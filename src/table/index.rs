//! Borrowing hash indexes over supported table columns.

use ahash::{AHashMap, AHashSet};
use smallvec::SmallVec;
use uuid::Uuid;

use crate::{DataType, ValueRef};

use super::{Table, TableError};

/// A hashable borrowed table-index key.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum IndexKeyRef<'a> {
    /// A Boolean key.
    Bool(bool),
    /// Any signed integer key, widened without loss.
    Signed(i64),
    /// Any unsigned integer key, widened without loss.
    Unsigned(u64),
    /// A UTF-8 string key.
    String(&'a str),
    /// An arbitrary byte sequence key.
    Bytes(&'a [u8]),
    /// A UUID key.
    Uuid(Uuid),
}

impl<'a> IndexKeyRef<'a> {
    pub(super) fn from_value(value: ValueRef<'a>) -> Option<Self> {
        Some(match value {
            ValueRef::Null | ValueRef::F32(_) | ValueRef::F64(_) => return None,
            ValueRef::Bool(value) => Self::Bool(value),
            ValueRef::I8(value) => Self::Signed(i64::from(value)),
            ValueRef::I16(value) => Self::Signed(i64::from(value)),
            ValueRef::I32(value) => Self::Signed(i64::from(value)),
            ValueRef::I64(value) => Self::Signed(value),
            ValueRef::U8(value) => Self::Unsigned(u64::from(value)),
            ValueRef::U16(value) => Self::Unsigned(u64::from(value)),
            ValueRef::U32(value) => Self::Unsigned(u64::from(value)),
            ValueRef::U64(value) => Self::Unsigned(value),
            ValueRef::String(value) => Self::String(value),
            ValueRef::Bytes(value) => Self::Bytes(value),
            ValueRef::Uuid(value) => Self::Uuid(value),
        })
    }
}

impl<'a> From<&'a str> for IndexKeyRef<'a> {
    fn from(value: &'a str) -> Self {
        Self::String(value)
    }
}

impl<'a> From<&'a [u8]> for IndexKeyRef<'a> {
    fn from(value: &'a [u8]) -> Self {
        Self::Bytes(value)
    }
}

impl From<bool> for IndexKeyRef<'_> {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<Uuid> for IndexKeyRef<'_> {
    fn from(value: Uuid) -> Self {
        Self::Uuid(value)
    }
}

macro_rules! impl_index_integer {
    (signed: $($signed:ty),*; unsigned: $($unsigned:ty),*) => {
        $(
            impl From<$signed> for IndexKeyRef<'_> {
                fn from(value: $signed) -> Self {
                    Self::Signed(i64::from(value))
                }
            }
        )*
        $(
            impl From<$unsigned> for IndexKeyRef<'_> {
                fn from(value: $unsigned) -> Self {
                    Self::Unsigned(u64::from(value))
                }
            }
        )*
    };
}

impl_index_integer!(signed: i8, i16, i32, i64; unsigned: u8, u16, u32, u64);

/// An immutable hash index borrowing keys from one table column.
///
/// Null rows and tombstoned rows are tracked separately. Tombstoned rows are
/// excluded from the key map and from [`ColumnIndex::null_rows`]. Floating-point
/// columns are rejected because NaN and signed-zero equality need an explicit
/// application policy.
#[derive(Clone, Debug)]
pub struct ColumnIndex<'a> {
    table: &'a Table,
    column: usize,
    by_key: IndexStorage<'a>,
    null_rows: SmallVec<[usize; 1]>,
    tombstoned_rows: SmallVec<[usize; 1]>,
}

#[derive(Clone, Debug)]
enum IndexStorage<'a> {
    Bool(AHashMap<bool, SmallVec<[usize; 1]>>),
    Signed(AHashMap<i64, SmallVec<[usize; 1]>>),
    Unsigned(AHashMap<u64, SmallVec<[usize; 1]>>),
    String(AHashMap<&'a str, SmallVec<[usize; 1]>>),
    Bytes(AHashMap<&'a [u8], SmallVec<[usize; 1]>>),
    Uuid(AHashMap<Uuid, SmallVec<[usize; 1]>>),
}

impl<'a> IndexStorage<'a> {
    fn new(data_type: DataType, capacity: usize) -> Result<Self, TableError> {
        Ok(match data_type {
            DataType::Bool => Self::Bool(AHashMap::with_capacity(capacity)),
            DataType::I8 | DataType::I16 | DataType::I32 | DataType::I64 => {
                Self::Signed(AHashMap::with_capacity(capacity))
            }
            DataType::U8 | DataType::U16 | DataType::U32 | DataType::U64 => {
                Self::Unsigned(AHashMap::with_capacity(capacity))
            }
            DataType::String => Self::String(AHashMap::with_capacity(capacity)),
            DataType::Bytes => Self::Bytes(AHashMap::with_capacity(capacity)),
            DataType::Uuid => Self::Uuid(AHashMap::with_capacity(capacity)),
            DataType::Null | DataType::F32 | DataType::F64 => {
                return Err(TableError::UnsupportedIndexType(data_type));
            }
        })
    }

    fn insert(&mut self, value: ValueRef<'a>, row: usize) -> Result<(), TableError> {
        macro_rules! insert {
            ($map:expr, $key:expr) => {
                $map.entry($key).or_default().push(row)
            };
        }

        match (self, IndexKeyRef::from_value(value)) {
            (Self::Bool(map), Some(IndexKeyRef::Bool(key))) => insert!(map, key),
            (Self::Signed(map), Some(IndexKeyRef::Signed(key))) => insert!(map, key),
            (Self::Unsigned(map), Some(IndexKeyRef::Unsigned(key))) => insert!(map, key),
            (Self::String(map), Some(IndexKeyRef::String(key))) => insert!(map, key),
            (Self::Bytes(map), Some(IndexKeyRef::Bytes(key))) => insert!(map, key),
            (Self::Uuid(map), Some(IndexKeyRef::Uuid(key))) => insert!(map, key),
            _ => {
                return Err(TableError::InternalInvariant {
                    detail: "value type did not match index storage",
                });
            }
        }

        Ok(())
    }

    fn rows(&self, key: IndexKeyRef<'_>) -> &[usize] {
        match (self, key) {
            (Self::Bool(map), IndexKeyRef::Bool(key)) => map.get(&key),
            (Self::Signed(map), IndexKeyRef::Signed(key)) => map.get(&key),
            (Self::Unsigned(map), IndexKeyRef::Unsigned(key)) => map.get(&key),
            (Self::String(map), IndexKeyRef::String(key)) => map.get(key),
            (Self::Bytes(map), IndexKeyRef::Bytes(key)) => map.get(key),
            (Self::Uuid(map), IndexKeyRef::Uuid(key)) => map.get(&key),
            _ => None,
        }
        .map_or(&[], SmallVec::as_slice)
    }

    fn len(&self) -> usize {
        match self {
            Self::Bool(map) => map.len(),
            Self::Signed(map) => map.len(),
            Self::Unsigned(map) => map.len(),
            Self::String(map) => map.len(),
            Self::Bytes(map) => map.len(),
            Self::Uuid(map) => map.len(),
        }
    }
}

/// Estimates how many distinct keys a column is likely to produce.
///
/// A full row-count reservation is wasted for low-cardinality columns but
/// avoids repeated growth for unique ones. Sample a bounded number of live rows
/// and extrapolate conservatively: a sample that is mostly distinct keeps the
/// row-count reservation, while a low-distinct sample reserves only a small
/// multiple of its observed key count.
fn estimated_capacity(table: &Table, storage: &super::storage::ColumnStorage) -> usize {
    let live_row_count = table.live_row_count();

    if live_row_count <= super::INDEX_SMALL_TABLE_ROWS {
        return live_row_count;
    }

    let mut distinct_keys = AHashSet::with_capacity(super::INDEX_SAMPLE_ROWS);
    let mut sampled_rows = 0;

    for row in 0..table.row_count() {
        if table.tombstones.is_tombstoned(row) {
            continue;
        }
        if sampled_rows == super::INDEX_SAMPLE_ROWS {
            break;
        }

        sampled_rows += 1;

        if let Some(value) = storage.get(row) {
            if let Some(key) = IndexKeyRef::from_value(value) {
                distinct_keys.insert(key);
            }
        }
    }

    if distinct_keys.len().saturating_mul(2) >= sampled_rows {
        live_row_count
    } else {
        distinct_keys
            .len()
            .saturating_mul(4)
            .clamp(16, live_row_count)
    }
}

impl<'a> ColumnIndex<'a> {
    pub(super) fn new(table: &'a Table, column: usize) -> Result<Self, TableError> {
        let spec = table
            .schema
            .column(column)
            .ok_or(TableError::ColumnOutOfBounds {
                column,
                column_count: table.column_count(),
            })?;

        let storage = table
            .columns
            .get(column)
            .ok_or(TableError::ColumnOutOfBounds {
                column,
                column_count: table.column_count(),
            })?;

        let mut by_key =
            IndexStorage::new(spec.data_type(), estimated_capacity(table, storage))?;
        let mut null_rows = SmallVec::new();
        let mut tombstoned_rows = SmallVec::new();

        for row in 0..table.row_count() {
            if table.tombstones.is_tombstoned(row) {
                tombstoned_rows.push(row);
                continue;
            }

            let value = storage.get(row).ok_or(TableError::RowOutOfBounds {
                row,
                row_count: table.row_count(),
            })?;

            if value == ValueRef::Null {
                null_rows.push(row);
            } else {
                by_key.insert(value, row)?;
            }
        }

        Ok(Self {
            table,
            column,
            by_key,
            null_rows,
            tombstoned_rows,
        })
    }

    /// Returns the indexed column position.
    #[must_use]
    pub const fn column(&self) -> usize {
        self.column
    }

    /// Returns the source table.
    #[must_use]
    pub const fn table(&self) -> &'a Table {
        self.table
    }

    /// Returns all rows exactly matching `key` in insertion order.
    #[must_use]
    pub fn rows(&self, key: IndexKeyRef<'_>) -> &[usize] {
        self.by_key.rows(key)
    }

    /// Returns all live rows whose indexed cell is null.
    #[must_use]
    pub fn null_rows(&self) -> &[usize] {
        &self.null_rows
    }

    /// Returns the tombstoned rows excluded from this index.
    #[must_use]
    pub fn tombstoned_rows(&self) -> &[usize] {
        &self.tombstoned_rows
    }

    /// Returns the number of distinct non-null keys.
    #[must_use]
    pub fn distinct_key_count(&self) -> usize {
        self.by_key.len()
    }
}
