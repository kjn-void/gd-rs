# Benchmark methodology and results

The [interned string comparison](interned-string-results.md) measures default
`CompactString` columns, opt-in Rust interning, and C++ GD `rstring` columns at
five repetition levels. It reports retained allocation sizes and separate timings
for insertion, copying, replacement with existing values, and replacement with
new unique values.

The [text filtering and transform comparison](text-workflow-results.md) compares
GD preallocated buffers, C++ `std::string` rows, gd-rs `CompactString` columns, and gd-rs
fixed-capacity buffers across small and large tables with one and eight workers. Each linked
report records its own toolchains, workload, and measurement conditions.
The [UTF-8 validation comparison](text-validation-results.md) measures the effect
of trusting valid stored strings on reads, using paired runs of the same workload.

The C++ reference uses Google Benchmark and the pinned CMake release presets. Rust uses
Criterion and Cargo's release profile. The M3 Max results in the sections below were
measured on 2026-07-15 with `gd-rs` commit
`11a876c7ab84a25c6aa01da7620c6f9aae4d82fb` and GD commit
`3d1e112b0806845854e863f9fd8288a2f79ba378`. The Core Ultra results were measured on
2026-12-26 with `gd-rs` commit `07ad6940041e3e360b93a5a06fab3771afb248cb` and GD commit
`99f5ec6f608f9ccda93f07b1ea1a583e25ba20c9`. A section that used other revisions states
them.

The M3 Max tables do not describe the current code for row ordering and row appends. On
the same M3 Max with rustc 1.101.0, `07ad694` orders 1,000 rows in 6.5 µs where
`11a876c` needs 24.4 µs, and appends 10,000 rows with prepared strings in 177 µs where
`11a876c` needs 121 µs (medians of five alternating runs).

Three configurations are shown separately so every table compares C++ with Rust under
one hardware and ISA policy:

| Configuration | Host and operating system | C++ toolchain | Rust toolchain | ISA policy |
|---|---|---|---|---|
| M3 Max release | Apple M3 Max, 16 cores, macOS 26.5 (`arm64`) | Apple Clang 21.0.0 | rustc 1.97.0 | normal release defaults |
| Core Ultra P-core | Intel Core Ultra 5 225H, Ubuntu 24.04, Linux 7.0, CPU 0 (Lion Cove) | GCC 13.3.0 | rustc 1.101.0 | normal portable `x86-64` release defaults |
| Core Ultra E-core | same Core Ultra host, CPU 4 (Skymont) | GCC 13.3.0 | rustc 1.101.0 | normal portable `x86-64` release defaults |

The Core Ultra single-threaded processes were pinned with `taskset`: CPU 0 for the
P-core results and CPU 4 for the E-core results. `lscpu -e` reports maximum frequencies
of 4.9 GHz and 4.4 GHz respectively. The `intel_pstate` governor reported `powersave`
with `balance_performance`, which still permits demand-based turbo. The M3 processes
were not pinned. These are benchmark snapshots, not thresholds that can be compared
across machines.

Commands:

```sh
cd benches/cpp-reference
cmake --preset release
cmake --build --preset release
../../target/cpp-reference/release/gd_cpp_reference_benchmarks \
  --benchmark_min_time=1s \
  --benchmark_repetitions=3 \
  --benchmark_report_aggregates_only=true

cd ../..
cargo bench
```

The two Core Ultra configurations use the same portable binaries. Reproduce either
core-specific run by changing the CPU number passed to `taskset`:

```sh
cd benches/cpp-reference
cmake --preset release
cmake --build --preset release
taskset -c 4 ../../target/cpp-reference/release/gd_cpp_reference_benchmarks \
  --benchmark_min_time=1s \
  --benchmark_repetitions=3 \
  --benchmark_report_aggregates_only=true

cd ../..
taskset -c 4 cargo bench --bench value -- '(ConstructInteger|ValueString/)'
taskset -c 4 cargo bench --bench arguments -- 'Arguments/(ReadUri|BuildUri)'
taskset -c 4 cargo bench --bench table -- \
  'Table/(AppendRows|ColumnScan|NamedCellScan|OpenSchema|RowOrder)'
taskset -c 4 cargo bench --bench binary -- 'Binary/'
taskset -c 4 cargo bench --bench text -- \
  'Text/(JsonEncode/(4096|65536)|UriEncode/(4096|65536)|UriDecode/(4096|65536)|XmlEscape/(4096|65536))'
taskset -c 4 cargo bench --bench format -- \
  'Format/(Table/(Json|Csv)/10000|Arguments/UriJson)'
taskset -c 4 cargo bench --bench expression -- 'Expression/'
taskset -c 4 cargo bench --bench sqlite -- 'SQLite/QueryTable'
```

The open-schema subset can be reproduced directly with:

```sh
cd benches/cpp-reference
../../target/cpp-reference/release/gd_cpp_reference_benchmarks \
  --benchmark_filter=OpenSchema \
  --benchmark_min_time=1s \
  --benchmark_repetitions=3 \
  --benchmark_report_aggregates_only=true

cd ../..
cargo bench --bench table -- OpenSchema
```

Both harnesses use optimized builds, adaptive measurement, repeated sampling, and
black-box barriers. Small sub-nanosecond view benchmarks mostly confirm that no
allocation or payload copy occurs; differences at that scale should not be interpreted
as application throughput.

Every `Rust/C++` column reports **C++ elapsed time divided by Rust elapsed time**.
Therefore **×1.20 means Rust is 1.20 times faster**, ×1.00 is parity, and ×0.80 means
Rust is 0.80 times as fast as C++ for that fixture.
`n/a` means that no equivalent checked-in API or measurement exists.

Rust timings use Criterion's reported mean point estimates. C++ timings are the median
CPU time from three optimized repetitions. Each matched pair was run sequentially to
avoid contention. The tables select the checked-in workloads described by each
section.

The Core Ultra tables come from two passes over the workloads
([raw data](measurements/core-ultra-225h-2026-12-26.json)). Rust values are from the
second pass. C++ values for dynamic values, arguments, text, expressions, and formatting
are also from the second pass; the other C++ groups ran only in the first. C++ cases
measured in both passes agree within 7%, and C++ wall time exceeded CPU time by at most
1.3%, so there was little contention on the pinned cores.

The E-core held 4.3 GHz with practically no throttling. The P-core averaged 4.6 GHz of
its 4.9 GHz maximum: the package reached 105 °C with a single busy core, and the core's
throttle counter rose in nearly every five-second sample. The P-core values therefore
describe a thermally limited core. Both languages ran under the same limit.

## Dynamic values

Benchmark sources: [Rust `construct_integer` and `dynamic_strings`](../../benches/value.rs#L8-L35) ·
[C++ `ConstructInteger`, `ConstructString`, and `BorrowString`](../../benches/cpp-reference/variant_benchmark.cpp#L11-L40)

Central point estimates in nanoseconds:

**M3 Max release**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| construct integer | 0.540 ns | 0.932 ns | ×0.58 |
| construct 8-byte string | 18.7 ns | 2.72 ns | ×6.89 |
| construct 64-byte string | 18.1 ns | 18.7 ns | ×0.97 |
| construct 512-byte string | 26.7 ns | 25.1 ns | ×1.07 |
| construct 4 KiB string | 64.1 ns | 59.0 ns | ×1.09 |
| construct 32 KiB string | 454 ns | 422 ns | ×1.08 |
| borrow string view, all tested sizes | about 0.322 ns | about 0.913 ns | about ×0.35 |

**Core Ultra P-core (CPU 0)**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| construct integer | 0.211 ns | 6.04 ns | ×0.03 |
| construct 8-byte string | 6.79 ns | 6.42 ns | ×1.06 |
| construct 64-byte string | 7.50 ns | 6.00 ns | ×1.25 |
| construct 512-byte string | 8.67 ns | 8.80 ns | ×0.98 |
| construct 4 KiB string | 34.0 ns | 57.3 ns | ×0.59 |
| construct 32 KiB string | 542 ns | 511 ns | ×1.06 |
| borrow string view, all tested sizes | about 0.312 ns | about 6.51 ns | about ×0.05 |

**Core Ultra E-core (CPU 4)**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| construct integer | 0.236 ns | 7.32 ns | ×0.03 |
| construct 8-byte string | 7.96 ns | 8.73 ns | ×0.91 |
| construct 64-byte string | 8.66 ns | 9.22 ns | ×0.94 |
| construct 512-byte string | 11.7 ns | 13.3 ns | ×0.88 |
| construct 4 KiB string | 89.7 ns | 108 ns | ×0.83 |
| construct 32 KiB string | 562 ns | 591 ns | ×0.95 |
| borrow string view, all tested sizes | about 0.351 ns | about 6.04 ns | about ×0.06 |

The 8-byte result reflects inline `CompactString` storage. At 64 bytes and above both
implementations allocate. The 32 KiB measurement has allocator variance and must be
repeated when comparing changes.

## URI-shaped arguments

Benchmark sources: [Rust `uri`](../../benches/arguments.rs#L90-L150) ·
[C++ URI reads and companion construction](../../benches/cpp-reference/arguments_benchmark.cpp#L70-L123).
The C++ side has no hash-name-index equivalent.

The fixture contains eleven named string, integer, and Boolean fields.

**M3 Max release**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| read by name using a linear scan | 167 ns | 120 ns | ×1.39 |
| read positionally: C++ companion / Rust direct iteration | 46.7 ns | 22.3 ns | ×2.09 |
| read by name using Rust's `AHashMap` index | n/a | 88.0 ns | n/a |
| build C++ positional companion / Rust name index | 47.5 ns | 139 ns | ×0.34 |

**Core Ultra P-core (CPU 0)**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| read by name using a linear scan | 193 ns | 78.3 ns | ×2.47 |
| read positionally: C++ companion / Rust direct iteration | 58.8 ns | 16.5 ns | ×3.56 |
| read by name using Rust's `AHashMap` index | n/a | 112 ns | n/a |
| build C++ positional companion / Rust name index | 31.2 ns | 141 ns | ×0.22 |

**Core Ultra E-core (CPU 4)**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| read by name using a linear scan | 201 ns | 106 ns | ×1.90 |
| read positionally: C++ companion / Rust direct iteration | 77.5 ns | 37.0 ns | ×2.10 |
| read by name using Rust's `AHashMap` index | n/a | 185 ns | n/a |
| build C++ positional companion / Rust name index | 38.5 ns | 145 ns | ×0.27 |

The C++ companion structure accelerates positional access but still scans its slots for
name lookup. Rust already has direct positional vector access; its optional structure is
an `ahash` name index. These build operations are therefore informative but not
semantically identical. For eleven fields, the Rust hash index pays for itself only
across repeated name reads on the M3 Max. On the Core Ultra, the hash lookup itself is
slower than the linear scan at this size, so the index does not pay off.

The positional Rust read on the E-core varied between 18 and 37 ns from one process to
the next, with every tested `gd-rs` revision. The table shows the value of the reported
pass; it is not a stable estimate.

## Three-column table

Benchmark sources: [Rust `append_rows` and `scans`](../../benches/table.rs#L703-L761) ·
[C++ append and scan benchmarks](../../benches/cpp-reference/table_column_buffer_benchmark.cpp#L288-L335)

Rows contain `u64 id`, a 16-way short group name, and `i64 value`. Construction includes
group-name formatting in both fixtures.

**M3 Max release**

| Rows and fixture | C++ construct | Rust construct | Rust/C++ |
|---|---:|---:|---:|
| 10 | 0.537 µs | 0.657 µs | ×0.82 |
| 100 | 3.74 µs | 4.91 µs | ×0.76 |
| 1,000 | 36.4 µs | 47.7 µs | ×0.76 |
| 10,000 | 334 µs | 476 µs | ×0.70 |
| 10,000, group strings prepared | 177 µs | 114 µs | ×1.55 |

**Core Ultra P-core (CPU 0)**

| Rows and fixture | C++ construct | Rust construct | Rust/C++ |
|---|---:|---:|---:|
| 10 | 233 ns | 596 ns | ×0.39 |
| 100 | 1.81 µs | 4.34 µs | ×0.42 |
| 1,000 | 17.1 µs | 41.6 µs | ×0.41 |
| 10,000 | 168 µs | 424 µs | ×0.40 |
| 10,000, group strings prepared | 117 µs | 278 µs | ×0.42 |

**Core Ultra E-core (CPU 4)**

| Rows and fixture | C++ construct | Rust construct | Rust/C++ |
|---|---:|---:|---:|
| 10 | 251 ns | 579 ns | ×0.43 |
| 100 | 1.86 µs | 4.32 µs | ×0.43 |
| 1,000 | 17.8 µs | 41.7 µs | ×0.43 |
| 10,000 | 177 µs | 413 µs | ×0.43 |
| 10,000, group strings prepared | 120 µs | 226 µs | ×0.53 |

Preparing the 16 group strings removes integer-to-string formatting from the timed
insertion loop. That changes the M3 result enough for Rust to lead, but not the Core
Ultra result; construction costs are therefore both fixture- and platform-sensitive.

`push_row` validates each cell and then dispatches on the column type to store it. This
work costs more in the current code than in the revision behind the M3 Max rows, and the
difference depends on the row. With rustc 1.101.0 on the Core Ultra P-core, one million
rows of two `u32` cells take 17.8 ms with `07ad694` and 10.1 ms with `11a876c`; on the
E-core they take 15.9 ms and 11.6 ms. In the prepared fixture above, the P-core takes
275 µs and 240 µs.

For a 100,000-row `i64` scan:

**M3 Max release**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| C++ cell view by column index / Rust pre-resolved `Column::iter` | 216 µs | 134 µs | ×1.62 |
| resolve the column name for every cell | 1.026 ms | 775 µs | ×1.32 |

**Core Ultra P-core (CPU 0)**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| C++ cell view by column index / Rust pre-resolved `Column::iter` | 150 µs | 90.9 µs | ×1.65 |
| resolve the column name for every cell | 787 µs | 1.02 ms | ×0.77 |

**Core Ultra E-core (CPU 4)**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| C++ cell view by column index / Rust pre-resolved `Column::iter` | 234 µs | 117 µs | ×2.00 |
| resolve the column name for every cell | 849 µs | 1.11 ms | ×0.76 |

The Rust column-view scan resolves the column once and traverses its contiguous
column-major storage, but still yields `ValueRef`; it is not the typed-slice API used
later in the mixed-numeric benchmark. Allocation counts and retained bytes are still
required before drawing a memory conclusion.

### Open schemas

Benchmark sources: [Rust open-schema benchmarks](../../benches/table.rs#L763-L850) ·
[C++ open-schema benchmarks](../../benches/cpp-reference/table_column_buffer_benchmark.cpp#L337-L403).
The C++ side has no equivalent to Rust's validated atomic row build.

The small fixture reserves its rows with one fixed `u64` column and stores two short
extra strings per row. “Late” adds each field through the ordinary named setter;
“atomic” supplies the fixed row and both extras to `push_row_with_extras` as one
all-or-nothing validation and insertion operation. Here, atomic describes failure
semantics, not thread synchronization. The C++ comparison has no single-call
equivalent.

Construction point estimates:

**M3 Max release**

| Rows | C++ late fields | Rust late fields | Rust/C++ | Rust atomic |
|---:|---:|---:|---:|---:|
| 100 | 6.19 µs | 5.55 µs | ×1.12 | 4.85 µs |
| 1,000 | 60.7 µs | 57.8 µs | ×1.05 | 46.9 µs |
| 10,000 | 607 µs | 585 µs | ×1.04 | 485 µs |

**Core Ultra P-core (CPU 0)**

| Rows | C++ late fields | Rust late fields | Rust/C++ | Rust atomic |
|---:|---:|---:|---:|---:|
| 100 | 4.83 µs | 9.06 µs | ×0.53 | 12.1 µs |
| 1,000 | 46.9 µs | 93.3 µs | ×0.50 | 128 µs |
| 10,000 | 506 µs | 951 µs | ×0.53 | 1.28 ms |

**Core Ultra E-core (CPU 4)**

| Rows | C++ late fields | Rust late fields | Rust/C++ | Rust atomic |
|---:|---:|---:|---:|---:|
| 100 | 5.73 µs | 7.86 µs | ×0.73 | 10.8 µs |
| 1,000 | 56.6 µs | 85.1 µs | ×0.67 | 115 µs |
| 10,000 | 565 µs | 833 µs | ×0.68 | 1.13 ms |

Lookup reads both extras by name on every row:

**M3 Max release**

| Rows | C++ lookup | Rust lookup | Rust/C++ |
|---:|---:|---:|---:|
| 100 | 1.78 µs | 1.81 µs | ×0.99 |
| 1,000 | 17.6 µs | 18.0 µs | ×0.98 |
| 10,000 | 178 µs | 182 µs | ×0.98 |
| 100,000 | 1.79 ms | 1.81 ms | ×0.98 |

**Core Ultra P-core (CPU 0)**

| Rows | C++ lookup | Rust lookup | Rust/C++ |
|---:|---:|---:|---:|
| 100 | 1.96 µs | 1.53 µs | ×1.28 |
| 1,000 | 20.1 µs | 16.0 µs | ×1.25 |
| 10,000 | 201 µs | 156 µs | ×1.28 |
| 100,000 | 2.02 ms | 1.61 ms | ×1.25 |

**Core Ultra E-core (CPU 4)**

| Rows | C++ lookup | Rust lookup | Rust/C++ |
|---:|---:|---:|---:|
| 100 | 2.39 µs | 1.99 µs | ×1.20 |
| 1,000 | 23.7 µs | 20.1 µs | ×1.18 |
| 10,000 | 238 µs | 198 µs | ×1.20 |
| 100,000 | 2.71 ms | 2.47 ms | ×1.10 |

The Rust sidecar keeps up to four fields in a compact linear representation, with the
first two entries inline, and promotes to an `AHashMap` on the fifth unique name. The
small fixture above exercises the two-field inline path; the wide fixture below
exercises the hashed path. The checked-in suite does not separately measure the
four-to-five-field crossover.

The wide fixture stresses the promoted representation with **1,000 rows × 1,000
extra `u64` fields**, or one million extras. Both implementations reserve all rows and
prepare the 1,000 field names before timing.

**M3 Max release**

| Wide open-schema workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| build through replacement-capable named setters | 1.146 s | 32.7 ms | ×35.00 |
| validated atomic row build (Rust only) | no exact API | 21.3 ms | n/a |
| C++ append-only / Rust validated atomic (different contracts) | 8.80 ms | 21.3 ms | ×0.41 |
| look up all one million fields by name | 1.142 s | 22.3 ms | ×51.29 |

**Core Ultra P-core (CPU 0)**

| Wide open-schema workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| build through replacement-capable named setters | 2.06 s | 76.4 ms | ×26.92 |
| validated atomic row build (Rust only) | no exact API | 74.0 ms | n/a |
| C++ append-only / Rust validated atomic (different contracts) | 18.1 ms | 74.0 ms | ×0.24 |
| look up all one million fields by name | 2.05 s | 27.2 ms | ×75.31 |

**Core Ultra E-core (CPU 4)**

| Wide open-schema workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| build through replacement-capable named setters | 2.43 s | 100 ms | ×24.30 |
| validated atomic row build (Rust only) | no exact API | 79.0 ms | n/a |
| C++ append-only / Rust validated atomic (different contracts) | 18.9 ms | 79.0 ms | ×0.24 |
| look up all one million fields by name | 2.42 s | 38.9 ms | ×62.32 |

The replacement-capable C++ setter searches the row's packed argument buffer before
every insertion, making this construction shape quadratic in fields per row. Named
C++ lookup also scans the packed row, while promoted Rust lookup uses an `AHashMap` with
expected constant-time access. The one-million-lookup row measures those complete
lookup paths rather than isolated first, middle, and last positions.

`cell_add_argument` explains the fast C++ append-only result: it assumes the name is
new, skips replacement lookup, permits duplicates, and appends directly to the packed
buffer. Rust's atomic API still rejects fixed-schema conflicts and gives repeated
extra names last-value-wins semantics, so that row is useful as an upper-bound
comparison rather than an equivalent contract.

A separate, non-harness observation of peak process RSS while constructing one wide
table was approximately 33.3 MiB for C++ and 111.6 MiB for Rust. This is process-level
peak RSS, not retained-allocation accounting or a Criterion/Google Benchmark result.
It nevertheless illustrates the expected trade-off: the C++ packed buffer is more
compact, while Rust spends hash-table capacity to make large-row lookup and replacement
expected constant time. A thousand row-local extras should still be treated as an
exceptional shape; fields common across rows belong in typed schema columns.

### Large tables

The ten-million-row mixed-numeric results, storage diagrams, harvested-vector
experiments, and the 100-million-row parallel transform are collected in
[Large-table performance](perf_large_table.md).

### Row ordering

Benchmark sources: [Rust `row_order`](../../benches/table.rs#L960-L981) ·
[C++ `RowSortSelection`](../../benches/cpp-reference/table_column_buffer_benchmark.cpp#L536-L549)

The fixture orders one deterministic `u64` key column. C++ selection sort mutates the
table; Rust constructs a stable borrowed row permutation and leaves payload columns
in place. Fixture construction is outside both timed regions.

**M3 Max release**

| Rows | C++ selection sort | Rust row order | Rust/C++ |
|---:|---:|---:|---:|
| 100 | 11.8 µs | 1.51 µs | ×7.80 |
| 1,000 | 990 µs | 23.5 µs | ×42.11 |
| 5,000 | 24.03 ms | 148 µs | ×162.14 |

**Core Ultra P-core (CPU 0)**

| Rows | C++ selection sort | Rust row order | Rust/C++ |
|---:|---:|---:|---:|
| 100 | 13.7 µs | 493 ns | ×27.76 |
| 1,000 | 1.07 ms | 6.39 µs | ×166.91 |
| 5,000 | 25.4 ms | 44.2 µs | ×574.91 |

**Core Ultra E-core (CPU 4)**

| Rows | C++ selection sort | Rust row order | Rust/C++ |
|---:|---:|---:|---:|
| 100 | 18.1 µs | 555 ns | ×32.55 |
| 1,000 | 1.59 ms | 7.68 µs | ×206.55 |
| 5,000 | 38.7 ms | 48.7 µs | ×795.39 |

Google Benchmark's complexity fit remains quadratic for the C++ workload. The Rust
path uses the standard stable **O(n log n)** slice sort and stores an **O(n)**
permutation. These APIs do different post-sort work: C++ has physically reordered
rows, while Rust consumers traverse the returned order.

### Row-wise sum (GD DTO test)

Benchmark sources: [Rust `TableDto`](../../benches/table_dto.rs#L19-L187) ·
[C++ `TableDto`](../../benches/cpp-reference/table_dto_benchmark.cpp#L19-L164)

This is the GD author's "[benchmark] table dto" test. The C++ file keeps the upstream
table setup and loop bodies and replaces only `gd::benchmark::run_s` with Google
Benchmark. Both sides build 10,000 rows of three nullable `u64` inputs plus a nullable
`SUM` column, write each row's sum, return the grand total, and compare it with a
precomputed checksum on every iteration. Setup is outside the timed region.

The variants are not all expressible in both libraries:

- `SumSpecial` uses GD's `(uint64_t)` conversion without a null check; gd-rs has no
  unchecked conversion.
- GD `Sum04`/`Sum05` cast `cell_get(row, 0)` to a struct, relying on the DTO row layout,
  and `Sum05` writes the sum without updating null metadata. gd-rs stores columns
  separately and has no safe row-memory cast. Its counterparts borrow three typed input
  columns and one output column through `columns_io`: nullable for `Sum04`, and a
  required (non-nullable) schema for `Sum05`, which matches `Sum05` reading raw values
  without consulting nulls.

**M6 release**, measured 2026-10-21 ([raw data](measurements/table-dto-m6.json)): an
otherwise idle Apple M6 (12 cores, macOS 27.0.1) held awake with `caffeinate -dimsu`,
Apple Clang 21.0.0 with CMake `Release` (`-O3 -DNDEBUG`), rustc 1.99.1 with the crate's
release profile (thin LTO, one codegen unit), default features, no native-CPU flags,
single thread. gd-rs at `28a509b`; GD at `1bba194`. GD is built twice: as the reference
build does, with GD linked as a static library without link-time optimization, and with
`-flto` added to the C, C++ and linker flags so GD's functions can be inlined into the
benchmark. C++ values are medians over five Google Benchmark repetitions of at least one
second; Rust values are Criterion point estimates. Each of two rounds ran all three
builds; ranges span both rounds and speedups use their mean.

| Variant | GD | GD `-flto` | gd-rs | GD/gd-rs | GD `-flto`/gd-rs |
|---|---:|---:|---:|---:|---:|
| `Sum01` row iterator, null check | 81.0–81.1 µs | 72.6–73.5 µs | 83.6–83.8 µs | ×0.97 | ×0.87 |
| `Sum02` indexed, null check | 81.1–81.5 µs | 72.5–74.0 µs | 70.2–70.6 µs | ×1.15 | ×1.04 |
| `Sum03` indexed, no null check | 78.9–79.0 µs | 73.0–74.7 µs | 73.9–76.5 µs | ×1.05 | ×0.98 |
| `SumSpecial` `(uint64_t)` cast | 52.6 µs | 38.5–39.5 µs | no counterpart | — | — |
| `Sum04` struct cast / typed nullable columns | 26.4 µs | 26.3–26.5 µs | 6.04–6.07 µs | ×4.36 | ×4.36 |
| `Sum05` struct cast, direct write / typed required columns | 6.79 µs | 3.06–3.07 µs | 2.40–2.43 µs | ×2.81 | ×1.27 |

Without link-time optimization, GD's `cell_get` and `cell_set` are out-of-line calls
from its static library, made once or twice per row. With `-flto`, `cell_get` is inlined
in every variant: the `Sum05` timed loop then contains no calls and runs 2.2× faster,
and the per-cell variants gain 6–10%. `Sum04` and `SumSpecial` still call `cell_set` once
per row; it wraps the value in a `variant_view`, dispatches on the column type, copies
the bytes and updates the null bitmap, so `Sum04` is unchanged. GD's loops stay scalar
under either build, because the packed row layout interleaves the columns.

gd-rs checks types and nullability once per call, then loops over plain column slices
without calls. Its required-column `Sum05` loop is vectorized (128-bit loads and
`add.2d`, eight rows per iteration); its nullable `Sum04` loop is a 13-instruction scalar
loop that multiplies each value by its validity byte. GD's unchecked `SumSpecial` is
1.34× faster than gd-rs's fastest checked per-cell form (`Sum02`) without LTO, and 1.80×
faster with it. gd-rs's nullable typed `Sum04` (6.05 µs) is 1.12× faster than GD's raw
`Sum05` without LTO and 1.97× slower than it with LTO; GD's `Sum05` reads and writes the
packed row without consulting null flags.

Nullable numeric columns store dense values plus validity bytes. Compared on the same M6
with an `Option<u64>` variant, which uses 16 bytes per value
([raw data](measurements/nullable-storage-m6.json)), the dense layout was 5–11% slower for
`Sum01`–`Sum03` and 4–10% slower for `Sum04` and `Sum05`. Per-cell access reads two
vectors, and these 10,000-row columns stay in cache in both layouts. There are two
`Option<u64>` samples and one dense sample per workload, so these runs do not establish
timing variability. See
[nullable numeric storage](order-workflow.md#nullable-numeric-storage) for the effect on
a one-million-row workflow.

The row view that `Sum01` passes to its closure resolves cells lazily. A variant that builds
every cell before each call takes 387.8 µs instead of 167.7 µs (×2.31). Both were built from
the same Criterion file against gd-rs `46d05a1` with Cargo's default release profile; the
other workloads did not differ.

**Core Ultra P-core (CPU 0)**, conditions as in the introduction; C++ values are medians
of three repetitions, and `-flto` is added as on the M6:

| Variant | GD | GD `-flto` | gd-rs | GD/gd-rs | GD `-flto`/gd-rs |
|---|---:|---:|---:|---:|---:|
| `Sum01` row iterator, null check | 124 µs | 48.3 µs | 116 µs | ×1.07 | ×0.42 |
| `Sum02` indexed, null check | 123 µs | 48.4 µs | 98.6 µs | ×1.25 | ×0.49 |
| `Sum03` indexed, no null check | 111 µs | 48.2 µs | 256 µs | ×0.43 | ×0.19 |
| `SumSpecial` `(uint64_t)` cast | 93.8 µs | 36.0 µs | no counterpart | — | — |
| `Sum04` struct cast / typed nullable columns | 31.5 µs | 17.9 µs | 7.37 µs | ×4.27 | ×2.43 |
| `Sum05` struct cast, direct write / typed required columns | 8.52 µs | 4.97 µs | 2.71 µs | ×3.14 | ×1.83 |

**Core Ultra E-core (CPU 4)**

| Variant | GD | GD `-flto` | gd-rs | GD/gd-rs | GD `-flto`/gd-rs |
|---|---:|---:|---:|---:|---:|
| `Sum01` row iterator, null check | 129 µs | 63.8 µs | 138 µs | ×0.93 | ×0.46 |
| `Sum02` indexed, null check | 129 µs | 70.3 µs | 110 µs | ×1.17 | ×0.64 |
| `Sum03` indexed, no null check | 124 µs | 61.7 µs | 248 µs | ×0.50 | ×0.25 |
| `SumSpecial` `(uint64_t)` cast | 114 µs | 51.9 µs | no counterpart | — | — |
| `Sum04` struct cast / typed nullable columns | 42.2 µs | 22.7 µs | 7.37 µs | ×5.72 | ×3.08 |
| `Sum05` struct cast, direct write / typed required columns | 9.38 µs | 4.88 µs | 2.45 µs | ×3.84 | ×2.00 |

Link-time optimization helps GD more here than on the M6: every variant runs 1.7–2.6
times as fast on the P-core. The typed gd-rs loops stay ahead of it, while the per-cell
gd-rs variants fall behind.

`Sum03` takes more than twice as long as `Sum02` in gd-rs, although it reads the same
cells. On the P-core, `perf stat` counted 16.8 loads blocked by an earlier store per 1,000
instructions in `Sum03`, against 7.2 in `Sum02`. This is consistent with `Table::cell`
copying the cell into its `Result` before the caller matches on it. Typed column access
avoids the copy.

## Binary operations

Benchmark sources: [Rust binary benchmarks](../../benches/binary.rs#L8-L61) ·
[C++ binary benchmarks](../../benches/cpp-reference/binary_benchmark.cpp#L11-L80)

The hex fixture converts byte arrays to lowercase text and back. The endian fixture
writes or reads 4,096 `u64` values in big-endian order. The search fixture looks for the
six-byte string `needle`, appended after a 64 KiB buffer.

**M3 Max release**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| encode 64 KiB as hex | 23.5 µs | 2.89 µs | ×8.14 |
| decode 128 KiB of hex | 25.4 µs | 7.26 µs | ×3.50 |
| write 4,096 big-endian `u64` values | 3.32 µs | 1.34 µs | ×2.47 |
| read 4,096 big-endian `u64` values | 3.77 µs | 1.30 µs | ×2.89 |
| find the tail sequence | 141 µs | 1.44 µs | ×97.90 |

**Core Ultra P-core (CPU 0)**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| encode 64 KiB as hex | 52.5 µs | 1.79 µs | ×29.28 |
| decode 128 KiB of hex | 22.0 µs | 3.43 µs | ×6.43 |
| write 4,096 big-endian `u64` values | 1.73 µs | 2.42 µs | ×0.72 |
| read 4,096 big-endian `u64` values | 1.93 µs | 2.40 µs | ×0.81 |
| find the tail sequence | 65.6 µs | 1.14 µs | ×57.78 |

**Core Ultra E-core (CPU 4)**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| encode 64 KiB as hex | 293 µs | 3.16 µs | ×92.95 |
| decode 128 KiB of hex | 23.7 µs | 8.14 µs | ×2.91 |
| write 4,096 big-endian `u64` values | 2.88 µs | 2.90 µs | ×0.99 |
| read 4,096 big-endian `u64` values | 2.89 µs | 2.52 µs | ×1.14 |
| find the tail sequence | 122 µs | 1.22 µs | ×100.02 |

Rust uses the safe APIs of `hex-simd` and `memchr`; its cursor arithmetic remains
bounds checked. The C++ byte finder is a naive scan, so its time is **O(h n)** in the
worst case for haystack length `h` and needle length `n`. `memchr::memmem` uses a
specialized substring-search implementation while keeping **O(1)** auxiliary space
for this call site.

## Text conversion

Benchmark sources: [Rust `text_benchmarks`](../../benches/text.rs#L18-L55) ·
[C++ UTF-8/text benchmarks](../../benches/cpp-reference/utf8_benchmark.cpp#L27-L81)

The fixture repeats ASCII, XML punctuation, an accented character, an astral
character, URI punctuation, and a newline. The JSON workload produces a complete
quoted string literal in both languages. The URI decoder writes/returns validated
UTF-8; Rust additionally checks every percent triple before decoding.

The percent-encoded decoder input is larger than the named source size.

**M3 Max release**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| JSON string encode, 4 KiB | 12.6 µs | 1.99 µs | ×6.30 |
| JSON string encode, 64 KiB | 198 µs | 27.1 µs | ×7.32 |
| URI component encode, 4 KiB | 15.7 µs | 10.6 µs | ×1.48 |
| URI component encode, 64 KiB | 253 µs | 165 µs | ×1.53 |
| URI component decode, 4 KiB | 6.76 µs | 11.4 µs | ×0.59 |
| URI component decode, 64 KiB | 112 µs | 180 µs | ×0.62 |
| XML entity escape, 4 KiB | 10.8 µs | 5.78 µs | ×1.87 |
| XML entity escape, 64 KiB | 170 µs | 90.4 µs | ×1.88 |

**Core Ultra P-core (CPU 0)**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| JSON string encode, 4 KiB | 6.70 µs | 1.73 µs | ×3.87 |
| JSON string encode, 64 KiB | 127 µs | 25.9 µs | ×4.89 |
| URI component encode, 4 KiB | 7.19 µs | 5.38 µs | ×1.34 |
| URI component encode, 64 KiB | 181 µs | 86.4 µs | ×2.09 |
| URI component decode, 4 KiB | 3.29 µs | 7.40 µs | ×0.44 |
| URI component decode, 64 KiB | 53.3 µs | 116 µs | ×0.46 |
| XML entity escape, 4 KiB | 5.44 µs | 4.34 µs | ×1.25 |
| XML entity escape, 64 KiB | 89.6 µs | 69.1 µs | ×1.30 |

**Core Ultra E-core (CPU 4)**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| JSON string encode, 4 KiB | 7.69 µs | 1.24 µs | ×6.22 |
| JSON string encode, 64 KiB | 139 µs | 19.7 µs | ×7.08 |
| URI component encode, 4 KiB | 8.69 µs | 6.06 µs | ×1.43 |
| URI component encode, 64 KiB | 190 µs | 95.7 µs | ×1.99 |
| URI component decode, 4 KiB | 5.33 µs | 9.17 µs | ×0.58 |
| URI component decode, 64 KiB | 85.0 µs | 165 µs | ×0.52 |
| XML entity escape, 4 KiB | 6.91 µs | 4.48 µs | ×1.54 |
| XML entity escape, 64 KiB | 108 µs | 71.6 µs | ×1.51 |

URI decoding is the one measured text path where the Rust implementation
takes longer; its timing includes syntax validation and UTF-8 validation that the C++
buffer overload does not perform. Both implementations are **O(n)** for these fixtures
and allocate output proportional to the encoded or decoded result.

## String building in a stack buffer

Benchmark sources: [Rust string-building benchmark](../../benches/string_transport.rs) ·
[C++ `string_transport` benchmark](../../benches/cpp-reference/string_transport_benchmark.cpp)

Each iteration constructs a string, assigns `"0123456789!"`, appends
`" 0123456789!"` five times, and destroys the string. The 71-character result fits the
150-byte stack buffer of the borrowed case, so that case never moves to the heap. Both
fixtures hide the string's state before filling it (`DoNotOptimize` and `black_box`),
so the compiler cannot precompute the constant result.

The Rust fixture measures standalone storage strategies, not the public
[`StringTransport`](../api/string-transport.md) API:

- **Borrowed buffer:** C++ `gd::string_transport` over `std::array<std::byte, 150>`;
  Rust a NUL-terminated writer over a `&mut [u8]` slice of `[u8; 150]`. The Rust writer
  rejects text that does not fit instead of moving to the heap.
- **Owned storage:** C++ `gd::string_transport` without a buffer, which allocates an
  exact-size buffer, copies, and frees the old one on every append; Rust a direct port
  of that strategy over `Box<[u8]>`.
- **Standard string:** libc++ `std::string` and Rust `String`.

Measured on 2026-10-18 and 2026-10-19 on an Apple M1 MacBook Air (`MacBookAir10,1`,
8 cores), macOS 27.0.1, with GD `1bba194909d997891c05fe5a4ce1d3d3a888e0cf`, from the
change that adds these benchmarks on top of `gd-rs` commit `40b3dce`. C++ uses Apple
Clang 21.0.0 with libc++, the `release-native` preset (`-O3 -DNDEBUG -march=native`),
and link-time optimization: the benchmark executable compiles `gd_string_transport.cpp`
itself, with full LTO (`-flto`) by default or ThinLTO (`-flto=thin`) through
`GD_STRING_TRANSPORT_LTO_FLAG`. Rust uses rustc 1.99.0, the release profile (thin LTO,
one codegen unit), `-C target-cpu=native`, and no crate features. C++ values are means
of ten Google Benchmark repetitions; Rust values are Criterion means. The processes
were not pinned. The two C++ LTO modes were run alternately, twice each, while the load
average was elevated by a preceding build; every value was within 2% of the quieter
complete runs, and a second complete run was within 8% for every row.

```sh
./benches/run_string_transport.sh

# ThinLTO variant of the C++ benchmark
cmake -S benches/cpp-reference -B target/cpp-reference/release-native-thinlto \
  --preset release-native -DGD_STRING_TRANSPORT_LTO_FLAG=-flto=thin
cmake --build target/cpp-reference/release-native-thinlto \
  --target gd_cpp_reference_string_transport
target/cpp-reference/release-native-thinlto/gd_cpp_reference_string_transport \
  --benchmark_repetitions=10 --benchmark_report_aggregates_only=true
```

| Case | C++ `-flto` | C++ `-flto=thin` | Rust | C++ `-flto`/Rust | C++ `-flto=thin`/Rust |
|---|---:|---:|---:|---:|---:|
| Borrowed 150-byte stack buffer | 19.4 ns | 19.5 ns | 4.86 ns | ×3.99 | ×4.01 |
| Owned storage, exact-size allocation per append | 230 ns | 231 ns | 176 ns | ×1.31 | ×1.31 |
| Standard library string (`std::string` / `String`) | 104 ns | 76.9 ns | 140 ns | ×0.74 | ×0.55 |

The borrowed buffer is the fastest way to build this string in both languages. With
link-time optimization, GD's `append` and `allocate` are inlined into the loop, so the
remaining difference is the work inside each append. GD decodes and re-encodes its
packed state word, which holds the borrowed flag, buffer size and length. It also writes
the text through a `char*`, which C++ allows to alias the `string_transport` object
itself, so the compiler reloads the pointer and state word after every copy. Rust's
`&mut` excludes such aliasing: the length stays in a register, the 12-byte copy becomes
two stores, and the length is stored once at the end. Without link-time optimization,
each C++ append is additionally an out-of-line call and a library `memcpy` call.

Both owned-storage variants perform six allocate, copy, and free cycles per
iteration and are the slowest case in each language. For the standard strings,
libc++ keeps the first 22 bytes inline and allocates twice (capacities 47 and 95),
whereas `String` allocates or reallocates four times (11, 23, 46 and 92), which is why
`std::string` is faster here. The LTO mode matters only for `std::string`: with full LTO
its growth path calls the precompiled `basic_string::__grow_by_and_replace` in the
libc++ shared library, while ThinLTO inlines the growth path from the libc++ headers
into direct allocation and copy calls.

The C++ borrowed-buffer result applies to the measured GD `1bba194`. The pinned GD
`99f5ec6` [allocates on the first write](../port/cpp-gd-issues.md#txt-8-string_transport-never-uses-the-buffer-it-borrows)
and never uses the borrowed buffer.

**Core Ultra**, measured on 2026-12-26 with `gd-rs` commit `e54b3d0`, GD `99f5ec6`, GCC
13.3.0 with libstdc++ and `-flto`, rustc 1.101.0, and otherwise the same flags. C++
values are medians of three repetitions, Rust values are Criterion means, and each
process was pinned:

| Case | P-core C++ | P-core Rust | C++/Rust | E-core C++ | E-core Rust | C++/Rust |
|---|---:|---:|---:|---:|---:|---:|
| Borrowed 150-byte stack buffer | no result | 3.39 ns | n/a | no result | 6.57 ns | n/a |
| Owned storage, exact-size allocation per append | 67.0 ns | 158 ns | ×0.42 | 66.5 ns | 164 ns | ×0.40 |
| Standard library string (`std::string` / `String`) | 32.1 ns | 69.5 ns | ×0.46 | 32.1 ns | 70.9 ns | ×0.45 |

The C++ borrowed case has no result because the benchmark checks that the text is in the
borrowed buffer and stops when GD has moved it to the heap.

## Compiled expressions

Benchmark sources: [Rust compile and evaluate benchmarks](../../benches/expression.rs#L14-L50) ·
[C++ compile and evaluate benchmarks](../../benches/cpp-reference/expression_benchmark.cpp#L51-L92)

Both harnesses preload `x = 10` and `y = 20`. Compilation includes parsing and owned
compiled-form construction. Evaluation starts from an already compiled formula and
returns an owned scalar; the Rust timing includes conversion from Rhai's dynamic
result into `Value`.

**M3 Max release**

| Formula | C++ compile | Rust compile | Rust/C++ compile | C++ evaluate | Rust evaluate | Rust/C++ evaluate |
|---|---:|---:|---:|---:|---:|---:|
| `x + y * 2` | 267 ns | 741 ns | ×0.36 | 144 ns | 94.9 ns | ×1.51 |
| `abs(x - y) + max(x, y)` | 423 ns | 1.40 µs | ×0.30 | 299 ns | 318 ns | ×0.94 |
| `x > y && x < 100` | 302 ns | 994 ns | ×0.30 | 180 ns | 80.9 ns | ×2.23 |

**Core Ultra P-core (CPU 0)**

| Formula | C++ compile | Rust compile | Rust/C++ compile | C++ evaluate | Rust evaluate | Rust/C++ evaluate |
|---|---:|---:|---:|---:|---:|---:|
| `x + y * 2` | 109 ns | 674 ns | ×0.16 | 72.1 ns | 151 ns | ×0.48 |
| `abs(x - y) + max(x, y)` | 161 ns | 1.21 µs | ×0.13 | 188 ns | 351 ns | ×0.54 |
| `x > y && x < 100` | 124 ns | 850 ns | ×0.15 | 105 ns | 125 ns | ×0.84 |

**Core Ultra E-core (CPU 4)**

| Formula | C++ compile | Rust compile | Rust/C++ compile | C++ evaluate | Rust evaluate | Rust/C++ evaluate |
|---|---:|---:|---:|---:|---:|---:|
| `x + y * 2` | 120 ns | 732 ns | ×0.16 | 83.6 ns | 142 ns | ×0.59 |
| `abs(x - y) + max(x, y)` | 174 ns | 1.36 µs | ×0.13 | 200 ns | 348 ns | ×0.57 |
| `x > y && x < 100` | 136 ns | 955 ns | ×0.14 | 111 ns | 114 ns | ×0.97 |

The C++ compiled form is a postfix token vector; Rust uses a Rhai AST. Parsing and
compilation are **O(source bytes)** for these straight-line formulas. Evaluation is
**O(executed tokens/AST operations)** plus variable and function lookup. Retained AST
and token-vector bytes have not yet been measured, so this table makes no memory-use
claim.

## Interchange formatting

Benchmark sources: [Rust table and argument formatting](../../benches/format.rs#L37-L77) ·
[C++ table formatting](../../benches/cpp-reference/table_column_buffer_benchmark.cpp#L551-L579) ·
[C++ argument formatting](../../benches/cpp-reference/arguments_benchmark.cpp#L125-L137)

The table fixture has 10,000 rows containing `u64`, one of 16 short strings, and
`i64`. CSV includes a header. The C++ JSON workload calls the name-keyed object
writer, which [emits alternating columns and omits the enclosing array](../port/cpp-gd-issues.md#tio-2-table-json-with-column-names-loses-columns-or-names);
it is not output-equivalent to the Rust writer's complete array of named objects, so
the JSON row compares the checked-in formatters rather than matched output. Both timed
regions begin with an already constructed table.

**M3 Max release**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| table JSON, 10,000 rows | 647 µs | 547 µs | ×1.18 |
| table CSV, 10,000 rows | 655 µs | 390 µs | ×1.68 |
| URI and JSON for 11 arguments | 1.64 µs | 0.886 µs | ×1.85 |

**Core Ultra P-core (CPU 0)**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| table JSON, 10,000 rows | 623 µs | 536 µs | ×1.16 |
| table CSV, 10,000 rows | 562 µs | 304 µs | ×1.85 |
| URI and JSON for 11 arguments | 1.03 µs | 565 ns | ×1.82 |

**Core Ultra E-core (CPU 4)**

| Workload | C++ | Rust | Rust/C++ |
|---|---:|---:|---:|
| table JSON, 10,000 rows | 560 µs | 472 µs | ×1.19 |
| table CSV, 10,000 rows | 516 µs | 333 µs | ×1.55 |
| URI and JSON for 11 arguments | 1.07 µs | 610 ns | ×1.76 |

The Rust table writers stream into one output buffer. JSON uses `serde_json` for
scalar escaping; CSV uses the `csv` state machine and stack-backed `itoa`/`ryu`
numeric text. The argument JSON workload additionally checks for duplicate names,
and both Rust argument formats reject unnamed entries rather than silently omitting
them. All three workloads are **O(values + output bytes)**.

## SQLite table materialization

Benchmark sources: [Rust `query`](../../benches/sqlite.rs#L41-L70) ·
[C++ `QueryTableSchema`](../../benches/cpp-reference/sqlite_benchmark.cpp#L109-L119)

The C++ fixture uses bundled SQLite 3.53.2. The Core Ultra Rust results use the same
version through `libsqlite3-sys` 0.38.2, as in the current lockfile; the M3 Max Rust
results used SQLite 3.51.3 from `libsqlite3-sys` 0.37. Both fixtures use the same
in-memory table with columns `id INTEGER`, `group_name TEXT`, and `value INTEGER`. Setup
and inserts occur outside the timed region. Timing includes statement preparation, row
stepping, SQLite storage- class validation, owned text copies, and materialization into
typed column vectors.

GD's SQLite record wrapper is not a valid comparison target because of its
[ownership, lifetime, deletion, and `BLOB` classification defects](../port/cpp-gd-issues.md#sqlite).
The Google Benchmark fixture therefore uses the SQLite C API and a small typed
structure-of-arrays adapter rather than modifying C++ product code. Rust measures
`query_table_with_schema`, including construction of its `Schema`, null metadata, and
`ahash` column-name index. The two adapters produce the same observable rows but do not
have identical metadata overhead.

Central estimates:

**M3 Max release**

| Rows | C++ | Rust | Rust/C++ |
|---:|---:|---:|---:|
| 100 | 12.6 µs | 13.0 µs | ×0.97 |
| 1,000 | 117 µs | 109 µs | ×1.07 |
| 10,000 | 1.174 ms | 1.074 ms | ×1.09 |

**Core Ultra P-core (CPU 0)**

| Rows | C++ | Rust | Rust/C++ |
|---:|---:|---:|---:|
| 100 | 8.12 µs | 9.69 µs | ×0.84 |
| 1,000 | 72.5 µs | 82.7 µs | ×0.88 |
| 10,000 | 715 µs | 808 µs | ×0.89 |

**Core Ultra E-core (CPU 4)**

| Rows | C++ | Rust | Rust/C++ |
|---:|---:|---:|---:|
| 100 | 9.68 µs | 11.5 µs | ×0.84 |
| 1,000 | 86.5 µs | 90.9 µs | ×0.95 |
| 10,000 | 834 µs | 887 µs | ×0.94 |

Both implementations are **O(rows + copied text bytes)** time and retain
**O(rows + copied text bytes)** result space. The C++ figures are medians from three
Google Benchmark repetitions; the Rust figures are Criterion mean point estimates.
No memory-use conclusion follows from these timings.

## Regression policy

Store raw benchmark output for investigations, but do not compare absolute timings
from different machines. Review confidence intervals, fixture equivalence, algorithmic
complexity, and allocation behavior. A benchmark change is actionable only when the
work performed and ownership boundary are the same.
