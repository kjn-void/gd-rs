# Argument lookup on four CPUs

Measured 2026-11-02. Times are nanoseconds per lookup, lower is better. The original four CPU tables use the arithmetic mean of eight batch means; the additional M1 Clang table uses 16. All use 10,000 timed samples per batch, 50 mixed values, and hot cache. Hash-index construction is excluded from lookup timing.

Sources: [Rust](rust/src/main.rs), [C++](../cpp-reference/arguments_find_benchmark.cpp), [runner](run.py). [Copyable BBCode](FOUR_CPUS.bbcode).

## 3900X — 192.168.50.143

| Scenario | C++ compact | C++ shared | gd-rs linear | gd-rs ahash |
|---|---:|---:|---:|---:|
| Alla namn, snitt | 109.54 | 148.11 | 73.32 | 13.20 |
| Första namnet | 4.98 | 5.63 | 5.93 | 11.48 |
| Sista namnet | 202.70 | 289.32 | 133.55 | 11.37 |
| Saknat namn | 186.70 | 208.95 | 50.47 | 5.86 |

Index construction plus destruction: **0.771 µs**. [Raw results and environment](results/zen-20261102/).

## M6 — via 192.168.50.100 → 172.30.30.4

| Scenario | C++ compact | C++ shared | gd-rs linear | gd-rs ahash |
|---|---:|---:|---:|---:|
| Alla namn, snitt | 50.01 | 68.93 | 43.62 | 6.77 |
| Första namnet | 2.30 | 2.23 | 2.53 | 3.74 |
| Sista namnet | 94.64 | 106.86 | 88.67 | 4.06 |
| Saknat namn | 64.38 | 101.89 | 27.45 | 2.33 |

Index construction plus destruction: **0.383 µs**. [Raw results and environment](results/m6-20261102/).

## M1 — GCC 15.2 + libstdc++ 15

Original access: `192.168.50.100`. Current access: `192.168.0.5` → `172.30.30.6`.

| Scenario | C++ compact | C++ shared | gd-rs linear | gd-rs ahash |
|---|---:|---:|---:|---:|
| Alla namn, snitt | 147.85 | 189.13 | 73.48 | 10.91 |
| Första namnet | 4.77 | 4.98 | 4.30 | 8.41 |
| Sista namnet | 283.24 | 375.95 | 143.58 | 8.61 |
| Saknat namn | 281.49 | 300.92 | 58.94 | 5.32 |

Index construction plus destruction: **0.850 µs**. [Raw results and environment](results/m1-20261102/).

## M1 — Clang 21.1.8 + libstdc++ 15

Same Linux M1 and CPU 4, accessed through `192.168.0.5` → `172.30.30.6`.
Four complete executions, 16 batch means per cell. Rust was rerun using the same
binary as the earlier M1 experiment.

| Scenario | C++ compact | C++ shared | gd-rs linear | gd-rs ahash |
|---|---:|---:|---:|---:|
| Alla namn, snitt | 135.41 | 158.06 | 74.26 | 12.91 |
| Första namnet | 4.40 | 4.28 | 4.44 | 8.25 |
| Sista namnet | 263.01 | 306.04 | 143.70 | 8.86 |
| Saknat namn | 267.20 | 252.21 | 58.91 | 5.17 |

Index construction plus destruction: **0.836 µs**.
The ahash all-name mean includes one slow batch at 37.94 ns; the other 15 were
9.57–12.46 ns. No batches were discarded. [Method, GCC and libc++ comparisons](M1_CLANG.md),
[raw results and environment](results/m1-clang-20261102/).

## i7-5775C — 192.168.50.44

| Scenario | C++ compact | C++ shared | gd-rs linear | gd-rs ahash |
|---|---:|---:|---:|---:|
| Alla namn, snitt | 171.84 | 180.28 | 94.96 | 19.38 |
| Första namnet | 6.20 | 7.42 | 7.65 | 16.84 |
| Sista namnet | 320.35 | 334.98 | 184.23 | 16.45 |
| Saknat namn | 314.65 | 318.68 | 73.81 | 10.22 |

Index construction plus destruction: **1.136 µs**. [Raw results and environment](results/broadwell-20261102/).

## Configuration

| CPU | C++ compiler | Rust | Scheduling |
|---|---|---|---|
| Ryzen 9 3900X | c++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0 | rustc 1.99.1 (58cf8f9c3 2026-10-13) | CPU 4, schedutil |
| Apple M6 | Apple clang version 21.0.0 (clang-2100.3.34.2) | rustc 1.99.1 (58cf8f9c3 2026-10-13) | User-interactive QoS verified in both executables; no hard affinity |
| Apple M1 | c++ (Ubuntu 15.2.0-16ubuntu1) 15.2.0 | rustc 1.99.1 (58cf8f9c3 2026-10-13) | CPU 4, ondemand |
| Apple M1, Clang comparison | Ubuntu Clang 21.1.8 + libstdc++ 15 | rustc 1.99.1 (58cf8f9c3 2026-10-13) | CPU 4, ondemand |
| Intel i7-5775C | c++ (Ubuntu 13.3.0-6ubuntu2~24.04.1) 13.3.0 | rustc 1.99.1 (58cf8f9c3 2026-10-13) | CPU 2, schedutil |

C++ uses `-O3 -DNDEBUG`, with a C++23 harness and C++20 GD core. Rust uses opt-level 3 and one codegen unit, without optional gd-rs features. Neither language uses LTO or architecture overrides. The Rust dependency lock is shared across hosts; ahash is 0.8.12. These measurements use GD `092802ac2518064eefe208786c2e5bb0273d75bc` and gd-rs `5fd2ef8` plus these benchmark sources. The pinned submodule, `99f5ec6`, has different argument and benchmark-timing sources, so a run from this checkout does not measure the same C++ code.

Each original host configuration ran two complete executions, each containing two rounds with mirrored implementation order. The added M1 Clang configuration ran four complete executions. The principal table uses per-lookup compiler barriers in both languages; the raw records also contain the C++ loops from the post without those added barriers. Every process verified all values and missing-key behavior before timing. Hash results were checked against the linear argument references. All host correctness tests passed.

The M6 was accessed through M1 and used a generated GD reporting source with explicit uint64 casts for Darwin size_t. Its animated wallpaper was temporarily paused during measurement and resumed afterward. Broadwell omits an unused `<print>` include from a generated header for GCC 13 compatibility. These adaptations leave the lookup and timing algorithms intact.

M6 has no hard CPU affinity. The different compilers, operating systems, scheduling policies and enabled target features are part of each configuration; cross-host differences are not a CPU-only comparison. Raw records retain batch variation.
