# Large-table performance

This companion to [Benchmark methodology and results](performance.md) collects
fixtures whose row counts, memory footprint, or run time make them easier to
understand separately from the smaller API microbenchmarks.

## Ten-million-row mixed-numeric sheet

Benchmark sources: [Rust `mixed_numeric_statistics`](../../benches/table.rs#L853-L935) ·
[Rust nightly `std::simd` maximum](../../benches/table_nightly_simd.rs#L1-L188) ·
[C++ mixed-numeric benchmarks](../../benches/cpp-reference/table_column_buffer_benchmark.cpp#L405-L483)

This fixture models a large spreadsheet with 10,000,000 rows and six fixed columns:
`u8`, `f64`, `u16`, `u64`, `f32`, and `i32`, in that order. Construction allocates the
complete table and inserts every row. Validation calculates average, minimum, maximum,
and median for every column. The timed statistics are average, maximum, and median;
minimum is validated but not timed separately. For the even row count, median is the
mean of the two central values, matching spreadsheet `MEDIAN` behavior.

Rows use the deterministic permutation `p = (row × 48271) mod 10000000`, so median
selection does not receive pre-sorted input. The six values are `p mod 251`,
`p × 0.5 - 2500000`, `p mod 65521`, `p × 1000`, `p - 5000000` as `f32`, and
`p - 5000000` as `i32`. Both implementations validate these results outside the
timed loop:

| Field | Average | Minimum | Maximum | Median |
|---|---:|---:|---:|---:|
| `u8` | 124.999272 | 0 | 250 | 125 |
| `f64` | -0.25 | -2500000 | 2499999.5 | -0.25 |
| `u16` | 32709.5755948 | 0 | 65520 | 32679 |
| `u64` | 4999999500 | 0 | 9999999000 | 4999999500 |
| `f32` | -0.5 | -5000000 | 4999999 | -0.5 |
| `i32` | -0.5 | -5000000 | 4999999 | -0.5 |

The M3 Max results were measured on 2026-07-17 with `gd-rs` commit
`e312813db841a4debc63b19b05d0d1031be566fe` and GD commit
`3d1e112b0806845854e863f9fd8288a2f79ba378`. The Core Ultra results were measured on
2026-12-26 with `gd-rs` commit `07ad6940041e3e360b93a5a06fab3771afb248cb` and GD commit
`99f5ec6f608f9ccda93f07b1ea1a583e25ba20c9` ([raw
data](measurements/core-ultra-225h-2026-12-26.json)). The configurations match
[performance.md](performance.md), including its note on P-core throttling: an unpinned
M3 Max release run and two Core Ultra runs using the same portable binaries pinned to
CPU 0 (Lion Cove P-core) or CPU 4 (Skymont E-core). No `-march=native`,
`target-cpu=native`, sanitizers, or unchecked Rust paths are included.

The M3 Max used Apple Clang 21.0.0 and rustc 1.97.0. The Core Ultra used GCC
13.3.0 and rustc 1.101.0. The explicit-SIMD runs used rustc 1.99.0-nightly
(`da80ed070`, 2026-07-14) on the M3 Max and rustc 1.103.0-nightly (`6f5af70d5`,
2026-12-25) with `gd-rs` commit `e54b3d0` on the Core Ultra.

The C++ benchmark and GD core use the optimized portable release preset with `-O3`
and `-DNDEBUG`, matching GD's release configuration. Rust uses the safe table API in
Cargo's ordinary optimized release profile.

The optimized C++ and Rust runs are reproduced with:

```sh
cd benches/cpp-reference
cmake --preset release
cmake --build --preset release
../../target/cpp-reference/release/gd_cpp_reference_benchmarks \
  --benchmark_filter=MixedNumeric \
  --benchmark_min_time=1s \
  --benchmark_repetitions=3 \
  --benchmark_report_aggregates_only=true

cd ../..
cargo bench --bench table -- MixedNumeric

# Core Ultra: rerun the two benchmark invocations above with `taskset -c 0`
# for the P-core or `taskset -c 4` for the E-core.
```

The nightly maximum is reproduced separately; `std::simd` remains an unstable
standard-library API and is not part of the crate's Rust 1.86 compatibility surface:

```sh
# M3 Max
CARGO_TARGET_DIR=target/nightly-simd-release \
  RUSTFLAGS='--cfg nightly_simd' \
  cargo +nightly bench --bench table_nightly_simd

# Core Ultra 5 225H, Skymont CPU 4, portable ISA policy
taskset -c 4 env \
  CARGO_TARGET_DIR=target/nightly-simd-release \
  RUSTFLAGS='--cfg nightly_simd' \
  cargo +nightly bench --bench table_nightly_simd
```

Central estimates:

**M3 Max release**

| Build 10,000,000 rows | C++ | Rust |
| --- | ---: | ---: |
| complete table | 315 ms | 212 ms |

**Core Ultra P-core (CPU 0)**

| Build 10,000,000 rows | C++ | Rust |
| --- | ---: | ---: |
| complete table | 305 ms | 405 ms |

**Core Ultra E-core (CPU 4)**

| Build 10,000,000 rows | C++ | Rust |
| --- | ---: | ---: |
| complete table | 350 ms | 418 ms |

Every bulk operation below scans exactly one column over all 10,000,000 rows; no timing
combines multiple columns or aggregates several operations. C++ values are medians of
three optimized repetitions. Rust values are Criterion means from ten
flat samples. The three Rust paths are `Column::iter` (shown as `iter`),
`Column::for_each_value` (shown as `for_each_value`), and `Column::as_slice::<T>` (shown
as `&[T]`). `iter` repeats storage dispatch for every cell. `for_each_value` selects
storage and nullability once, then presents each value to its callback as `ValueRef`.
The ratio headers state their formulas directly; values above ×1.00 favor the
denominator.

#### Average

**M3 Max release**

| Field | C++ | Rust `iter` | Rust `for_each_value` | Rust `&[T]` | `iter / for_each_value` | `for_each_value / &[T]` | `C++ / for_each_value` | `C++ / &[T]` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `u8` | 8.100 ms | 13.354 ms | 0.179 ms | 0.178 ms | ×74.65 | ×1.00 | ×45.28 | ×45.41 |
| `f64` | 8.130 ms | 13.372 ms | 6.943 ms | 6.996 ms | ×1.93 | ×0.99 | ×1.17 | ×1.16 |
| `u16` | 8.050 ms | 13.367 ms | 0.703 ms | 0.705 ms | ×19.00 | ×1.00 | ×11.44 | ×11.42 |
| `u64` | 8.110 ms | 13.387 ms | 0.969 ms | 0.991 ms | ×13.82 | ×0.98 | ×8.37 | ×8.18 |
| `f32` | 10.800 ms | 13.360 ms | 7.079 ms | 7.008 ms | ×1.89 | ×1.01 | ×1.53 | ×1.54 |
| `i32` | 8.120 ms | 16.065 ms | 0.703 ms | 0.714 ms | ×22.86 | ×0.99 | ×11.55 | ×11.38 |

**Core Ultra P-core (CPU 0)**

| Field | C++ | Rust `iter` | Rust `for_each_value` | Rust `&[T]` | `iter / for_each_value` | `for_each_value / &[T]` | `C++ / for_each_value` | `C++ / &[T]` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `u8` | 14.117 ms | 8.847 ms | 1.072 ms | 1.070 ms | ×8.26 | ×1.00 | ×13.17 | ×13.19 |
| `f64` | 40.957 ms | 21.778 ms | 4.714 ms | 4.769 ms | ×4.62 | ×0.99 | ×8.69 | ×8.59 |
| `u16` | 14.114 ms | 9.317 ms | 1.897 ms | 1.567 ms | ×4.91 | ×1.21 | ×7.44 | ×9.00 |
| `u64` | 14.160 ms | 11.042 ms | 2.896 ms | 2.902 ms | ×3.81 | ×1.00 | ×4.89 | ×4.88 |
| `f32` | 40.137 ms | 21.350 ms | 5.276 ms | 5.285 ms | ×4.05 | ×1.00 | ×7.61 | ×7.59 |
| `i32` | 13.548 ms | 10.059 ms | 1.726 ms | 1.639 ms | ×5.83 | ×1.05 | ×7.85 | ×8.27 |

**Core Ultra E-core (CPU 4)**

| Field | C++ | Rust `iter` | Rust `for_each_value` | Rust `&[T]` | `iter / for_each_value` | `for_each_value / &[T]` | `C++ / for_each_value` | `C++ / &[T]` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `u8` | 12.127 ms | 12.498 ms | 1.189 ms | 1.188 ms | ×10.51 | ×1.00 | ×10.20 | ×10.21 |
| `f64` | 28.263 ms | 24.316 ms | 4.715 ms | 4.712 ms | ×5.16 | ×1.00 | ×5.99 | ×6.00 |
| `u16` | 12.168 ms | 12.538 ms | 1.982 ms | 2.032 ms | ×6.33 | ×0.98 | ×6.14 | ×5.99 |
| `u64` | 11.965 ms | 11.748 ms | 2.561 ms | 2.529 ms | ×4.59 | ×1.01 | ×4.67 | ×4.73 |
| `f32` | 28.229 ms | 23.448 ms | 4.740 ms | 4.742 ms | ×4.95 | ×1.00 | ×5.96 | ×5.95 |
| `i32` | 12.009 ms | 12.525 ms | 2.309 ms | 2.396 ms | ×5.42 | ×0.96 | ×5.20 | ×5.01 |

#### Maximum

**M3 Max release**

| Field | C++ | Rust `iter` | Rust `for_each_value` | Rust `&[T]` | `iter / for_each_value` | `for_each_value / &[T]` | `C++ / for_each_value` | `C++ / &[T]` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `u8` | 8.110 ms | 13.359 ms | 0.096 ms | 0.096 ms | ×139.05 | ×1.00 | ×84.42 | ×84.30 |
| `f64` | 8.040 ms | 13.379 ms | 5.377 ms | 5.347 ms | ×2.49 | ×1.01 | ×1.50 | ×1.50 |
| `u16` | 8.090 ms | 13.354 ms | 0.203 ms | 0.209 ms | ×65.64 | ×0.97 | ×39.76 | ×38.75 |
| `u64` | 8.080 ms | 13.367 ms | 1.417 ms | 1.410 ms | ×9.43 | ×1.01 | ×5.70 | ×5.73 |
| `f32` | 8.050 ms | 13.398 ms | 5.357 ms | 5.334 ms | ×2.50 | ×1.00 | ×1.50 | ×1.51 |
| `i32` | 8.090 ms | 13.424 ms | 0.448 ms | 0.442 ms | ×29.96 | ×1.01 | ×18.06 | ×18.30 |

**M3 Max nightly `std::simd`**

| Field | C++ | Rust stable `&[T]` | Rust nightly `std::simd` | `stable / std::simd` | `C++ / std::simd` |
|---|---:|---:|---:|---:|---:|
| `u8` | 8.110 ms | 0.096 ms | 0.096 ms | ×1.00 | ×84.21 |
| `f64` | 8.040 ms | 5.347 ms | 1.445 ms | ×3.70 | ×5.56 |
| `u16` | 8.090 ms | 0.209 ms | 0.202 ms | ×1.03 | ×40.07 |
| `u64` | 8.080 ms | 1.410 ms | 1.439 ms | ×0.98 | ×5.61 |
| `f32` | 8.050 ms | 5.334 ms | 0.724 ms | ×7.36 | ×11.11 |
| `i32` | 8.090 ms | 0.442 ms | 0.451 ms | ×0.98 | ×17.95 |

The nightly path explicitly loads 128-bit `Simd` values and uses four independent
vector accumulators, allowing the M3 to overlap reductions instead of serializing every
vector maximum through one dependency chain. This makes the finite `f64` maximum
×3.70 faster than the stable typed-slice loop and the finite `f32` maximum ×7.36
faster. The integer stable loops are already as fast or slightly faster, so explicit
SIMD is not a blanket improvement. The fixture contains no NaNs; adopting this as a
table API would require an explicit floating-point NaN and signed-zero policy rather
than assuming scalar and `simd_max` edge semantics are interchangeable.

**Core Ultra P-core (CPU 0)**

| Field | C++ | Rust `iter` | Rust `for_each_value` | Rust `&[T]` | `iter / for_each_value` | `for_each_value / &[T]` | `C++ / for_each_value` | `C++ / &[T]` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `u8` | 14.108 ms | 10.159 ms | 0.215 ms | 0.215 ms | ×47.15 | ×1.00 | ×65.48 | ×65.66 |
| `f64` | 31.250 ms | 25.025 ms | 8.790 ms | 8.789 ms | ×2.85 | ×1.00 | ×3.56 | ×3.56 |
| `u16` | 14.135 ms | 10.090 ms | 1.049 ms | 1.081 ms | ×9.62 | ×0.97 | ×13.47 | ×13.07 |
| `u64` | 14.118 ms | 12.304 ms | 3.219 ms | 3.203 ms | ×3.82 | ×1.00 | ×4.39 | ×4.41 |
| `f32` | 31.873 ms | 23.187 ms | 8.512 ms | 8.525 ms | ×2.72 | ×1.00 | ×3.74 | ×3.74 |
| `i32` | 14.257 ms | 9.984 ms | 1.537 ms | 1.522 ms | ×6.50 | ×1.01 | ×9.28 | ×9.37 |

**Core Ultra E-core (CPU 4)**

| Field | C++ | Rust `iter` | Rust `for_each_value` | Rust `&[T]` | `iter / for_each_value` | `for_each_value / &[T]` | `C++ / for_each_value` | `C++ / &[T]` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `u8` | 12.167 ms | 14.064 ms | 0.178 ms | 0.176 ms | ×79.03 | ×1.01 | ×68.37 | ×69.02 |
| `f64` | 23.553 ms | 23.461 ms | 4.712 ms | 4.713 ms | ×4.98 | ×1.00 | ×5.00 | ×5.00 |
| `u16` | 12.147 ms | 14.079 ms | 1.162 ms | 1.158 ms | ×12.11 | ×1.00 | ×10.45 | ×10.49 |
| `u64` | 12.054 ms | 14.137 ms | 2.483 ms | 2.486 ms | ×5.69 | ×1.00 | ×4.85 | ×4.85 |
| `f32` | 23.555 ms | 23.572 ms | 4.702 ms | 4.684 ms | ×5.01 | ×1.00 | ×5.01 | ×5.03 |
| `i32` | 12.002 ms | 14.038 ms | 2.316 ms | 2.291 ms | ×6.06 | ×1.01 | ×5.18 | ×5.24 |

**Core Ultra E-core (CPU 4) nightly `std::simd`**

| Field | C++ | Rust stable `&[T]` | Rust nightly `std::simd` | `stable / std::simd` | `C++ / std::simd` |
|---|---:|---:|---:|---:|---:|
| `u8` | 12.167 ms | 0.176 ms | 0.156 ms | ×1.13 | ×78.14 |
| `f64` | 23.553 ms | 4.713 ms | 3.062 ms | ×1.54 | ×7.69 |
| `u16` | 12.147 ms | 1.158 ms | 1.181 ms | ×0.98 | ×10.29 |
| `u64` | 12.054 ms | 2.486 ms | 4.435 ms | ×0.56 | ×2.72 |
| `f32` | 23.555 ms | 4.684 ms | 2.577 ms | ×1.82 | ×9.14 |
| `i32` | 12.002 ms | 2.291 ms | 1.905 ms | ×1.20 | ×6.30 |

The nightly E-core run uses the same portable ISA policy as the stable E-core run.
Explicit SIMD improves `u8`, `f64`, `f32`, and `i32`, is effectively neutral for
`u16`, and regresses `u64`. As on the M3, explicit vector syntax is not a universal
speed switch: element width, reduction dependencies, and code generation all matter.

#### Nullable `u32` and auto-vectorization

Benchmark source: [Rust stable and nightly nullable maximum](../../benches/nullable_maximum.rs)

This focused fixture asks whether a maximum over `Vec<Option<u32>>` receives the same
automatic vectorization as a dense required `Vec<u32>`. Both vectors contain
10,000,000 ascending values; every sixteenth nullable element is `None`, and the
remaining maximum is `Some(9,999,999)`. On these 64-bit targets, `u32` occupies four
bytes while `Option<u32>` occupies eight, so the scanned storage is 40 MB and 80 MB
respectively. The Rust layout of `Option<u32>` must not be reinterpreted as a stable
pair of integers even though that describes the observed size.

The stable case uses the idiomatic iterator reductions
`values.iter().copied().max()` and `values.iter().flatten().copied().max()`. The
nightly case uses four independent 128-bit `std::simd` accumulators. Required values
can be loaded directly from the slice. Nullable values are packed safely, lane by
lane, with `None` mapped to zero; no assumption is made about the enum's physical
representation. Finding an initial `Some` separately preserves the all-`None` result.

The benchmark is reproduced with:

```sh
cargo bench --bench nullable_maximum

CARGO_TARGET_DIR=target/nullable-nightly-simd \
  RUSTFLAGS='--cfg nightly_simd' \
  cargo +nightly bench --bench nullable_maximum

# Core Ultra P-core: prefix each command with `taskset -c 0 env`.
```

Criterion means from ten flat samples, measured on 2026-07-18 (M3 Max) and 2026-12-26
(Core Ultra; stable at `gd-rs` `07ad694`, nightly at `e54b3d0`):

| Host and implementation | Required `Vec<u32>` | Nullable `Vec<Option<u32>>` | Nullable / required |
|---|---:|---:|---:|
| M3 Max, stable rustc 1.97 | 0.465 ms | 5.288 ms | ×11.38 |
| M3 Max, nightly `std::simd` | 0.448 ms | 2.014 ms | ×4.50 |
| Core Ultra P-core, stable rustc 1.101 | 1.704 ms | 3.863 ms | ×2.27 |
| Core Ultra P-core, nightly `std::simd` | 1.583 ms | 4.999 ms | ×3.16 |
| Core Ultra E-core, stable rustc 1.101 | 2.419 ms | 3.152 ms | ×1.30 |
| Core Ultra E-core, nightly `std::simd` | 2.421 ms | 3.255 ms | ×1.34 |

Generated optimized assembly answers the auto-vectorization question directly. On
both machines, rustc 1.97 turns the required reduction into a packed vector loop with
multiple accumulators. It leaves the nullable reduction scalar: each element loads
and tests its discriminant before conditionally selecting its payload. Therefore Rust
*can* auto-vectorize the dense `Vec<u32>` maximum, but this compiler does not
auto-vectorize the equivalent idiomatic `Vec<Option<u32>>` loop on either AArch64 or
x86-64.

Explicit `std::simd` reduces the M3 nullable time by ×2.63, but it is still ×4.50 slower
than the required SIMD path because every vector first has to be assembled from scalar
`Option` values. On the Core Ultra P-core, that packing cost is worse than rustc's
scalar conditional-move loop: explicit SIMD is ×1.29 slower than stable for the nullable
vector. On the E-core the two are within 4%. This is also why `Vec<Option<T>>` is a poor
layout for SIMD-oriented nullable primitive columns. Nullable numeric table columns
therefore store a dense `Vec<T>` plus one validity byte per row, which retains
contiguous payload loads and makes null handling an independent mask operation. This
fixture still measures standalone `Vec<Option<u32>>` vectors, not table storage.

There is no C++ counterpart for this result: it isolates Rust's nullable storage and
code generation rather than comparing the GD table APIs.

#### Floating-point column sums

Benchmark source: [Rust sequential and lane-split float sums](../../benches/float_sum.rs)

This fixture compares the idiomatic sequential reductions `values.iter().sum()` and
`values.iter().flatten().sum()` with `Column::sum_f64` and `Column::sum_f32`, which
use 16 independent accumulators in a fixed order. Each table has 1,000,000 rows: one
required column and one nullable column of the same type, holding a fixed
pseudo-random pattern of integers from 0 to 999. Every tenth nullable cell is null.
The benchmark asserts that both orders give the same `f64` totals, which the
integer-valued input guarantees; the `f32` totals exceed 2^24 and may differ in
rounding.

The sequential `f64` sum is the same single dependency chain that dominates the `f64`
and `f32` rows of the [Average](#average) results above, where the accumulator is
`f64`.

There is no exact C++ counterpart. C++ GD has no column-sum API, and its
`gd_table_simd` `pack_sum` reduces one pack of 4 to 16 values at a time.

The benchmark is reproduced with:

```sh
cargo bench --bench float_sum --no-default-features
```

Criterion means from ten flat samples, measured on 2026-10-17 on an Apple M1 (macOS
27.0.1) with rustc 1.99.0 (LLVM 23.1.1), the repository release profile, and no
`target-cpu` flag. Source revision: the change introducing these methods, on top of
`3d1e099`. A second run was within 14% for every row.

| Column | Sequential iterator | Lane-split method | Sequential / lane-split |
|---|---:|---:|---:|
| Required `f64` | 1.013 ms | 0.122 ms | ×8.30 |
| Nullable `f64` | 1.617 ms | 0.373 ms | ×4.34 |
| Required `f32` | 0.977 ms | 0.062 ms | ×15.83 |
| Nullable `f32` | 1.637 ms | 0.260 ms | ×6.31 |

The sequential sums run at about one element per floating-point addition latency
whatever the element width, so `f32` gains nothing from being narrower. With 16
independent chains the required sums reach the speed of the vectorized integer sum,
and `f32` processes twice as many elements per vector as `f64`. The nullable
rows of this table measured a `Vec<Option<T>>` layout, where each `Option<T>` is unpacked
before it is added. gd-rs stores nullable float columns as dense values plus validity bytes
and masks nulls with a bitwise AND. On an Apple M6 with one million rows, the dense layout
runs nullable `sum_f64` 1.52× and `sum_f32` 2.67× faster than the `Vec<Option<T>>` layout,
using the mean of two `Vec<Option<T>>` samples for each comparison
([raw data](measurements/nullable-storage-m6.json)).

#### Price calculation: aligned AoS versus typed SoA

Benchmark sources: [Rust typed-SoA price calculation](../../benches/price_total.rs) ·
[C++ GD aligned-AoS price calculation](../../benches/cpp-reference/price_total_benchmark.cpp)

This fixture stores 10,000,000 prices, tax percentages, and quantities, then writes
each row's total cost into a separate preallocated `f64` result vector:

```text
total_cost[row] = qty[row] * price[row] * (1 + tax[row] / 100)
```

The output is deliberately outside both tables. Its 80 MB allocation happens once
before timing, every timed pass overwrites all elements, and the complete buffer is
passed through the benchmark black-box or memory-clobber boundary. This prevents the
compiler from deleting calculations whose results would otherwise be unused.

The C++ input is a GD `table_column_buffer`. Its row bytes match this AoS structure:

```cpp
struct alignas(8) PriceRow {
    double price;       // offset  0, 8 bytes
    double tax;         // offset  8, 8 bytes
    std::uint32_t qty;  // offset 16, 4 bytes
                       // offset 20, 4 bytes padding
};                      // size 24, alignment 8
```

GD does not round the three-column row from 20 to 24 bytes, which would place every
other row's `double` values at a four-byte-aligned address. The fixture therefore adds
a fourth `uint32` padding column and aborts unless GD reports a 24-byte row. Each pass
uses GD's raw row API and `memcpy`s those 24 bytes into a `PriceRow`; this is defined
for alignment and aliasing and lets the optimizer lower the copy to ordinary loads.

The C++ source contains two otherwise identical ten-million-row loops. `AoSCompiler`
leaves unrolling and vectorization entirely to the optimizer. `AoSUnrolled16` applies
Clang's or GCC's 16-way unroll hint directly to the full loop; it does not reduce the
fixture to 16 rows and does not introduce a block/tail algorithm. Keeping both cases
shows whether forcing that decision improves the generated loop on each CPU.

Rust stores the three required columns as independent dense vectors and borrows them
through `Column::as_slice`: `Vec<f64>` price, `Vec<f64>` tax, and `Vec<u32>` quantity.
The calculation zips those slices with the mutable output slice. It has 20 input bytes
per logical row without inter-column padding:

```text
C++ GD AoS input                       Rust typed SoA input

[price tax qty pad][price tax qty pad]  price: [p0 p1 p2 ...]
    8   8   4   4 = 24 bytes/row        tax:   [t0 t1 t2 ...]
                                         qty:   [q0 q1 q2 ...]
                                         total: 8 + 8 + 4 = 20 bytes/row

10M rows = 240 MB input                 10M rows = 200 MB input
result   =  80 MB output                result   =  80 MB output
```

Prices repeat from 1.00 through 100.99, tax repeats from 0 through 25 percent, and
quantity repeats from 1 through 100. Construction, slice selection, output allocation,
and validation are outside the measured operation. Both implementations use portable
optimized release settings without architecture-native flags, sanitizers, unchecked
Rust, or fast-math. The Core Ultra uses the same binaries pinned to CPU 0 or CPU 4.

The runs are reproduced with:

```sh
cargo bench --bench price_total

cd benches/cpp-reference
cmake --preset release
cmake --build --preset release
../../target/cpp-reference/release/gd_cpp_reference_benchmarks \
  --benchmark_filter='^PriceTotal/' \
  --benchmark_min_time=2s \
  --benchmark_repetitions=3 \
  --benchmark_report_aggregates_only=true

# Core Ultra: prefix each benchmark invocation with `taskset -c 0`
# for the P-core or `taskset -c 4` for the E-core.
```

Central estimates measured on 2026-07-18 (M3 Max) and 2026-12-26 (Core Ultra, `gd-rs`
`07ad694` and GD `99f5ec6`). Each C++ value is the median of three repetitions; Rust is
the Criterion mean of ten flat samples. The comparison selects the faster C++ loop on
each host. `Best C++ / Rust` above ×1.00 favors Rust; `Rust faster` is the corresponding
throughput advantage, `(C++ time / Rust time - 1) × 100`.

| Host | C++ compiler-selected | C++ forced unroll ×16 | Best C++ | Rust typed SoA | Best C++ / Rust | Rust faster |
|---|---:|---:|---:|---:|---:|---:|
| M3 Max | 4.46 ms | 4.70 ms | 4.46 ms | 2.535 ms | ×1.76 | 76% |
| Core Ultra P-core (CPU 0) | 14.7 ms | 12.7 ms | 12.7 ms | 9.230 ms | ×1.38 | 38% |
| Core Ultra E-core (CPU 4) | 12.6 ms | 12.7 ms | 12.6 ms | 10.010 ms | ×1.25 | 25% |

Forced unrolling is therefore useful for this GCC-generated P-core loop, improving it
by about 13%. It is not a portable improvement: it makes the Apple Clang M3 loop about
5% slower and does not help the GCC E-core loop. The proposed L1 explanation does
not apply here. Every implementation streams through 10 million rows once, and the
384 bytes corresponding to 16 rows are not reused after entering cache. The pragma's
effect is instead compiler- and microarchitecture-specific loop code generation, with
tradeoffs such as instruction-level parallelism, dependency scheduling, front-end
bandwidth, and code size.

An earlier P-core measurement, on 2026-07-18, ran each case in a separate process and in
both execution orders, separated by a 30-second idle interval. A→B measured 14.3 then
12.3 ms; B→A measured 12.3 then 14.3 ms. Both sequences began with CPU 0 reporting its
400 MHz idle frequency, while readings between cases were approximately 4.45–4.83 GHz.
Reversing which implementation received the cold start did not change either result.
This does not support a run-order or simple frequency-ramp explanation. Package
temperature was not instrumented, so the order control is not a general thermal
characterization.

The input-size advantage alone is 240/200 = ×1.20, so it closely matches the E-core
ratio but does not explain the larger M3 and P-core gaps. SoA also gives each input a
unit-stride stream of one type, while AoS makes each field a 24-byte-stride stream and
requires extracting three differently sized members from every row. The result
therefore measures the combination of lower input traffic and simpler loop code, not
an isolated claim about RAM bandwidth or arithmetic throughput.

#### Harvest cost and operations over one reused vector

Benchmark sources: [C++ `MixedNumeric/HarvestCost/u8`,
`MixedNumeric/MaximumReusedHarvest/u8`, and
`MixedNumeric/MedianReusedHarvest/u8`](../../benches/cpp-reference/table_column_buffer_benchmark.cpp#L485-L534) ·
[Rust typed-slice maximum](../../benches/table.rs#L550-L583),
[typed-slice median](../../benches/table.rs#L620-L645), and
[their `u8` registrations](../../benches/table.rs#L885-L900).

This additional `u8` experiment separates the materialization that `harvest<T>`
introduces from operations over the resulting contiguous vector. The harvest row
includes allocating a 10,000,000-element `std::vector<u8>`, gathering the fixed-stride
cells into it, and destroying the vector. Both C++ operation rows harvest one vector
before timing and reuse it as their source. Maximum scans that vector directly. Median
must copy the reusable source into a fresh scratch vector on every iteration because
`std::nth_element` mutates its input. Rust has no harvest phase because the table
already owns the column as a typed vector; its `&[u8]` median performs the corresponding
scratch copy before `select_nth_unstable`.

The ratio column is C++ time divided by Rust time, so values above
×1.00 favor Rust. Table construction, C++ harvest construction, and correctness checks
are outside the timed operation rows.

**M3 Max release**

| Phase | C++ | Rust | C++ / Rust |
| --- | ---: | ---: | ---: |
| harvest materialization | 18.8 ms | n/a: already column-major | n/a |
| maximum over reused contiguous values | 0.098 ms | 0.096 ms | ×1.02 |
| median from reused contiguous values | 32.2 ms | 9.589 ms | ×3.36 |

**Core Ultra P-core (CPU 0)**

| Phase | C++ | Rust | C++ / Rust |
| --- | ---: | ---: | ---: |
| harvest materialization | 17.4 ms | n/a: already column-major | n/a |
| maximum over reused contiguous values | 0.212 ms | 0.215 ms | ×0.99 |
| median from reused contiguous values | 26.1 ms | 24.011 ms | ×1.09 |

**Core Ultra E-core (CPU 4)**

| Phase | C++ | Rust | C++ / Rust |
| --- | ---: | ---: | ---: |
| harvest materialization | 18.4 ms | n/a: already column-major | n/a |
| maximum over reused contiguous values | 0.179 ms | 0.176 ms | ×1.01 |
| median from reused contiguous values | 29.7 ms | 11.126 ms | ×2.67 |

For a single maximum, harvest plus the contiguous scan remains slower than the direct
C++ maximum. Once materialized, however, C++ and Rust perform the contiguous `u8`
maximum at effectively the same speed in all three configurations. This supports
harvest as an amortization strategy only when several later operations reuse the
vector.

Reusing the harvest reduces the M3 C++ median from 39.0 to 32.2 ms, but Rust remains
×3.36 faster. Rust is ×1.09 faster on the P-core and ×2.67 faster on the E-core. The
table-layout gather is therefore only part of the median gap. The remaining
implementation- and host-specific difference is consistent with `std::nth_element` and
Rust's `select_nth_unstable` generating materially different partition code for this
pseudo-random, 251-value fixture; it is not a general language-level median advantage.

There is also a correctness blocker in this exact fixture: `harvest` calls
`cell_get_variant_view`, whose fixed 8-byte path does `*(uint64_t*)puRowValue`. The
`f64` starts at offset 4, so that is an unaligned typed dereference and C++ undefined
behavior. The measured harvest experiment therefore uses the safely aligned `u8`
column; `harvest<double>` should not be benchmarked here until that load is made
source-level defined.

#### Median

**M3 Max release**

| Field | C++ | Rust `iter` | Rust `for_each_value` | Rust `&[T]` | `iter / for_each_value` | `for_each_value / &[T]` | `C++ / for_each_value` | `C++ / &[T]` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `u8` | 39.000 ms | 22.877 ms | 14.784 ms | 9.588 ms | ×1.55 | ×1.54 | ×2.64 | ×4.07 |
| `f64` | 13.700 ms | 25.706 ms | 18.062 ms | 13.472 ms | ×1.42 | ×1.34 | ×0.76 | ×1.02 |
| `u16` | 42.300 ms | 23.233 ms | 15.135 ms | 10.089 ms | ×1.54 | ×1.50 | ×2.79 | ×4.19 |
| `u64` | 13.900 ms | 25.044 ms | 17.034 ms | 12.748 ms | ×1.47 | ×1.34 | ×0.82 | ×1.09 |
| `f32` | 13.600 ms | 24.815 ms | 17.121 ms | 11.799 ms | ×1.45 | ×1.45 | ×0.79 | ×1.15 |
| `i32` | 12.400 ms | 22.912 ms | 14.660 ms | 9.932 ms | ×1.56 | ×1.48 | ×0.85 | ×1.25 |

**Core Ultra P-core (CPU 0)**

| Field | C++ | Rust `iter` | Rust `for_each_value` | Rust `&[T]` | `iter / for_each_value` | `for_each_value / &[T]` | `C++ / for_each_value` | `C++ / &[T]` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `u8` | 41.057 ms | 32.321 ms | 28.540 ms | 24.011 ms | ×1.13 | ×1.19 | ×1.44 | ×1.71 |
| `f64` | 60.751 ms | 48.322 ms | 49.606 ms | 44.896 ms | ×0.97 | ×1.10 | ×1.22 | ×1.35 |
| `u16` | 47.312 ms | 20.803 ms | 16.896 ms | 11.748 ms | ×1.23 | ×1.44 | ×2.80 | ×4.03 |
| `u64` | 59.698 ms | 46.331 ms | 43.711 ms | 44.069 ms | ×1.06 | ×0.99 | ×1.37 | ×1.35 |
| `f32` | 46.939 ms | 33.729 ms | 32.605 ms | 27.953 ms | ×1.03 | ×1.17 | ×1.44 | ×1.68 |
| `i32` | 43.807 ms | 31.593 ms | 28.659 ms | 26.187 ms | ×1.10 | ×1.09 | ×1.53 | ×1.67 |

**Core Ultra E-core (CPU 4)**

| Field | C++ | Rust `iter` | Rust `for_each_value` | Rust `&[T]` | `iter / for_each_value` | `for_each_value / &[T]` | `C++ / for_each_value` | `C++ / &[T]` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `u8` | 43.161 ms | 22.991 ms | 24.605 ms | 11.126 ms | ×0.93 | ×2.21 | ×1.75 | ×3.88 |
| `f64` | 51.904 ms | 51.072 ms | 53.463 ms | 45.471 ms | ×0.96 | ×1.18 | ×0.97 | ×1.14 |
| `u16` | 53.473 ms | 21.172 ms | 22.641 ms | 9.363 ms | ×0.94 | ×2.42 | ×2.36 | ×5.71 |
| `u64` | 52.720 ms | 49.552 ms | 51.369 ms | 43.185 ms | ×0.96 | ×1.19 | ×1.03 | ×1.22 |
| `f32` | 36.719 ms | 36.082 ms | 38.479 ms | 25.644 ms | ×0.94 | ×1.50 | ×0.95 | ×1.43 |
| `i32` | 35.012 ms | 34.616 ms | 36.119 ms | 24.209 ms | ×0.96 | ×1.49 | ×0.97 | ×1.45 |

The C++ benchmark copies each cell into an aligned local value with fixed-size
`memcpy`, avoiding undefined behavior from dereferencing the `f64` field at offset 4.
This is source-level defined behavior, not sanitizer instrumentation.

C++ `harvest<T>` was not substituted for these individual scans. It first allocates a
`std::vector<T>` and gathers the strided cells through `cell_get_variant_view`, so one
average or maximum would pay both the gather and the later contiguous scan. The `u8`
experiment above reports those phases separately. Harvesting once and reusing that
vector for average, minimum, maximum, and median could amortize the gather and may
improve that combined pipeline, but it would no longer measure each statistic directly
over the table.

`Column::iter` performs runtime storage dispatch, bounds checking, and dynamic tag
reconstruction for every cell. `Column::for_each_value` hoists storage and nullability
dispatch out of the loop while retaining a `ValueRef` callback. For simple averages
and maxima it is close to the typed slice in almost every case. This is consistent with
LLVM inlining the callback and eliminating the known `ValueRef` variant; the timings
alone do not prove which stable loops were auto-vectorized. `Column::as_slice::<T>`
remains the explicit way to guarantee a monomorphic contiguous input. The separate
nightly maximum uses `std::simd` explicitly and is not one of these three stable paths.

The stable Maximum paths use the same explicit accumulator loop for all three Rust APIs
so the access mechanisms are compared with the same reduction shape. The float fixture
contains no NaNs; both languages use ordinary finite comparisons in these bulk cases.
Table ordering elsewhere continues to use `total_cmp`. The nightly SIMD path is a
separate algorithmic comparison with four vector accumulators.

Median copies one scratch vector and partitions it with `std::nth_element` or
`select_nth_unstable`. A typed slice iterator can be collected with a bulk copy,
whereas the callback writes one reconstructed value at a time; the branch-heavy
selection phase then dominates both paths. The typed slice leads on the M3 and the
E-core for every type. On the P-core, selection cost narrows the difference for most
types, and the `u64` callback and slice results are effectively tied.

#### What the configurations say about SIMD and bandwidth

The M3 nightly experiment isolates explicit four-accumulator SIMD while retaining the
ordinary release ISA policy. Its large `f32` and `f64` gains, alongside parity or small
regressions for integers, show that the stable floating-point maximum shape leaves
reduction parallelism unavailable while the integer cases generally do not. This
evidence is specific to finite maximum reduction and does not generalize to average or
median.

The portable Core Ultra E-core result points in the same direction, but with different
magnitudes: explicit SIMD makes `f64` ×1.54 and `f32` ×1.82 faster, while `u64`
regresses to ×0.56 of stable typed-slice performance. The P-core and E-core stable
tables also prevent treating core class as a scalar multiplier. The E-core wins some
wide floating-point scans but loses other operations, despite both core classes using
the identical portable binary.

Memory traffic still cannot be removed from the explanation. A Rust `u8` column is
10 MB and its `f64` column is 80 MB. A 128-bit vector also holds eight times as many
`u8` values as `f64` values, and a 256-bit vector preserves that same 8:1 lane ratio.
Thus element width changes both values processed per vector operation and bytes read by
a factor of eight. On the M3, the typed-slice maximum takes 0.096 ms for `u8` and
5.347 ms for `f64`, a ×55.7 time ratio that is consistent with both effects combining;
it does not identify either one in isolation. The C++ column scan, by contrast, walks
the same 320 MB row-address span for every type because each next value is 32 bytes
away. The measured evidence supports “layout plus reduction code generation plus the
memory hierarchy,” not bandwidth alone and not SIMD operations per cycle alone.

#### Row-storage accounting

This is capacity accounting, not RSS:

| Implementation | Row model | Bytes per row | Row-storage bytes | MiB | Relative bytes |
|---|---|---:|---:|---:|---:|
| C++ | physical fixed-stride row | 32 | 320,000,000 | 305.18 | ×1.00 |
| Rust | virtual sum across typed vectors | 27 | 270,000,000 | 257.49 | ×0.84 |

These figures cover row-bearing payload capacity and exclude allocator bookkeeping and
the small fixed table/schema objects. The C++ fixture checks `size_reserved_total()`.
The Rust figure is the requested row capacity multiplied by the sum of the six element
widths; it is logical payload accounting, not allocator-reported usable size. GD aligns
the start of every field to four bytes, not to that field's natural alignment. Its
physical 32-byte row is:

```text
C++ table_column_buffer: one physical row, repeated 10,000,000 times

byte offset   00 01 02 03 04 05 06 07 08 09 10 11 12 13 14 15
              ├u8┤--padding--├────────── f64 ──────────┤├u16┤pad

byte offset   16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31
              ├────────── u64 ──────────┤├── f32 ──┤├── i32 ──┤

payload: 1 + 8 + 2 + 8 + 4 + 4    = 27 bytes
padding: 3 after u8 + 2 after u16 =  5 bytes
physical row:                       32 bytes
```

The `f64` begins at offset 4, which satisfies GD's four-byte rule but not C++'s
eight-byte `double` alignment requirement. This is why the benchmark reads cells with
fixed-size `memcpy`. The following `u64` happens to land at naturally aligned offset
16. Ten million physical rows reserve `10,000,000 × 32 = 320,000,000` bytes.

Rust has no physical row object. Each required column is an independent `Vec<T>` whose
allocation starts suitably aligned for `T`; adjacent elements have exactly
`size_of::<T>()` stride. “27 bytes per row” is therefore a virtual or amortized row
contribution obtained by adding one same-index element from each separate vector:

The `MB` labels in the diagram are decimal millions of bytes; the table above also
shows the binary MiB equivalents.

```text
Rust Table: separate allocations (not adjacent in RAM)

Vec<u8>       [u8₀ ][u8₁ ][u8₂ ]...      1 byte  × 10M =  10 MB
Vec<f64>      [ f64₀ ][ f64₁ ]...        8 bytes × 10M =  80 MB
Vec<u16>      [u16₀][u16₁][u16₂]...      2 bytes × 10M =  20 MB
Vec<u64>      [ u64₀ ][ u64₁ ]...        8 bytes × 10M =  80 MB
Vec<f32>      [f32₀][f32₁][f32₂]...      4 bytes × 10M =  40 MB
Vec<i32>      [i32₀][i32₁][i32₂]...      4 bytes × 10M =  40 MB
                                                  total = 270 MB

virtual row r = u8[r] + f64[r] + u16[r] + u64[r] + f32[r] + i32[r]
                1   +   8    +   2    +   8    +   4    +   4     = 27 bytes
```

There is no inter-column or per-row padding in those 27 bytes. Each vector base is
aligned independently, outside the per-element accounting. The benchmark schema uses
`UnknownFields::Reject`, so `Table` disables extras storage and neither reserves nor
populates a per-row sidecar vector.

An open schema using `UnknownFields::Store` instead enables a parallel
`Vec<Option<Box<RowExtras>>>`. `Option<Box<RowExtras>>` uses the null-pointer niche and
is eight bytes on this target, so an open ten-million-row table reserves another
80,000,000 bytes even when every slot is `None`:

```text
closed schema: 27 typed bytes                        = 27 bytes/row = 270 MB
open schema:   27 typed bytes + 8-byte sidecar slot  = 35 bytes/row = 350 MB
```

The accounting excludes the small `Vec` headers, schema objects, allocator metadata,
allocator size-class rounding, and unused capacity beyond the requested ten million
elements; it is not an RSS measurement.

Median uses one temporary vector at a time, adding at most 80,000,000 bytes (76.29 MiB)
of live scratch space in either implementation; that scratch is not part of the table
figures. A validity bitmap would be a more compact future representation for nullable
primitive columns.

`Column::as_slice::<T>` exposes dense required columns without exposing the storage
enum itself. Borrowing ties the slice lifetime to the table and prevents mutation while
it is in use. Nullable numeric columns use `Column::as_nullable_slice::<T>` to expose
`NullableValues<T>` (dense values plus validity bytes), with matching mutable access
through `ColumnMut::as_nullable_mut_slice::<T>`. The dense numeric kernels measured
here use required columns; their figures do not measure nullable handling.

The same price-calculation kernel is also measured across RISC-V, AArch64, and
x86-64 with several single-core cache regimes. See the complete
[2k-row Cortex-A55 private-L2 report](../../benches/price-total-2k.md),
[10k-row cross-platform cache report](../../benches/price-total-10k.md), and
[500k-row larger-working-set report](../../benches/price-total-500k.md) for timings,
load/store totals, cycles, cache and TLB counters, generated-loop analysis, compiler
comparisons, and full CPU-topology diagrams.

## Hundred-million-row parallel recursive transform

Benchmark sources: [Rust/Rayon `par_benchmark`](../../benches/par_benchmark.rs) ·
[C++/OpenMP `par_benchmark`](../../benches/cpp-reference/par_benchmark.cpp) ·
[OpenMP build configuration](../../benches/cpp-reference/CMakeLists.txt).

This fixture constructs a closed-schema table with 100,000,000 rows and two required
`u32` columns named `arg` and `result`. Row `r` starts as
`arg = (r mod 23) + 1` and `result = 0`, giving a repeating distribution over
`1..=23`. The timed transform reads each stored `arg`, evaluates the deliberately
naive recursive definition below, and stores the value in the corresponding `result`
cell:

```text
fib(n) = n                         when n < 2
fib(n) = fib(n - 1) + fib(n - 2)  otherwise
```

Both implementations prevent inlining of the recursive function. Rust borrows the
required columns as disjoint `&[u32]` and `&mut [u32]` slices, then zips Rayon parallel
slice iterators. C++ uses an OpenMP `schedule(dynamic, 4096)` loop and fixed-size
`memcpy` reads and writes on distinct row cells. Dynamic 4,096-row chunks let faster
cores claim more work on asymmetric CPUs without paying one scheduling operation per
row. The `u32` fields are naturally aligned in this
fixture, but `memcpy` also keeps the access source-level defined independently of typed
pointer alignment. An iterative Fibonacci implementation validates every result in a
separate parallel pass after timing.

The default programs are intentionally one-pass harnesses rather than adaptive
Criterion or Google Benchmark cases: repeating this exponential workload
automatically would make an already long run impractical. `GD_PAR_ROWS` and
`GD_PAR_MAX_ARG` can reduce the fixture for calibration. `GD_PAR_OPERATION=square`
selects the cheaper transform used below, while `GD_PAR_WARMUPS` and
`GD_PAR_REPETITIONS` control repeated execution. Release execution without those
variables uses the exact one-pass 100M-row, `1..=23` Fibonacci defaults. Cargo's
debug/test execution automatically substitutes 400 rows and `1..=20`, so the
repository's all-target test command remains bounded.

```sh
# Rust, release defaults: 100M rows, arg 1..=23
cargo bench --bench par_benchmark

# C++, portable optimized baseline with OpenMP
cd benches/cpp-reference
cmake --preset release
cmake --build --preset release --target gd_cpp_reference_par_benchmark
../../target/cpp-reference/release/gd_cpp_reference_par_benchmark

# Example calibration override, identical in either implementation
GD_PAR_ROWS=4000 GD_PAR_MAX_ARG=23 <benchmark executable>
```

The CMake target uses the compiler OpenMP target on Linux. Apple Clang requires
Homebrew `libomp`; configuration locates it and supplies `-Xpreprocessor -fopenmp`,
the include directory, and the runtime library automatically. If OpenMP is unavailable,
CMake skips only this separate executable and leaves the other C++ references usable.

### Storage

Both table payloads reserve exactly 800,000,000 bytes (762.94 MiB), excluding small
schema/table objects and allocator bookkeeping:

```text
C++: 100M physical rows × [arg: u32 | result: u32] = 100M × 8 bytes = 800 MB

Rust: Vec<u32> arg     = 100M × 4 bytes = 400 MB
      Vec<u32> result  = 100M × 4 bytes = 400 MB
                                           total = 800 MB
```

The Rust figure is the sum of two separate column allocations, not a physical
eight-byte row. The schema rejects unknown fields, so it has no per-row extras
sidecar. Neither timed transform allocates a 100M-element scratch vector.

### Results

Both programs used their complete default thread pools and validated every `result`
cell after each process-level sample. The C++ binary is the optimized portable release
build; Rust uses the ordinary portable release profile. Neither uses
native-ISA flags or sanitizer instrumentation.

Each host ran the order-balanced sequence `C++, Rust, Rust, C++` back-to-back, the M3 Max
once and the Core Ultra twice. The table reports the median of the process-level samples
per implementation, with the transform range in parentheses; the ranges remain visible
because sustained thermal state is material. The Core Ultra samples were taken on
2026-12-26 with GCC 13.3.0, rustc 1.101.0, GD `99f5ec6`, and `gd-rs` `e54b3d0` for the
first sequence and `07ad694` for the second
([raw data](measurements/core-ultra-225h-2026-12-26.json)).

| Host | Threads | C++ build | Rust build | C++ transform | Rust transform | C++ / Rust transform |
|---|---:|---:|---:|---:|---:|---:|
| M3 Max | 16 | 1.267 s | 0.600 s | 59.615 s (59.441–59.789) | 63.640 s (63.060–64.220) | ×0.94 |
| Core Ultra 5 225H | 14 | 1.154 s | 2.393 s | 61.768 s (59.903–63.582) | 66.741 s (66.255–67.132) | ×0.93 |

The last column divides C++ transform time by Rust transform time, so values above
×1.00 favor Rust. Equivalent transform throughput is:

| Host | C++/OpenMP | Rust/Rayon |
|---|---:|---:|
| M3 Max | 1.677 million rows/s | 1.571 million rows/s |
| Core Ultra 5 225H | 1.619 million rows/s | 1.498 million rows/s |

The balanced central estimates put C++ about 6.8% ahead on the M3 Max and 8.1% ahead
on the Core Ultra for this complete recursive-transform path. Those are fixture-level
results, not a general OpenMP-versus-Rayon ranking.

### Run-order and thermal sensitivity

The balanced sequence still exposes position sensitivity. On the M3, C++ changes
by 0.6% between positions one and four and Rust by 1.8% between positions two and
three. On the Core Ultra, the identical C++ executable takes 5.6% and 5.7% longer in the
fourth position than in the first, while the two middle Rust samples differ by 0.7% and
1.3%. During these runs the package averaged 103 °C, and CPU 0 averaged 1.9 GHz of its
4.9 GHz maximum. Symmetric ordering prevents either implementation from owning only the
cold or hot endpoint, but so few samples do not remove the underlying thermal and
sustained-power uncertainty.

Future long-running comparisons should continue to alternate or randomize execution
order, cool the machine to a defined starting condition, collect more samples, and
record frequency, power, and temperature telemetry. The Core Ultra C++ range is nearly
as wide as the difference between the central estimates.

This is not a table-bandwidth result. Each pass moves only about 1.6 GB of table
payload—one four-byte input and one four-byte output per row—over roughly one minute.
That is tens of MB/s, far below either machine's memory bandwidth, because `fib`
performs many recursive calls for each eight bytes of table traffic.

The layouts still differ: C++ reads and writes two fields in one eight-byte physical
row, while Rust reads the `arg` and writes the `result` through separate contiguous
vectors. With this arithmetic intensity, however, those access patterns are a small
part of elapsed time. The result should be read as a comparison of the complete
dynamic-OpenMP and Rayon transform paths generated by these toolchains, not as a
universal language or scheduler ranking.

## One-million-row parallel square transform

Benchmark sources: [Rust/Rayon `par_benchmark`](../../benches/par_benchmark.rs) ·
[C++/OpenMP `par_benchmark`](../../benches/cpp-reference/par_benchmark.cpp) ·
[OpenMP build configuration](../../benches/cpp-reference/CMakeLists.txt).

This variation keeps the same closed schema and parallel access paths but reduces the
table to 1,000,000 rows and replaces recursive Fibonacci with one unsigned
multiplication:

```text
result[row] = arg[row] * arg[row]
```

The two required `u32` columns reserve 8,000,000 bytes (7.63 MiB). Both programs use
their complete default worker pools. Every timed repetition launches a new Rayon or
OpenMP parallel operation, so the warmed measurement retains parallel scheduling
overhead rather than timing a single long-lived worker loop.

Run the first-transform case with:

```sh
GD_PAR_ROWS=1000000 GD_PAR_OPERATION=square \
  GD_PAR_WARMUPS=0 GD_PAR_REPETITIONS=1 <benchmark executable>
```

Run the warmed repeated case with:

```sh
GD_PAR_ROWS=1000000 GD_PAR_OPERATION=square \
  GD_PAR_WARMUPS=5 GD_PAR_REPETITIONS=1000 <benchmark executable>
```

The results below are medians of process-level samples with implementation order
alternated between samples: five per case on the M3 Max, and ten on the Core Ultra from
the two passes described above. “First transform” comes from fresh processes and
therefore includes initial parallel-runtime activation and cold-state effects. “Warm
transform” is the median per-pass time from 1,000-repetition processes after five
untimed warmups. Build time is taken from the fresh-process samples. Validation runs
after timing.

| Host | Workers | C++ build | Rust build | C++ first transform | Rust first transform | C++ warm transform | Rust warm transform |
|---|---:|---:|---:|---:|---:|---:|---:|
| M3 Max | 16 | 13.218 ms | 5.978 ms | 0.746 ms | 0.767 ms | 0.165 ms | 0.252 ms |
| Core Ultra 5 225H | 14 | 9.919 ms | 17.149 ms | 0.590 ms | 0.659 ms | 0.187 ms | 0.114 ms |

Construction, not the transform, dominates the end-to-end time. Adding the median build and
first-transform measurements gives about 13.96 ms for C++ versus 6.75 ms for Rust on
the M3 Max, and 10.51 ms for C++ versus 17.81 ms for Rust on the Core Ultra. Those sums
exclude the separate validation pass. The M3 Max Rust build predates the current append
path, whose cost for this two-column row is given in
[performance.md](performance.md#three-column-table).

The Core Ultra first-transform samples range from 0.48 to 0.87 ms for C++ and from 0.48
to 0.84 ms for Rust, so the difference between their medians is small compared with that
spread.

The warmed comparison reverses between hosts: OpenMP is about 1.53 times as fast as
Rayon on the M3 Max, while Rayon is about 1.64 times as fast as OpenMP on the Core
Ultra. At only 0.1–0.9 ms per pass, parallel-region entry and exit, chunk scheduling,
heterogeneous-core placement, cache state, and ordinary timing noise are material
parts of the result. This is consequently a useful parallel-overhead case, but not a
stable ranking of the languages or a measurement of scalar multiplication throughput.

The 100M investigation above also makes thermal and run-order state a plausible
contributor to this reversal. A complete 1,000-pass batch lasts only about 0.1–0.3
seconds, so it does not by itself demonstrate sustained thermal throttling. However,
back-to-back samples can inherit temperature, boost clocks, package power budgets,
and core-placement state from earlier benchmarks. Future repetitions of this short
case should therefore alternate implementation order and record the starting machine
state instead of assuming that five sequential process samples are independent.
