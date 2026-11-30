# M1 argument lookup with Clang

Measured on 2026-11-02 on the same Asahi Linux M1 as the [GCC results](FOUR_CPUS.md).
Access: `192.168.0.5` (M6), then `172.30.30.6` (M1).
Times are nanoseconds per lookup; lower is better. Each cell is the arithmetic
mean of **16 batch means**, from four complete executions. No samples or batches
were discarded. Hash-index construction is excluded from lookup timing.

Sources: [C++ fixture](../cpp-reference/arguments_find_benchmark.cpp),
[Rust fixture](rust/src/main.rs), [runner](run.py), [summary generator](summarize.py).
[Copyable BBCode](M1_CLANG.bbcode) and [raw results](results/m1-clang-20261102/).

| Scenario | C++ compact | C++ shared | gd-rs linear | gd-rs ahash |
|---|---:|---:|---:|---:|
| All 50 names, average | 135.41 | 158.06 | 74.26 | 12.91 |
| First name | 4.40 | 4.28 | 4.44 | 8.25 |
| Last name | 263.01 | 306.04 | 143.70 | 8.86 |
| Missing name | 267.20 | 252.21 | 58.91 | 5.17 |

Index construction plus destruction: **0.836 µs**.

The Rust binary is identical to the earlier GCC experiment; Rust was rerun with
the Clang baseline. The all-name ahash average includes one unusually slow batch
at **37.94 ns**, versus **9.57–12.46 ns** for the other 15. The median batch mean
is **11.45 ns**. Two additional full executions were run to check this observation;
the table retains all four executions. The cause of that batch is not established.
Differences in Rust results are run variation, not an effect of the C++ compiler.

## C++ compared with the earlier GCC run

Both compilers use the same system **libstdc++ 15** and the same lookup fixture.
Percentages describe the reduction in lookup time with Clang.

| Scenario | GCC compact | Clang compact | Less time | GCC shared | Clang shared | Less time |
|---|---:|---:|---:|---:|---:|---:|
| All names | 147.85 | 135.41 | 8.4% | 189.13 | 158.06 | 16.4% |
| First | 4.77 | 4.40 | 7.8% | 4.98 | 4.28 | 14.1% |
| Last | 283.24 | 263.01 | 7.1% | 375.95 | 306.04 | 18.6% |
| Missing | 281.49 | 267.20 | 5.1% | 300.92 | 252.21 | 16.2% |

For missing keys, Shared changes from **6.9% slower** than Compact with GCC to
**5.6% faster** with Clang. It remains slower for all-name and last-name hits.
The first-key timings are short and show more relative batch variation; their
small differences should not be treated as equally strong evidence.

## Standard-library control

A separate experiment held the M1, OS, affinity and workload fixed while changing
compiler and standard library. Eight batch means per cell:

| Missing-key lookup | Compact | Shared |
|---|---:|---:|
| GCC 15.2 + libstdc++ 15 | 281.48 | 300.70 |
| Clang 21.1.8 + libstdc++ 15 | 267.05 | 252.10 |
| Clang 21.1.8 + libc++ | 265.05 | 256.28 |

The libc++ experiment uses version 21 headers and the available version 22 ABI
runtime libraries; exact packages and resolved libraries are recorded in the
[environment](results/m1-compiler-review-20261102/environment.json).
The `string_view` equality implementation is inline in the headers.

Switching libraries changes these Clang missing-key times by about 1–2%, and
Shared is faster with both. This control does not support the standard-library
implementation as the explanation for the much larger M6/macOS gap.
`key_missing` has length 11, while stored names have length 5 or 6, so every
comparison rejects the name by length without comparing its characters.

Explicit `-mcpu=apple-m1` tuning of both GD argument translation units was also
checked with each library. Shared remained faster: 251.31 vs 270.97 ns with
libstdc++, and 255.48 vs 272.00 ns with libc++.

These controls do not isolate the remaining differences between Apple Clang on
M6/macOS and Ubuntu Clang on M1/Linux, including the CPU itself. Assembly shows
different loop structures, but does not by itself quantify their timing impact.
A temporary M6 branch-forcing probe did not establish that conditional selection
alone causes the gap; no upstream source change or optimization is claimed.

[Control raw data, assembly and diagnostic runners](results/m1-compiler-review-20261102/).
The larger M6 probe archive is local at
`target/arguments-find/compiler-review-20261102/m6/`.

## Configuration and reproduction

- M1 Firestorm performance core, one worker pinned to CPU 4, governor `ondemand`.
  Two seconds of preconditioning before each complete execution. No cache eviction.
- C++: Ubuntu Clang 21.1.8, libstdc++ 15, `-O3 -DNDEBUG`, C++23 harness and C++20 GD.
  Default generic CPU target, no LTO or architecture override in the principal table.
- Rust: rustc 1.99.1 / LLVM 23.1.1, release opt-level 3, one codegen unit, no LTO,
  no optional gd-rs features, ahash 0.8.12. Same binary hash as the earlier M1 run.
- GD snapshot `092802ac2518064eefe208786c2e5bb0273d75bc`; the four argument
  headers/implementations and two benchmark files match current `c8897db`
  byte-for-byte. gd-rs is `5fd2ef8` plus the standalone benchmark sources.
- Fifty mixed named values. Three warmups and 10,000 timed samples per batch;
  50 finds per sample for all-name lookup, 200 for first, last and missing.
  Two mirrored rounds per execution, four complete executions. Every process
  verifies its fixture and results before timing. All checks passed.
- Per-lookup compiler barriers in both languages. The raw results also include
  the C++ posted loops without these added barriers.
- Clang needs a compatibility include for an unrelated GD header that uses
  unqualified `nullptr_t`. The generated header contains only
  `#include <cstddef>` and `using std::nullptr_t;`. GD sources are unchanged.
- The measured C++ harness predates the current Apple-only QoS additions.
  Those additions are compiled out on Linux; the [source diff](results/m1-clang-20261102/measured-harness-to-current.diff)
  and source hashes are retained. Full flags, binary hashes, environments,
  verification and process snapshots are in the raw-results directory.

With Clang 21 installed, from the repository root:

```sh
mkdir -p target/arguments-find/clang
printf '#include <cstddef>\nusing std::nullptr_t;\n' > target/arguments-find/clang/compat.h
cmake -S benches/arguments_find/cpp -B target/arguments-find/clang \
  -DCMAKE_BUILD_TYPE=Release -DCMAKE_C_COMPILER=clang-21 \
  -DCMAKE_CXX_COMPILER=clang++-21 \
  -DCMAKE_CXX_FLAGS="-include $PWD/target/arguments-find/clang/compat.h"
cmake --build target/arguments-find/clang --target arguments_find -j 4
cargo build --release --locked --manifest-path benches/arguments_find/rust/Cargo.toml
```

After builds complete, repeat the following with fresh output directories for
four executions:

```sh
python3 benches/arguments_find/run.py \
  target/arguments-find/clang/arguments_find \
  benches/arguments_find/rust/target/release/arguments-find-bench \
  target/arguments-find/clang-run-1 \
  --cpu 4 --samples 10000 --count 50 --rounds 2 --cpp-compiler clang++-21
```
