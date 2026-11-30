# Argument name lookup benchmarks

This reproduces the workload in [SweClockers post 21316263](https://www.sweclockers.com/forum/post/21316263):
50 named values, `key_0` through `key_49`, alternating `int32`, `double` and
`"some text value"`. Both GD C++ classes are measured as baselines against
gd-rs linear lookup and its existing `ahash` index.

[Results on all four CPUs](FOUR_CPUS.md), including 3900X and M6, are available
with [copyable BBCode](FOUR_CPUS.bbcode). The [Intel Broadwell report](BROADWELL.md)
has its host details. The Apple M1 results follow below.
The [M1 Clang comparison](M1_CLANG.md) adds a full Clang/libstdc++ table alongside
the original GCC results, including freshly measured Rust columns and a
controlled libc++ comparison.

Sources:

- [Rust fixture, verification and timing](rust/src/main.rs)
- [C++ compact/shared fixture, verification and timing](../cpp-reference/arguments_find_benchmark.cpp)
- [Sequential runner](run.py) and [summary generator](summarize.py)
- [gd-rs Arguments and ArgumentIndex implementations](../../src/arguments.rs)
- [Measured C++ arguments](https://github.com/codemopper/gd/blob/092802ac2518064eefe208786c2e5bb0273d75bc/source/gd_arguments.cpp)
  and [shared arguments](https://github.com/codemopper/gd/blob/092802ac2518064eefe208786c2e5bb0273d75bc/source/gd_arguments_shared.cpp)

## Debug the original forum test

Open [arguments-find.code-workspace](arguments-find.code-workspace) in VS Code:

```sh
code benches/arguments_find/arguments-find.code-workspace
```

Choose **GD TEST_CASE: stop in Compact next_s** or
**GD TEST_CASE: stop in Shared next_s** in Run and Debug, then press **F5**.
Each configuration builds the project and installs function breakpoints on all
`next_s` overloads for the selected variant. The Call Stack view shows the caller;
locals and GD source lines are available. The first stop is during the test's
`size()` verification, before its timed `find()` calls.

The workspace contains the benchmark project, C++ benchmark sources and upstream
GD sources. It has its own CMake settings and does not change the repository's
existing VS Code settings. CodeLLDB is required and recommended by the workspace.

The [test source](../cpp-reference/arguments_find_forum_test.cpp) reproduces
`TEST_CASE("[benchmark] arguments find", "[benchmark]")` from the forum post.
Catch2 supplies `TEST_CASE` and `CHECK`; `gd::benchmark::run_s()` does the timing.
The test body retains the original counts and lookup loops.

Both the test and GD are built with `-O0 -g3 -fno-omit-frame-pointer -fno-inline`,
with assertions enabled. macOS also gets a dSYM bundle. These debug timings are
for stepping through code and are not the performance results below.

```sh
cd benches/arguments_find/cpp
cmake --preset debug-forum
cmake --build --preset debug-forum
```

The binary is `target/arguments-find/debug/gd_arguments_find_forum_test`.
The optional `ARGUMENTS_FIND_FORUM_TEST` CMake switch fetches pinned Catch2 3.8.1;
it is disabled in the regular timing builds. The debug test passed its assertions,
and LLDB stops inside both Compact and Shared `next_s` were verified.

## Apple M1 results

Measured on **2026-11-02**, `192.168.50.100`, Apple M1 running Asahi Linux.
All numbers are **nanoseconds per lookup; lower is better**. Each cell is the
arithmetic mean of eight independent batch means. No index construction is
included in indexed lookup times.

| Scenario | C++ compact | C++ shared | gd-rs linear | gd-rs ahash |
|---|---:|---:|---:|---:|
| All 50 names, average | 147.85 | 189.13 | 73.48 | 10.91 |
| First name | 4.77 | 4.98 | 4.30 | 8.41 |
| Last name | 283.24 | 375.95 | 143.58 | 8.61 |
| Missing name, full scan for linear lookup | 281.49 | 300.92 | 58.94 | 5.32 |

For this workload, gd-rs linear lookup takes about half as long as C++ compact
for hits across the collection and for the last key. The ahash index is about
6.7 times as fast as gd-rs linear lookup across all names, 16.7 times as fast for
the last key, and 11.1 times as fast for the missing key. A first-key linear
lookup remains faster than hashing.

Index **construction plus destruction** takes **850 ns** on average
(798–906 ns across eight batch means). That is separate from the lookup table.
For the uniform hit workload, the measured lifecycle cost is recovered after
approximately `850 / (73.48 - 10.91) = 14` lookups. This estimate applies to these
50 entries and hot-cache timings; first-key-only queries have no such crossover.
The index allocates additional storage and borrows the immutable Arguments.

```rust
let index = arguments.index(); // existing gd-rs ArgumentIndex using ahash
let argument = index.get_named("key_49");
```

The C++ shared representation is slower than compact on this M1: approximately
28% for all-name lookup, 33% for the last key, and 7% for the missing key.
The second complete execution confirmed the first. These classes differ in
decoding and scanning logic as well as alignment, so this does not isolate the
cost of alignment alone.

The min–max range of the **batch means**, not individual samples:

| Scenario | C++ compact | C++ shared | gd-rs linear | gd-rs ahash |
|---|---:|---:|---:|---:|
| All names | 146.60–148.93 | 187.42–190.25 | 72.79–74.75 | 10.07–12.22 |
| First | 4.36–5.11 | 4.70–5.57 | 4.01–4.75 | 8.07–8.80 |
| Last | 282.29–284.39 | 375.27–376.35 | 143.34–144.02 | 7.85–9.79 |
| Missing | 281.05–281.85 | 300.63–301.14 | 58.47–59.92 | 4.50–6.32 |

## C++ baseline using the posted inner loops

The main comparison adds per-lookup optimization barriers to both languages.
The C++ baseline was also run with the original inner loops: only the posted
volatile pointer checksum prevents elimination. Results are close to the guarded
C++ measurements, confirming that the barriers do not explain the Rust gains.

| Scenario | C++ compact, posted loop | C++ shared, posted loop |
|---|---:|---:|
| All names | 147.94 | 188.48 |
| First | 4.64 | 5.01 |
| Last | 283.36 | 376.68 |
| Missing | 281.10 | 300.70 |

## Storage for this fixture

| Representation | Used entry/buffer bytes | Reserved entry/buffer bytes |
|---|---:|---:|
| C++ compact | 964 | 1088 |
| C++ shared | 1324 | 1384 |
| gd-rs Arguments | 2400 | 2400 |

These figures exclude allocator metadata, object headers, query-name storage and
the ahash index. C++ shared additionally has a reference-counted buffer header.
Rust entries are 48 bytes each; the short names and 15-byte text values fit
inline. Its representation is a vector of owned typed values, not a packed byte
buffer, so this is a comparison of public lookup operations rather than an
identical-layout Rust translation.

`buffer_size()` gives C++ used bytes; `buffer_buffer_size()` gives capacity.
Shared uses 37.3% more buffer bytes than compact, while reserved capacity is
27.2% greater in this run. Those are different denominators and quantities.

## Method and provenance

- gd-rs source revision: `5fd2ef8`, with the new standalone benchmark sources.
- GD source revision: `092802ac2518064eefe208786c2e5bb0273d75bc`.
  Its argument headers, implementations and benchmark timing files are identical
  to upstream `c8897db009cfba0c0aba227f3164a4a3efcbd0bb`, checked on 2026-11-02.
  These timings retain their measured revision. The repository now points to
  `c8897db`; only `gd_table.h` differs between these GD revisions.
- Host: Apple M1, Linux `7.0.0-1002-asahi-arm`, AArch64. One worker pinned to
  CPU 4, a Firestorm performance core (maximum 2.988 GHz); governor `ondemand`.
  A two-second preconditioning loop runs on that CPU before each execution.
- C++: GCC/libstdc++ 15.2.0, `-O3 -DNDEBUG`; C++23 harness and C++20 GD core.
  Rust: rustc 1.99.1 / LLVM 23.1.1, release `opt-level=3`, one codegen unit.
  Neither language uses LTO or an architecture override. Rust has no optional
  gd-rs features enabled; ahash is version 0.8.12. Dependencies are locked in
  [rust/Cargo.lock](rust/Cargo.lock).
- Hot cache, no eviction. Four scenarios: one lookup of each of the 50 names,
  or 200 repetitions of the first, last or missing name.
- Each batch has three warmups and 10,000 timed samples. Clock overhead remains
  included and is amortized over the 50 or 200 lookups, as in the forum method.
- Within each round, execution order is compact, shared, Rust linear, Rust
  ahash, Rust ahash, Rust linear, shared, compact. Each batch is a fresh process
  with an independently verified fixture. Two rounds reverse scenario order;
  a second complete execution repeats the experiment. This gives eight batch
  means per implementation and scenario. C++ posted-loop baselines use ABBA.
- Per-lookup barriers make inputs and returned pointers opaque to the compiler.
  AArch64 disassembly confirms that both Rust variants retain the 200-iteration
  loops with a lookup call inside each iteration; C++ does likewise.
- Every batch checks all inserted values and missing-key behavior before timing.
  The hash index is checked to return the same argument references as linear
  lookup. Focused tests also cover duplicate-name first-match behavior.
- No sanitizers or unrelated heavy load were present during timing. All builds
  and correctness checks finished before measurement.

Raw CSVs and environment records are in [results/m1-20261102](results/m1-20261102/).
The larger local audit archive is
`target/arguments-find/m1-20261102/`, including build logs, source hashes,
disassembly and the source post.

## Reproduce on Linux

From the repository root, with the GD submodule initialized:

```sh
cmake -S benches/arguments_find/cpp -B target/arguments-find/cpp -DCMAKE_BUILD_TYPE=Release
cmake --build target/arguments-find/cpp --target arguments_find -j 4
cargo build --release --locked --manifest-path benches/arguments_find/rust/Cargo.toml
cargo test --release --locked --manifest-path benches/arguments_find/rust/Cargo.toml

python3 benches/arguments_find/run.py \
  target/arguments-find/cpp/arguments_find \
  benches/arguments_find/rust/target/release/arguments-find-bench \
  target/arguments-find/m1-run-1 --cpu 4 --samples 10000 --count 50 --rounds 2
python3 benches/arguments_find/run.py \
  target/arguments-find/cpp/arguments_find \
  benches/arguments_find/rust/target/release/arguments-find-bench \
  target/arguments-find/m1-run-2 --cpu 4 --samples 10000 --count 50 --rounds 2
python3 benches/arguments_find/summarize.py \
  target/arguments-find/m1-run-1/raw.csv target/arguments-find/m1-run-2/raw.csv
```

Choose an appropriate idle performance core on another host. Do not run build
commands concurrently with measurements. The output directories must not exist.

Validation completed: release fixture tests on M1 and macOS, Clippy with warnings
denied, Rust 1.86 compatibility check, formatting and Python syntax checks. The
macOS build adapts only a generated copy of GD's reporting helpers to resolve
Darwin `size_t` overload ambiguity. M1 Linux builds use unmodified GD. The
Broadwell GCC 13 build omits an unused `<print>` include from a generated header,
as described in the [Broadwell report](BROADWELL.md).
