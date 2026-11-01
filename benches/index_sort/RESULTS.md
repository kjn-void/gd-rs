# Index sort results

The current GD checkout is `092802a`; current C++ harnesses use its native key
sort. The tables below retain the revisions recorded in their environment
sections and archived source bundles. They have not been relabeled as measurements
of the upgraded table code. See the [cache-flush review](CACHE_FLUSH_REVIEW.md) for
the upgrade checks and separate eviction diagnostics.

These are the results of the six cases and the three sort methods described in the
[README](README.md). The README covers the table formats, the sort algorithms, and how
to run the benchmarks.

The sources of the six-case tables are:

- **C++:** [`cpp/index_sort_benchmark.cpp`](cpp/index_sort_benchmark.cpp), with the
  `std::sort` row iterator in
  [`../cpp-reference/gd_table_row_iterator.h`](../cpp-reference/gd_table_row_iterator.h)
- **Rust, C#, and Kotlin:** the ports' six-case benchmarks at commit
  [`8754801`](https://github.com/kjn-void/gd-rs/tree/8754801/benches/index_sort):
  [`rust/benches/index_sort.rs`](https://github.com/kjn-void/gd-rs/blob/8754801/benches/index_sort/rust/benches/index_sort.rs)
  with [`rust/src/lib.rs`](https://github.com/kjn-void/gd-rs/blob/8754801/benches/index_sort/rust/src/lib.rs),
  [`csharp/`](https://github.com/kjn-void/gd-rs/tree/8754801/benches/index_sort/csharp), and
  [`kotlin/src/main/kotlin/indexsort/`](https://github.com/kjn-void/gd-rs/tree/8754801/benches/index_sort/kotlin/src/main/kotlin/indexsort).
  The ports no longer run these cases.

## Environment

The six-case results were measured on 2026-10-30 on an Apple M6 (12 cores:
2 Super, 4 Performance and 6 Efficiency; 32 GB, macOS 27.0). There was no CPU
pinning, and the load average stayed between 1.6 and 2.1. They were produced with:

```bash
benches/index_sort/run_all.sh fast <out-dir>
```

```bash
benches/index_sort/run_all.sh selection <out-dir>
```

| Port | Toolchain and settings | Value | ± |
|---|---|---|---|
| C++ | Apple clang 21.0.0 (clang-2100.3.34.2), CMake `Release` (`-O3 -DNDEBUG`), no `-march`, GD `a5b1e3e`, Google Benchmark 1.9.5 | mean of 5 repetitions | standard deviation |
| C++ GD selection sort, 10⁶ rows | as above | one timed iteration | – |
| Rust | rustc 1.99.1, `bench` profile, no `target-cpu`, Criterion 0.8 | point estimate | half the 95% confidence interval |
| C# | .NET 10.0.13 runtime, SDK 10.0.402, BenchmarkDotNet 0.15.8; default job at 1,000 rows; 3 warm-up and 10 measured iterations at 10⁶ rows | mean | half the 99.9% confidence interval |
| Kotlin | Kotlin 2.4.10, OpenJDK 25.0.4.1 (Microsoft build), JMH through kotlinx-benchmark 0.4.14; one fork; 5 warm-up and 5 measured iterations at 1,000 rows; 3 and 5 at 10⁶ rows | mean | half the 99.9% confidence interval |

Every value in the six-case tables includes clearing the target and appending the
source rows before sorting.

In the 1,000- and 10⁶-row tables, the Rust, C#, and Kotlin index sorts (cases 04 to
06) applied the sorted order in place by swapping rows along permutation cycles, as GD
does.

## 1,000 rows (µs)

| Case | C++ GD | C++ `std::sort` | Rust | C# | Kotlin |
|---|---:|---:|---:|---:|---:|
| 01 physical uint64 | 893 ± 3.3 | 51.7 ± 0.04 | 15.8 ± 0.01 | 34.1 ± 0.41 | 33.2 ± 2.6 |
| 02 physical string(8) | 1,209 ± 2.9 | 63.6 ± 0.73 | 17.4 ± 0.01 | 36.9 ± 0.65 | 39.0 ± 3.3 |
| 03 physical string(50) | 1,357 ± 3.5 | 65.9 ± 0.70 | 37.9 ± 0.05 | 68.0 ± 0.77 | 54.2 ± 5.4 |
| 04 index uint64 | 92.3 ± 0.07 | | 15.1 ± 0.01 | 18.9 ± 0.05 | 24.1 ± 0.21 |
| 05 index string(8) | 113 ± 0.05 | | 17.0 ± <0.01 | 21.6 ± 0.06 | 37.3 ± 0.30 |
| 06 index string(50) | 127 ± 0.24 | | 36.1 ± 0.05 | 51.8 ± 0.05 | 40.4 ± 1.0 |

## 1,000,000 rows (ms)

| Case | C++ GD | C++ `std::sort` | Rust | C# | Kotlin |
|---|---:|---:|---:|---:|---:|
| 01 physical uint64 | 918,153 | 114 ± 0.07 | 69.7 ± 0.08 | 91.6 ± 1.8 | 211 ± 2.1 |
| 02 physical string(8) | 1,314,520 | 140 ± 0.26 | 90.9 ± 0.09 | 108 ± 0.19 | 213 ± 0.64 |
| 03 physical string(50) | 1,450,633 | 165 ± 0.20 | 179 ± 0.14 | 247 ± 0.90 | 332 ± 1.6 |
| 04 index uint64 | 433 ± 0.56 | | 159 ± 0.68 | 166 ± 1.2 | 183 ± 1.2 |
| 05 index string(8) | 484 ± 0.85 | | 179 ± 0.15 | 189 ± 0.38 | 240 ± 2.3 |
| 06 index string(50) | 538 ± 0.68 | | 280 ± 0.28 | 355 ± 1.3 | 313 ± 2.0 |

GD's 10⁶-row selection sorts take 15 to 24 minutes each.

## Observations

- **The upstream speedup comes from the algorithm.** Replacing GD's selection sort
  with `std::sort` is faster than GD's own index sort, even though `std::sort` still
  moves whole rows: 1.8 to 1.9× at 1,000 rows and 3.3 to 3.8× at 10⁶ rows. GD's index
  sort compares through `cell_get_variant_view` on both rows for every comparison. The
  `std::sort` variant reads typed keys straight from the row bytes.
- **With the same algorithm, sorting an index does not win at 10⁶ rows.**
  - In Rust and C#, the physical quicksort is faster than the index quicksort for
    every key, by up to 2.3× on uint64.
  - In Kotlin, which swaps more arrays per row, the two sorts are close.
  - The likely cause is memory access. The physical sort's partition scans read rows
    in order. The index sort reads the key column through row numbers that become
    scattered as sorting proceeds, so many comparisons miss the cache.
- **At 1,000 rows the table fits in cache, and moving rows costs more.** There the
  index sort is faster than the physical sort:
  - up to 1.8× in C#, which swaps 7 arrays per row;
  - up to 1.4× in Kotlin, which swaps 16 arrays per row;
  - within 5% in Rust.
- **German strings help only when the prefix differs.**
  - C2's comparisons are decided by the inline prefix, so cases 02 and 05 stay close
    to the uint64 cases.
  - C7's prefix is the same in every row and never decides, so cases 03 and 06 follow
    the heap pointer and compare from byte 4 onward on every comparison.

## Swap versus gather, 10,000 rows (µs)

This comparison led the ports to replace the in-place swap with a gather. Cases 04 to
06 applied the index sort's permutation by swapping rows in place with the cycle walk.
Cases 07 to 09 ran the same quicksort over row numbers, then built a new table by
gathering each column in sorted order. Both variants are at commit `8754801`:
[`rust/src/lib.rs`](https://github.com/kjn-void/gd-rs/blob/8754801/benches/index_sort/rust/src/lib.rs) (`index_sort`, `index_gather_sort`),
[`csharp/Sorts.cs`](https://github.com/kjn-void/gd-rs/blob/8754801/benches/index_sort/csharp/Sorts.cs) and [`csharp/Table.cs`](https://github.com/kjn-void/gd-rs/blob/8754801/benches/index_sort/csharp/Table.cs)
(`IndexSort`, `IndexGatherSort`, `Gather`), and
[`kotlin/src/main/kotlin/indexsort/`](https://github.com/kjn-void/gd-rs/tree/8754801/benches/index_sort/kotlin/src/main/kotlin/indexsort)
(`indexSort`, `indexGatherSort`, `Table.gather`). There is no C++ counterpart; GD's
key sort below also gathers, but caches keys and runs on a table with every column
set.

It was measured on 2026-10-30 on the same M6 and toolchains as above, with a load
average between 1.0 and 2.0, using that commit's `run_all.sh gather`. Rust and Kotlin used the
1,000-row settings; C# used BenchmarkDotNet's default job. ± has the same meaning as in
the environment table.

| Key | Rust swap | Rust gather | C# swap | C# gather | Kotlin swap | Kotlin gather |
|---|---:|---:|---:|---:|---:|---:|
| C1 uint64 | 209 ± 0.4 | 138 ± 0.3 | 252 ± 0.9 | 211 ± 0.4 | 324 ± 7.0 | 169 ± 0.2 |
| C2 string(8) | 248 ± 0.2 | 180 ± 0.1 | 315 ± 1.4 | 258 ± 0.4 | 335 ± 6.4 | 189 ± 1.3 |
| C7 string(50) | 766 ± 0.5 | 725 ± 9.3 | 1,074 ± 4.1 | 980 ± 2.8 | 703 ± 32 | 495 ± 106 |

- **Gathering is faster in every port and for every key.** It saves 28 to 48% on
  C1 and C2. On C7 it saves 5% in Rust, 9% in C#, and about 30% in Kotlin, where the
  error margin is wide.
- **The saving is in applying the permutation; the sort itself is identical.** The
  cycle walk swaps every column at two scattered positions, reading and writing
  both. The gather reads each value once from a scattered position and writes it
  sequentially. Kotlin swaps 16 arrays per row, so it gains the most.
- **C7 is dominated by comparisons.** Each one follows the heap pointer past the
  shared prefix, so the faster apply step is a small share of the total.
- **Extra memory per row** (heap text is shared, never copied):

  | Port | Row | Swap | Gather |
  |---|---:|---:|---:|
  | Rust | 80 B | 8 B index | 24 B: index plus one column, as each old column is freed once moved |
  | C# | 96 B | 4 B index | 100 B: index plus a whole new table |
  | Kotlin | 75 B | 4 B index | 79 B: index plus a whole new table |

## Optimized ports and gd-rs order views, M6, 10,000 rows

Measured on **2026-10-31**, on `192.168.0.5` / Apple M6 (12 cores:
2 Super, 4 Performance and 6 Efficiency; 32 GB, macOS 27.0). All seven columns are
populated. The fixture, including C7's actual 45-byte text and shared 20-byte prefix,
is unchanged. gd-rs
uses the exact Rust-generated rows, German string storage for C2, and ordinary
`CompactString` storage for C7. The other ports retain their shared German C7 strings.

The GD C++ key cells implement [post 21315112](https://www.sweclockers.com/forum/post/21315112),
replacing the previous GD key implementation and figures. The current materializing
gd-rs workflow creates a view and then copies rows in its order.

Sources: [GD key helper](../cpp-reference/gd_table_key_sort.h),
[GD key verification](../cpp-reference/gd_table_key_sort_verify.cpp), [Rust harness](rust/benches/sort_methods.rs), [Rust key sort](rust/src/lib.rs),
[Rust reusable candidates](rust/src/reused.rs), [gd-rs fixture](rust/src/gd_order.rs),
[gd-rs ordering implementation](../../src/table/ordering.rs),
[C# harness/policy](csharp/SortMethods.cs), [C# workspace](csharp/SortWorkspace.cs),
[Kotlin harness](kotlin/src/main/kotlin/indexsort/Benchmarks.kt),
[Kotlin workspace/policy](kotlin/src/main/kotlin/indexsort/SortWorkspace.kt), and
[C++ control](cpp/sort_methods_benchmark.cpp) with its
[typed comparator](../cpp-reference/gd_table_row_iterator.h), and the standard-container
[SoA table/iterator](../cpp-reference/soa_table_row_iterator.h),
[cached-key materializer](../cpp-reference/soa_table_key_sort.h) and
[verifier](../cpp-reference/soa_table_row_iterator_verify.cpp).

Settings:

- Rust 1.99.1, Criterion 0.8.2, the independent benchmark crate's default optimized
  bench profile, no LTO or `target-cpu` override. gd-rs disables default features and
  enables only `german-strings`. Criterion uses 1 s warm-up, 3 s measurement and
  100 samples. Sorts are single-threaded; no Rayon workers or CPU pinning.
- C# 14 / .NET 10.0.13, SDK 10.0.402, BenchmarkDotNet 0.15.8, Release, 3 warm-ups,
  10 measured iterations targeting 250 ms, with memory diagnostics.
- Kotlin 2.4.10, Microsoft OpenJDK 25.0.4.1, JMH 1.21. Ablations use one fork,
  five 1 s warm-ups and five 1 s measurements. The final policy uses two forks,
  three warm-ups and five measurements. C1 and the final C2 control use three
  forks, five warm-ups and five measurements; C2 was also checked with ten
  warm-ups and ten measurements per fork.
- C++ Apple clang 21.0.0, CMake Release (`-O3 -DNDEBUG`), no `-march`, GD
  `a5b1e3e`, Google Benchmark 1.9.5. `std_sort` is the mean of five repetitions; the updated
  GD `key` and `soa_rows` figures each pool two independent five-repetition runs
  (ten samples). All use libc++ and C++20; SoA uses only standard containers.

Steam was stopped before measurement. Runs were sequential, with process/load
snapshots and no observed heavy unrelated CPU work. Base revision was `4cfac1f`
plus the working-tree changes; source diffs, hashes and snapshots are retained with
the reports in `target/index_sort/m6-optimized-20261031/`. `final/` contains the
gd-rs improvement and corrected C# key-cache measurements; `final/policy/` contains
the directly measured policy entry points and Kotlin confirmations. An initial
C# `Span.Sort` cache prototype is excluded from these tables; current cached sorts
use the same custom quicksort as their index baseline.

### Comparison (µs)

GD C++, the C++ `std::sort` index case, Rust, C# and Kotlin include append plus
physical materialization. **C++ SoA key/gather** builds the order from the existing
source and gathers directly into reused output columns and string buffers, without
an input append. **gd-rs view** only constructs a stable order over an existing table.
**gd-rs view + materialize** creates the view, then gathers a new table with
`source.copy_rows(order.positions())`, including copying ordinary long strings and
output destruction. It does not append an input copy first. View-only retains
indexes; materialization produces physically ordered rows.

Point estimates below; the SoA column also shows pooled sample standard deviation.
C++ reports mean CPU time; Criterion reports its fitted estimate; C#/Kotlin report
mean elapsed time. Ablations show the ports' confidence intervals.

| Column | Type | C++ GD key | C++ std::sort index | C++ SoA key/gather | Rust key | C# optimized | Kotlin optimized | gd-rs view | gd-rs view + materialize |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 | uint64 | 440.3 | 377.9 | 141.3 ± 0.3 | 116.6 | 145.4 | 153.7 | 69.9 | 235.3 |
| 1 | string(8) | 740.8 | 727.0 | 451.0 ± 13.7 | 173.2 | 183.0 | 289.5 ± 82.3† | 122.4 | 286.6 |
| 2 | double | 445.2 | 375.9 | 146.0 ± 1.8 | 127.2 | 149.5 | 150.3 | 83.5 | 245.5 |
| 3 | double, nullable | 446.0 | 376.9 | 146.0 ± 1.5 | 128.3 | 150.4 | 152.3 | 87.7 | 251.6 |
| 4 | int32, nullable | 440.6 | 366.0 | 153.3 ± 9.3 | 115.6 | 139.4 | 139.1 | 71.0 | 234.2 |
| 5 | uint32, nullable | 454.7 | 365.6 | 136.7 ± 1.5 | 115.3 | 138.4 | 138.5 | 71.5 | 237.7 |
| 6 | string(50) | 924.7 | 808.3 | 570.8 ± 11.3 | 430.0 | 928.3 | 455.3 | 420.0 | 587.5 |

† Kotlin C2 is **inconclusive across forks**. The final policy keeps the original
allocating index algorithm. Its repeated baseline was 229 ± 60 µs and policy was
290 ± 82 µs (99.9% intervals), despite tighter within-fork results in the initial
ablation. Longer warm-up did not remove this variability. Do not infer a C2
speedup or regression from the policy point estimate. Raw samples are preserved.

The measured policies are explicit code paths, not a table assembled from the
minimum sample of each variant:

- Rust retains the allocating `sort_unstable_by` key sort.
- C# caches numeric keys, and uses reusable index sorting for C2/C7.
- Kotlin reuses C1's index/destination, caches C3–C6 in primitive arrays, and keeps
  allocating index sorting for C2/C7. C1 uses the direct reuse entry point.

C# numeric time fell 26–33% from its allocating index baseline, and steady-state
allocation fell from about **1 MB/op to 0 B/op** for every column. Workspace
allocation is outside timing; retained workspace memory is the tradeoff. Kotlin's
C3–C6 numeric times fell 11–23%; the integer-key improvement was confirmed in two
forks (179 ± 0.3 µs baseline versus 137 ± 2.4 µs cached). No Kotlin long-string
reuse gain was established, so C7 keeps its baseline algorithm.

### C++ standard-container SoA key sort and gather

`soa_rows` uses the [typed const row iterator](../cpp-reference/soa_table_row_iterator.h)
and [`KeySortWorkspace<Column, Table>`](../cpp-reference/soa_table_key_sort.h) from the
[C++ harness](cpp/sort_methods_benchmark.cpp). The source has the same GD-generated
values in seven `std::vector`s, with ordinary `std::string` for C2/C7 and
`std::optional` for C4 to C6. Each timed operation caches numeric keys by value or
borrows string views, validates nullable keys once, runs `std::sort` over key/index
pairs, then gathers all seven columns directly from the unchanged source.

The key workspace and output retain capacity across iterations. Long-string text
is copied once into an independent output string whose buffer is reused after
initial sizing. There is no preliminary append or physical whole-row sort. Vector
and key reservation happen outside timing; key fill, validation, sorting and every
column assignment are timed. The returned order is unstable. Retained memory is
the tradeoff, and output allocation/destruction is not repeated each operation.

Only the SoA case was remeasured on 2026-10-31, in two independent five-repetition
processes on each host. The M6 pooled means are 137–153 µs for numeric keys, 451 µs
for C2 and 571 µs for C7. On M6 this is 2.1–2.6× faster on numeric keys than the
archived physical-row implementation. All other comparison cells retain their
previous measurements. The raw current runs, source archive/hashes, compiler flags,
command and load snapshots are in `target/index_sort/m6-optimized-20261031/soa_cpp/`;
the superseded reports remain under `soa_cpp_before_key_gather/`.

The [verifier](../cpp-reference/soa_table_row_iterator_verify.cpp) passes with both
Clang/libc++ and GCC/libstdc++, plus local ASan/UBSan. It covers row integrity,
source immutability, output-buffer reuse, nullable-key rejection/recovery, duplicate
keys, empty/short inputs, invalid/duplicate gather positions, and the iterator's
copy/move and move-only utilities.

```bash
cmake -S benches/index_sort/cpp -B target/index_sort/cpp -DCMAKE_BUILD_TYPE=Release
cmake --build target/index_sort/cpp -j
ctest --test-dir target/index_sort/cpp --output-on-failure
# Run twice with separate output files, then pool all ten repetitions.
INDEX_SORT_ROWS=10000 target/index_sort/cpp/sort_methods_benchmark --benchmark_filter='^soa_rows/' --benchmark_repetitions=5 --benchmark_report_aggregates_only=true --benchmark_out=<soa.json> --benchmark_out_format=json
```

### Updated GD key sort and materialization

The maintained [GD helper](../cpp-reference/gd_table_key_sort.h) follows
[post 21315112](https://www.sweclockers.com/forum/post/21315112): raw cached views,
once-selected numeric comparators, and one uninitialized overwrite buffer shared
by row and metadata gathers. The pinned submodule is unchanged. It lacks the posted
same-type overload, so the helper adapts its string fallback; all fixture strings
have equal lengths within each column. C7 stays the controlled `string(50)` fixture.

The new key cases were measured on the same M6 and flags on 2026-10-31. The table
uses the pooled mean of two five-repetition processes; legacy tables below use the
pooled sample standard deviation after replacing their old GD key cells. Other
legacy cells retain their original measurements. The latest GD key takes about
440–455 µs on numeric columns, 741 µs on C2, and 925 µs on C7.

The two gd-rs columns now have these exact meanings:

- `order_view`: create the stable borrowing order over the existing source.
- `view_materialize`: create that order, then call `source.copy_rows(order.positions())`
  to produce a fresh table whose rows are physically in the requested order. It
  includes allocation, ordinary C7 text copies, and destruction. There is no timed
  append before creating the view. Materialization was verified cell-by-cell for
  every column; repeated C1/C7 measurements agreed closely.

Raw new runs, the independent repeat, and environment/source hashes are in
`target/index_sort/m6-optimized-20261031/latest_gd/`. CTest and an AddressSanitizer
run of the maintained C++ verifier passed; the Rust benchmark release checks passed.
The verifier covers stability, ranges, whole-row and null/status metadata integrity,
empty/short inputs, and metadata larger than data rows.

```bash
cmake -S benches/index_sort/cpp -B target/index_sort/cpp -DCMAKE_BUILD_TYPE=Release
cmake --build target/index_sort/cpp -j
ctest --test-dir target/index_sort/cpp --output-on-failure
# Run twice; pool the two means/standard deviations, five repetitions per run.
INDEX_SORT_ROWS=10000 target/index_sort/cpp/sort_methods_benchmark --benchmark_filter='^key/' --benchmark_repetitions=5 --benchmark_report_aggregates_only=true --benchmark_out=<key.json> --benchmark_out_format=json
INDEX_SORT_ROWS=10000 cargo bench --manifest-path benches/index_sort/rust/Cargo.toml --bench sort_methods -- '^gd_rs/view_materialize/'
```

### General gd-rs improvement

`Table::row_order` resolves the physical column layout once, caches numeric keys by
value or borrows other key payloads, separates null positions, and stably sorts
cached keys. Comparisons no longer repeat storage dispatch or fallible cell access.
It applies to every supported storage family, with no assumptions about this
fixture's ranges, lengths, or prefixes. Stable ties, independent null placement,
NaN payload ordering and signed zeros are preserved. The returned position vector
may reuse the key allocation and retain spare capacity; temporary key storage is
an O(rows) memory tradeoff.

The baseline used the [pre-change public implementation at 4cfac1f](https://github.com/kjn-void/gd-rs/blob/4cfac1f/src/table.rs).
Both rounds use the same checked-in harness and data. A second complete view-only
run matched the improved estimates within 1% on every column.

Sources: [Rust row-order harness](rust/benches/sort_methods.rs) and
[ordering implementation](../../src/table/ordering.rs). There is no exact C++
counterpart to this borrowing-view comparison; the [C++ sort harness](cpp/sort_methods_benchmark.cpp)
materializes rows, as described above.

| Column | Before view | Improved view | Speedup |
|---|---:|---:|---:|
| 0 | 289.06 | 69.89 | 4.14× |
| 1 | 380.97 | 122.44 | 3.11× |
| 2 | 312.41 | 83.48 | 3.74× |
| 3 | 351.89 | 87.69 | 4.01× |
| 4 | 309.24 | 71.01 | 4.36× |
| 5 | 295.53 | 71.48 | 4.13× |
| 6 | 686.02 | 420.04 | 1.63× |

The general regression tests cover required/nullable columns across every storage
family, both directions and null placements, stable duplicate keys, empty/all-null
columns, NaN payloads and signed zero. Full `scripts/ci.sh`, the independent Rust
benchmark's release tests/Clippy, Rust 1.86 checks, C# verification and Kotlin tests
passed. No new unsafe code was added.

### Rust ablation (µs, 95% confidence intervals)

Sources: [Rust harness](rust/benches/sort_methods.rs), [key sort](rust/src/lib.rs)
and [reusable buffers](rust/src/reused.rs). The [C++ cases](cpp/sort_methods_benchmark.cpp)
use different storage/materialization; there is no exact C++ counterpart to all three ablations.

The allocating key sort wins on every column. Safe buffer reuse avoids allocation
but adds descriptor/default writes and retains scratch buffers; it was not promoted
to the Rust policy. The custom quicksort was replaced by `sort_unstable_by`.

| Column | key | reuse_index | reuse_key |
|---|---:|---:|---:|
| 0 | 116.60 ± 0.22 | 144.19 ± 0.09 | 134.23 ± 0.18 |
| 1 | 173.17 ± 0.12 | 182.27 ± 0.61 | 180.27 ± 0.31 |
| 2 | 127.20 ± 0.03 | 148.22 ± 0.12 | 139.11 ± 0.28 |
| 3 | 128.34 ± 0.03 | 179.63 ± 0.11 | 140.92 ± 0.15 |
| 4 | 115.57 ± 0.04 | 168.36 ± 0.10 | 135.27 ± 0.09 |
| 5 | 115.28 ± 0.06 | 167.24 ± 0.40 | 135.00 ± 0.07 |
| 6 | 430.03 ± 0.07 | 452.90 ± 0.11 | 452.78 ± 0.12 |

### C# ablation (µs, 99.9% confidence intervals)

Sources: [C# harness](csharp/SortMethods.cs) and [workspace](csharp/SortWorkspace.cs).
The related [Rust](rust/benches/sort_methods.rs) and [C++](cpp/sort_methods_benchmark.cpp)
benchmarks use different storage/allocation policies, rather than exact counterparts to each C# ablation.

| Column | index | reuse | validated | cached | optimized |
|---|---:|---:|---:|---:|---:|
| 0 | 196.70 ± 1.38 | 155.63 ± 0.45 | 156.12 ± 0.40 | 148.30 ± 0.51 | 145.37 ± 0.46 |
| 1 | 223.83 ± 0.99 | 183.13 ± 0.23 | 183.79 ± 1.23 | 185.50 ± 1.04 | 182.99 ± 0.63 |
| 2 | 204.85 ± 1.53 | 162.50 ± 0.85 | 161.80 ± 0.73 | 149.19 ± 0.44 | 149.49 ± 0.92 |
| 3 | 214.47 ± 1.88 | 174.32 ± 0.80 | 168.77 ± 0.51 | 150.94 ± 0.47 | 150.44 ± 1.47 |
| 4 | 205.05 ± 0.97 | 164.95 ± 0.62 | 155.85 ± 0.77 | 139.02 ± 0.45 | 139.35 ± 1.24 |
| 5 | 205.84 ± 1.54 | 165.49 ± 0.16 | 157.04 ± 0.33 | 139.04 ± 0.38 | 138.39 ± 0.96 |
| 6 | 974.04 ± 8.42 | 929.94 ± 13.33 | 921.92 ± 19.02 | 933.79 ± 27.22 | 928.29 ± 19.36 |

### Kotlin ablation (µs, 99.9% confidence intervals)

Sources: [Kotlin harness](kotlin/src/main/kotlin/indexsort/Benchmarks.kt) and
[workspace](kotlin/src/main/kotlin/indexsort/SortWorkspace.kt). The related
[Rust](rust/benches/sort_methods.rs) and [C++](cpp/sort_methods_benchmark.cpp)
benchmarks use different storage/allocation policies, rather than exact counterparts to each Kotlin ablation.

| Column | index | reuse | validated | cached | optimized |
|---|---:|---:|---:|---:|---:|
| 0 | 164.81 ± 3.09 | 154.96 ± 1.41 | 155.57 ± 4.90 | 157.41 ± 0.53 | 153.70 ± 1.58 |
| 1 | 195.35 ± 2.57 | 185.98 ± 2.43 | 181.31 ± 2.06 | 186.15 ± 1.60 | 289.50 ± 82.31 |
| 2 | 168.97 ± 4.02 | 160.22 ± 3.71 | 165.07 ± 41.76 | 149.76 ± 1.74 | 150.28 ± 2.87 |
| 3 | 192.51 ± 1.06 | 184.44 ± 1.89 | 165.20 ± 0.76 | 154.72 ± 3.06 | 152.34 ± 0.62 |
| 4 | 179.82 ± 1.36 | 172.00 ± 1.14 | 153.40 ± 1.23 | 139.45 ± 0.43 | 139.10 ± 2.36 |
| 5 | 178.90 ± 2.46 | 172.92 ± 1.75 | 166.67 ± 93.42 | 140.04 ± 2.56 | 138.50 ± 0.73 |
| 6 | 469.01 ± 120.65 | 466.93 ± 24.95 | 475.33 ± 90.45 | 478.49 ± 169.08 | 455.26 ± 4.68 |

The first four Kotlin columns are the initial single-fork ablation. The optimized
column uses the multi-fork confirmations described above; notably C2's broader
uncertainty captures the cross-fork variability missed by its single-fork interval.
C7's policy retains the allocating index path; differences across runs are not an
algorithm change or evidence that reuse wins.

### Reproduction

From the repository root on an idle M6:

```bash
INDEX_SORT_ROWS=10000 benches/index_sort/run_all.sh ports <out-dir>
python3 benches/index_sort/summarize.py <out-dir>
```

The table's additional confirmations ran sequentially after the main ablation:

```bash
# General gd-rs improvement and an independent full view-only repeat.
INDEX_SORT_ROWS=10000 cargo bench --manifest-path benches/index_sort/rust/Cargo.toml --bench sort_methods -- '^gd_rs/'
INDEX_SORT_ROWS=10000 cargo bench --manifest-path benches/index_sort/rust/Cargo.toml --bench sort_methods -- '^gd_rs/order_view/'
# C++ control, after the normal CMake Release build.
INDEX_SORT_ROWS=10000 target/index_sort/cpp/sort_methods_benchmark --benchmark_filter='^std_sort/' --benchmark_repetitions=5 --benchmark_report_aggregates_only=true
# Directly measured C# policy (Release build).
INDEX_SORT_ROWS=10000 dotnet benches/index_sort/csharp/bin/Release/net10.0/IndexSort.dll --filter '*optimized*' --warmupCount 3 --iterationCount 10 --iterationTime 250 --memory --exporters json
# Directly measured Kotlin policy (after ./gradlew test mainBenchmarkJar).
INDEX_SORT_ROWS=10000 java -jar benches/index_sort/kotlin/build/benchmarks/main/jars/index-sort-bench-main-jmh-JMH.jar 'indexsort.SortMethods.index' -p variant=optimized -f 2 -wi 3 -i 5 -w 1s -r 1s
# C1 direct reuse follow-up and C2 baseline control.
INDEX_SORT_ROWS=10000 java -jar benches/index_sort/kotlin/build/benchmarks/main/jars/index-sort-bench-main-jmh-JMH.jar 'indexsort.SortMethods.index' -p column=0,1 -p variant=optimized -f 3 -wi 5 -i 5 -w 1s -r 1s
INDEX_SORT_ROWS=10000 java -jar benches/index_sort/kotlin/build/benchmarks/main/jars/index-sort-bench-main-jmh-JMH.jar 'indexsort.SortMethods.index' -p column=1 -p variant=index,optimized -f 3 -wi 5 -i 5 -w 1s -r 1s
```

## Rock / Orange Pi 5 Plus, 10,000 rows (µs)

Measured on **2026-10-31** on `172.30.30.2` (`rock`), an Orange Pi 5 Plus / RK3588
with 16 GB RAM, four Cortex-A76 cores up to 2.4 GHz and four Cortex-A55 cores up to
1.8 GHz. The OS is Ubuntu 26.04.1, running Linux `7.0.0-31-generic-64k` with 64 KiB
pages. Sorts are single-threaded, without CPU affinity; Linux's `ondemand` governor
is unchanged. This uses the same 10,000-row fixture shape and fixed policies as the
M6 comparison, including both gd-rs workflows. All nullable columns are populated.

Sources: [C++ harness](cpp/sort_methods_benchmark.cpp),
[updated GD key sort](../cpp-reference/gd_table_key_sort.h),
[C++ SoA iterator](../cpp-reference/soa_table_row_iterator.h) and
[key materializer](../cpp-reference/soa_table_key_sort.h),
[Rust harness](rust/benches/sort_methods.rs) and [key sort](rust/src/lib.rs),
[gd-rs fixture](rust/src/gd_order.rs) and [ordering](../../src/table/ordering.rs),
[C# policy](csharp/SortMethods.cs) and [workspace](csharp/SortWorkspace.cs),
[Kotlin harness](kotlin/src/main/kotlin/indexsort/Benchmarks.kt) and
[policy/workspace](kotlin/src/main/kotlin/indexsort/SortWorkspace.kt).

Settings:

- GCC 15.2.0 / libstdc++, CMake 4.2.3, C++20 Release (`-O3 -DNDEBUG`), no architecture
  override, Google Benchmark 1.9.5. Every C++ cell pools two independent processes
  with five repetitions each; values use mean CPU time.
- Rust 1.99.1 and Criterion 0.8.2, default optimized bench profile, no LTO or
  `target-cpu` override. The recorded Cargo fingerprint has empty `rustflags`.
  gd-rs disables default features and enables `german-strings`. Criterion requests
  1 s warm-up, 3 s measurement and 100 samples, extending collection when necessary.
- .NET 10.0.13 / SDK 10.0.402, BenchmarkDotNet 0.15.8, Release, 3 warm-ups and 10
  measured iterations targeting 250 ms, with memory diagnostics.
- Microsoft OpenJDK 25.0.4.1, Kotlin 2.4.10 through the project's Gradle 9.8.2 wrapper,
  JMH 1.21, three forks, five 1 s warm-ups and five 1 s measurements per fork.
  The Java and .NET versions match the M6; the system apt Kotlin/Gradle are unused.

GD C++, the C++ `std::sort` index case, Rust, C# and Kotlin include appending the
source and producing physically ordered rows. **C++ SoA key/gather** sorts cached
keys from the existing source and gathers directly into retained output columns
and string buffers, without an input append. **gd-rs view** creates only a stable
order over the existing source;
**gd-rs view + materialize** creates the view and copies rows into a new table,
including ordinary long-string text copies and output destruction, without first
appending an input copy. C++ SoA uses ordinary `std::string` in both string columns;
Rust/C#/Kotlin retain their shared German strings, and gd-rs uses German C2 and
ordinary C7 strings. These are comparisons of the specified storage and algorithms.

The SoA column shows mean ± pooled sample standard deviation. Kotlin shows mean ±
99.9% confidence interval; its fork means and all other uncertainty estimates are
retained in the raw reports. Other cells are point estimates.

| Column | Type | C++ GD key | C++ std::sort index | C++ SoA key/gather | Rust key | C# optimized | Kotlin optimized | gd-rs view | gd-rs view + materialize |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 | uint64 | 2683.7 | 2699.0 | 1182.0 ± 34.4 | 751.6 | 1286.3 | 1281.4 ± 33.5 | 300.9 | 1624.4 |
| 1 | string(8) | 4082.4 | 3856.5 | 2282.4 ± 18.0 | 981.6 | 1536.2 | 2250.1 ± 42.9 | 570.9 | 1901.8 |
| 2 | double | 2790.6 | 2739.8 | 1235.7 ± 21.5 | 830.6 | 1331.5 | 1166.8 ± 46.4 | 396.1 | 1721.6 |
| 3 | double, nullable | 2807.5 | 2749.7 | 1262.4 ± 32.6 | 810.1 | 1337.4 | 1135.9 ± 41.8 | 410.8 | 1784.2 |
| 4 | int32, nullable | 2714.9 | 2604.2 | 1120.2 ± 36.7 | 735.3 | 1139.1 | 1081.5 ± 45.6 | 293.4 | 1648.1 |
| 5 | uint32, nullable | 2692.0 | 2613.4 | 1119.6 ± 27.9 | 760.9 | 1160.5 | 1065.7 ± 26.5 | 314.4 | 1624.4 |
| 6 | string(50) | 4368.9 | 4048.1 | 2650.2 ± 47.4 | 2633.7 | 4505.2 | 3637.7 ± 77.1 | 2103.5 | 3455.6 |

The C++ SoA case was remeasured separately in two five-repetition processes after
changing it to cached-key sorting and direct reusable materialization. Numeric
means are now 1120–1262 µs, C2 is 2282 µs and C7 is 2650 µs. Numeric cases are
2.9–3.1× faster than the archived physical-row implementation. Only this column
changed. Raw new runs and source/command/load evidence are in
`target/index_sort/rock-comparison-20261031/soa_cpp/`; the original C++ reports retain
the superseded SoA case alongside the unchanged GD key and `std::sort` index cells.

The C++ source and output still own ordinary strings, so text is copied into output
buffers. Rust's shared German strings share text and its current policy allocates
key/output storage per operation; the C++ workspace retains storage. These are
explicit storage and allocation choices in addition to their library sort routines.

All four languages' verification passed before timing. The cached-key/gather and
iterator checks pass with GCC/libstdc++, Clang/libc++ and local ASan/UBSan. The OS
upgrade and apt installation completed before the published run; the earlier
overlapping run is excluded. The original run's sampled thermal zones ranged from
52.7 to 63.8°C. The separate
SoA rerun has its own temperature/frequency snapshots; neither published run shows
heavy unrelated CPU work.
The base is `index-sort` at `4cfac1f`, with the recorded working-tree changes and GD
`a5b1e3e`; the submodule is unchanged.

Reproduce from the repository root, using the matched user-local toolchains on Rock:

```bash
export DOTNET_ROOT="$HOME/.local/share/index-sort-toolchains/dotnet"
export JAVA_HOME="$HOME/.local/share/index-sort-toolchains/jdk-25.0.4.1"
export PATH="$DOTNET_ROOT:$JAVA_HOME/bin:$HOME/.cargo/bin:$PATH"
INDEX_SORT_ROWS=10000 benches/index_sort/run_comparison.sh <new-output-dir>
```

The [comparison runner](run_comparison.sh) builds and verifies before measuring each
harness sequentially. Raw output, the exact command, toolchains, source hashes,
Cargo fingerprint, source archive and load/temperature/frequency snapshots are in
`target/index_sort/rock-comparison-20261031/`; [summarize.py](summarize.py) reproduces
the table's inputs. No Pi 5 timing results are included.

## Zen / Ryzen 9 3900X, 10,000 rows (µs)

Measured on **2026-10-31** on `192.168.50.143` (`zen`), an AMD Ryzen 9 3900X
with 12 physical cores, 24 logical CPUs and approximately 38 GiB usable RAM.
The OS is Ubuntu 26.04.1, running Linux `7.0.0-38-generic` with 4 KiB pages.
CPU boost is enabled. Sorts are single-threaded without CPU affinity; the recorded
Linux `schedutil` governor is unchanged. The fixture shape, seven populated columns and
per-language policies match the M6/Rock comparisons above.

Sources: [C++ harness](cpp/sort_methods_benchmark.cpp),
[GD key sort](../cpp-reference/gd_table_key_sort.h),
[C++ SoA row iterator](../cpp-reference/soa_table_row_iterator.h) and
[key/gather workspace](../cpp-reference/soa_table_key_sort.h),
[Rust harness](rust/benches/sort_methods.rs) and [key sort](rust/src/lib.rs),
[gd-rs fixture](rust/src/gd_order.rs) and [ordering](../../src/table/ordering.rs),
[C# policy](csharp/SortMethods.cs) and [workspace](csharp/SortWorkspace.cs),
[Kotlin harness](kotlin/src/main/kotlin/indexsort/Benchmarks.kt) and
[policy/workspace](kotlin/src/main/kotlin/indexsort/SortWorkspace.kt).

Settings:

- GCC 15.2.0 / libstdc++, CMake 4.2.3, C++20 Release (`-O3 -DNDEBUG`), no architecture
  override, Google Benchmark 1.9.5. Every C++ cell pools two independent processes
  with five repetitions each (ten samples).
- Rust 1.99.1 and Criterion 0.8.2, default optimized bench profile, no LTO or
  `target-cpu` override. The saved Cargo fingerprint has empty `rustflags`.
  gd-rs disables default features and enables `german-strings`. Criterion requests
  1 s warm-up, 3 s measurement and 100 samples, extending collection when necessary.
- .NET 10.0.13 / SDK 10.0.402, BenchmarkDotNet 0.15.8, Release, 3 warm-ups and 10
  measured iterations targeting 250 ms, with memory diagnostics.
- Microsoft OpenJDK 25.0.4.1, Kotlin 2.4.10 through the Gradle 9.8.2 wrapper, JMH 1.21,
  three forks, five 1 s warm-ups and five 1 s measurements per fork. Java, .NET and
  Rust versions match the earlier hosts; user-local installations select them for
  this run.

GD C++, the C++ `std::sort` index case, Rust, C# and Kotlin include an input append
and produce physically ordered rows. **C++ SoA key/gather** caches keys from the
existing source and gathers directly into retained output columns and ordinary
`std::string` buffers, without an input append. **gd-rs view** constructs only the
stable row order; **gd-rs view + materialize** creates that order and a fresh table,
including ordinary long-string copies and output destruction, without appending an
input copy. Rust/C#/Kotlin use shared German strings; gd-rs uses German C2 and
ordinary C7 strings. Storage and allocation policies remain explicit parts of the
comparison.

C++ reports mean CPU time, Criterion its fitted estimate, and C#/Kotlin mean elapsed
time. The SoA column includes pooled sample standard deviation; Kotlin includes its
99.9% confidence interval. Full uncertainty and per-fork data are in the raw reports.

| Column | Type | C++ GD key | C++ std::sort index | C++ SoA key/gather | Rust key | C# optimized | Kotlin optimized | gd-rs view | gd-rs view + materialize |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 0 | uint64 | 1179.1 | 1107.8 | 545.6 ± 28.6 | 360.4 | 549.1 | 586.7 ± 12.6 | 223.7 | 655.1 |
| 1 | string(8) | 1945.4 | 1899.7 | 1252.9 ± 32.3 | 602.5 | 754.9 | 768.7 ± 27.5 | 357.6 | 776.0 |
| 2 | double | 1262.7 | 1216.0 | 622.0 ± 24.4 | 417.5 | 688.6 | 539.7 ± 10.8 | 257.3 | 705.8 |
| 3 | double, nullable | 1244.5 | 1216.2 | 615.6 ± 28.0 | 414.6 | 702.0 | 581.6 ± 22.5 | 253.9 | 687.9 |
| 4 | int32, nullable | 1191.9 | 1041.9 | 503.9 ± 27.6 | 347.6 | 505.1 | 538.2 ± 11.3 | 184.6 | 622.7 |
| 5 | uint32, nullable | 1128.4 | 1036.3 | 496.6 ± 23.1 | 344.6 | 489.4 | 539.1 ± 8.2 | 181.0 | 612.2 |
| 6 | string(50) | 1866.3 | 1784.8 | 1253.0 ± 26.9 | 1263.8 | 2122.4 | 2280.1 ± 32.5 | 1147.7 | 1543.5 |

All four languages' verification passed before timing. The source checkout is
clean `index-sort` at `cf55e03`, with GD pinned to `a5b1e3e`; the submodule is
unchanged. Runs were sequential. Desktop services, Steam and browser processes
remained open at low CPU utilization; no heavy unrelated CPU work was observed.
The sampled AMD `k10temp` Tctl temperature ranged from 55.0 to 70.8°C.

Reproduce from the repository root with the matched user-local toolchains:

```bash
export DOTNET_ROOT="$HOME/.local/share/index-sort-toolchains/dotnet"
export JAVA_HOME="$HOME/.local/share/index-sort-toolchains/jdk-25.0.4.1"
export RUSTUP_TOOLCHAIN=1.99.1
export PATH="$DOTNET_ROOT:$JAVA_HOME/bin:$HOME/.cargo/bin:$PATH"
INDEX_SORT_ROWS=10000 INDEX_SORT_BUILD_JOBS=6 benches/index_sort/run_comparison.sh <new-output-dir>
```

The [runner](run_comparison.sh) builds and verifies first, then measures each
implementation sequentially. Raw reports, environment/compiler flags, the exact
command, source hashes/archive, Cargo fingerprint, load/frequency snapshots and AMD
temperature samples are in `target/index_sort/zen-comparison-20261031/`.
[The summarizer](summarize.py) reproduces the table inputs. M6 and Rock results are
unchanged.

## Cache temperature on Linux x86-64 and ARM64, 10,000 rows

Measured on **2026-10-31**, following [forum post 21315519](https://www.sweclockers.com/forum/post/21315519).
This experiment measures **GD key sorting alone**. Clearing/appending the target
and any eviction or cache maintenance happen before the timer. Its values are
therefore separate from the append-plus-sort tables above.

Sources: [C++ experiment](cpp/cache_temperature_benchmark.cpp),
[range-flush helper](../cpp-reference/cache_flush.h) (x86 only now: the ARM64
`DC CIVAC` variant measured below was removed after this run),
[GD key-sort adapter](../cpp-reference/gd_table_key_sort.h),
[runner](run_cache_temperature.sh) and
[summarizer](summarize_cache_temperature.py). Timing, preparation and the original
flusher use unmodified upstream [gd_benchmark.h](https://github.com/codemopper/gd/blob/ba919afb0aa3dd20c90aab0c605177ff7c858a19/source/gd_benchmark.h)
and [gd_benchmark.cpp](https://github.com/codemopper/gd/blob/ba919afb0aa3dd20c90aab0c605177ff7c858a19/source/gd_benchmark.cpp),
fetched at `ba919afb0aa3dd20c90aab0c605177ff7c858a19` with checked SHA-256 hashes.
The table library remains pinned to GD `a5b1e3e`; the maintained adapter supplies
the previously tested stable key sort. There is no Rust counterpart in this experiment.

All three hosts use GCC 15.2.0/libstdc++, CMake 4.2.3, an optimized Release build
(`-O3 -DNDEBUG`), no `-march` override or LTO. The upstream benchmark header requires
C++23 for `<print>`; the pinned GD library is built as C++20. Each run uses one
worker pinned to **logical CPU 4**, a Cortex-A76 on Rock and Firestorm core on M1.
The Ryzen governor is `schedutil`; the ARM hosts use `ondemand`. Governors and
frequency policies were unchanged.

| Host | CPU and caches relevant to the selected core | RAM | Kernel / page size | Processes × samples per case |
|---|---|---|---|---|
| 192.168.50.143, zen | Ryzen 9 3900X, 12C/24T; 32 KiB L1D, 512 KiB L2, 16 MiB local L3 (64 MiB total), boost enabled | 38 GiB usable | 7.0.0-38-generic / 4 KiB | 3 × 100 |
| 192.168.50.200, rock | Orange Pi 5 Plus/RK3588, 4×A76 + 4×A55; selected A76 up to 2.4 GHz, 64 KiB L1D, 512 KiB L2, 3 MiB L3 | 15 GiB usable | 7.0.0-31-generic-64k / 64 KiB | 6 × 100 |
| 192.168.50.100, m1 | Apple M1, 4×Firestorm + 4×Icestorm; selected Firestorm up to 2.988 GHz, 128 KiB L1D, 12 MiB cluster L2 | 14 GiB usable | 7.0.0-1002-asahi-arm / 16 KiB | 3 × 100 |

Each case has three warmups before its measured samples. Mode order rotates
between independent processes and columns. Rock was repeated to check greater
variation; both three-process batches are pooled. Sort sample coefficients of
variation, including between-process differences, are 0.7–2.9% on Ryzen,
2.4–7.5% on Rock and 0.5–2.7% on M1. Raw reports retain sample standard deviations
and each process's statistics; the tables below round pooled means to whole µs.

The fixture is the same seven populated columns, 10,000 rows and seeded generator
as the existing C++ comparison: 104 row bytes plus 8 metadata bytes per row. C7
uses inline `string(50)` with 45-byte values, including the common 20-byte prefix,
rather than the forum example's reference-string storage. Stable whole-row and
metadata comparisons against an independently sorted row index passed for every
column/mode/process. The standalone GD key-sort verifier and strict warnings
checks of the experiment also passed on all three hosts.

The three modes have different scope:

- **Warm:** prepare the target by appending the source, then sort immediately.
- **Upstream walk:** after preparation, `all_s()` writes one byte per 64 bytes of
  a separate buffer, for two passes over twice the reported L3 capacity. This
  already works on ARM64; it does not use x86 instructions. Ryzen reports a 16 MiB
  local L3, giving a 32 MiB eviction buffer. On both ARM hosts glibc's cache-size
  queries return no size, so the upstream 32 MiB L3 fallback gives a **64 MiB**
  buffer. The fallback is larger than the actual caches, and also adds different
  memory traffic and frequency effects than address-based maintenance.
- **Range attempt:** after preparation, flush only the target's row and metadata
  regions. The added helper uses x86 `CLFLUSH` + `MFENCE`, or ARM64 `DC CIVAC` per
  intersecting line + `DSB ISH`. It reads a conservative ARM line size from
  `CTR_EL0`; a child process first checks that the OS permits the instructions.

The original upstream range function is a no-op on ARM64. The additional helper's
instructions execute successfully on both ARM machines, but **execution alone does
not establish eviction**. A separate randomized dependent pointer traversal of
512 positions, 128 bytes apart, measures reload latency after each preparation.
The traversal is warmed before each sample and then traversed once under the timer.
The entries below are mean ns per dependent load, including amortized timer cost.

| Host | Warm | Upstream walk | Original upstream range | Added range helper |
|---|---:|---:|---:|---:|
| Ryzen 9 3900X / 192.168.50.143 | 2.67 | 90.60 | 49.43 | 40.75 |
| Cortex-A76 / 192.168.50.200 | 2.04 | 84.51 | 2.15 | 72.18 |
| Apple M1 / 192.168.50.100 | 1.38 | 34.36 | 1.43 | 1.38 |

The added range helper increases latency by about 15× on Ryzen and 35× on A76.
On this M1 it leaves latency at its warm level, while the upstream eviction walk
increases it about 25×. The M1 result repeats in all three processes; a separate
100-sample control using `DSB SY`/`ISB`, including dirty-line writes, also remains
at approximately 1.41 ns/load. The M1 range column below is an **ineffective flush
attempt**, not a cold result. No privileged register or kernel changes were made.

[ARM defines DC CIVAC](https://support.arm.com/documentation/ddi0601/2026-09/AArch64-Instructions/DC-CIVAC--Data-or-unified-Cache-line-Clean-and-Invalidate-by-VA-to-PoC?lang=en)
as maintenance to the Point of Coherency, with EL0 access subject to system controls.
Even an effective cache eviction is an initial condition: sorting subsequently
refills caches, and these tests do not establish that every access reaches DRAM.
The global eviction walk also disturbs allocations and other cached state that the
range attempt leaves warm. These modes cannot be treated as equivalent ways of
making only the input cold.

### Ryzen 9 3900X / 192.168.50.143: sort only, µs

| Key | Warm | Upstream walk | Range attempt |
|---|---:|---:|---:|
| uint64 | 612 | 716 | 647 |
| string(8) | 1390 | 1476 | 1418 |
| double | 704 | 809 | 744 |
| double, nullable | 704 | 804 | 743 |
| int32, nullable | 606 | 704 | 641 |
| uint32, nullable | 600 | 706 | 640 |
| string(50) | 1299 | 1391 | 1332 |

### Cortex-A76 / 192.168.50.200: sort only, µs

| Key | Warm | Upstream walk | Range attempt |
|---|---:|---:|---:|
| uint64 | 1438 | 1877 | 1676 |
| string(8) | 2857 | 3091 | 2971 |
| double | 1532 | 1955 | 1759 |
| double, nullable | 1536 | 1966 | 1758 |
| int32, nullable | 1430 | 1867 | 1653 |
| uint32, nullable | 1437 | 1862 | 1710 |
| string(50) | 3096 | 3363 | 3230 |

### Apple M1 / 192.168.50.100: sort only, µs

| Key | Warm | Upstream walk | Range attempt (ineffective) |
|---|---:|---:|---:|
| uint64 | 603 | 661 | 600 |
| string(8) | 1137 | 1201 | 1136 |
| double | 714 | 777 | 714 |
| double, nullable | 712 | 775 | 711 |
| int32, nullable | 576 | 640 | 577 |
| uint32, nullable | 578 | 639 | 578 |
| string(50) | 1215 | 1280 | 1215 |

For uint64 the upstream walk adds 17% on Ryzen, 31% on A76 and 10% on M1.
The string columns show smaller relative changes. This is the measured effect
of these particular preparations, rather than a universal cache-miss penalty.

The final Ryzen batch writes output under `~/.cache` to avoid desktop indexing
of newly created reports; the first two batches are archived separately and not
pooled into its table. Desktop services/Steam/browser remained open at low CPU
utilization; the pre-run Ryzen interval was 99.8% idle. Rock's load snapshots include
Node-RED and short-lived login services. Recorded Ryzen Tctl spans 48.6–70.6°C;
Rock's SoC thermal zones span 49.9–58.2°C across both batches. M1's available hwmon
sensors span 27.2–33.5°C; these are not identified as CPU junction sensors.

Reproduce with the commands in the [README](README.md#warm-versus-cold-data-on-linux-and-macos).
The source base is `cf55e03` plus this cache experiment; the submodule was not
modified. Isolated source archives/manifests, upstream snapshots, compiler flags,
raw per-process statistics, verification/build logs and load/thermal/frequency
snapshots are retained locally at:

- `target/index_sort/cache-temperature-zen-20261031/`;
- `target/index_sort/cache-temperature-rock-20261031/`;
- `target/index_sort/cache-temperature-m1-20261031/`.

Remote builds remain in `~/gd-cache-test-20261031/` on each host. Final Ryzen raw
reports are under `~/.cache/gd-rs-bench/cache-temperature-20261031/`; ARM reports are
under the build directory's `results/` (and `results-repeat/` for Rock). Runner
arguments were `build <output> 4 100 3` for each batch. Results are pooled by
[summarize_cache_temperature.py](summarize_cache_temperature.py), including
between-process variance. The existing append-plus-sort comparison tables are
unchanged.

## Warm/cold C++ and Rust workflows on four targets, 10,000 rows

Measured on **2026-10-31**. This extends the sort-only experiment to the three C++
workflows, standalone Rust, and both gd-rs variants on all four requested hosts.
The measurements are elapsed time per operation, with **preparation and eviction
outside timing**. They are separate from the earlier append-plus-sort comparison.
Each table entry below is **warm → cold, rounded to whole µs**, without spread.

Sources: [C++ harness](cpp/cache_workflows_benchmark.cpp),
[C++ fixture](../cpp-reference/index_sort_cache_fixture.h),
[GD key sort](../cpp-reference/gd_table_key_sort.h),
[GD typed comparator](../cpp-reference/gd_table_row_iterator.h),
[C++ SoA iterator](../cpp-reference/soa_table_row_iterator.h) and
[key/gather workspace](../cpp-reference/soa_table_key_sort.h),
[Rust harness and eviction](rust/src/bin/cache_workflows.rs),
[standalone Rust key sort](rust/src/lib.rs),
[gd-rs fixture](rust/src/gd_order.rs) and [ordering](../../src/table/ordering.rs),
[scheduling launcher](cpp/cache_workflow_launcher.cpp),
[runner](run_cache_workflows.sh) and [summarizer](summarize_cache_workflows.py).

These runs predate the detected eviction size: since then both languages use
GD's `all_s()` size (64 MiB where no L3 is found, twice the L3 elsewhere).

The common cold preparation uses a **64 MiB buffer on every host**, with two
read/modify/write passes and a 64-byte stride. C++ uses upstream GD's flusher with
its size explicitly overridden; Rust uses a safe byte walk through opaque
`black_box` mutable references. Inspection of Rust's optimized ARM64 assembly
confirms byte loads/stores and the 64-byte stride. Each language independently
checks the effect using a dependent traversal of 512 positions, 128 bytes apart.
The buffer is allocated and touched before sampling.

Warm preparation explicitly touches every input column and external string
payload. SoA also touches its retained destination. Cold preparation starts the
same way and then runs the eviction walk. The source plus destination for ordinary
owning C++ strings can exceed smaller caches; touching both does not promise that
the whole working set remains resident. The eviction walk also disturbs allocator
and other cached state. Here **cold means after this eviction protocol**, not a
claim that every table access reaches DRAM or that the entire cache hierarchy has
been invalidated. The new comparison uses no privileged cache instructions.

| Timed case | Work performed inside the timer |
|---|---|
| C++ GD key | Cache keys, stable-sort them, gather prepared GD row/metadata storage in place; temporary allocations and destruction included |
| C++ std::sort index | Sort row numbers through a typed comparator, materialize a new GD table and replace the prepared input; allocation/destruction included |
| C++ SoA key/gather | Cache/sort typed keys and gather into retained output columns and ordinary std::string buffers; source is unchanged |
| Rust key | The standalone Vec/SharedString implementation's unstable key sort and full-column gather; prepared target values move into newly allocated output vectors |
| gd-rs view | Create and destroy a stable borrowing row order over the existing source |
| gd-rs view + materialize | Create the order, copy rows into a fresh table, and destroy the output and order |

GD and the standalone Rust target are cleared/appended before timing. The gd-rs
source is not appended. C++ SoA starts directly from its source. Ordinary owning
strings are used in C++ SoA; standalone Rust uses shared German strings for both
string columns. gd-rs uses German C2 and ordinary C7 strings. GD's strings are
inline. C7 has 45-byte values with a common 20-byte prefix. Every key is populated;
nullable columns are all non-null. C++ and Rust use their existing distinct seeded
RNGs with the same distributions; C++'s fixture can also differ between standard
libraries. These cases retain their different storage and materialization contracts.

All hosts use Rust **1.99.1**, the independent benchmark crate's default optimized
release profile, no LTO or target-cpu override, and empty RUSTFLAGS. gd-rs disables
default features and enables `german-strings`. C++ is Release `-O3 -DNDEBUG`, with
C++23 for the harness/upstream `<print>` header, C++20 for the GD library, no LTO or
architecture override. GD stays pinned to `a5b1e3e`; upstream benchmark files are
hash-pinned at `ba919afb0aa3dd20c90aab0c605177ff7c858a19`. On macOS only two unused
reporting-helper calls receive an explicit uint64_t conversion for the pinned GD
API; timing/flushing code is unchanged.

| Host | Hardware / OS | C++ toolchain | Scheduling |
|---|---|---|---|
| M6, 172.30.30.4 through M1 | Apple M6, 2 Super + 4 Performance + 6 Efficiency, 32 GB; macOS 27.0.1, Darwin 27.0.0, 16 KiB pages | Apple clang 21.0.0 / libc++, CMake 4.4.5 | One worker, user-interactive QoS requested and verified in both workloads; no CPU affinity |
| Zen, 192.168.50.143 | Ryzen 9 3900X, 12C/24T, 38 GiB usable; Linux 7.0.0-38-generic, 4 KiB pages | GCC 15.2.0 / libstdc++, CMake 4.2.3 | CPU 4, one worker, schedutil, boost enabled |
| Rock, 192.168.50.200 | Orange Pi 5 Plus/RK3588, 4×A76 + 4×A55, 15 GiB usable; Linux 7.0.0-31-generic-64k, 64 KiB pages | GCC 15.2.0 / libstdc++, CMake 4.2.3 | CPU 4 (A76, up to 2.4 GHz), one worker, ondemand |
| M1, 192.168.50.100 | Apple M1, 4×Firestorm + 4×Icestorm, 14 GiB usable; Linux 7.0.0-1002-asahi-arm, 16 KiB pages | GCC 15.2.0 / libstdc++, CMake 4.2.3 | CPU 4 (Firestorm, up to 2.988 GHz), one worker, ondemand |

Each case has three warmups. Independent processes rotate case/mode order, and
which language runs first alternates between processes. Main results pool three
processes with 100 measured samples per case (300 samples). M6 C++ was repeated
with **1,000 samples per process** (3,000 samples per case) after shorter batches
showed large variation. Its tables use only that longer foreground-QoS batch;
M6 Rust uses the 300-sample foreground-QoS batch. Earlier M6 batches are archived
separately. The animated M6 wallpaper was temporarily paused during timing and
resumed afterward.

Stable whole-row/metadata checks for C++, full-row permutation checks for standalone
Rust, and independent stable row-order/full-materialization checks for gd-rs all
passed. All four hosts also passed the standalone C++ key-sort verifier, strict
C++ warnings checks and all five independent Rust benchmark-library tests before
timing. Rust's new Darwin scheduling FFI is limited to documented scalar-only
QoS calls; return status and the actual requested class are checked before timing.

Dependent-load sanity check, mean ns per load including amortized timer cost:

| Host | C++ warm | C++ cold | Rust warm | Rust cold |
|---|---:|---:|---:|---:|
| M6 — 172.30.30.4 via 192.168.50.100 | 1.06 | 23.94 | 0.84 | 22.12 |
| Ryzen 9 3900X — 192.168.50.143 | 3.01 | 90.46 | 2.98 | 91.64 |
| Cortex-A76 — 192.168.50.200 | 2.09 | 73.42 | 1.94 | 82.06 |
| Apple M1 — 192.168.50.100 | 1.38 | 34.21 | 1.38 | 44.26 |

All eight probes show increased latency after eviction. The separate address-flush
experiment remains useful as a control: M1 accepts DC CIVAC without a measurable
eviction in that test, while macOS on M6 rejects it with SIGILL. The workflow
tables use the eviction walk for their cold preparation.

### M6 — 172.30.30.4 via 192.168.50.100

| Key | C++ GD key | C++ std::sort index | C++ SoA key/gather | Rust key | gd-rs view | gd-rs view + materialize |
|---|---:|---:|---:|---:|---:|---:|
| uint64 | 180 → 187 | 104 → 121 | 162 → 209 | 86 → 103 | 71 → 73 | 233 → 294 |
| string(8) | 488 → 498 | 475 → 460 | 453 → 517 | 142 → 157 | 124 → 124 | 286 → 347 |
| double | 179 → 189 | 104 → 120 | 155 → 218 | 96 → 112 | 84 → 84 | 245 → 304 |
| double, nullable | 190 → 197 | 107 → 121 | 155 → 210 | 97 → 111 | 88 → 87 | 248 → 303 |
| int32, nullable | 187 → 188 | 95 → 111 | 145 → 201 | 84 → 101 | 71 → 71 | 232 → 289 |
| uint32, nullable | 179 → 198 | 95 → 116 | 145 → 205 | 84 → 101 | 72 → 71 | 232 → 291 |
| string(50) | 617 → 621 | 561 → 607 | 594 → 601 | 403 → 413 | 421 → 424 | 584 → 597 |

### Ryzen 9 3900X — 192.168.50.143

| Key | C++ GD key | C++ std::sort index | C++ SoA key/gather | Rust key | gd-rs view | gd-rs view + materialize |
|---|---:|---:|---:|---:|---:|---:|
| uint64 | 624 → 727 | 583 → 722 | 580 → 1071 | 273 → 425 | 250 → 275 | 825 → 1446 |
| string(8) | 1400 → 1490 | 1355 → 1417 | 1301 → 1717 | 465 → 599 | 357 → 349 | 735 → 1297 |
| double | 709 → 815 | 678 → 804 | 697 → 1228 | 329 → 475 | 262 → 276 | 675 → 1242 |
| double, nullable | 704 → 812 | 676 → 808 | 676 → 1200 | 331 → 468 | 274 → 280 | 672 → 1242 |
| int32, nullable | 609 → 712 | 539 → 672 | 576 → 1098 | 247 → 404 | 201 → 218 | 596 → 1173 |
| uint32, nullable | 601 → 710 | 533 → 682 | 531 → 1023 | 238 → 396 | 183 → 194 | 585 → 1161 |
| string(50) | 1314 → 1406 | 1244 → 1306 | 1358 → 1605 | 1084 → 1200 | 1115 → 1165 | 1533 → 1659 |

### Cortex-A76 — 192.168.50.200

| Key | C++ GD key | C++ std::sort index | C++ SoA key/gather | Rust key | gd-rs view | gd-rs view + materialize |
|---|---:|---:|---:|---:|---:|---:|
| uint64 | 1344 → 1774 | 1275 → 1503 | 1526 → 2137 | 491 → 786 | 332 → 361 | 1502 → 2385 |
| string(8) | 2721 → 2948 | 2487 → 2732 | 2563 → 3012 | 726 → 979 | 583 → 621 | 1907 → 2577 |
| double | 1405 → 1809 | 1334 → 1557 | 1497 → 2164 | 562 → 856 | 416 → 445 | 1594 → 2462 |
| double, nullable | 1463 → 1779 | 1372 → 1627 | 1562 → 2197 | 552 → 859 | 459 → 485 | 1700 → 2557 |
| int32, nullable | 1310 → 1718 | 1186 → 1435 | 1430 → 2090 | 477 → 806 | 337 → 354 | 1671 → 2393 |
| uint32, nullable | 1331 → 1682 | 1191 → 1415 | 1421 → 2059 | 472 → 783 | 322 → 343 | 1491 → 2388 |
| string(50) | 2986 → 3260 | 2686 → 2882 | 2821 → 3188 | 2284 → 2631 | 2085 → 2202 | 3215 → 3533 |

### Apple M1 — 192.168.50.100

| Key | C++ GD key | C++ std::sort index | C++ SoA key/gather | Rust key | gd-rs view | gd-rs view + materialize |
|---|---:|---:|---:|---:|---:|---:|
| uint64 | 611 → 659 | 620 → 655 | 533 → 679 | 151 → 203 | 148 → 157 | 501 → 664 |
| string(8) | 1134 → 1210 | 1195 → 1218 | 1080 → 1209 | 328 → 382 | 268 → 280 | 626 → 777 |
| double | 712 → 768 | 675 → 689 | 596 → 746 | 178 → 231 | 202 → 207 | 556 → 709 |
| double, nullable | 710 → 781 | 667 → 695 | 603 → 750 | 181 → 231 | 198 → 205 | 555 → 706 |
| int32, nullable | 580 → 626 | 534 → 550 | 459 → 608 | 148 → 204 | 138 → 144 | 499 → 657 |
| uint32, nullable | 578 → 632 | 517 → 549 | 448 → 601 | 147 → 203 | 140 → 145 | 503 → 659 |
| string(50) | 1210 → 1271 | 1242 → 1264 | 1157 → 1223 | 977 → 1036 | 977 → 1012 | 1340 → 1414 |

The raw summaries retain every process's mean and sample standard deviation.
Pooled variation includes within-process samples and between-process differences.
The largest per-case pooled coefficients of variation are:

- M6 — 172.30.30.4 via 192.168.50.100: 20.9% (`cpp_std_index/5/cold`).
- Ryzen 9 3900X — 192.168.50.143: 25.5% (`gd_rs_view/0/cold`).
- Cortex-A76 — 192.168.50.200: 22.0% (`gd_rs_materialize/4/warm`).
- Apple M1 — 192.168.50.100: 5.9% (`gd_rs_view/2/warm`).

Close warm/cold differences are inconclusive, especially in the variable M6 C++
allocating cases. The raw data should accompany any ranking of those entries.
The view-only case consistently does less work than full materialization; its
small cold penalty cannot be carried over to a materializing workflow.

Builds and tests completed before timing on each host. Rock cooled after its build;
its sampled SoC sensors during timing span 54.5–62.8°C. Ryzen Tctl spans 56.9–70.1°C.
M1's exposed hwmon sensors span 27.2–34.9°C (not identified as CPU junction sensors).
M6's recorded pmset reports contain no thermal/performance warning; no CPU-junction
temperature was available. Desktop services remained running at low load on Linux;
M6's wallpaper was restored after each batch.

Reproduce using [the workflow commands](README.md#all-c-and-rust-workflows) and
[runner](run_cache_workflows.sh), with `CACHE_ONLY_LANGUAGE=cpp` and arguments
`4 1000 3` for the final M6 C++ repeat. The source base is `cf55e03` plus the cache
harnesses; the M6 overlay adds its platform-only QoS request. All timed Linux code
is identical to the earlier snapshot's active Linux code. The GD submodule was
not modified. Source archives/overlays, manifests, Cargo fingerprints, build/test
logs, commands, compiler flags, scheduling, raw process statistics and load/thermal
observations are retained at:

- `target/index_sort/cache-workflows-m6-20261031/`;
- `target/index_sort/cache-workflows-zen-20261031/`;
- `target/index_sort/cache-workflows-rock-20261031/`;
- `target/index_sort/cache-workflows-m1-20261031/`.

Remote files are under `~/.cache/gd-rs-bench/cache-workflows-20261031/` on each host;
M6 uses `results-qos/` and `results-cpp-long/`, Linux uses `results/`. Rust was built
with `cargo build --release --locked --bin cache_workflows`, CARGO_BUILD_JOBS=4 and
an isolated CARGO_TARGET_DIR. The earlier comparison tables are unchanged.

## Three sort methods in four languages, 10,000 rows (µs)

GD's three sort methods, the C++ `std::sort` index sort that is not upstream, and each
port's sort, for every column of the 10,000-row table with every column set. The historical port sources are frozen at `4cfac1f`; the current optimized results
are above. Sources for this measurement are
[`cpp/sort_methods_benchmark.cpp`](cpp/sort_methods_benchmark.cpp),
[`rust/benches/sort_methods.rs`](https://github.com/kjn-void/gd-rs/blob/4cfac1f/benches/index_sort/rust/benches/sort_methods.rs) with the sort in
[`rust/src/lib.rs`](https://github.com/kjn-void/gd-rs/blob/4cfac1f/benches/index_sort/rust/src/lib.rs), [`csharp/SortMethods.cs`](https://github.com/kjn-void/gd-rs/blob/4cfac1f/benches/index_sort/csharp/SortMethods.cs)
with the sort in [`csharp/Sorts.cs`](https://github.com/kjn-void/gd-rs/blob/4cfac1f/benches/index_sort/csharp/Sorts.cs), and
[`kotlin/src/main/kotlin/indexsort/Benchmarks.kt`](https://github.com/kjn-void/gd-rs/blob/4cfac1f/benches/index_sort/kotlin/src/main/kotlin/indexsort/Benchmarks.kt)
with the sort in [`Sorts.kt`](https://github.com/kjn-void/gd-rs/blob/4cfac1f/benches/index_sort/kotlin/src/main/kotlin/indexsort/Sorts.kt).

It was measured on 2026-10-30 on the same M6 and toolchains as above, with a load
average between 0.8 and 1.7, using `run_all.sh methods`. C++ ran 5 repetitions; Rust
and Kotlin used the 1,000-row settings; C# used BenchmarkDotNet's default job. ± has
the same meaning as in the environment table.

| Column | Type | C++ GD physical | C++ GD index | C++ GD key | C++ `std::sort` index | Rust key | C# index | Kotlin index |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 0 | uint64 | 82,321 ± 720 | 1,128 ± 0.58 | 440.3 ± 0.9 | 379 ± 0.73 | 134 ± 0.12 | 198 ± 0.37 | 161 ± 0.47 |
| 1 | string(8) | 110,481 ± 4.3 | 1,399 ± 10 | 740.8 ± 6.1 | 763 ± 35 | 176 ± 0.06 | 229 ± 0.46 | 188 ± 0.26 |
| 2 | double | 82,927 ± 42 | 1,290 ± 2.0 | 445.2 ± 3.4 | 373 ± 0.48 | 140 ± 0.06 | 206 ± 0.33 | 166 ± 0.57 |
| 3 | double | 82,895 ± 340 | 1,288 ± 3.3 | 446.0 ± 3.0 | 375 ± 1.7 | 143 ± 0.15 | 218 ± 0.22 | 188 ± 0.39 |
| 4 | int32 | 88,613 ± 91 | 1,248 ± 2.0 | 440.6 ± 2.5 | 366 ± 2.6 | 131 ± 0.07 | 210 ± 0.30 | 176 ± 0.29 |
| 5 | uint32 | 88,545 ± 59 | 1,263 ± 1.0 | 454.7 ± 11.6 | 365 ± 0.26 | 128 ± 0.06 | 208 ± 0.47 | 179 ± 1.4 |
| 6 | string(50) | 127,048 ± 190 | 1,676 ± 1.9 | 924.7 ± 3.0 | 811 ± 5.4 | 630 ± 1.8 | 960 ± 2.9 | 509 ± 160 |

This measurement kept the sort with the lowest total over the seven columns in an earlier
run, on the same M6 the same afternoon, in which every port had a physical, an index,
and a key sort. The totals below are from that run, in µs. That code is at commit
[`906a410`](https://github.com/kjn-void/gd-rs/tree/906a410/benches/index_sort). All
three sorts produced the same row order, and all but the physical sort built a new
table.

| Port | Physical total | Index total | Key total | Kept |
|---|---:|---:|---:|---|
| Rust | 1,941 | 1,618 | 1,492 | key |
| C# | 4,118 | 2,400 | 2,441 | index |
| Kotlin | 3,405 | 1,523 | 1,579 | index |

- **The physical quicksort loses in every port.** It swaps all seven columns at each
  step.
- **Rust's key sort wins** because its (key, row) pairs hold numbers by value and
  strings by reference, 16 bytes each. Comparisons read the pair instead of following
  a row number into the column.
- **C# and Kotlin have no cheap string reference.** The C# pairs copy a 24-byte
  German string; Kotlin copies the whole German string column and swaps its four
  arrays. Their key sorts win on numbers by up to 16% (C#) and 20% (Kotlin), but lose
  on string(8) by 60% and 39%, so the index sort has the lower total.
- **GD key figures have been replaced by the latest implementation.** These cells
  are measured on 2026-10-31, while the other cells in this historical comparison
  remain from 2026-10-30. Use the current comparison above for the optimized ports
  and the two current gd-rs workflows. The new GD source is the maintained
  [key helper](../cpp-reference/gd_table_key_sort.h); no old key values are retained.

## Three sort methods, 10,000 rows (µs)

This reproduces the follow-up benchmark in
[forum post 21314807](https://www.sweclockers.com/forum/post/21314807), described in the
[README](README.md#three-sort-methods). The sources are
[`cpp/sort_methods_benchmark.cpp`](cpp/sort_methods_benchmark.cpp) and the updated
[key helper](../cpp-reference/gd_table_key_sort.h). This block records the C++ fixture and forum figures; the cross-language comparison
is above.

Physical/index figures were measured on 2026-10-30 on the same M6 and C++ toolchain,
with a load average below 1.1, and show means of five repetitions ± standard deviation.
M6 key figures replace the old results with the pooled mean ± standard deviation of
ten repetitions on 2026-10-31. Physical/index Dell columns are from the original post. The key column is replaced
by the latest [post 21315112](https://www.sweclockers.com/forum/post/21315112); that
post does not identify the machine or report C2 and labels C7 `rstring(50)`. Missing
C2 is marked —. These forum key values are not a controlled hardware/fixture match
to the M6 results. M6 key values are the new pooled 2026-10-31 measurements.

| Column | Type | M6 physical | M6 index | M6 key | Dell physical | Dell index | Latest forum key |
|---|---|---:|---:|---:|---:|---:|---:|
| 0 | uint64 | 80,835 ± 40 | 1,106 ± 1.6 | 440.3 ± 0.9 | 157,747 | 2,882 | 924 |
| 1 | string(8) | 110,235 ± 60 | 1,357 ± 0.9 | 740.8 ± 6.1 | 173,485 | 2,587 | — |
| 2 | double | 81,329 ± 7.3 | 1,293 ± 0.6 | 445.2 ± 3.4 | 126,247 | 2,217 | 937 |
| 3 | double | 81,350 ± 33 | 1,279 ± 9.1 | 446.0 ± 3.0 | 121,365 | 2,253 | 981 |
| 4 | int32 | 88,499 ± 21 | 1,235 ± 0.4 | 440.6 ± 2.5 | 124,804 | 2,406 | 923 |
| 5 | uint32 | 88,536 ± 27 | 1,245 ± 0.6 | 454.7 ± 11.6 | 113,424 | 2,188 | 1,140 |
| 6 | string(50) | 124,299 ± 118 | 1,700 ± 0.7 | 924.7 ± 3.0 | 213,917 | 2,537 | 1,665 |

- **The updated key sort beats the recorded M6 index sort on every column**, taking
  about 45–66% less time. The M6 key cells replace the previous algorithm's values.
- **Selection sort remains much slower:** approximately 134–201× the updated M6 key
  sort on this fixture.
- The newest forum key figures are reproduced as reported, including 1,140 µs for
  uint32 and the unreported short-string case. No speed ratio is inferred across
  its unspecified hardware and changed C7 label.
