//! Atomic column-wise table append with explicit source-to-destination mapping.

use std::ops::Range;

use super::storage::{ColumnStorage, ExtrasStorage, invariant};
use super::{ColumnSpec, Schema, Table, TableError, collect_extras, prepare_cell};
use crate::{DataType, Value};

/// One source column copied into one destination column during table append.
///
/// A source may be reused for several destinations; each destination may appear
/// only once. Unmapped destination columns receive nulls.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ColumnMapping {
    /// Column position in the source table.
    pub source: usize,
    /// Column position in the destination table.
    pub destination: usize,
}

impl ColumnMapping {
    /// Creates a source-to-destination mapping.
    #[must_use]
    pub const fn new(source: usize, destination: usize) -> Self {
        Self {
            source,
            destination,
        }
    }
}

impl Table {
    /// Appends all physical source rows by column position.
    ///
    /// Widths must match. Names need not match; destination converters and
    /// nullability apply. Source tombstones and extras are preserved, and existing
    /// rows retain their positions. Destination properties remain unchanged;
    /// source properties are not merged. Returns the newly appended range.
    ///
    /// # Errors
    ///
    /// Returns a width, type, nullability, conversion, extras, or row-count error
    /// without changing the destination. Converter side effects cannot be rolled
    /// back. Allocation failure follows ordinary Rust allocation behavior.
    pub fn append(&mut self, source: &Self) -> Result<Range<usize>, TableError> {
        if self.column_count() != source.column_count() {
            return Err(TableError::RowWidth {
                expected: self.column_count(),
                actual: source.column_count(),
            });
        }

        let mapping: Vec<_> = (0..self.column_count())
            .map(|column| ColumnMapping::new(column, column))
            .collect();
        self.append_mapped(source, &mapping)
    }

    /// Appends all physical rows using destination primary names and aliases.
    ///
    /// Each destination name/alias is resolved through source schema lookup.
    /// Matching different source columns is ambiguous and rejected. Missing
    /// destinations receive nulls, so must be nullable. Unmatched fixed source
    /// columns are omitted. Extras, tombstones, properties and atomicity follow
    /// [`Self::append`].
    ///
    /// # Errors
    ///
    /// Returns an ambiguous mapping or any error from [`Self::append_mapped`].
    pub fn append_named(&mut self, source: &Self) -> Result<Range<usize>, TableError> {
        let mut mapping = Vec::with_capacity(self.column_count());

        for (destination, spec) in self.schema().iter().enumerate() {
            let primary = source.schema().column_index(spec.name());
            let alias = spec
                .alias()
                .and_then(|name| source.schema().column_index(name));
            if primary.is_some() && alias.is_some() && primary != alias {
                return Err(TableError::AmbiguousColumnMapping {
                    column: destination,
                });
            }

            if let Some(column) = primary.or(alias) {
                mapping.push(ColumnMapping::new(column, destination));
            }
        }

        self.append_mapped(source, &mapping)
    }

    /// Appends all physical source rows with an explicit column mapping.
    ///
    /// Unmapped destinations receive nulls and must be nullable, even for an empty
    /// source. Repeated sources are allowed; repeated destinations are rejected.
    /// Exact-type columns bypass converters. Other non-null values require the
    /// destination's explicit converter; there is no implicit numeric coercion.
    /// Extras are preserved and validated against the destination schema: closed
    /// schemas or collisions with destination names/aliases reject the batch.
    /// Unmapped fixed source columns are omitted rather than becoming extras.
    ///
    /// All fallible preparation occurs before any destination mutation. Compatible
    /// columns are extended directly from the source after validation; converted
    /// and null-filled columns are staged cell by cell.
    /// Source tombstones are copied. Destination properties remain unchanged.
    ///
    /// ```
    /// use gd::{ColumnMapping, ColumnSpec, DataType, Schema, Table, Value};
    /// let mut source = Table::new(Schema::new([
    ///     ColumnSpec::new("name", DataType::String),
    ///     ColumnSpec::new("id", DataType::I64),
    /// ])?);
    /// source.push_row([Value::from("Ada"), Value::I64(7)])?;
    /// let mut target = Table::new(Schema::new([
    ///     ColumnSpec::new("id", DataType::I64),
    ///     ColumnSpec::new("name", DataType::String),
    /// ])?);
    /// assert_eq!(target.append_mapped(&source, &[
    ///     ColumnMapping::new(1, 0), ColumnMapping::new(0, 1),
    /// ])?, 0..1);
    /// # Ok::<(), gd::TableError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns mapping bounds/duplication, type, nullability, conversion, extras,
    /// or row-count errors without appending any row. Converter side effects and
    /// allocation failures are outside this transactional guarantee.
    pub fn append_mapped(
        &mut self,
        source: &Self,
        mapping: &[ColumnMapping],
    ) -> Result<Range<usize>, TableError> {
        let first_row = self.row_count;
        let new_row_count = first_row
            .checked_add(source.row_count)
            .ok_or(TableError::RowCountOverflow)?;

        let layout = resolve_mapping(source.column_count(), self.column_count(), mapping)?;
        let staged_columns = stage_columns(self.schema(), source, &layout)?;
        let staged_extras = stage_extras(self.schema(), source)?;

        // Verify every storage pair before mutating the destination, so the
        // commit below only repeats infallible typed extensions.
        let compatible = self.extras.can_append(&staged_extras)
            && self
                .columns
                .iter()
                .zip(&staged_columns)
                .all(|(column, addition)| addition.fits(column));

        if !compatible {
            return Err(TableError::InternalInvariant {
                detail: "append storage layouts differ",
            });
        }

        for (column, addition) in self.columns.iter_mut().zip(staged_columns) {
            addition.append_to(column)?;
        }

        self.extras.append(staged_extras)?;
        self.tombstones
            .append(&source.tombstones, first_row, source.row_count);
        self.row_count = new_row_count;

        Ok(first_row..new_row_count)
    }
}

fn layouts_match(source: &ColumnSpec, destination: &ColumnSpec) -> bool {
    let common = source.data_type() == destination.data_type()
        && source.is_nullable() == destination.is_nullable()
        && source.fixed_string_capacity() == destination.fixed_string_capacity()
        && source.is_interned_string() == destination.is_interned_string();
    #[cfg(feature = "german-strings")]
    let common = common && source.is_german_string() == destination.is_german_string();
    common
}

/// Returns the source column mapped to each destination column.
fn resolve_mapping(
    source_width: usize,
    destination_width: usize,
    mapping: &[ColumnMapping],
) -> Result<Vec<Option<usize>>, TableError> {
    let mut layout = vec![None; destination_width];

    for &ColumnMapping {
        source,
        destination,
    } in mapping
    {
        if source >= source_width {
            return Err(TableError::ColumnOutOfBounds {
                column: source,
                column_count: source_width,
            });
        }

        let slot = layout
            .get_mut(destination)
            .ok_or(TableError::ColumnOutOfBounds {
                column: destination,
                column_count: destination_width,
            })?;

        if slot.replace(source).is_some() {
            return Err(TableError::DuplicateColumnMapping {
                column: destination,
            });
        }
    }

    Ok(layout)
}

/// The cells that an append adds to one destination column.
enum Addition<'a> {
    /// No cells, because the source has no rows.
    Nothing,
    /// A source column whose storage layout matches the destination.
    Direct(&'a ColumnStorage),
    /// Cells converted to the destination layout in advance.
    Staged(ColumnStorage),
}

impl Addition<'_> {
    fn fits(&self, destination: &ColumnStorage) -> bool {
        match self {
            Self::Nothing => true,
            Self::Direct(source) => destination.can_append(source),
            Self::Staged(staged) => destination.can_append(staged),
        }
    }

    fn append_to(self, destination: &mut ColumnStorage) -> Result<(), TableError> {
        match self {
            Self::Nothing => Ok(()),
            Self::Direct(source) => destination.append_from(source),
            Self::Staged(staged) => destination.append(staged),
        }
    }
}

fn stage_columns<'a>(
    schema: &Schema,
    source: &'a Table,
    layout: &[Option<usize>],
) -> Result<Vec<Addition<'a>>, TableError> {
    schema
        .iter()
        .zip(layout)
        .enumerate()
        .map(|(destination, (spec, &from))| match from {
            Some(from) => stage_mapped_column(spec, source, from, destination),
            None => stage_null_column(spec, source.row_count, destination),
        })
        .collect()
}

fn stage_null_column<'a>(
    spec: &ColumnSpec,
    rows: usize,
    destination: usize,
) -> Result<Addition<'a>, TableError> {
    if !spec.is_nullable() {
        return Err(TableError::NullNotAllowed {
            column: destination,
        });
    }

    if rows == 0 {
        return Ok(Addition::Nothing);
    }

    let mut column = ColumnStorage::for_spec(spec, rows);

    for _ in 0..rows {
        column
            .push_validated(Value::Null)
            .map_err(invariant)?;
    }

    Ok(Addition::Staged(column))
}

fn stage_mapped_column<'a>(
    spec: &ColumnSpec,
    source: &'a Table,
    from: usize,
    destination: usize,
) -> Result<Addition<'a>, TableError> {
    let (Some(source_spec), Some(storage)) =
        (source.schema().column(from), source.columns.get(from))
    else {
        return Err(TableError::InternalInvariant {
            detail: "mapped source column is missing",
        });
    };

    if layouts_match(source_spec, spec) {
        return Ok(Addition::Direct(storage));
    }

    if source_spec.data_type() != spec.data_type()
        && source_spec.data_type() != DataType::Null
        && spec.converter().is_none()
    {
        return Err(TableError::TypeMismatch {
            column: destination,
            expected: spec.data_type(),
            actual: source_spec.data_type(),
        });
    }

    let mut column = ColumnStorage::for_spec(spec, source.row_count);

    for row in 0..source.row_count {
        let mut value = source.cell(row, from)?.to_owned();
        prepare_cell(spec, &mut value, destination)?;
        column.push_validated(value).map_err(invariant)?;
    }

    Ok(Addition::Staged(column))
}

fn stage_extras(schema: &Schema, source: &Table) -> Result<ExtrasStorage, TableError> {
    let mut staged_extras =
        ExtrasStorage::with_capacity(schema.unknown_fields(), source.row_count);

    for row in 0..source.row_count {
        staged_extras.push_empty();

        if let Some(extras) = source.extras.get(row) {
            let extras = collect_extras(
                schema,
                extras
                    .iter()
                    .map(|(name, value)| (name, value.clone())),
            )?;

            if !extras.is_empty() {
                staged_extras.set(row, extras)?;
            }
        }
    }

    Ok(staged_extras)
}
