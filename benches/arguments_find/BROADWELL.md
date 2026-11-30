# Argument name lookup on Intel Broadwell

Measured on **2026-11-02**, `192.168.50.44`, an Intel Core i7-5775C running
Ubuntu Linux. This uses the same 50-value fixture and protocol as the
[Apple M1 comparison](README.md).

Sources: [Rust linear and ahash benchmarks](rust/src/main.rs),
[C++ compact and shared benchmarks](../cpp-reference/arguments_find_benchmark.cpp),
[runner](run.py), [summary generator](summarize.py), and
[gd-rs argument implementations](../../src/arguments.rs).

## Results

**Nanoseconds per lookup; lower is better.** Each cell is the arithmetic mean
of eight independent batch means. Hash index construction is excluded from
lookup timing and measured separately.

| Scenario | C++ compact | C++ shared | gd-rs linear | gd-rs ahash |
|---|---:|---:|---:|---:|
| All 50 names, average | 171.84 | 180.28 | 94.96 | 19.38 |
| First name | 6.20 | 7.42 | 7.65 | 16.84 |
| Last name | 320.35 | 334.98 | 184.23 | 16.45 |
| Missing name | 314.65 | 318.68 | 73.81 | 10.22 |

The ahash index is **4.9 times as fast** as gd-rs linear lookup across all
names, **11.2 times** for the last key, and **7.2 times** for a missing key.
Linear lookup is faster for the first key; C++ compact is fastest in that case.
For all-name lookup, gd-rs linear takes 44.7% less time than C++ compact.

Index construction plus destruction takes **1135.85 ns** on average
(1128.89–1153.41 ns across eight batch means). For uniformly distributed hits,
the measured lifecycle cost is recovered after approximately
`1135.85 / (94.96 - 19.38) = 15.03`, or about **16 lookups** when rounded up.
The index uses additional memory and borrows the immutable Arguments.

C++ shared takes approximately 4.9% longer than compact across all names, 4.6%
longer for the last key, and 1.3% longer for a missing key on this host. This
comparison includes differences in decoding and scanning code; it does not
isolate alignment as the only variable.

## Variation between batches

Min–max of the eight batch means, in ns/find:

| Scenario | C++ compact | C++ shared | gd-rs linear | gd-rs ahash |
|---|---:|---:|---:|---:|
| All names | 171.10–173.26 | 179.22–181.97 | 93.95–97.30 | 18.91–19.82 |
| First | 6.20–6.21 | 7.41–7.42 | 7.63–7.71 | 16.35–17.64 |
| Last | 319.32–324.41 | 334.36–336.80 | 183.85–184.47 | 16.20–17.12 |
| Missing | 314.60–314.70 | 318.46–320.16 | 73.79–73.84 | 9.20–13.95 |

Each hash batch builds a fresh index with ahash's normal randomized state.
Table layout and collision behavior can therefore vary between processes.

## Original C++ inner loops

The principal comparison has per-lookup compiler barriers in both languages.
The C++ loops from the post were also measured with just their original
volatile pointer checksum:

| Scenario | C++ compact, posted loop | C++ shared, posted loop |
|---|---:|---:|
| All names | 172.26 | 181.12 |
| First | 6.20 | 7.44 |
| Last | 322.14 | 334.16 |
| Missing | 314.84 | 317.91 |

The close agreement shows that the added barriers do not explain the larger
differences between implementations. Disassembly confirms that repeated
lookups remain inside the 200-iteration loops in both languages.

## Build and measurement details

- CPU: Intel Core i7-5775C, Broadwell, four cores/eight threads, 3.30 GHz maximum
  with turbo disabled. One benchmark worker pinned to logical CPU 2; its sibling
  CPU 6 was idle. Governor `schedutil`; two seconds of preconditioning on CPU 2
  before each full execution.
- OS: Ubuntu Linux `6.8.0-138-generic`, x86-64.
- C++: GCC/libstdc++ 13.3.0, `-O3 -DNDEBUG`, C++23 harness and C++20 GD core.
- Rust: rustc 1.99.1 / LLVM 23.1.1, `opt-level=3`, one codegen unit, no optional
  gd-rs features. ahash 0.8.12, with the same [dependency lock](rust/Cargo.lock)
  as on M1. Neither language uses LTO or an architecture override.
- gd-rs revision: `5fd2ef8`, plus these benchmark sources. GD revision:
  `092802ac2518064eefe208786c2e5bb0273d75bc`; no upstream files were edited.
- GCC 13 lacks `<print>`. The [CMake recipe](cpp/CMakeLists.txt) generates a
  private copy of `gd_benchmark.h` with only its unused `#include <print>`
  removed, alongside a copy of `gd_benchmark.cpp`. The lookup and timing
  implementations are unchanged.
- Same hot-cache workload as M1: 50 mixed int32/double/string entries and three
  warmups followed by 10,000 samples per batch. All-name samples perform 50
  lookups; first/last/missing samples perform 200. Timer overhead remains included.
- Each round runs compact, shared, Rust linear, Rust ahash, Rust ahash, Rust
  linear, shared, compact. Each batch is a fresh verified process. Two rounds
  reverse scenario order; the complete experiment was then repeated. Each
  implementation/scenario has eight batch means. Original C++ loops use ABBA.
- All 50 values and missing-key behavior are checked before every batch. Hash
  results are checked against linear references. Rust release tests passed on
  this host, including duplicate-name first-match behavior. Both C++ fixtures
  passed before timing and are verified in every measured process.
- All compilation finished before measurement. No sanitizers or known unrelated
  heavy load were present. The source hashes were verified on the remote host.

The different C++ compiler versions on Broadwell and M1 are part of their
respective configurations. Cross-host differences cannot be attributed solely
to CPU architecture.

Raw CSVs, environment records, verification output, flags and source hashes:
[results/broadwell-20261102](results/broadwell-20261102/). The larger local audit
archive, including build logs and disassembly, is
`target/arguments-find/broadwell-20261102/`.

## Reproduce

Use the [shared build commands](README.md#reproduce-on-linux), then run on the
Broadwell host:

```sh
python3 benches/arguments_find/run.py \
  target/arguments-find/cpp/arguments_find \
  benches/arguments_find/rust/target/release/arguments-find-bench \
  target/arguments-find/broadwell-run-1 --cpu 2 --samples 10000 --count 50 --rounds 2
python3 benches/arguments_find/run.py \
  target/arguments-find/cpp/arguments_find \
  benches/arguments_find/rust/target/release/arguments-find-bench \
  target/arguments-find/broadwell-run-2 --cpu 2 --samples 10000 --count 50 --rounds 2
python3 benches/arguments_find/summarize.py \
  target/arguments-find/broadwell-run-1/raw.csv target/arguments-find/broadwell-run-2/raw.csv
```
