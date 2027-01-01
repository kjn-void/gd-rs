//! Inline records with shared field names and optional row-local extras.

use std::sync::Arc;

use compact_str::CompactString;

use super::{
    ColumnSpec, RowExtras, Schema, TableError, UnknownFields, collect_extras, validate_cell,
    validate_extra_name,
};
use crate::{Value, ValueRef};

/// Maps a typed record to borrowed values in schema order.
///
/// Implement [`Self::FIELD_COUNT`] and [`Self::field`] for the fixed fields.
/// Use [`RecordWithExtras`] to opt into row-local fields.
pub trait NamedRecord {
    /// Number of fixed fields in each record.
    const FIELD_COUNT: usize;

    /// Schema policy required by this record layout.
    const UNKNOWN_FIELDS: UnknownFields = UnknownFields::Reject;

    /// Returns a field by position, using [`ValueRef::Null`] for a null field
    /// and `None` for a position outside the record.
    fn field(&self, column: usize) -> Option<ValueRef<'_>>;

    /// Returns the row-local fields, excluding all fixed fields.
    fn extras(&self) -> impl Iterator<Item = (&str, ValueRef<'_>)> {
        std::iter::empty()
    }

    /// Looks up a row-local field.
    fn extra(&self, name: &str) -> Option<ValueRef<'_>> {
        self.extras()
            .find_map(|(key, value)| (key == name).then_some(value))
    }
}

/// A typed record with one optional pointer to lazily allocated row-local fields.
#[derive(Clone, Debug)]
pub struct RecordWithExtras<R> {
    /// Fixed fields stored inline.
    pub record: R,
    extras: Option<Box<RowExtras>>,
}

impl<R> RecordWithExtras<R> {
    /// Wraps a record without allocating any extras.
    #[must_use]
    pub const fn new(record: R) -> Self {
        Self {
            record,
            extras: None,
        }
    }
}

impl<R: NamedRecord> NamedRecord for RecordWithExtras<R> {
    const FIELD_COUNT: usize = R::FIELD_COUNT;
    const UNKNOWN_FIELDS: UnknownFields = UnknownFields::Store;

    fn field(&self, column: usize) -> Option<ValueRef<'_>> {
        self.record.field(column)
    }

    fn extras(&self) -> impl Iterator<Item = (&str, ValueRef<'_>)> {
        self.extras
            .iter()
            .flat_map(|fields| fields.iter())
            .map(|(name, value)| (name, value.as_ref()))
    }

    fn extra(&self, name: &str) -> Option<ValueRef<'_>> {
        self.extras.as_ref()?.get(name).map(Value::as_ref)
    }
}

/// An array of inline records with a shared schema for named reads.
///
/// [`NamedRecord`] defines the field order. The record type determines physical
/// storage, including nulls and strings. Cloning the table clones the records
/// and shares the schema. Input converters are never invoked.
#[derive(Clone, Debug)]
pub struct NamedRecordTable<R> {
    schema: Arc<Schema>,
    records: Vec<R>,
}

fn validated_field<'a>(
    record: &'a impl NamedRecord,
    spec: &ColumnSpec,
    column: usize,
) -> Result<ValueRef<'a>, TableError> {
    let value = record
        .field(column)
        .ok_or(TableError::SchemaMismatch)?;
    validate_cell(spec, value, column)?;

    Ok(value)
}

impl<R: NamedRecord> NamedRecordTable<R> {
    /// Creates an empty table with an owned or shared schema.
    ///
    /// # Errors
    /// Returns [`TableError::RowWidth`] for a different field count or
    /// [`TableError::SchemaMismatch`] for a different unknown-field policy.
    pub fn new(schema: impl Into<Arc<Schema>>) -> Result<Self, TableError> {
        Self::with_capacity(schema, 0)
    }

    /// Creates a table with space for `row_capacity` inline records.
    ///
    /// # Errors
    /// Returns the same schema errors as [`Self::new`].
    pub fn with_capacity(
        schema: impl Into<Arc<Schema>>,
        row_capacity: usize,
    ) -> Result<Self, TableError> {
        let schema = schema.into();

        if schema.len() != R::FIELD_COUNT {
            return Err(TableError::RowWidth {
                expected: schema.len(),
                actual: R::FIELD_COUNT,
            });
        }

        if schema.unknown_fields() != R::UNKNOWN_FIELDS {
            return Err(TableError::SchemaMismatch);
        }

        Ok(Self {
            schema,
            records: Vec::with_capacity(row_capacity),
        })
    }

    /// Borrows the fixed schema.
    #[must_use]
    pub fn schema(&self) -> &Schema {
        &self.schema
    }

    /// Clones the schema handle without copying metadata.
    #[must_use]
    pub fn schema_arc(&self) -> Arc<Schema> {
        Arc::clone(&self.schema)
    }

    /// Returns the number of records.
    #[must_use]
    pub fn row_count(&self) -> usize {
        self.records.len()
    }

    /// Borrows the contiguous records without projecting any fields.
    #[must_use]
    pub fn as_slice(&self) -> &[R] {
        &self.records
    }

    /// Edits records directly. Callers must preserve the schema contract,
    /// including extra names. Dynamic reads validate the requested fixed field.
    pub fn as_mut_slice(&mut self) -> &mut [R] {
        &mut self.records
    }

    /// Validates and appends one record, returning its row position.
    ///
    /// # Errors
    /// Returns an error without appending if a fixed field is missing, has an
    /// incompatible type, null or string length, or an extra shadows a column.
    pub fn push(&mut self, record: R) -> Result<usize, TableError> {
        for (name, _) in record.extras() {
            validate_extra_name(&self.schema, name)?;
        }

        self.validate_fields_and_push(record)
    }

    fn validate_fields_and_push(&mut self, record: R) -> Result<usize, TableError> {
        for (column, spec) in self.schema.iter().enumerate() {
            validated_field(&record, spec, column)?;
        }

        let row = self.row_count();
        self.records.push(record);

        Ok(row)
    }

    fn row(&self, row: usize) -> Result<&R, TableError> {
        self.records
            .get(row)
            .ok_or(TableError::RowOutOfBounds {
                row,
                row_count: self.row_count(),
            })
    }

    /// Reads a fixed field by position.
    ///
    /// # Errors
    /// Returns a bounds error for an invalid position or a validation error
    /// if the field no longer matches the schema.
    pub fn cell(&self, row: usize, column: usize) -> Result<ValueRef<'_>, TableError> {
        let record = self.row(row)?;
        let spec = self
            .schema
            .column(column)
            .ok_or(TableError::ColumnOutOfBounds {
                column,
                column_count: self.schema.len(),
            })?;

        validated_field(record, spec, column)
    }

    /// Reads a fixed field by name or alias, or an extra by name.
    ///
    /// # Errors
    /// Returns [`TableError::ColumnNotFound`] for an unknown name or a position
    /// or validation error as in [`Self::cell`].
    pub fn cell_named(&self, row: usize, name: &str) -> Result<ValueRef<'_>, TableError> {
        if let Some(column) = self.schema.column_index(name) {
            return self.cell(row, column);
        }

        if R::UNKNOWN_FIELDS == UnknownFields::Store {
            if let Some(value) = self.row(row)?.extra(name) {
                return Ok(value);
            }
        }

        Err(TableError::ColumnNotFound(name.into()))
    }
}

impl<R: NamedRecord> NamedRecordTable<RecordWithExtras<R>> {
    /// Appends a typed record with row-local fields. Repeated names keep the
    /// last value. Empty extras need no allocation.
    ///
    /// # Errors
    /// Returns the same validation errors as [`Self::push`] without appending.
    pub fn push_with_extras<I, K, V>(
        &mut self,
        record: R,
        extras: I,
    ) -> Result<usize, TableError>
    where
        I: IntoIterator<Item = (K, V)>,
        K: Into<CompactString>,
        V: Into<Value>,
    {
        let extras = collect_extras(&self.schema, extras)?;

        self.validate_fields_and_push(RecordWithExtras {
            record,
            extras: (!extras.is_empty()).then(|| Box::new(extras)),
        })
    }

    /// Inserts or replaces a row-local field, allocating storage on first use.
    ///
    /// # Errors
    /// Returns an error for an invalid row or a declared name or alias.
    pub fn set_extra(
        &mut self,
        row: usize,
        name: impl Into<CompactString>,
        value: impl Into<Value>,
    ) -> Result<(), TableError> {
        let name = name.into();
        validate_extra_name(&self.schema, &name)?;

        let row_count = self.row_count();
        let record = self
            .records
            .get_mut(row)
            .ok_or(TableError::RowOutOfBounds { row, row_count })?;

        record
            .extras
            .get_or_insert_with(Box::default)
            .set(name, value.into());

        Ok(())
    }
}
