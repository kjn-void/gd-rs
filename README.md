# gd-rs

An idiomatic Rust port of the portable data and expression core of
[`codemopper/gd`](https://github.com/codemopper/gd).

The port is semantic rather than ABI-compatible. Rust enums replace manually tagged
C++ variants, lifetimes replace borrowed pointer flags, and typed columns replace the
packed row buffer. SQLite value binding and typed-table materialization are available
through the default `sqlite` feature; general database abstractions and other drivers
are excluded.
Command-line parsing, filesystem policy, console behavior, logging sinks, COM-like
application routing, and SQL construction remain at application boundaries and are
not reimplemented by this crate.

The C++ reference source is the [`external/gd`](https://github.com/codemopper/gd) git
submodule. Clone with `--recurse-submodules`, or run
`git submodule update --init external/gd`, when working on the C++ audit links or the
reference benchmarks.

The implemented core currently provides:

- owned `Value` and borrowed `ValueRef` sum types;
- ordered `Arguments` with duplicate and positional entries;
- reusable lifetime-bound `ahash` indexes;
- validated schemas and typed column storage;
- ordinary UTF-8 strings and fixed-capacity shared column buffers with checked writes;
- opt-in interned string columns with shared payloads and checked replacement;
- opt-in German/Umbra 16-byte string columns with prefix-first ordering
  (`german-strings`, 64-bit only); C++ GD has no equivalent layout;
- [named inline records](docs/api/tables.md#named-inline-records) with a shared schema
  and optional row-local extras
- typed `SharedRecordTable<S>` with `Arc<S>` handles and copy-on-write editing;
- borrowing row and column views;
- owning immutable table selections with shared storage and constant-time cloning;
- shared mutable column projections with read/write guards over `Arc<RwLock<Table>>`;
- lazily allocated row tombstones with stable positions, live-row views, and
  explicit compaction;
- stable, lifetime-bound row ordering without moving table payloads;
- bounds-checked binary cursors, hex conversion, and byte search;
- UTF boundaries plus JSON, URI-component, and XML text conversion;
- compile-once expressions and scripts with bounded execution;
- loss-aware argument and table JSON, URI, and CSV formatting, with schema-driven
  table import from JSON and CSV;
- checked SQLite parameter binding and typed-table materialization;
- checked-in C++ Google Benchmark references built against the `external/gd` submodule;
- Rust integration/property tests and Criterion benchmarks.

The library contains no unsafe code except three unchecked UTF-8 conversions in
[fixed-capacity string storage](src/table/fixed_string.rs). Writes accept valid
strings, private offsets and lengths select their initialized prefixes, and safe
string mutation preserves UTF-8. This avoids rescanning stored strings on each read;
bounds, capacity, nullability, and borrowing remain checked. The
[fixed-string API guide](docs/api/tables.md#fixed-capacity-string-buffers) explains
the storage contract. Separate benchmark-only unsafe code is documented in the
[filter/copy benchmark guide](benches/filter_copy/README.md#unsafe-code-in-benchmark-experiments).

## Documentation

### API guide

- [Rust API guide index](docs/api/index.md) — Rust-oriented documentation translated
  from the original C++ API where applicable

### Core design and usage

- [Architecture](docs/high-level/architecture.md)
- [C++ and Rust usage examples](docs/high-level/examples.md)
- [Values](docs/high-level/value.md)
- [Arguments](docs/high-level/arguments.md)
- [Tables](docs/high-level/table.md)

### Supporting facilities

- [Binary data](docs/high-level/binary.md)
- [Text boundaries](docs/high-level/text.md)
- [Expressions and scripts](docs/high-level/expression.md)
- [Interchange formats](docs/high-level/format.md)
- [SQLite adapter](docs/high-level/sqlite.md)
- [Benchmark methodology and results](docs/high-level/performance.md)
- [Interned strings: memory, insertion, copying and mutation](docs/high-level/interned-string-results.md)
- [Rust benchmarks and examples in VS Code](docs/high-level/rust-debugging.md)
- [Large-table performance](docs/high-level/perf_large_table.md)
- [Cache latency and independent work](docs/high-level/cache-latency.md)
- [Text filtering and transform comparison](docs/high-level/text-workflow-results.md)
- [Text filtering and transform comparison on Apple M6](docs/high-level/text-workflow-m6-results.md)
- [Whole-record filter and copy comparison (latest M6 results)](docs/high-level/examples/filter-copy-results.md)
- [Arc multicore scaling and M6 comparison](docs/high-level/examples/arc-scaling-m6-results.md)
- [GD memcpy versus typed fixed-array SoA with text metadata on the M6](docs/high-level/examples/filter-copy-arrays-m6-results.md)
- [libc memory-operation scaling](docs/high-level/perf_memory.md)

### Porting record

- [Repository guardrails](AGENTS.md)
- [Porting plan](docs/port/porting-plan.md)
- [Compatibility decisions](docs/port/compatibility.md)
- [Design rationale](docs/port/postmortem.md)
- [C++ issues and audit](docs/port/cpp-gd-issues.md)
- [Source size and complexity](docs/port/source-stats.md)

## Development

### Rust formatting

Keep related statements together. Use a single blank line between distinct
steps such as validating input, updating storage, and returning the result.
Give counts and offsets explicit units when they could be ambiguous, for
example `byte_count` and `row_count`.

The VS Code workspace uses rust-analyzer to format Rust files on save.
Run `cargo fmt --all` to format the root package. For standalone benchmarks,
run `cargo fmt --manifest-path path/to/Cargo.toml`. Rustfmt preserves blank
lines between statements. Choose those boundaries when writing the code.

### Checks

Run the full check suite (the same one CI runs):

```sh
./scripts/ci.sh
```

The script runs:

```sh
cargo fmt --all -- --check
for manifest in benches/{arguments_find/rust,filter_copy/arc_scaling,index_sort/rust}/Cargo.toml; do
    cargo fmt --manifest-path "$manifest" --check
done
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets --all-features
cargo test --lib --tests --no-default-features
cargo test --doc --all-features
cargo test --doc --no-default-features --features rayon
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --no-default-features
cargo +1.86.0 check --lib --no-default-features
```

The doctest steps also compile and run the standalone API and usage-guide examples,
including the table guides with the optional German string API disabled.
