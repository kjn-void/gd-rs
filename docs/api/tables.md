# Tables and schemas

The C++ documentation describes member tables, DTO tables, and tables with per-row
argument sidecars. `gd-rs` consolidates the fixed-schema behavior into one `Table`:

- an immutable, shareable `Schema` describes names, aliases, types, and nullability;
- each column stores its primitive type directly in a contiguous vector;
- an opt-in schema policy stores unknown names as lazy row-local extras;
- `Row` and `Column` are borrowing views;
- `SharedTableSelection` retains immutable source storage through `Arc<Table>`;
- `SharedTableProjection` shares mutable source storage through `Arc<RwLock<Table>>`;
- all fixed-row mutations validate the complete schema contract.

There is no distinction between a temporary DTO table and a long-lived member table.
Choose ownership and placement through ordinary Rust structs and function signatures.

## Named inline records

Use `NamedRecordTable<R>` for an array of structs (AoS) with a known Rust
layout and runtime field names. Implement `NamedRecord` in schema order.
Return `Some(ValueRef::Null)` for a null field and `None` for an invalid
position. The schema maps both primary names and aliases to positions.

`NamedRecordTable<R>` uses the default `UnknownFields::Reject` policy for a
plain record. For row-local fields, wrap the same record in `RecordWithExtras<R>`
and select `UnknownFields::Store`.

```rust
use gd::{
    ColumnSpec, DataType, NamedRecord, NamedRecordTable, RecordWithExtras,
    Schema, UnknownFields, ValueRef,
};
use std::sync::Arc;

struct Reading {
    id: u32,
    score: Option<i32>,
}

impl NamedRecord for Reading {
    const FIELD_COUNT: usize = 2;

    fn field(&self, column: usize) -> Option<ValueRef<'_>> {
        match column {
            0 => Some(ValueRef::U32(self.id)),
            1 => Some(self.score.map_or(ValueRef::Null, ValueRef::I32)),
            _ => None,
        }
    }
}

let schema = Schema::new([
    ColumnSpec::new("id", DataType::U32).with_alias("sensor"),
    ColumnSpec::new("score", DataType::I32).nullable(true),
])?;
let shared = Arc::new(schema.clone());
let mut readings = NamedRecordTable::with_capacity(Arc::clone(&shared), 3)?;
readings.push(Reading { id: 7, score: None })?;
assert_eq!(readings.cell_named(0, "sensor")?, ValueRef::U32(7));
assert_eq!(readings.cell(0, 1)?, ValueRef::Null);
readings.as_mut_slice()[0].score = Some(42);
assert_eq!(readings.cell_named(0, "score")?, ValueRef::I32(42));

let open = schema.with_unknown_fields(UnknownFields::Store);
let mut events = NamedRecordTable::<RecordWithExtras<Reading>>::new(open)?;
events.push(RecordWithExtras::new(Reading { id: 8, score: None }))?;
events.set_extra(0, "source", "lab")?;
events.push_with_extras(Reading { id: 9, score: Some(5) }, [("batch", 3)])?;
assert_eq!(events.as_slice()[0].record.id, 8);
assert_eq!(events.cell_named(0, "source")?, ValueRef::String("lab"));
assert_eq!(events.cell_named(1, "batch")?, ValueRef::I32(3));
# Ok::<(), gd::TableError>(())
```

- `new` and `with_capacity` accept a `Schema` or `Arc<Schema>`. Reuse
  `schema_arc()` across tables to share metadata. A field count mismatch
  returns `TableError::RowWidth` and a policy mismatch returns `TableError::SchemaMismatch`.
- `push` and `push_with_extras` return the appended row position. Both check
  fixed fields before appending. A missing field returns `SchemaMismatch`.
  Type, nullability and string byte limits apply directly to the projected
  values. Typed records bypass input converters.
- `as_slice` and `as_mut_slice` expose the records directly. Keep typed edits
  compatible with the schema. `cell` and `cell_named` validate the requested
  fixed field on read. The caller defines field order, so swapping two
  same-typed fields in `field` cannot be detected.
- `set_extra` and `push_with_extras` reject declared names and aliases with
  `ExtraFieldConflictsWithColumn`. Repeated extra names keep the last value.
  Read extras with `cell_named` or iterate a record's `extras()` in unspecified
  order. A missing extra returns `ColumnNotFound` from `cell_named`.

See [inline record storage](../high-level/table.md#inline-record-storage)
for the layout and trade-offs.

## Typed shared records

`SharedRecordTable<S>` is a separate typed table with one column of `Arc<S>`
handles. It accepts arbitrary Rust structs without extending the closed dynamic
`Value` types. Fields inside `S` are accessed through Rust, rather than named schema
columns. It has no dynamic table formatting, SQL, nullability or index adapters.

```rust
use gd::SharedRecordTable;
use std::sync::Arc;

#[derive(Clone)]
struct Record { id: u64, name: String }

let mut source = SharedRecordTable::new();
source.push(Record { id: 1, name: "Anna".into() });
let mut target = source.filter(|record| record.id == 1);
assert!(Arc::ptr_eq(&source.as_slice()[0], &target.as_slice()[0]));
target.get_mut(0).unwrap().name.push_str(" edited"); // Arc::make_mut clones this record.
assert_eq!(source.get(0).unwrap().name, "Anna");
drop(source);
assert_eq!(target.get(0).unwrap().name, "Anna edited");
```

`push` allocates one `Arc`; `push_shared` takes an existing handle. `as_slice`
borrows the contiguous handle column and `get` borrows a record. `clone`,
`copy_rows`, and `filter` clone handles only. `copy_rows` preserves order and
duplicate positions, and rejects the first out-of-range position before copying.
The target remains valid after the source is dropped, but it initially shares all
record payloads. `get_mut` requires `S: Clone` and uses copy-on-write; its clone
depth follows the record's `Clone` implementation. Interior mutability inside `S`
continues to share whatever `S` itself shares.

With `rayon`, `par_copy_rows` and `par_filter` require `S: Send + Sync`, use the
current Rayon pool, and preserve output order. Parallel filtering fuses predicate
evaluation and Arc cloning into local buffers, then concatenates the buffers into
one destination handle vector. Serial filtering reserves the source row count as an upper bound and
copies matched handles directly. No record strings are copied during either path.

`par_filter_chunked(chunk_rows, predicate)` offers an explicit grain size. Each
chunk reserves enough local handle slots for its source rows, then all matched
handles are concatenated in source order into one target. This can reduce local
buffer growth for cheap predicates. Smaller chunks allow more work stealing;
larger chunks use fewer temporary allocations. A zero chunk size panics.

`par_drop()` consumes a table and releases its handles in parallel, joining all
work before returning. It also destroys payloads when those handles are the final
owners. Ordinary `drop` remains sequential. Tables below 4,096 rows use the caller
to avoid parallel dispatch overhead. Both methods use the current Rayon pool:

```rust
# #[cfg(feature = "rayon")] {
use gd::SharedRecordTable;
let source = SharedRecordTable::from(
    (0..10_000).map(std::sync::Arc::new).collect::<Vec<_>>()
);
let pool = rayon::ThreadPoolBuilder::new().num_threads(8).build().unwrap();
let target = pool.install(|| source.par_filter_chunked(1_024, |row| row % 2 == 0));
assert_eq!(target.row_count(), 5_000);
pool.install(|| target.par_drop());
assert_eq!(source.row_count(), 10_000);
# }
```

Choose the pool and grain for the workload. Parallel cleanup is especially useful
when target destruction would otherwise serialize many atomic decrements; it is
not automatically beneficial for small targets or heavily contended shared handles.

Arc also permits handles and tables to cross threads when `S: Send + Sync`.
Replacing Arc with Rc would prevent directly sharing the handle column with Rayon
or returning worker-local handle buffers. An Rc design can instead lend `&S`
payload references to workers, collect row positions, and clone its handles only
on the caller; that is a different pipeline with serial target construction.

See the [whole-record benchmark](../high-level/examples/filter-copy-results.md) for the
cost difference between independently copied values and shared record handles.

## Defining a schema

```rust
use gd::{ColumnSpec, DataType, Schema};

let schema = Schema::new([
    ColumnSpec::new("id", DataType::U64),
    ColumnSpec::new("name", DataType::String).with_alias("display_name"),
    ColumnSpec::new("score", DataType::I32).nullable(true),
])
.unwrap();

assert_eq!(schema.len(), 3);
assert_eq!(schema.column_index("display_name"), Some(1));

```

Primary names and aliases must be unique across different columns. `Schema::new`
returns `TableError::DuplicateColumnName` rather than selecting one ambiguous column.

A `DataType::Null` column is always nullable. Other columns are non-nullable unless
`nullable(true)` is specified.

### Fixed-capacity string buffers

Ordinary `DataType::String` columns retain `CompactString` storage: short UTF-8
values fit inside their descriptors, and longer values own separate allocations.
Use `ColumnSpec::fixed_string(name, capacity)` to select fixed-capacity storage.
The logical type remains `DataType::String`. Each string column owns one byte
buffer and an offset/length descriptor per physical row; every row reserves
`capacity` bytes, including null and empty cells. Capacity is measured in UTF-8
bytes. Zero capacity or a capacity above `isize::MAX` panics at schema construction.

```rust
use gd::{ColumnSpec, DataType, FixedStringError, Schema, Table, Value};

let schema = Schema::new([
    ColumnSpec::new("id", DataType::U64),
    ColumnSpec::fixed_string("name", 32).nullable(true),
])?;
let mut table = Table::new(schema);
table.push_row([Value::U64(1), Value::from("Åsa")])?;
table.push_row([Value::U64(2), Value::Null])?;

let names = table.column(1).unwrap().fixed_strings().unwrap();
assert_eq!(names.capacity(), 32);
assert_eq!(names.get(0), Some(Some("Åsa")));
assert_eq!(names.get(1), Some(None));
assert_eq!(names.get(2), None);

let (_, output) = table.column_pair_mut(0, 1).unwrap();
let mut names = output.fixed_strings_mut().unwrap();
names.set(1, Some(""))?; // Empty and null are distinct.
assert_eq!(names.get(1), Some(Some("")));
assert!(matches!(
    names.set(0, Some(&"x".repeat(33))),
    Err(FixedStringError::TooLong { capacity: 32, actual: 33 })
));
assert_eq!(names.get(0), Some(Some("Åsa"))); // Failed writes preserve the value.
# Ok::<(), Box<dyn std::error::Error>>(())
```

`ColumnSpec::fixed_string_capacity()` reports this policy. Dynamic table and row
writes reject oversized values with `TableError::StringTooLong`, including values
produced by converters. Complete-row insertion and table append remain atomic.
Appending between ordinary strings and fixed buffers, or between different slot
capacities, validates and copies into the destination layout.

`Column::fixed_strings()` and `ColumnMut::fixed_strings_mut()` return `None` for
other storage layouts. `FixedStrings::iter()` borrows strings without allocating.
`FixedStringsMut::set()` returns `FixedStringError` for bounds, size, or nullability
errors before changing a cell. It bypasses input conversion because its inputs
already have the exact logical string type. `cell_mut()` and `iter_mut()` expose
`FixedStringCellMut`, whose `set()` replaces a value and `as_str_mut()` supports
safe operations that preserve byte length, such as ASCII case conversion.

UTF-8 validity is established at the write boundary: input is `&str` or an
already-valid owned string, and byte decoding must validate before producing it.
Reads and mutable string borrows trust this invariant without scanning stored
text again. Bounds, byte capacity, and nullability remain checked. The storage
keeps raw bytes and descriptors private; the three internal unchecked UTF-8
conversions rely on checked string writes and UTF-8-preserving safe mutation.

`FixedStringsMut::split_at(mid)` partitions both index descriptors and byte slots
into disjoint ranges that can be sent to scoped workers. Positions in either view
are relative to that view; splitting outside its length panics.
`RowsMut` splitting and Rayon row mutation also support these buffers. Views
include tombstoned physical rows. Copies own independent buffers; compaction and
gather rebuild offsets, while replacing a string preserves its slot offset.

Ordinary string columns additionally support
`as_slice::<compact_str::CompactString>()` and
`as_nullable_slice::<compact_str::CompactString>()`, plus the corresponding mutable
slice methods. These expose the stored string descriptors directly. Requesting these slices from fixed-buffer strings returns
`ColumnSliceError::FixedStringBuffer`; use the fixed-string views instead.

### Interned string columns

`ColumnSpec::interned_string(name)` opts one column into string interning. Its
logical type remains `DataType::String`; names, aliases, nullability, converters,
formatting and index keys retain their ordinary meanings. `is_interned_string()`
reports the policy. `ColumnSpec::new(name, DataType::String)` continues to use
ordinary `CompactString` storage, and `fixed_string` continues to use fixed slots.

```rust
use gd::{ColumnSpec, Schema, Table, Value, ValueRef};

let mut table = Table::new(Schema::new([
    ColumnSpec::interned_string("country").with_alias("region").nullable(true),
])?);
table.push_row(["Belgium".into()])?;
table.push_row(["Belgium".into()])?;
table.push_row([Value::Null])?;
{
    let strings = table.column(0).unwrap().interned_strings().unwrap();
    assert_eq!(strings.get(0).unwrap().unwrap().as_ptr(),
               strings.get(1).unwrap().unwrap().as_ptr());
    assert_eq!(strings.get(2), Some(None));
}
{
    let (_, [column]) = table.columns_io([], [0])?;
    let mut strings = column.interned_strings_mut().unwrap();
    strings.set(0, Some("France"))?;
    strings.set(2, Some(""))?; // An empty string is distinct from null.
}
assert_eq!(table.cell_named(1, "region")?, ValueRef::String("Belgium"));
assert_eq!(table.cell(2, 0)?, ValueRef::String(""));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Each non-null cell owns an `Arc` entry containing an immutable `Arc<str>` payload.
A synchronized lookup cache maps string contents to weak entry references.
Reads borrow `&str` without locking. Copies clone entry handles without hashing
strings or locking the cache; entry reference counts track the associated cells.
Writes hash the new text and briefly lock the cache. New columns start with
separate interners. Table clones,
projections and copied row selections share the originating interner and text
allocations while retaining independent cell handles. Replacing a cell never
changes another row or table's value.

The entry's destructor removes its cache key when its last associated cell is
replaced, removed or dropped. It checks entry identity so a concurrent replacement
under the same key remains valid. Tombstoned rows still retain their values until
compaction or removal.
Clones can keep values alive after source deletion. Hash-table/vector capacity may
remain reserved. Append between different interners reuses a destination payload
when its contents match, or retains the incoming immutable payload; reference counts
are tracked independently for each interner. Appending between ordinary, fixed and
interned strings preserves the destination storage policy and validates the entire
batch before changing destination rows.

`Column::interned_strings()` and `ColumnMut::interned_strings_mut()` return `None`
for other layouts. `InternedStrings` supports `len`, `is_empty`, `get` and `iter`;
`get` returns outer `None` for out-of-bounds and inner `None` for null. The mutable
view adds `as_view`, `set`, `cell_mut` and `split_at`. `InternedStringCellMut::set`
interns a replacement instead of exposing mutable text bytes.
`InternedStringError` reports bounds or disallowed-null writes before any change.
Typed string setters accept exact string values and do not run converters.

`split_at` divides cell handles into disjoint ranges. It supports scoped threads;
the shared interner synchronizes lookup, insertion and release. Existing `RowMut`,
`RowsMut::split_at`, Rayon row mutation/copies, concurrent-builder finalization,
borrowed selections, owning immutable selections and shared mutable projections
all support interned storage. CSV/JSON import and SQLite schema-based loading also
honor the policy. Ordering and indexes compare string contents.

The typed `CompactString` slice APIs access ordinary columns. Fixed, interned and
German columns cannot provide those slices and return the
`ColumnSliceError::FixedStringBuffer` layout error. Use the corresponding string views.
Interning adds per-cell reference-counting and write-side hashing/locking costs.
It is useful when repeated text or shared copies justify that overhead; it does
not promise a speed or memory improvement for mostly unique or short inline text.

### German/Umbra string columns

`ColumnSpec::german_string(name)` opts one column into the 16-byte German/Umbra
layout. It requires the `german-strings` feature on a 64-bit target. The logical
type remains `DataType::String`; names, aliases, nullability, converters,
formatting, import, SQLite loading, selection, append and compaction retain their
ordinary behavior. C++ GD has no equivalent column layout.

```rust
# #[cfg(feature = "german-strings")] {
use gd::{ColumnSpec, Schema, Table, Value, ValueRef};

let mut table = Table::new(Schema::new([
    ColumnSpec::german_string("name").nullable(true),
])?);
table.push_row(["Åsa".into()])?;
table.push_row(["a longer value".into()])?;
table.push_row([Value::Null])?;

{
    let strings = table.column(0).unwrap().german_strings().unwrap();
    assert_eq!(strings.get(0), Some(Some("Åsa")));
    assert_eq!(strings.get(2), Some(None));
}
{
    let (_, [column]) = table.columns_io([], [0])?;
    let mut strings = column.german_strings_mut().unwrap();
    strings.set(0, Some("Ada"))?;
}
assert_eq!(table.cell(0, 0)?, ValueRef::String("Ada"));
# }
# Ok::<(), Box<dyn std::error::Error>>(())
```

Cells store a 32-bit length, a four-byte prefix, and either eight inline bytes or a
heap pointer. Values up to 12 bytes stay inline; longer values allocate. Ordering
compares the prefix first and falls back to the complete text on a tie, preserving
ordinary bytewise `str` order including interior NUL bytes. Indexes hash and compare
complete text. `GermanStrings` supports `len`, `is_empty`, `get` and `iter`;
`GermanStringsMut` adds `as_view` and `set`. `get` returns outer `None` for
out-of-bounds and inner `None` for null. `GermanStringError` reports bounds,
disallowed-null, or 32-bit length errors before changing a cell.

The layout saves eight bytes per cell compared with a 24-byte `CompactString` for
values up to 12 bytes, but values from 13 through 24 bytes allocate even though
`CompactString` stores them inline. It is not a universal replacement for ordinary
or interned string columns. Requesting `as_slice::<CompactString>()` from this
layout returns `ColumnSliceError::FixedStringBuffer`; use `german_strings` instead.

### Explicit column conversion

Table writes remain strict unless a column declares a named `ColumnConverter`. The
converter runs only when a non-null input has a different logical type. Exact-type
values keep the ordinary fast path, and nullability is never bypassed.

`ColumnConverter::new` takes a stable policy name and a `Send + Sync` closure. The
closure receives a borrowed `ValueRef` and either returns an owned value or a
`ColumnConversionError`. Attach the converter with `ColumnSpec::with_converter`:

```rust
use gd::{
    ColumnConversionError, ColumnConverter, ColumnSpec, DataType, Schema, Table, TableError,
    Value, ValueRef,
};

let parse_u32 = ColumnConverter::new("decimal-u32", |value| match value {
    ValueRef::String(text) => text
        .parse::<u32>()
        .map(Value::U32)
        .map_err(|error| ColumnConversionError::new(error.to_string())),
    _ => Err(ColumnConversionError::new("expected decimal text")),
});
let schema = Schema::new([
    ColumnSpec::new("id", DataType::U32).with_converter(parse_u32.clone()),
    ColumnSpec::new("attempts", DataType::U32).with_converter(parse_u32),
    ColumnSpec::new("name", DataType::String),
])
.unwrap();
let mut table = Table::new(schema);

table
    .push_row([
        Value::from("42"),
        Value::from("3"),
        Value::from("Ada"),
    ])
    .unwrap();
assert_eq!(table.cell(0, 0), Ok(ValueRef::U32(42)));
assert_eq!(table.cell(0, 1), Ok(ValueRef::U32(3)));

// Exact U32 inputs bypass the converter.
table
    .push_row([Value::U32(7), Value::U32(1), Value::from("Grace")])
    .unwrap();

// A failed conversion rejects the complete row.
let error = table
    .push_row([
        Value::from("not a number"),
        Value::from("4"),
        Value::from("Linus"),
    ])
    .unwrap_err();
assert!(matches!(
    error,
    TableError::ConversionFailed { column: 0, .. }
));
assert_eq!(table.row_count(), 2);
```

Converter output is checked against the column's type and nullability before any
column changes. A converter error becomes `TableError::ConversionFailed`; returning a
value of the wrong type remains a `TypeMismatch`, and returning null for a required
column remains `NullNotAllowed`.

Conversion is part of every dynamic fixed-cell write path: `push_row`,
`push_row_vec`, `push_row_with_extras`, `set_cell`, `set_named`, mutable `RowMut`
writes, and `ConcurrentTableBuilder` insertion. Complete-row writes remain atomic: a
later conversion failure does not append values already converted earlier in that
row.

Their names are semantic identities for structural schema equality. Independently
constructed converters with the same name must therefore implement the same contract.
Use different names when two converters intentionally apply different policies, even
if they produce the same destination type.

### Sharing one schema between tables

`Table::new` and `Table::with_capacity` accept either an owned `Schema` or an
`Arc<Schema>`. Use an `Arc` when many independent tables have the same layout; each
table then stores one cloned handle instead of copying the column metadata and name
map:

```rust
use std::sync::Arc;

use gd::{ColumnSpec, DataType, Schema, Table};

let schema = Arc::new(
    Schema::new([
        ColumnSpec::new("id", DataType::U64),
        ColumnSpec::new("enabled", DataType::Bool),
    ])
    .unwrap(),
);

let first = Table::new(Arc::clone(&schema));
let second = Table::with_capacity(Arc::clone(&schema), 100);

assert!(std::ptr::eq(first.schema(), second.schema()));
assert!(Arc::ptr_eq(&schema, &first.schema_arc()));
```

The schema remains immutable. Row and column storage is still owned independently by
each table.

## Constructing and appending

```rust
use gd::{ColumnSpec, DataType, Schema, Table, Value};

let schema = Schema::new([
    ColumnSpec::new("id", DataType::U64),
    ColumnSpec::new("name", DataType::String),
    ColumnSpec::new("score", DataType::I32).nullable(true),
])
.unwrap();
let mut table = Table::with_capacity(schema, 100);

let first = table
    .push_row([Value::U64(1), Value::from("Ada"), Value::I32(95)])
    .unwrap();
let second = table
    .push_row([Value::U64(2), Value::from("Grace"), Value::Null])
    .unwrap();

assert_eq!((first, second), (0, 1));
assert_eq!(table.row_count(), 2);

```

Use `push_row([Value; N])` when the width is known at the call site.
`push_row_vec(Vec<Value>)` consumes an existing runtime-width vector without creating a
second staging vector.

The entire row is checked before any column changes. Width, exact logical type, and
nullability errors therefore leave the table unchanged. Columns without converters
do not implicitly widen or parse values during insertion.

### Table properties

Properties are insertion-ordered, uniquely named dynamic values describing the table
as a whole. They are independent of row-local extras and are preserved when a table is
cloned or copied with `copy_range`, `copy_rows`, or their parallel variants:

```rust
use gd::{ColumnSpec, DataType, Schema, Table, Value, ValueRef};

let schema = Schema::new([ColumnSpec::new("id", DataType::U64)]).unwrap();
let mut table = Table::new(schema);
table.push_row([Value::U64(1)]).unwrap();

assert_eq!(table.set_property("source", "sqlite"), None);
assert_eq!(table.set_property("version", 1_u32), None);
assert_eq!(table.property("source"), Some(ValueRef::String("sqlite")));

let copied = table.copy_range(0..1).unwrap();
assert_eq!(copied.property("version"), Some(ValueRef::U32(1)));
```

`set_property` replaces an existing value and returns it. `contains_property` checks
for a name; `remove_property` and `clear_properties` remove values, while `properties`
exposes an immutable `Arguments` view in insertion order. Row JSON and CSV formatters
serialize rows only; they do not include table properties.

### Constructing rows concurrently

`ConcurrentTableBuilder` lets multiple threads validate and publish complete rows
without putting one application mutex around a `Table`. Each successful call returns
the row position assigned by the concurrent collector. Scheduling determines that
order, so retain the returned position when insertion order matters.

```rust
use std::thread;

use gd::{ColumnSpec, ConcurrentTableBuilder, DataType, Schema, Value};

let schema = Schema::new([
    ColumnSpec::new("arg", DataType::U32),
    ColumnSpec::new("result", DataType::U64),
])
.unwrap();
let builder = ConcurrentTableBuilder::new(schema);

thread::scope(|scope| {
    for shard in 0_u32..4 {
        let builder = &builder;
        scope.spawn(move || {
            for offset in 0_u32..250 {
                let arg = shard * 250 + offset;
                builder
                    .push_row([Value::U32(arg), Value::U64(u64::from(arg) * 3)])
                    .unwrap();
            }
        });
    }
});

assert_eq!(builder.row_count(), 1_000);

// Freezing consumes the collector and transposes its temporary rows into the
// same dense typed columns used by an ordinarily constructed Table.
let table = builder.into_table();
let args = table.column(0).unwrap().as_slice::<u32>().unwrap();
let results = table.column(1).unwrap().as_slice::<u64>().unwrap();
assert!(args
    .iter()
    .zip(results)
    .all(|(&arg, &result)| result == u64::from(arg) * 3));
```

To add concurrently produced rows after rows already stored in a table, construct the
builder from the table's shared schema and perform one exclusive final merge:

```rust
use gd::{ColumnSpec, ConcurrentTableBuilder, DataType, Schema, Table, Value};

let schema = Schema::new([
    ColumnSpec::new("arg", DataType::U32),
    ColumnSpec::new("result", DataType::U64),
])
.unwrap();
let mut table = Table::new(schema);
table.push_row([Value::U32(1), Value::U64(1)]).unwrap();

let builder = ConcurrentTableBuilder::new(table.schema_arc());
builder
    .extend_rows([
        [Value::U32(2), Value::U64(4)],
        [Value::U32(3), Value::U64(9)],
    ])
    .unwrap();

let appended = builder.append_to(&mut table).unwrap();
assert_eq!(appended, 1..3);
assert_eq!(table.row_count(), 3);
```

`append_to` accepts structurally equal schemas, even when they are held by different
`Arc`s. It returns `TableError::SchemaMismatch` without changing the destination when
column definitions or the unknown-field policy differ. Existing rows keep their
positions, and the returned range identifies the newly appended rows.

`push_row_vec` accepts runtime-width rows, `push_row_with_extras` supports open
schemas, and `extend_rows` validates an entire batch before publishing it as one
consecutive range. A failed row or batch changes nothing.

The builder intentionally does not expose a live `Table` or concurrent cell updates.
Its temporary representation is row-oriented so all values and extras for one row
become visible together. `into_table` requires ownership of the builder, while
`append_to` additionally borrows the destination table exclusively for the transpose.
After either operation, use the ordinary mutable table API or partition typed columns
and rows with Rayon.

### Copying row selections

`copy_range` creates a new table from one contiguous source range. It shares the
immutable schema and copies each typed column as one contiguous slice. For required
fixed-width columns, this is one allocation and bulk copy per column; values are not
converted through `Value` or a row view.

`copy_rows` accepts arbitrary source positions and gathers each column into a dense
destination column. Selection order and duplicate positions are preserved:

With the `rayon` feature, `par_copy_range` and `par_copy_rows` submit one independent
task per fixed column. The current Rayon pool controls concurrency, allowing callers
to limit workers without statically grouping uneven columns. The sequential methods
can remain faster for small selections or narrow schemas.

```rust
use gd::{ColumnSpec, DataType, Schema, Table, Value, ValueRef};

let schema = Schema::new([
    ColumnSpec::new("id", DataType::U64),
    ColumnSpec::new("score", DataType::F32),
])
.unwrap();
let mut source = Table::new(schema);
for id in 0_u64..5 {
    source
        .push_row([Value::U64(id), Value::F32(id as f32 * 0.5)])
        .unwrap();
}

let range = source.copy_range(1..4).unwrap();
assert_eq!(range.row_count(), 3);
assert_eq!(range.cell(0, 0).unwrap(), ValueRef::U64(1));

let selected = source.copy_rows(&[4, 1, 4]).unwrap();
assert_eq!(selected.row_count(), 3);
assert_eq!(selected.cell(0, 0).unwrap(), ValueRef::U64(4));
assert_eq!(selected.cell(1, 0).unwrap(), ValueRef::U64(1));
assert_eq!(selected.cell(2, 0).unwrap(), ValueRef::U64(4));
```

Both methods clone nullable values and open-schema row extras along with their fixed
columns. Invalid positions return `TableError` without constructing a partial result.

## Reading rows, columns, and cells

```rust
use gd::{ColumnSpec, DataType, Schema, Table, Value, ValueRef};

let schema = Schema::new([
    ColumnSpec::new("id", DataType::U64),
    ColumnSpec::new("name", DataType::String),
])
.unwrap();
let mut table = Table::new(schema);
table.push_row([Value::U64(1), Value::from("Ada")]).unwrap();
table.push_row([Value::U64(2), Value::from("Grace")]).unwrap();

assert_eq!(table.cell(0, 0).unwrap(), ValueRef::U64(1));
assert_eq!(
    table.cell_named(1, "name").unwrap(),
    ValueRef::String("Grace")
);

let first_row = table.row(0).unwrap();
assert_eq!(first_row.get_named("name"), Some(ValueRef::String("Ada")));

let names: Vec<_> = table
    .column_named("name")
    .unwrap()
    .iter()
    .map(|value| value.as_str().unwrap())
    .collect();
assert_eq!(names, ["Ada", "Grace"]);

```

`Table::rows` iterates borrowing row views. A `Row` performs positional or schema-name
lookup; a `Column` scans one contiguous typed storage vector. The views do not own or
copy cell payloads.

### Typed bulk column operations

Fixed-width columns can be checked once and borrowed as ordinary typed slices:
required columns expose `&[T]`. Nullable numeric columns expose `NullableValues<T>`
(dense values plus one validity byte per row); nullable `bool` and `Uuid` columns
expose `&[Option<T>]`.
The supported element types are `bool`, the fixed-width integer and
floating-point primitives, and `Uuid`:

```rust
use gd::{ColumnSpec, DataType, Schema, Table, Value, ValueRef};

let schema = Schema::new([ColumnSpec::new("requests", DataType::U64)]).unwrap();
let mut table = Table::new(schema);
for value in [500_u64, 1_000, 1_500, 2_000] {
    table.push_row([Value::U64(value)]).unwrap();
}

let values = table
    .column_named("requests")
    .unwrap()
    .as_slice::<u64>()
    .unwrap();

let doubled: Vec<_> = values.iter().map(|value| value * 2).collect();
assert_eq!(doubled, [1_000, 2_000, 3_000, 4_000]);

let large: Vec<_> = values
    .iter()
    .copied()
    .filter(|value| *value >= 1_500)
    .collect();
assert_eq!(large, [1_500, 2_000]);

let selected_rows: Vec<_> = values
    .iter()
    .enumerate()
    .filter_map(|(row, value)| (*value >= 1_500).then_some(row))
    .collect();
assert_eq!(selected_rows, [2, 3]);

let total = values
    .iter()
    .copied()
    .fold(0_u64, u64::saturating_add);
assert_eq!(total, 5_000);
```

These are the standard slice and `Iterator` `map`, `filter`, and `fold` operations;
the table does not wrap them in a second collection API. `as_slice` performs runtime
type and nullability checks once. It returns `ColumnSliceError::TypeMismatch` for the
wrong `T` and `ColumnSliceError::Nullable` when a column can contain nulls.

Use `Column::as_nullable_slice::<T>` for nullable storage, including columns whose
current values are all populated. The view depends on `T` and is chosen at compile
time:

- For fixed-width integers and floats it returns `NullableValues<T>`. `values()` and
  `validity()` borrow the dense values and per-row validity bytes; a null row's value
  is an unspecified placeholder. `value(row)` reads one row as `Option<T>`, `iter()`
  yields `Option<T>` in row order, and `get(row)` also reports out-of-bounds rows.
- For `bool`, `Uuid`, and `CompactString` it returns `&[Option<T>]`, where `None`
  represents null; these `Option` types cost no more than a separate validity byte.

Neither form allocates or converts cells through `ValueRef`. A required column
returns `ColumnSliceError::Required`, and a wrong type returns `TypeMismatch`.
These checks depend on the schema, not on the observed values.

Nullable columns support the same checked bulk mutation through
`ColumnMut::as_nullable_mut_slice::<T>`. For numbers it returns
`NullableValuesMut<T>`: `set(row, value)` replaces one row, and `into_parts()` borrows
the values and validity bytes mutably for a bulk loop:

```rust
use gd::{ColumnSpec, DataType, Schema, Table, Value, ValueRef};

let schema = Schema::new([
    ColumnSpec::new("amount", DataType::I64).nullable(true),
])
.unwrap();
let mut table = Table::new(schema);
table.push_row([Value::I64(25)]).unwrap();
table.push_row([Value::Null]).unwrap();
assert_eq!(
    table.column(0).unwrap().as_nullable_slice::<i64>().unwrap(),
    &[Some(25), None],
);

let (_, [amounts]) = table.columns_io([], [0]).unwrap();
let (values, valid) = amounts
    .as_nullable_mut_slice::<i64>()
    .unwrap()
    .into_parts();
for (value, &valid) in values.iter_mut().zip(valid.iter()) {
    if valid {
        *value *= 2;
    }
}
assert_eq!(table.cell(0, 0), Ok(ValueRef::I64(50)));
assert_eq!(table.cell(1, 0), Ok(ValueRef::Null));
```

Both required and nullable slices include every physical row, including tombstoned
rows. A slice mutation changes values, not deletion flags. For live-row filtering,
use `select_rows` with a predicate that indexes the typed slice by `Row::position`,
or explicitly consult tombstones when collecting positions yourself.

For required columns, the returned `&[T]` makes the hot loop monomorphic and contiguous. It
also lets LLVM eliminate bounds checks and auto-vectorize suitable integer reductions
and element-wise transformations. For a table filter, retain row identity by using
`enumerate` and collecting positions as above.

#### Floating-point column sums

`Column::sum_f64` and `Column::sum_f32` sum a required or nullable `F64` or `F32`
column without returning a slice first. They check the column type once and return
`ColumnSliceError::TypeMismatch` for any other type; nullability selects the storage
path automatically.

```rust
use gd::{ColumnSpec, DataType, Schema, Table, Value};

let schema = Schema::new([
    ColumnSpec::new("price", DataType::F64),
    ColumnSpec::new("weight", DataType::F32).nullable(true),
])?;
let mut table = Table::new(schema);
table.push_row([Value::F64(1.5), Value::F32(0.5)])?;
table.push_row([Value::F64(2.5), Value::Null])?;
table.push_row([Value::F64(4.0), Value::F32(2.0)])?;

assert_eq!(table.column(0).unwrap().sum_f64()?, 8.0);
assert_eq!(table.column(1).unwrap().sum_f32()?, 2.5);
# Ok::<(), Box<dyn std::error::Error>>(())
```

A sequential `values.iter().sum()` over `f32` or `f64` is a single dependency chain:
IEEE addition is not associative, so the compiler must keep every addition in row
order and can neither overlap nor vectorize them. These methods fix a different
order instead. Element `i` of the leading `len - len % 16` elements is added to
accumulator `i % 16`; the 16 accumulators are then combined in order, followed by the
trailing elements in row order. The independent chains overlap in the pipeline and
auto-vectorize without fast-math.

- The order is fixed, so the same cells always produce the same bits. Rounding can
  differ from a sequential sum.
- NaN and infinities propagate as in any IEEE sum.
- Null cells contribute nothing. An empty or all-null column sums to `+0.0`.
- `sum_f32` accumulates in `f32`. For a wider accumulator, sum the values from
  `as_slice::<f32>` or `as_nullable_slice::<f32>` explicitly.
- Like typed slices, both methods include tombstoned rows. Compact the table first,
  or iterate live rows, to exclude them.

`Table::columns_io(inputs, outputs)` supports direct bulk transforms without exposing
the storage enum. Its const-generic position arrays can select any number of immutable
`Column` inputs and mutable `ColumnMut` outputs. Input positions may repeat; outputs
must be unique and cannot overlap an input. Invalid selections return a descriptive
`ColumnSelectionError`.

For the common one-input, one-output case, `column_pair_mut` is a specialized
zero-allocation path. It validates the two positions and uses `split_at_mut` directly,
without constructing the generalized selection request:

```rust
use rayon::prelude::*;

# use gd::{ColumnSpec, DataType, Schema, Table, Value};
# let schema = Schema::new([ColumnSpec::new("arg", DataType::U32), ColumnSpec::new("result", DataType::U32)]).unwrap();
# let mut table = Table::new(schema);
# table.push_row([Value::U32(3), Value::U32(0)]).unwrap();
let (args, results) = table.column_pair_mut(0, 1).unwrap();
let args = args.as_slice::<u32>().unwrap();
let results = results.as_mut_slice::<u32>().unwrap();

args.par_iter()
    .zip(results.par_iter_mut())
    .for_each(|(&arg, result)| *result = arg.saturating_mul(arg));
```

Use `column_pair_mut` for unary transforms and `columns_io` once a kernel has multiple
inputs or outputs.

`ColumnMut::as_mut_slice::<T>` applies the same fixed-width type and nullability checks
as `Column::as_slice::<T>`, then returns `&mut [T]`. The disjoint slices can be zipped
by ordinary sequential iterators or a parallel slice library.

For example, an application can add `rayon = "1.12"` to its dependencies and run a
parallel source-to-target transform directly over the borrowed columns:

```rust
use gd::{ColumnSpec, DataType, Schema, Table, Value};
use rayon::prelude::*;

let schema = Schema::new([
    ColumnSpec::new("arg", DataType::U32),
    ColumnSpec::new("scale", DataType::U32),
    ColumnSpec::new("bias", DataType::U32),
    ColumnSpec::new("result", DataType::U32),
    ColumnSpec::new("even", DataType::Bool),
])
.unwrap();

let mut table = Table::with_capacity(schema, 1_000_000);
for arg in 0_u32..1_000_000 {
    table
        .push_row([
            Value::U32(arg),
            Value::U32(3),
            Value::U32(1),
            Value::U32(0),
            Value::Bool(false),
        ])
        .unwrap();
}

let ([args, scales, biases], [results, even]) =
    table.columns_io([0, 1, 2], [3, 4]).unwrap();
let args = args.as_slice::<u32>().unwrap();
let scales = scales.as_slice::<u32>().unwrap();
let biases = biases.as_slice::<u32>().unwrap();
let results = results.as_mut_slice::<u32>().unwrap();
let even = even.as_mut_slice::<bool>().unwrap();

(args, scales, biases, &mut *results, &mut *even)
    .into_par_iter()
    .for_each(|(&arg, &scale, &bias, result, even)| {
        *result = arg.saturating_mul(scale).saturating_add(bias);
        *even = *result % 2 == 0;
    });

assert_eq!(results[12], 37);
assert!(!even[12]);
```

Rayon's `MultiZip` implementation handles tuple zips through twelve participants.
Larger kernels can drive parallel iteration from their outputs and index additional
immutable inputs by row, or nest zips. `columns_io` itself has no fixed arity. Rayon
partitions the ordinary slices so workers receive non-overlapping mutable elements;
`gd-rs` provides the checked column borrows and leaves scheduling to Rayon.

When the column type is not known until runtime, `Column::for_each_value` retains a
`ValueRef` callback but dispatches the column's storage type and nullability only once:

```rust
# use gd::{ColumnSpec, DataType, Schema, Table, Value, ValueRef};
# let schema = Schema::new([ColumnSpec::new("requests", DataType::U64)]).unwrap();
# let mut table = Table::new(schema);
# table.push_row([Value::U64(7)]).unwrap();
let column = table.column_named("requests").unwrap();
let mut total = 0_u64;
column.for_each_value(|value| {
    if let ValueRef::U64(value) = value {
        total = total.saturating_add(value);
    }
});
```

Use `iter` when iterator composition or early termination matters. Use
`for_each_value` for a terminal dynamic scan, and `as_slice::<T>` or
`as_nullable_slice::<T>` when the caller knows the fixed-width type.

## Mutation

`set_cell` applies the selected column's converter when needed, then validates
position, type, and nullability before changing storage.
`pop_row` removes the last cell from every column atomically with respect to the table
structure.

```rust
use gd::{ColumnSpec, DataType, Schema, Table, Value};

let schema = Schema::new([ColumnSpec::new("count", DataType::I64)]).unwrap();
let mut table = Table::new(schema);
table.push_row([Value::I64(1)]).unwrap();
table.set_cell(0, 0, Value::I64(2)).unwrap();
assert_eq!(table.cell(0, 0).unwrap().to_i64(), Ok(2));
assert!(table.pop_row());
assert!(table.is_empty());
```

### Tombstoning rows

A tombstone logically deletes a row while retaining its payload and physical position.
Tombstone metadata is allocated on the first deletion and released when no tombstoned
row remains, so tables that never delete a row pay nothing:

```rust
use gd::{ColumnSpec, DataType, Schema, Table, Value, ValueRef};

let schema = Schema::new([
    ColumnSpec::new("id", DataType::U64),
    ColumnSpec::new("name", DataType::String),
])
.unwrap();
let mut table = Table::new(schema);
for (id, name) in [(1_u64, "Ada"), (2, "Grace"), (3, "Linus")] {
    table.push_row([Value::U64(id), Value::from(name)]).unwrap();
}

assert!(table.tombstone_row(1).unwrap());
assert!(!table.tombstone_row(1).unwrap()); // already tombstoned
assert_eq!(table.row_count(), 3);
assert_eq!(table.live_row_count(), 2);
assert_eq!(table.tombstone_count(), 1);
assert_eq!(table.tombstoned_rows().collect::<Vec<_>>(), [1]);

// The retained row is still readable and writable at its physical position.
assert_eq!(table.cell_named(1, "name"), Ok(ValueRef::String("Grace")));
let live: Vec<_> = table
    .live_rows()
    .map(|row| row.position())
    .collect();
assert_eq!(live, [0, 2]);

assert!(table.restore_row(1).unwrap());
assert_eq!(table.live_row_count(), 3);
assert_eq!(table.restore_all_rows(), 0);
```

`row_count`, `is_empty`, `rows`, `cell`, `set_cell`, and `row_mut` remain physical;
`live_row_count`, `live_rows`, indexes, and JSON/CSV output use the live view.
`Row::is_tombstoned` reports the flag through a row view, and `RowMut::is_tombstoned`
does the same for mutable row processing. `is_tombstoned`, `tombstone_row`, and
`restore_row` return `TableError::RowOutOfBounds` for an invalid position.

Tombstone flags travel with copied rows. `copy_range`, `copy_rows`,
`par_copy_range`, and `par_copy_rows` preserve the logical state of every copied
position, including selection order and duplicates. `pop_row` removes the last
physical row whether or not it is tombstoned. `ConcurrentTableBuilder` always
publishes live rows, and `append_to` leaves the destination's existing tombstones
untouched.

`table_to_json`, `table_to_csv`, and `row_order_to_json` omit tombstoned rows.
`table_debug::print` and related helpers remain physical so retained data stays
inspectable.

### Compacting tombstoned rows

`compact` physically removes every tombstoned row. Surviving rows keep their relative
order and move down to close the gaps, so positions after the first removed row
change. The returned `RowCompaction` translates positions recorded before the call:

```rust
use gd::{ColumnSpec, DataType, Schema, Table, Value, ValueRef};

let schema = Schema::new([ColumnSpec::new("id", DataType::U64)]).unwrap();
let mut table = Table::new(schema);
for id in 0_u64..5 {
    table.push_row([Value::U64(id)]).unwrap();
}
table.tombstone_row(1).unwrap();
table.tombstone_row(3).unwrap();

let compaction = table.compact();
assert_eq!(compaction.removed_rows(), &[1, 3]);
assert_eq!(compaction.new_position(0), Some(0));
assert_eq!(compaction.new_position(1), None); // removed
assert_eq!(compaction.new_position(4), Some(2));

assert_eq!(table.row_count(), 3);
assert_eq!(table.tombstone_count(), 0);
assert_eq!(table.cell(2, 0), Ok(ValueRef::U64(4)));
```

Compaction is final: removed rows cannot be restored. Row-local extras move with their
rows, table properties are unchanged, and column capacity is retained. Without
tombstones, `compact` returns an empty mapping without touching column storage.
`ColumnIndex` and `RowOrder` borrow the table, so none can survive compaction; rebuild
them afterwards. `RowCompaction::new_position` is a binary search over the removed
positions, and `previous_row_count` reports the physical row count before the call.

gd-rs deliberately provides compaction instead of reusing tombstoned slots. Reusing a
slot would silently give an old position a different row and would end restorability
implicitly; compaction makes both changes explicit in one call and keeps columns dense.

`row_mut` provides the same checked mutation through one borrowing row view. This is
useful when one operation reads or changes several differently typed fields:

```rust
use gd::{ColumnSpec, DataType, Schema, Table, UnknownFields, Value, ValueRef};

let schema = Schema::new([
    ColumnSpec::new("id", DataType::U64),
    ColumnSpec::new("name", DataType::String),
])
.unwrap()
.with_unknown_fields(UnknownFields::Store);

let mut table = Table::new(schema);
table
    .push_row([Value::U64(7), Value::from("Ada")])
    .unwrap();

let mut row = table.row_mut(0).unwrap();
assert_eq!(row.get_named("name"), Some(ValueRef::String("Ada")));
row.set_named("name", "Grace").unwrap();
row.set_named("language", "COBOL").unwrap();
assert_eq!(row.get_named("language"), Some(ValueRef::String("COBOL")));
```

The mutable view cannot add or remove fixed columns or rows. Declared fields retain
the schema's conversion and validation policy; an unknown name is accepted only by an
open schema and remains local to that row.

### Parallel row mutation

Enable the optional `rayon` feature to apply heterogeneous row logic in parallel:

```toml
[dependencies]
gd-rs = { version = "0.1", features = ["rayon"] }
```

```rust
use gd::{ColumnSpec, DataType, Schema, Table, Value, ValueRef};

let schema = Schema::new([
    ColumnSpec::new("arg", DataType::U32),
    ColumnSpec::new("result", DataType::U32),
])
.unwrap();
let mut table = Table::with_capacity(schema, 10_000);
for arg in 0_u32..10_000 {
    table.push_row([Value::U32(arg), Value::U32(0)]).unwrap();
}

table.par_for_each_row_mut(256, |mut row| {
    let ValueRef::U32(arg) = row.get_named("arg").unwrap() else {
        unreachable!()
    };
    row.set_named("result", arg.saturating_mul(arg)).unwrap();
});

assert_eq!(table.cell_named(12, "result"), Ok(ValueRef::U32(144)));
```

The grain size (`256` here) is the splitting threshold: ranges larger than it are
halved until they fit, so scheduled ranges never exceed it and can be about half as
large. Internally, `rows_mut` divides every typed column and the optional extras
sidecar at identical row boundaries. The resulting `RowsMut` halves own disjoint mutable slices, so Rayon needs
neither a table lock nor unsafe aliasing. Callers that manage their own scoped threads
can use `table.rows_mut().split_at(mid)` directly.

Each `RowMut` borrows its row's column storage and resolves a cell only when it is
read or written, so creating a view does not depend on the column count. Every `get`
and `set` still dispatches on the column type and validates written values, so row
views suit genuinely row-oriented, heterogeneous work. For a uniform transform,
`columns_io` and typed slices avoid that per-cell dispatch and remain the preferred
bulk-performance API.

`RowMut` implements `Send` and `Sync`, so an individual row view can also be moved
to a scoped thread. Its exclusive borrow keeps the underlying storage unavailable
to other code until the view is released.

The current API does not insert or remove columns after construction. Build a new
schema and table when the data model changes.

## Debug printing

`table_debug` provides four diagnostic views that match GD's C++ table debug helpers
`print`, `print_row`, and `print_column`. Rust has no function overloading, so the C++
`print(table, count)` overload is named `print_rows`:

```rust
use gd::{ColumnSpec, DataType, Schema, Table, Value, table_debug};

let schema = Schema::new([
    ColumnSpec::new("id", DataType::U64),
    ColumnSpec::new("name", DataType::String).with_alias("display_name"),
])
.unwrap();
let mut table = Table::new(schema);
table.push_row([Value::U64(7), Value::from("Ada")]).unwrap();
table.push_row([Value::U64(8), Value::from("Grace")]).unwrap();

assert_eq!(table_debug::print(&table), "7, Ada\n8, Grace\n");
assert_eq!(table_debug::print_rows(&table, 1), "7, Ada\n");
assert_eq!(table_debug::print_row(&table, 1), "8, Grace\n");
assert_eq!(
    table_debug::print_column(&table),
    "[(0) id,u64,8] [(1) name (display_name),string,0]"
);
```

Rows are rendered in schema order with `", "` separators, `null` text, and a final
newline. A requested row count is clamped to the available rows; an invalid row uses
GD's `Max row is:N` diagnostic. Column output contains position, primary name,
optional alias, Rust logical type, and fixed payload width (`0` for variable-width
types).

These functions intentionally use the public `Table`, `Row`, `Schema`, and `ValueRef`
views. They do not expose column storage internals, and they omit open-schema extras
because those values are row-local fields rather than fixed columns. The ordinary
`Debug` implementation remains a structural developer view and is not a substitute
for this stable, selected output.

## Storage model

Each logical column has a matching storage variant. Required columns use dense storage
such as `Vec<i64>` or `Vec<CompactString>`. Nullable numeric columns use dense values, such
as `Vec<i64>`, plus a `Vec<bool>` of validity bytes. Other nullable columns use
`Vec<Option<T>>`, such as `Vec<Option<CompactString>>`; `Option<T>` needs no extra space for
`bool`, strings, and bytes. The C++ table uses a packed row-major buffer. Required numeric
columns expose `&[T]` for direct bulk scans, while dynamic `ValueRef` iteration remains
available for code that does not know the type statically.

`as_slice` and `as_mut_slice` require non-nullable storage; `as_nullable_slice` and
`as_nullable_mut_slice` expose each nullable layout directly. Fixed-capacity strings encode
null with a reserved descriptor length and use the dedicated fixed-string views.

Cloning a `Table` shares its immutable schema and clones its column data. Constructing
several empty tables from clones of the same `Arc<Schema>` shares metadata while
leaving every table's rows independent. `schema_arc` obtains another shared handle
from an existing table. This uses standard atomic `Arc` ownership rather than the C++
manual schema reference count; it does not make mutable table contents shared.

## Dynamic per-row fields

Schemas reject unknown names by default. A schema can explicitly allow row-local
dynamic values without making its fixed typed columns mutable:

```rust
use gd::{ColumnSpec, DataType, Schema, Table, TableError, UnknownFields, Value, ValueRef};

fn files() -> Result<Table, TableError> {
    let schema = Schema::new([
        ColumnSpec::new("path", DataType::String),
        ColumnSpec::new("size", DataType::U64),
    ])?
    .with_unknown_fields(UnknownFields::Store);
    let mut table = Table::new(schema);

    let row = table.push_row_with_extras(
        [Value::from(r"C:\data\entry.bin"), Value::U64(1_000)],
        [
            ("category", Value::from("binary")),
            ("region", Value::from("north")),
        ],
    )?;
    assert_eq!(table.cell_named(row, "category")?, ValueRef::String("binary"));

    table.set_named(row, "category", "archive")?;
    assert_eq!(table.cell_named(row, "category")?, ValueRef::String("archive"));
    Ok(table)
}
```

Known names still use typed column storage and schema-directed conversion and
validation. A closed schema allocates no extras sidecar. An open schema adds a parallel nullable-pointer
vector and creates each row's extras object only when the row receives an unknown
field; the first two values use inline storage. `cell_named` and `Row::get_named`
search fixed names first and then the row extras.

Extras are row metadata rather than logical columns. They are therefore absent from
`column_named`, table indexes, row ordering, fixed-schema row iteration, JSON, and CSV.
Promote a repeatedly scanned or serialized field to a real nullable column. Use an
external collection keyed by stable domain identity when the metadata should not be
owned by the table at all.

## Related operations

- [Indexes and row ordering](indexes.md) covers repeated equality lookup and stable
  sorted traversal.
- [Formatting](formatting.md) covers table JSON and CSV output.
- [SQLite](sqlite.md) materializes query results directly into typed tables.

## Filtering and projection

`select_rows(predicate)` visits live rows once, in source order, and returns their
physical positions. `filter_rows(predicate)` gathers those rows into a new table,
sharing the immutable schema and copying values, extras, and properties. Tombstoned
rows never reach either predicate.

```rust
use gd::{ColumnSpec, DataType, Schema, Table, Value, ValueRef};
let mut source = Table::new(Schema::new([
    ColumnSpec::new("id", DataType::I64),
    ColumnSpec::new("name", DataType::String),
])?);
source.push_row([Value::I64(1), Value::from("Ada")])?;
source.push_row([Value::I64(2), Value::from("Åsa")])?;
let positions = source.select_rows(|row| row.get(0) == Some(ValueRef::I64(2)));
let selected = source.select(&positions, &[1, 0])?;
assert_eq!(selected.cell(0, 0)?, ValueRef::String("Åsa"));
# Ok::<(), gd::TableError>(())
```

`project(columns)` copies all physical rows of the selected columns.
`select(rows, columns)` gathers both dimensions without a full-width intermediate.
Both preserve selection order, column specifications (including aliases and
converters), table properties, extras, and deletion flags. Duplicate row positions
are allowed; duplicate columns are rejected because schema names must be unique.
An empty projection retains its row count. An invalid position returns `TableError`
before anything is copied. Results own their cell data and may be edited independently.

Positions are snapshots, not durable row IDs: do not reuse them after row removal or
compaction. Projection preserves row-local extras even when declared columns are
omitted; it is not a data-redaction API.

## Atomic mapped append

`append(&source)` appends by position and requires equal widths.
`append_named(&source)` resolves each destination's primary name and optional alias
through source schema lookup. `append_mapped` accepts explicit
`ColumnMapping::new(source_column, destination_column)` entries:

```rust
use gd::{ColumnMapping, ColumnSpec, DataType, Schema, Table, Value};

let mut source = Table::new(Schema::new([
    ColumnSpec::new("name", DataType::String),
    ColumnSpec::new("id", DataType::I64),
])?);
source.push_row([Value::from("Ada"), Value::I64(7)])?;
let mut destination = Table::new(Schema::new([
    ColumnSpec::new("id", DataType::I64),
    ColumnSpec::new("name", DataType::String),
    ColumnSpec::new("note", DataType::String).nullable(true),
])?);
assert_eq!(destination.append_mapped(&source, &[
    ColumnMapping::new(1, 0),
    ColumnMapping::new(0, 1),
])?, 0..1);
assert_eq!(destination.cell(0, 2)?.to_owned(), Value::Null);
# Ok::<(), gd::TableError>(())
```

Policies are explicit:

- Source rows include tombstones; payloads, deletion flags and row-local extras are
  copied. Existing destination row positions remain unchanged. The returned range
  identifies every appended physical row.
- Destination properties remain unchanged; source properties are not merged.
- A source column may feed multiple destinations. Each destination may be mapped
  only once. Unmapped destinations must be nullable, including for an empty source,
  and receive nulls. Unmapped fixed source columns are omitted.
- Named mapping accepts source aliases and destination aliases. If a destination's
  primary name and alias resolve to different source columns, the batch fails with
  `AmbiguousColumnMapping` instead of choosing one silently.
- Exact-type values bypass converters. Other non-null inputs require the named
  destination converter. Converted output and nullability are checked.
  Mismatched declared types without a converter fail even for an empty source,
  except that a `Null`-typed source supplies nulls. Nullable-to-required mappings
  check actual values, so an empty source has no nulls to reject.
- Extras are preserved, not promoted into fixed columns. Supplying nonempty extras
  to a closed destination schema, or an extra name colliding with a destination
  name/alias, rejects the batch.

Compatible columns are copied directly into typed destination vectors after
validation. Columns requiring conversion or a nullability change are staged cell by
cell. Extras are prepared and checked before destination columns are extended. A
returned error leaves the destination unchanged, even if a late source value fails
conversion. Converter side effects cannot be rolled back, and allocation failure has
normal Rust behavior. Peak staging space covers converted columns and extras, not
compatible source columns; append does not clone the destination.

To append live rows only, use a live selection and materialize it before appending:
`destination.append(&source.filter_view(|_| true).materialize()?)?`.

## Borrowed selections

`select_view(rows, columns)` borrows selected physical rows and columns.
`project_view(columns)` borrows all physical rows with a projection, while
`filter_view(predicate)` selects matching live rows and retains all fixed columns.
These return `TableSelection<'a>`: it owns row/column positions and projected schema
metadata but borrows the source cells, extras and properties.

```rust
use gd::{ColumnSpec, DataType, Schema, Table, Value, ValueRef, selection_to_json};

let mut table = Table::new(Schema::new([
    ColumnSpec::new("id", DataType::I64),
    ColumnSpec::new("name", DataType::String),
])?);
table.push_row([Value::I64(7), Value::from("Ada")])?;
let filtered = table.filter_view(|row| row.get(0) == Some(ValueRef::I64(7)));
let names = filtered.project(&[1])?;
assert_eq!(selection_to_json(&names)?, "[{\"name\":\"Ada\"}]");
let independent = names.materialize()?;
assert_eq!(independent.column_count(), 1);
# Ok::<(), Box<dyn std::error::Error>>(())
```

`TableSelection::rows` includes selected tombstones and repeated positions;
`live_rows` excludes tombstones. `filter_rows` composes a live-row predicate over
projected `SelectedRow` views. `project` uses positions relative to the current
projection. Columns cannot repeat because the resulting schema would have duplicate
names. An empty projection retains row count and row-local extras.

`SelectedRow::get` uses projected column positions; `position` returns the original
physical row position. Named lookup recognizes projected names/aliases and extras,
but hides omitted fixed columns. `table`, `positions`, `columns` and `schema` expose
the source and selection metadata for explicit application integration.

The view's source borrow prevents mutation or compaction while the view is used.
This is stronger than the snapshot positions returned by `select_rows`. Selection
construction allocates O(selected rows + selected columns) metadata and copies no
cell payloads. `materialize` gathers column by column and copies
properties, extras and deletion flags without rerunning converters.

`selection_to_json` and `selection_to_csv` export the projection directly, skip
tombstones, and preserve row order/duplicates. They use the ordinary table formatting
rules and omit extras/properties. Empty projections produce JSON objects with no
fields; CSV rejects them with `ZeroColumnTable`.

## Owning immutable selections

`Table::into_shared()` moves a table into a `SharedTableSelection` containing all
physical rows and fixed columns. `SharedTableSelection::new(table)` also accepts
an existing `Arc<Table>`, retaining that allocation. Cell payloads, extras,
tombstones and table properties stay in the source. Cloning a selection shares
both the source and selection metadata in constant time. A projection can outlive
the original handle and can be moved to another thread without a scoped borrow:

```rust
use gd::{ColumnSpec, DataType, Schema, Table, ValueRef, shared_selection_to_json};

let mut table = Table::new(Schema::new([
    ColumnSpec::new("id", DataType::I64),
    ColumnSpec::new("name", DataType::String).with_alias("display"),
])?);
table.push_row([7_i64.into(), "Ada".into()])?;
table.push_row([8_i64.into(), "Grace".into()])?;
let shared = table.into_shared();
let names = shared.project(&[1])?;
drop(shared);
assert_eq!(names.row(0).unwrap().get_named("display"), Some(ValueRef::String("Ada")));

let worker_names = names.clone();
let worker = std::thread::spawn(move || shared_selection_to_json(&worker_names).unwrap());
assert_eq!(worker.join().unwrap(), r#"[{"name":"Ada"},{"name":"Grace"}]"#);
let mut independent = names.materialize()?;
independent.set_cell(0, 0, "edited".into())?;
assert_eq!(names.row(0).unwrap().get(0), Some(ValueRef::String("Ada")));
# Ok::<(), Box<dyn std::error::Error>>(())
```

The source is immutable through selection handles. `table()` returns `&Table`,
including source columns/rows omitted from the selection; it provides no mutation
access. Materialization creates an independent mutable `Table`. An external
`Arc<Table>` owner can use `Arc::make_mut` to edit a detached copy, leaving existing
selections unchanged. Every selection, including an empty one, retains the entire
source table until its last owning handle is dropped. Materialize a small subset
and release the selection when retaining the complete source is undesirable.

The read APIs mirror borrowed selections: `row`, `rows`, `live_rows`, `columns`,
`schema`, `column`, `row_count`, `column_count` and `is_empty`. They return the same
`SelectedRow` views with projected lookup, aliases, extras, physical source
positions and tombstone flags. Rows and cell values borrow from the handle used to
read them, so they cannot outlive it. `SharedTableSelection` is `Send + Sync`.

Composition uses positions relative to the current selection:

- `project(columns)` reorders/subsets columns and retains every selected row;
- `select(rows, columns)` selects both dimensions, preserving row order, duplicates
  and tombstones; repeated columns are rejected like borrowed projections;
- `slice(range)` takes a contiguous range of selection-relative rows, preserving
  order, duplicates and tombstones, in constant time;
- `filter_rows(predicate)` selects matching live rows, passing projected
  `SelectedRow` values to the predicate and excluding tombstones before it runs.

Invalid positions return `TableError` bounds or duplicate-name
errors. Range errors report this selection's row count. Empty projections retain
row count and extras. `materialize` preserves metadata, extras, properties and
tombstones without rerunning converters.

Whole-table views keep a range rather than allocating every row position.
Construction allocates O(source columns) metadata; `project` allocates O(selected
columns) metadata and shares row mappings. `slice` shares even an indexed mapping.
Explicit `select` allocates O(selected rows + selected columns) metadata, and
`filter_rows` scans selected live rows and allocates O(matched rows) positions.
These operations copy no cell payloads. Unlike the borrowed API's
`positions() -> &[usize]`, the owning API's `positions()` returns an exact-size,
double-ended iterator of physical source positions.

`as_borrowed()` constructs a `TableSelection<'_>` borrowing this handle. It
allocates row/column position vectors for the slice-based borrowed API and shares
the projected schema and cells. `shared_selection_to_json` and
`shared_selection_to_csv` export owning selections directly without this metadata
conversion or an intermediate materialized table, using the same value, live-row,
projection-order and error rules as their borrowed counterparts.

## Shared mutable projections

`Table::into_shared_mut()` moves a table into a `SharedTableProjection` of all fixed
columns, backed by `Arc<RwLock<Table>>`. `SharedTableProjection::new(table)` provides
the same construction; `from_shared(arc)` accepts an existing `Arc<RwLock<Table>>`
and captures its schema under a read lock. Clones and projections retain the same
source, so writes through one are visible through the others.

```rust
use gd::{ColumnSpec, DataType, Schema, Table, ValueRef, selection_to_json};

let mut table = Table::new(Schema::new([
    ColumnSpec::new("key", DataType::I64),
    ColumnSpec::new("name", DataType::String),
    ColumnSpec::new("qty", DataType::U64),
    ColumnSpec::new("cost", DataType::U64),
])?);
table.push_row([1_i64.into(), "Ada".into(), 10_u64.into(), 100_u64.into()])?;
let shared = table.into_shared_mut();
let a = shared.project(&[0, 1, 2])?;
let b = shared.project(&[1, 2, 3])?;
drop(shared);

{
    let mut write = a.write()?;
    let qty = write.cell(0, 2)?.to_i64()?;
    write.set_cell(0, 2, u64::try_from(qty + 1)?)?;
    write.set_named(0, "name", "Ada Lovelace")?;
} // Release the write lock before reading through B.
{
    let read = b.read()?;
    assert_eq!(read.cell(0, 1)?, ValueRef::U64(11));
    assert_eq!(read.row(0).unwrap().get_named("name"), Some(ValueRef::String("Ada Lovelace")));
    assert_eq!(selection_to_json(&read.as_borrowed())?,
        r#"[{"name":"Ada Lovelace","qty":11,"cost":100}]"#);
}

let snapshot = b.materialize()?.into_shared();
b.set_cell(0, 1, 99_u64)?; // One checked write under one exclusive lock.
assert_eq!(snapshot.row(0).unwrap().get(1), Some(ValueRef::U64(11)));
assert_eq!(b.read()?.cell(0, 1)?, ValueRef::U64(99));
# Ok::<(), Box<dyn std::error::Error>>(())
```

`project(columns)` uses positions relative to the current projection, rejects
duplicate columns, and creates column/schema metadata without copying cells or
acquiring a lock. `columns()`, `schema()` and `column_count()` describe this captured
metadata. Cloning a projection shares its source and metadata in constant time.
Every projection retains the entire source, including an empty projection.

`read()` returns a `TableProjectionReadGuard` holding one read lock. It exposes
projected `cell`, `row`, `rows`, `live_rows`, `schema`, `column`, `columns`,
`column_count`, `row_count` and `is_empty`. Row iterators allocate no position arrays.
`table()` borrows the complete source immutably, allowing properties and other
read-only source operations. Row-local extras and projected aliases follow the
`SelectedRow` rules; omitted fixed columns are hidden by projected lookup.
Borrowed rows, strings, bytes, indexes and selections cannot outlive the guard.

`write()` returns a `TableProjectionWriteGuard`. It holds one exclusive lock across
multiple checked reads and writes, including read-modify-write sequences. It exposes
`cell`, `row`, `row_count`, immutable `table()`, `as_borrowed()`, `set_cell`,
`set_named`, `tombstone_row` and `restore_row`. Borrowed values must be released before
the guard can mutate again. Projected setters use the table's own
validation; converters, type checks, nullability and fixed-string capacity rules
apply. `set_named` accepts projected names/aliases and permitted row-local extras,
but rejects omitted fixed columns. Column bounds errors from mapping are projection
relative; errors from the source setter identify physical source columns.

`set_cell` and `set_named` on the projection acquire a write guard for one operation.
Use an explicit write guard to make a sequence indivisible with respect to other
readers and writers. Individual validation errors leave the rejected cell unchanged;
earlier successful writes in that guard remain committed. A guard is not a rollback
transaction. Do not acquire the same source lock again while holding a guard,
including inside converters or callbacks. Recursive locking and read-to-write
upgrades can deadlock. Move projection handles to worker threads and acquire their
guards there.

Every current physical row belongs to the projection, including tombstones. A later
guard observes source appends, `pop_row`, tombstone changes and compaction. Compaction can change what a
numeric row position identifies between guards. `source_arc()` clones the owner
handle for explicit structural operations under the source's write lock. A read
guard prevents those changes until it is dropped. To select specific rows, use
`guard.as_borrowed().filter_rows(...)` or `select_view` on `guard.table()` within that
guard's lifetime. Persist a selection across writes by materializing a snapshot.

Each read/write acquisition checks the entire source schema against the captured
schema, including column order, names/aliases, nullability, converters, storage policy
and unknown-field policy. A mismatch returns `SharedProjectionError::SchemaChanged`
before cells are accessed. Rebuild from the current `source_arc()` after an intentional
schema change. A different schema allocation with equal metadata is accepted;
converter equality compares semantic names.

`SharedProjectionError::LockPoisoned` reports a source write-lock panic. Poison is
not automatically ignored or cleared, and a rejected setter does not poison the
lock. A panic holding only a read lock does not poison it. The `Table` variant wraps
ordinary checked table errors returned by convenience setters and materialization.

`as_borrowed()` allocates row/column position vectors and shares schema/cell storage,
allowing the selection serializers and filtering APIs to run while the
guard remains held. `materialize()` on a read guard or projection copies one
consistent state, including properties, extras and tombstones, without rerunning
converters. Converting that result with `into_shared()` creates an owning immutable
snapshot that is unaffected by later writes.
