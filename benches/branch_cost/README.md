# Cost of an `if`, by how predictable it is

This reproduces the benchmark in [SweClockers post 21331166](https://www.sweclockers.com/forum/post/21331166).
One loop runs over 1,048,576 bytes that are each 0 or 1 and takes one of two small
paths depending on the byte. Scenarios 2 to 5 run the same loop. They differ only
in the share of zeros (0%, 5%, 25% and 50%), which sets how often the branch
predictor guesses wrong. Scenario 1 is a separate loop with no `if`.
The post measured with MSVC `/O2` on an unnamed CPU.

Sources:

- [Forum TEST_CASE: data checks and timing](../cpp-reference/branch_cost_forum_test.cpp).
  The body is the post's code unchanged; only the include block differs.
- [CMake project](cpp/CMakeLists.txt) and [presets](cpp/CMakePresets.json)
- [The two loops alone, for comparing compiler output](codegen/kernel.cpp)
- Timing: [`gd::benchmark::run_s`](https://github.com/codemopper/gd/blob/99f5ec6/source/gd_benchmark.h)
  at GD `99f5ec6`

gd-rs has no counterpart: this measures the CPU and the compiler, not a GD or gd-rs API.

## Does the compiler keep the branch?

The post says the volatile store in each path stops the compiler from replacing the
`if` with branch-free code. **That does not hold for every compiler.** Merging
`puSink[0] = i` and `puSink[1] = i` into a single store `puSink[c] = i` still performs
exactly one volatile access per step, so the compiler is allowed to do it. Clang 18
does:

| Compiler | x86-64 | AArch64 |
|---|---|---|
| GCC 13.3 (x86-64 native, AArch64 cross), GCC 15.2 (AArch64), `-O2`/`-O3` | branch (`cmpb` + `je`) | branch (`cbz`) |
| Clang 21 (Apple 21.0.0, Ubuntu 21.1.8), `-O2`/`-O3` | branch (`cmpb` + `je`/`jne`) | branch (`cbnz`) |
| Clang 18.1.3, `-O2`/`-O3` | **no branch** with a constant count (as in the forum test) | **no branch** with a constant or variable count |

Every cell was read from the kernel. These cells were also confirmed in the
full forum test binary that was timed: GCC 13 and Clang 18 on both architectures,
Clang 21 on AArch64. GCC 15.2 was checked on the kernel only, because it crashes
building GD (see Hosts).

Clang 18 on x86-64 unrolls by two. In each copy, `setne` computes which slot to
store to, the store goes to `(%rsi,%r10,4)`, and `cmovne` picks either `acc ^ (i<<2)`
or `acc + (i<<1)`. On AArch64 it does the same with `cset`, `csel` and
`str w11, [x1, w13, uxtw #2]`. Both results are computed every step and one is kept.
The only branch left is the loop's back edge.

Apple Clang 21 and Ubuntu Clang 21 keep a real `cbnz`/`je` on both architectures,
including inside the full forum test binary. GCC keeps a branch everywhere.
MSVC was not checked.

Commands for the table, with the kernel in [codegen/kernel.cpp](codegen/kernel.cpp):

```sh
clang++ -std=c++20 -O3 -target x86_64-linux-gnu -c -o kernel.o benches/branch_cost/codegen/kernel.cpp
objdump -d --no-show-raw-insn -C kernel.o
```

Use `-target aarch64-linux-gnu` and an AArch64 `objdump` (or `llvm-objdump`) for ARM.
In the forum test binaries the count becomes the constant `0x100000` through
interprocedural constant propagation, which is why the kernel's callers pass it.

## Results

Measured on **2026-11-22**. All numbers are **nanoseconds per step; lower is
better**. Each cell is the median of five complete test executions. Each execution
already reports, per scenario, the mean of a forward and a reverse pass, each pass
being the median of 40 timed calls after 3 warm-up calls. "Per miss" is the post's
own formula: (scenario 5 − scenario 2) / 0.5.

| Host, core, compiler | 1 no if | 2 always 1 | 3 5% zeros | 4 25% zeros | 5 50% zeros | Per miss |
|---|---:|---:|---:|---:|---:|---:|
| Forum post, MSVC `/O2`, CPU not named | 0.36 | 0.43 | 0.65 | 1.59 | 2.78 | 4.7 |
| Core Ultra 5 225H, P-core, GCC 13.3 | 0.21 | 0.21 | 0.59 | 1.75 | 3.04 | 5.7 |
| Core Ultra 5 225H, E-core, GCC 13.3 | 0.25 | 0.33 | 0.64 | 1.86 | 3.32 | 6.0 |
| Core Ultra 5 225H, P-core, Clang 18.1.3 (no branch) | 0.32 | 0.44 | 0.42 | 0.43 | 0.42 | 0.0 |
| Core Ultra 5 225H, E-core, Clang 18.1.3 (no branch) | 0.35 | 0.72 | 0.72 | 0.72 | 0.72 | 0.0 |
| Cortex-A76 (RK3588), Clang 21.1.8 | 1.05 | 1.13 | 1.52 | 3.03 | 4.62 | 7.0 |
| Cortex-A76 (RK3588), GCC 13.3 cross | 1.04 | 0.90 | 1.23 | 2.56 | 4.30 | 6.8 |
| Cortex-A76 (RK3588), Clang 18.1.3 cross (no branch) | 1.13 | 1.63 | 1.63 | 1.63 | 1.63 | 0.0 |
| Apple M6, Apple Clang 21.0.0 | 0.42 | 0.25 | 0.41 | 1.11 | 2.02 | 3.6 |

Every execution passed all six assertions. In every cell, the slowest of the
five executions was at most 0.06 ns slower than the fastest.

### What the numbers show

- **When the branch exists, the post's model holds.** Computing the per-miss cost
  from the 5%, 25% and 50% scenarios separately gives nearly the same value. On the
  A76 it is 7.8, 7.6 and 7.0 ns with Clang 21 and 6.6, 6.6 and 6.8 ns with GCC 13;
  on the 225H E-core with GCC, 6.2, 6.1 and 6.0 ns. The cost grows linearly with
  the miss rate, as it should.
- **With Clang 18 there is no branch to measure.** Scenarios 2 to 5 take the same
  time, and the post's formula prints a miss cost of 0.0 ns. The table's "wrong
  guesses per 100 steps" column still shows 5, 25 and 50, because it is computed
  from the share of zeros, not counted.
- **Branch-free is not automatically faster.** On the P-core, Clang's branch-free
  loop (0.42 ns) is twice as slow as GCC's well-predicted branch (0.21 ns). It wins
  once more than about 4% of guesses are wrong. On the E-core the break-even is
  about 6.5% (0.72 vs 0.33 ns, at 6.0 ns per miss). On the A76 it is about 11%
  against GCC's branch (1.63 vs 0.90 ns, at 6.8 ns per miss).
- **Scenario 1 is not the same work as scenario 2.** It is a different loop:
  `acc += (i<<1) + v` with a store to `puSink[0]`, while scenario 2 always runs
  `acc ^= i<<2` with a store to `puSink[1]`. Whether it is faster or slower than
  scenario 2 depends on the compiler and the core. It is slower on Apple M6 with
  Clang (0.42 vs 0.25 ns) and on the A76 with GCC (1.04 vs 0.90 ns). It is equal
  on the 225H P-core with GCC, and faster on the A76 with Clang 21. The cause was
  not isolated. Clang's AArch64 version does two dependent adds on the accumulator
  per step, but GCC's A76 version does only one and is still slower than scenario 2.
  The post's "compared to no if" column is therefore not a clean measure of the
  `if`.
- **"A right guess costs nothing" is not quite true.** Scenario 2 is 1.2× scenario 1
  in the post, and 1.3× on the 225H E-core with GCC. A correctly predicted branch
  still costs instructions and branch-unit throughput.

## Follow-up: how long a pattern can the predictor learn?

The forum test cannot show how good a predictor is. Every byte is independent and
random, so no predictor can beat "always guess the more common value", and every CPU
ends up with the same miss rate. Only the cost of a miss differs. This follow-up
gives the predictor something it *can* learn: a random pattern of period L that
repeats end to end. Every period holds exactly L/2 zeros, so guessing the majority is
always wrong half the time. The only way to go faster is to memorize the sequence.
Sweeping L from 2 to 4M shows how long a sequence each CPU can remember.

Sources: [sweep](../cpp-reference/branch_pattern_sweep.cpp),
[summary and chart script](sweep_summary.py), [raw logs](results/20261122-sweep/).

Design:

- **Kernel.** One data-dependent branch per byte. Each path ends in its own
  `asm volatile` statement with a different template. A compiler may not execute such
  a statement speculatively and cannot merge two different ones. So it can neither
  turn the `if` into selects nor sink both paths into one. The branch stays a real
  conditional branch with every compiler used here, including Clang 18, which makes
  the forum loop branch-free. This was checked in the disassembly on each host.
- **Data.** For each L, the shuffled period is repeated whole to at least 1M steps
  (L steps for L above 1M), and each timed call runs through it once. The predictor
  therefore sees one continuous periodic stream across calls. Periods are 2^k and
  1.5·2^k, from 2 to 4M.
- **Scale.** The output is `fraction = (t − floor) / (ceiling − floor)`. The floor
  is an all-ones run with the same kernel, measured before and after each pass. The
  ceiling is L = 4M, which no CPU here can learn. So 0 means as fast as an always-taken
  branch, and 1 means as slow as random data.
- **Timing.** `gd::benchmark::run_s`: the median of 15 calls after 3 warm-up calls.
  There is a forward and a reverse pass over all periods, and their mean is taken.
  The program exits with an error instead of printing results if the ceiling costs
  less than 0.5 ns per step more than the floor, which would mean the branch is
  missing.
- **Runs.** Five runs per core with pattern seeds 1–5. Every value below is the median
  across seeds.

![Fraction of the random-data cost versus pattern length on seven cores](sweep.svg)

ns per step, with the fraction in parentheses:

| Period | M6 S-core | M4 P-core | Skymont | Lion Cove | Zen 2 | Cortex A76 | Cortex A55 |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 2 | 0.24 (-0.00) | 0.26 (0.00) | 0.39 (0.02) | 0.31 (0.04) | 0.45 (0.01) | 0.90 (0.00) | 2.86 (0.01) |
| 8 | 0.24 (0.00) | 0.26 (-0.00) | 0.41 (0.03) | 0.31 (0.04) | 0.52 (0.03) | 1.30 (0.11) | 2.89 (0.02) |
| 64 | 0.24 (-0.00) | 0.26 (0.00) | 0.47 (0.05) | 0.41 (0.08) | 0.67 (0.09) | 1.28 (0.11) | 4.47 (0.64) |
| 512 | 0.31 (0.03) | 0.38 (0.06) | 0.46 (0.05) | 0.44 (0.09) | 0.82 (0.15) | 1.31 (0.11) | 5.33 (0.97) |
| 1,024 | 0.36 (0.06) | 0.43 (0.08) | 0.47 (0.05) | 0.45 (0.09) | 0.87 (0.17) | 1.41 (0.14) | 5.38 (1.00) |
| 2,048 | 0.43 (0.10) | 0.56 (0.14) | 0.47 (0.05) | 0.47 (0.10) | 0.98 (0.21) | 1.68 (0.22) | 5.38 (0.99) |
| 4,096 | 0.49 (0.13) | 0.59 (0.16) | 0.47 (0.05) | 0.78 (0.22) | 1.12 (0.26) | 2.39 (0.42) | 5.41 (0.99) |
| 6,144 | 0.50 (0.13) | 0.61 (0.17) | 0.47 (0.05) | 1.19 (0.37) | 1.28 (0.32) | 2.98 (0.58) | 5.42 (1.00) |
| 8,192 | 0.51 (0.14) | 0.62 (0.17) | 0.52 (0.07) | 1.85 (0.62) | 1.47 (0.39) | 3.50 (0.73) | 5.39 (1.00) |
| 12,288 | 0.51 (0.14) | 0.62 (0.17) | 1.42 (0.36) | 2.16 (0.75) | 2.16 (0.66) | 3.89 (0.84) | 5.38 (0.99) |
| 16,384 | 0.50 (0.14) | 0.66 (0.19) | 2.13 (0.60) | 2.29 (0.79) | 2.72 (0.86) | 4.11 (0.90) | 5.40 (1.00) |
| 32,768 | 0.51 (0.14) | 1.43 (0.56) | 2.90 (0.85) | 2.51 (0.88) | 3.08 (1.00) | 4.28 (0.95) | 5.37 (0.99) |
| 49,152 | 0.59 (0.18) | 1.76 (0.71) | 3.05 (0.89) | 2.49 (0.87) | 3.08 (1.00) | 4.33 (0.96) | 5.40 (0.99) |
| 65,536 | 1.08 (0.44) | 2.07 (0.86) | 3.14 (0.92) | 2.51 (0.88) | 3.08 (1.00) | 4.36 (0.97) | 5.40 (1.00) |
| 98,304 | 1.54 (0.68) | 2.20 (0.93) | 3.20 (0.95) | 2.70 (0.95) | 3.08 (1.00) | 4.38 (0.98) | 5.41 (1.00) |
| 131,072 | 1.63 (0.73) | 2.23 (0.94) | 3.24 (0.96) | 2.78 (0.98) | 3.09 (1.00) | 4.40 (0.98) | 5.42 (1.00) |
| 262,144 | 1.97 (0.91) | 2.25 (0.95) | 3.29 (0.97) | 2.78 (0.98) | 3.08 (1.00) | 4.43 (0.99) | 5.39 (1.00) |
| 1,048,576 | 2.13 (0.99) | 2.28 (0.97) | 3.34 (0.99) | 2.81 (0.99) | 3.08 (1.00) | 4.46 (1.00) | 5.40 (1.00) |
| 4,194,304 | 2.15 (1.00) | 2.35 (1.00) | 3.37 (1.00) | 2.84 (1.00) | 3.08 (1.00) | 4.46 (1.00) | 5.39 (1.00) |

Where each core gets back to half of the random-data cost (interpolated in log L),
and the longest period at which it still stays at or below 0.2:

| Core | CPU | 50% point | Fraction ≤ 0.2 up to |
|---|---|---:|---:|
| M6 S-core | Apple M6 | ~73k branches | ~48k |
| M4 P-core | Apple M4 | ~31k | ~24k |
| Skymont | Core Ultra 5 225H E-core | ~14.5k | ~8k |
| Zen 2 | Ryzen 9 3900X | ~9.7k | ~1.5k |
| Lion Cove | Core Ultra 5 225H P-core | ~7k | ~3k |
| Cortex A76 | RK3588 big core | ~5k | ~1.5k |
| Cortex A55 | RK3588 little core | ~45 | ~24 |

What this shows:

- **Prediction capacity differs by three orders of magnitude.** The M6 S-core
  memorizes a random sequence about 2.3 times longer than the M4 P-core, 10 times
  longer than Lion Cove, 15 times longer than the A76, and 1,600 times longer than the
  A55. Skymont goes about twice as far as Lion Cove on the same chip. Zen 2 does not
  drop off a cliff the way the others do. It rises steadily, from 0.09 at 64 and 0.17
  at 1k to 0.39 at 8k, before its 50% point near 10k.
- **The A55 barely learns anything.** It is perfect up to a period of 8 and still
  under 0.2 at 24. By 512 it is at 0.97. Only very short repeating patterns are
  predicted well on this core.
- **The seeds agree.** All five seeds give the same picture. The largest
  seed-to-seed differences are on the steep parts of the curves, where a small shift
  in L moves the fraction a lot: 0.43 on the A55 at L = 48, 0.39 on the M6 at 128k,
  and 0.21 on Lion Cove at 12k.
- **The forum test's 1M of data was beyond every predictor here.** At 1M every core
  is at 0.97 or above. Its "too long to memorize" comment holds, and that is exactly
  why it measured only the cost of a miss.
- **"Learned" does not mean free.** Below the cliff, the fraction sits on a plateau
  above zero: for example about 0.11 on the A76 from L = 6, 0.05–0.09 on Skymont and
  Lion Cove, and 0.14 on the M6 between 4k and 48k. That is 0.08–0.4 ns per step. A
  miss costs 3.8–7.1 ns on these cores, so if the plateau were mispredictions alone
  it would mean a miss on about 1–7% of steps. It could also be a slower predictor
  stage or a front-end bubble. Separating the two needs hardware branch-miss counters,
  which were not read here.
- **The fraction is a time, not a miss count.** It shows how much of the random-data
  cost came back, whatever the cause. Converting it to a miss rate requires assuming
  that all of the extra time is mispredictions.

Compilers, all `-O3 -DNDEBUG`:

- **M6 and M4:** Apple Clang 21.0.0. The M6 binary was built on the M6. The M4
  binary was built on the local macOS 27.2.1 machine and copied over; it requires
  macOS 27.2 at minimum, which the M4 runs.
- **A76, A55 and Zen 2:** Ubuntu Clang 21.1.8, built on the host.
- **Lion Cove and Skymont:** GCC 13.3.0.

The branch was checked in the disassembly of every binary.

- **Pinning.** On Linux, `taskset` pins to Lion Cove CPU 2, Skymont CPU 6, A76 CPU 7,
  A55 CPU 0 and Zen 2 CPU 2 (its SMT sibling, CPU 14, was idle). macOS cannot pin a
  thread. The program sets and verifies user-interactive QoS, which places it on the
  fastest cores. The M6 has 2 Super, 4 Performance and 6 Efficiency cores, the M4 has
  4 Performance and 6 Efficiency cores. "S-core" and "P-core" name the top tier the
  QoS targets; which core ran each sample was not recorded.
- **Load.** The 1-minute load averages during the runs were 1.4–1.5 on the M6, 1.5–1.7
  on the M4, 1.3–1.4 on the Zen 2 and 1.0–1.3 on the 225H. The RK3588 runs (2.4–2.7
  for the A76, 4.3–5.3 for the A55) overlapped another user's compile jobs. Those
  jobs ran on A76 CPUs 4 and 5, not on the pinned CPU 7 or CPU 0, but they share the
  L3 and memory.
- **Seed agreement.** Between seeds, floors and ceilings varied by at most 0.03 ns on
  every core except the A55, where they varied by up to 0.09 ns (about 2%).
- **Duration.** Each sweep run takes about 3–6 s, and about 20 s on the A55.

```sh
cd benches/branch_cost/cpp
cmake --preset release && cmake --build --preset release
for s in 1 2 3 4 5; do taskset -c 2 ../../../target/branch-cost/release/branch_pattern_sweep $s; done > lion-cove.txt
python3 ../sweep_summary.py RESULTS_DIR sweep.svg   # one log per core, named as in sweep_summary.py
```

## Hosts

- **Core Ultra 5 225H** (`192.168.115.2`, `arrow`): Ubuntu 24.04.5, Linux
  7.0.0-42. `intel_pstate` with the `powersave` governor, `balance_performance` EPP,
  turbo on. Pinned with `taskset`: CPU 2 (P-core, 4.9 GHz max) and CPU 6 (E-core,
  4.4 GHz max). Clang 18.1.3 builds pass
  `--gcc-install-dir=/usr/lib/gcc/x86_64-linux-gnu/13`, because Clang otherwise picks
  GCC 14 headers that have no matching libstdc++. GCC builds use g++ 13.3.0. The
  1-minute load average was about 3 on 14 CPUs, partly from the build that had just
  finished; the pinned results varied by at most 0.06 ns across executions.
- **Cortex-A76** (Orange Pi 5 Plus, RK3588, `172.30.30.2` through `192.168.0.3`):
  Ubuntu 26.04.1, Linux 7.0.0-31 (64k pages), `ondemand` governor, pinned to CPU 7
  (A76, 2.4 GHz max). Ubuntu Clang 21.1.8 with libstdc++ 15, built on the host.
  1-minute load about 1.1–1.5.
  GCC 15.2 on this host stops with an internal compiler error (segfault) at
  `gd_expression_code.cpp:97`, with one job and 10 GiB free, so the GCC and Clang 18
  binaries were cross-compiled on the 225H and copied over. They use
  `aarch64-linux-gnu-g++-13` 13.3.0 and Clang 18.1.3 with that GCC's libstdc++,
  are statically linked, and use the toolchain files in [cpp/toolchains](cpp/toolchains/).
  The raw logs record each binary's SHA-256.
- **Apple M6** (`192.168.0.5`): macOS 27.0.1 (26A434), 12 CPUs, 32 GiB, Apple Clang
  21.0.0, CMake 4.5.0. macOS has no CPU pinning, so the default QoS was used.
  The 1-minute load average was 2.1, the idle baseline on this host (the busiest process was `airportd` at about 20% of one CPU).
- **Apple M4** (`192.168.115.101`, `Helium`, Mac16,10; sweep only): macOS 27.2
  (26B123), 4 Performance and 6 Efficiency cores, 16 GiB. No CMake there; the
  sweep binary was built locally with Apple Clang 21.0.0 and copied.
- **Ryzen 9 3900X** (`172.20.20.42`, `zen`; sweep only): Zen 2, 12 cores and 24 threads,
  Ubuntu 26.04.1, Linux 7.0.0-42, `acpi-cpufreq` with the `schedutil` governor, pinned to
  CPU 2. Ubuntu Clang 21.1.8 with libstdc++ 15, built on the host.
- **Cortex-A55** (the RK3588's little cores; sweep only): same board and binary as the
  A76, pinned to CPU 0 (A55, 1.8 GHz max).

All builds are CMake `Release` (`-O3 -DNDEBUG`). Each host got a copy of this tree
(GD `99f5ec6` working tree, this project and the test), so its own checkout was not
touched. On Linux, `gd_core` is built with a forced include that declares
`using std::nullptr_t;`. GD's `gd_com.h` uses an unqualified `nullptr_t`, which Clang
with libstdc++ does not provide. `gd_core` is not part of the timed code.

The local Apple M3 Max was under unrelated load (load average about 28), so it was
used only to build and to check codegen. Its timings are not reported.

## Reproduce

```sh
cd benches/branch_cost/cpp
cmake --preset release
cmake --build --preset release
taskset -c 2 ../../../target/branch-cost/release/gd_branch_cost_forum_test "[benchmark]"
```

Leave out `taskset` on macOS. For GCC on Linux, configure a separate build directory
with `CC=gcc CXX=g++ cmake -S . -B ../../../target/branch-cost/release-gcc -DCMAKE_BUILD_TYPE=Release`.
For the AArch64 cross builds on an x86-64 Ubuntu host with `g++-13-aarch64-linux-gnu`
installed, add `-DCMAKE_TOOLCHAIN_FILE=toolchains/aarch64-gcc13.cmake` or
`-DCMAKE_TOOLCHAIN_FILE=toolchains/aarch64-clang18.cmake`. The Clang 18 file also
needs `clang-18`.
Raw output of every execution, with the environment captured before and after, is in
[results/20261122](results/20261122/).
