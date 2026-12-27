# Architecture

`gd-rs` is a semantic port of the portable core of `gd`. It preserves useful
observable behavior while replacing C++ layout coupling, manual variants, and raw
ownership flags with Rust types.

The `sqlite` feature is a narrow adapter from GD values and arguments to `rusqlite`
and from query rows to typed tables. Generic database interfaces, ODBC and other
drivers are excluded. Pure SQL construction is also excluded from this crate; it can
be considered as a separate package if golden-output tests establish a concrete need.

## Dependency direction

```mermaid
flowchart TD
    Arguments["Arguments / ArgumentIndex"] --> Value["DataType / Value / ValueRef"]
    Schema["Schema / ColumnSpec / ColumnConverter"] --> Value
    Table["Table / Row / Column"] --> Schema
    Table --> Value
    Builder["ConcurrentTableBuilder"] --> Schema
    Builder --> Value
    Builder --> Table
    Builder --> Orx["orx-concurrent-vec"]
    ColumnIndex["ColumnIndex / CompositeIndex"] --> Table
    Selection["TableSelection / RowOrder"] --> Table
    SharedSelection["SharedTableSelection"] -->|"Arc ownership"| Table
    SharedProjection["SharedTableProjection"] -->|"Arc RwLock ownership"| Table
    Table --> Rayon["Rayon row partitioning (feature)"]
    NamedRecords["NamedRecordTable&lt;R&gt;"] --> Schema
    NamedRecords --> Value
    NamedRecords --> Records["Vec&lt;R&gt;"]
    SharedRecords["SharedRecordTable&lt;S&gt;"] --> ArcRecords["Vec&lt;Arc&lt;S&gt;&gt;"]
    SharedRecords --> Rayon
    Binary["Binary cursors / hex / byte search"]
    Text["Text and parsing"]
    Expression["Expression engine / context / program"] --> Value
    Formatting["Formatting and import"] --> Arguments
    Formatting --> Table
    Formatting --> Text
    Formatting --> Binary
    SQLite["SQLite adapter (feature)"] --> Arguments
    SQLite --> Table
    SQLite --> Rusqlite["rusqlite"]
```

Arrows point from each facility to the facilities it uses. Only the
feature-gated SQLite adapter depends on a database API; no module depends on a global
logger or service locator.

Expression parsing and execution are delegated to Rhai behind a GD-value boundary.
This replaces the C++ tokenizer, postfix compiler, erased function-pointer registry,
and bytecode interpreter with one maintained component. The boundary deliberately
returns only `Value`; Rhai-only arrays, maps, function pointers, and custom objects
produce a typed error.

CLI parsing, filesystem and rotation policy, console rendering, logging sinks, and
COM-like request routing are application integration concerns. Rust applications
should use `clap`, `std::fs`/`std::path`, and purpose-built logging or routing crates
directly. Re-exporting those crates here would add coupling without a GD-specific
abstraction.

## Ownership model

`NamedRecordTable<R>` owns a contiguous array of structs and shares an
immutable `Schema`. The `NamedRecord` implementation projects fields into
`ValueRef` on demand. Cloning the table clones the records. The optional
`RecordWithExtras<R>` wrapper keeps each row's extras with its fixed fields.

`SharedRecordTable<S>` shares individual records. Its single
column stores `Arc<S>` handles. Filtering and gathering copy references while
record fields and strings stay shared. Targets survive source destruction.
`get_mut` uses `Arc::make_mut`, so editing a shared record first clones `S`; any
interior sharing follows `S`'s own implementation. SQL, formatting and index
adapters remain specific to `Table`.

```mermaid
flowchart LR
    Schema["Arc&lt;Schema&gt;<br/>immutable metadata"] --> Table["Table<br/>owned row storage"]
    Schema --> Builder["ConcurrentTableBuilder"]
    Value["Value"] -->|"borrow"| ValueRef["ValueRef"]
    Arguments["Arguments"] -->|"immutable borrow"| ArgumentIndex["ArgumentIndex"]
    Table -->|"borrow"| View["Row / Column"]
    Table -->|"immutable borrow"| ColumnIndex["ColumnIndex"]
    SharedSelection["SharedTableSelection"] -->|"Arc ownership"| Table
    SharedSelection --> Plan["Arc selection plan<br/>row range or shared indexes + column map + schema"]
    ArgumentIndex -->|"prevents mutation"| Stable["Stable borrowed keys and positions"]
    ColumnIndex -->|"prevents mutation"| Stable
```

Borrowed views carry lifetimes. An index borrows its source immutably, so the source
cannot be structurally mutated while offsets or borrowed keys are in use. This removes
the stale-pointer and stale-offset states possible in the C++ companion index types.

`SharedTableSelection` retains its complete immutable source through `Arc<Table>`
and shares selection metadata through an `Arc` plan. Cloning a handle is constant
time. Projections share row mappings, slices share maps, and filtered/explicit row
selections allocate positions while borrowing all payloads on read. A small or empty
selection still retains the whole source. Rows and values borrow the reading
handle; materialization explicitly creates independent mutable storage. The
`as_borrowed` bridge allocates positions to preserve `TableSelection`'s public slice
contracts. Owning-selection serializers consume its position iterator directly.

`SharedTableProjection` adds explicit shared mutable ownership through
`Arc<RwLock<Table>>`. A shared plan maps projected columns and captures the source
schema. Each read/write guard validates that schema under the lock. The guard then
keeps row positions, schema and payloads stable until dropped; values and borrowed
selections are tied to its lifetime. Projections include all current physical rows,
so they resolve the latest positions after append/removal/compaction rather than
retaining a row-index snapshot. Immutable snapshots use explicit materialization.

`Schema` is immutable and normally held through `Arc`, so independent tables and
concurrent builders can share column metadata and named input converters without
sharing row storage. Converters are explicit per-column policies for mismatched,
non-null input; their output still passes the schema's ordinary type and nullability
checks. Standard atomic reference counting replaces the source implementation's manual
schema lifetime protocol.

Opt-in interned string columns keep independently mutable thin `Arc` entry handles
and share a lookup cache across copies. Entries own immutable `Arc<str>` payloads
and weak references to their interner; the cache holds weak entry references.
Copying clones handles without hashing strings or locking. Last-entry destruction
removes its key under the cache lock, checking identity against concurrent
replacement. Distinct interners use distinct entries even when appends share
the same payload. Reads borrow text directly without locking. Disjoint row views
remain safely splittable; brief internal locks coordinate lookups and cleanup.
Interned columns use the same
`DataType::String` and `ValueRef::String` interfaces as ordinary string columns.

Each `Table` also owns an insertion-ordered property collection. Properties describe
the complete table rather than individual rows, are cloned by row-selection copies,
and do not affect the shared schema or typed column layout.

## Concurrency model

Concurrency is divided into explicit phases rather than making every `Table` operation
internally synchronized:

```mermaid
flowchart LR
    P0["producer 0"] --> Builder["ConcurrentTableBuilder<br/>validated complete rows"]
    P1["producer 1"] --> Builder
    PN["producer N"] --> Builder

    Builder -->|"consume: into_table()"| New["new Table"]
    Builder -->|"consume + exclusive &mut: append_to()"| Existing["existing Table<br/>old rows preserved"]

    New --> SoA["dense typed SoA columns"]
    Existing --> SoA
    SoA --> Shared["shared &Table<br/>parallel immutable reads"]
    SoA --> Split["disjoint mutable slices / RowsMut"]
    Split --> Rayon["Rayon workers"]
```

During construction, producers share `&ConcurrentTableBuilder`. Row values are first
processed by any schema-declared converters; converted values and any open-schema
extras are checked and assembled before one complete pending row is
published through `orx-concurrent-vec`; separate typed columns are never allowed to
advance independently. Single-row insertion returns its schedule-dependent final
position. Batch insertion reserves a consecutive range and validates the complete
batch before publishing any of its rows. While producers are active, `row_count` is
the completely published contiguous prefix; it is exact after all producers return.

The transition to `Table` is deliberately exclusive. `into_table` consumes the
builder and creates a new table. `append_to` also consumes the builder and requires
`&mut Table`, checks structural schema equality, preserves existing row positions, and
returns the appended range. A schema mismatch leaves the destination unchanged. Both
paths move pending values into dense typed column vectors, so the finished table pays
no concurrent-element overhead.

An established table then follows normal Rust borrowing. Multiple threads may share
immutable access. Mutation requires an exclusive borrow unless the table is first
partitioned into disjoint typed column slices or row ranges; those disjoint borrows can
be processed by scoped threads or the optional Rayon integration.
`SharedTableProjection` synchronizes shared access to a live table: multiple read
guards may coexist, while a write guard excludes all other reads and writes.
Structural operations through its source handle use the same lock, coordinating
columns, extras, row counts and borrowed indexes or selections. A sequence under a
write guard is indivisible to other threads but is not a rollback transaction.

### Thread-safety classification

These are separate properties, rather than three levels of one guarantee:

- **Thread-compatible**: distinct objects can be used on distinct threads without
  synchronization. One object used from several threads needs caller-provided
  synchronization, and distinct objects share no hidden mutable state.
- **Reentrant**: a function can be entered again, by recursion or a callback, before
  an earlier call returns without corrupting its state. This also depends on any
  application callbacks and locks it uses; thread safety alone does not establish it.
- **Safe sharing**: one object can be accessed by several threads at once without
  caller-provided synchronization, at least for reads.

| Property | gd-rs | GD (C++) |
|---|---|---|
| Thread-compatible | Core data types are `Send`; expression objects are not. Borrowing and `Send`/`Sync` constrain cross-thread use | Application must check shared backing objects, non-atomic reference counts, and global state such as the `r64` UUID generator |
| Reentrant | Borrowing prevents conflicting access to an ordinary `Table`; callback reentrancy and deadlock freedom are not compiler guarantees | No general guarantee; callers must preserve views and avoid conflicting access or callback mutation |
| Safe sharing | Shared reads of `Table`; guarded mutable access through `SharedTableProjection`; shared appends through `ConcurrentTableBuilder`; disjoint mutable partitions | No general internally synchronized table API; verified frozen reads require an application-enforced protocol |

#### gd-rs

The library contains no unsafe code except three internal unchecked UTF-8 conversions in
[`fixed_string.rs`](../../src/table/fixed_string.rs). Validity is established by
string-typed writes; private byte buffers and descriptors, checked bounds, and safe
`str` mutation preserve it. See the [fixed-string contract](../api/tables.md#fixed-capacity-string-buffers).
There are no manual `Send`/`Sync` implementations. The compiler derives these traits
from field types; this is distinct from establishing logical correctness or callback
reentrancy. With the current dependency features:

| Types | `Send` | `Sync` | Consequence |
|---|---|---|---|
| `Table`, `SharedTableSelection`, `SharedTableProjection`, `Schema`, `ConcurrentTableBuilder`, `Value`, `Arguments` | Yes | Yes | May be moved to and shared between threads |
| `SqliteDatabase` | Yes | No | May be moved to another thread; shared access needs synchronization such as a `Mutex` because `rusqlite::Connection` uses `RefCell` |
| `ExpressionEngine`, `ExpressionContext`, `Program` | No | No | Existing objects cannot be moved or shared across threads; create one per worker. Rhai is built without its `sync` feature, so it uses `Rc` and `RefCell` |

Shared backing data, namely `Arc<Schema>` and named converters (`Send + Sync`
closures), uses atomic reference counts. Tables that share a schema therefore remain
independent row storage for threading purposes. Converters may capture synchronized
application state, so sharing a schema does not promise independent callback behavior.

Conflicting re-entry into an ordinary table is prevented by borrowing. Mutation requires `&mut`,
converters receive only a `ValueRef`, row-mutation callbacks cannot reach the table
they are mutating, and borrowed index and ordering views prevent structural mutation
while they are alive. Shared immutable operations can re-enter; callbacks can also
re-enter other objects or acquire locks. The compiler does not prevent recursive
business logic or deadlocks. A panic in a row-wise mutation callback leaves earlier rows
modified; this is memory-safe but not transactional. `ConcurrentTableBuilder` avoids
partial rows by validating each complete row before publishing it.

Safe sharing includes immutable `&Table` access, concurrent appends to
`ConcurrentTableBuilder`, disjoint mutable partitions and guarded live projections.
`SharedTableProjection` owns the `RwLock` protocol for its cell operations; callers
perform structural operations through the same source lock. Poisoned locks and
schema changes are explicit errors. Recursive lock acquisition, including through
converter callbacks, can deadlock. Acquire projection guards in the worker that
uses them; standard-library lock guards cannot be moved to another thread.

#### GD (C++)

GD does not provide a general thread-safety contract for these containers. Separate
table objects can still share backing storage, and unrelated utilities can use shared
mutable state. In particular:

- Member tables share `detail::columns` schema objects whose reference count is a
  plain `int` ([`gd_table_column.h`](../../external/gd/source/gd_table_column.h)).
  Schema-sharing construction paths, including the `tag_columns` overload, increment the source's count
  ([`gd_table_table.cpp`](../../external/gd/source/gd_table_table.cpp)), so two
  threads doing so from one frozen source race.
- Copies of `shared::arguments` and of default (reference-counted) `utf8::string`
  values share one buffer through a plain `int` count, so copies handed to different
  threads race ([`gd_arguments_shared.h`](../../external/gd/source/gd_arguments_shared.h),
  [`gd_utf8_string.h`](../../external/gd/source/gd_utf8_string.h)).
- String and binary `reference` storage in tables also has a plain `int` count
  ([`gd_table.h`](../../external/gd/source/gd_table.h)), but it does not cross table
  boundaries: each table owns its entries, and copying a table copies them
  ([`gd_table.cpp`](../../external/gd/source/gd_table.cpp)).
- `r64::new_uuid` draws from a static `std::mt19937_64` without a lock
  ([`gd_uuid.h`](../../external/gd/source/gd_uuid.h)). In contrast,
  `uuid_generate_g` uses a thread-local engine
  ([`gd_types.cpp`](../../external/gd/source/gd_types.cpp)).

GD's ordinary table operations do not internally synchronize access. Growth such as
`row_add` can invalidate live views or iterators; subsequently using invalidated views
can be undefined behavior. Unsynchronized conflicting accesses, including reference
count updates, can themselves be data races. A `const` operation can change shared
reference counts, so `const` alone is not evidence of safe sharing. Genuinely read-only
operations on safely published, frozen storage can run concurrently if the application
also preserves lifetimes and prevents reference-count changes. The order workflow's frozen-input,
single-writer-output protocol is the only concurrent pattern that has been checked; see
[What the application must enforce for concurrent GD use](order-workflow.md#what-the-application-must-enforce-for-concurrent-gd-use).

## Error and diagnostic policy

Expected failures use typed `Result` errors. The library has no global logger and does
not emit output as a side effect of normal API failures. If a later module has a
concrete need for spans or diagnostics, it can expose optional `tracing` integration;
the application remains responsible for selecting and configuring a subscriber.

## Hash policy

Hash-backed schemas and indexes use `ahash`. This assumes keys are trusted or otherwise
non-adversarial. Ordered sequences remain vectors, because `Arguments` must preserve
duplicate names, unnamed entries, and insertion order.
