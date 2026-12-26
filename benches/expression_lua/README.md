# gd-expression vs Lua benchmarks

This reproduces the benchmark in [SweClockers post 21324387](https://www.sweclockers.com/forum/post/21324387):
GD's Lua-like `gd::expression` engine against Lua, timed with `gd::benchmark`.
It covers three workloads:

- **Compilation**: `code::compile()` against `luaL_loadbuffer()`.
- **Execution** of an already compiled script: `code::execute()` against
  `lua_pcall()`.
- **Cold start**: create the engine, compile, execute and tear down.

Each workload runs on a small hand-written script (about 230 bytes) and a
generated large one (about 6,500 bytes: 20 functions, loops and `if` statements).
The generator emits the same program in gd and Lua syntax from one seeded random
sequence. Before any timing, the tests check that both engines produce the same
final `x`, `y` and `z`.

Sources:

- [Forum TEST_CASEs: verification and timing](../cpp-reference/expression_lua_forum_test.cpp)
- [CMake project](cpp/CMakeLists.txt) and [presets](cpp/CMakePresets.json)
- [Measured gd-expression sources](https://github.com/codemopper/gd/tree/99f5ec6/source/expression)
  at GD `99f5ec6`
- Optimized and fixed engine copy: `external/gd-opt`, which is **not part of this repository**
  (see [below](#the-engine-copy))
- [Fix tests and Lua oracle](cpp/expression_fixes_test.cpp), [differential checker](cpp/expression_diff.cpp)
  and [defect reproducers](cpp/expression_bugs.cpp)
- [Defects in the original engine and how the copy fixes them](BUGS.md)

gd-rs has no Lua-dialect script engine, so there is no Rust counterpart to these
cases. [`../expression.rs`](../expression.rs) covers single-expression evaluation only.

## The engine copy

`external/gd-opt` is a modified copy of GD `99f5ec6`. It is not committed here or upstream, so
a clone of this repository can build and run the original engine only. The CMake preset
`release-opt` needs the copy at `external/gd-opt`, and `release-fast` needs a second copy, with
a single-pass compiler, at `external/gd-fast`. The results for the copy below are recorded
measurements that this repository alone cannot reproduce.

## Original and optimized engine on Apple M6

In the copy, the `gd::expression` executor is optimized (described
[below](#optimized-engine)) and the defects in [BUGS.md](BUGS.md) are fixed. The original
engine is the unmodified `external/gd` submodule. Both builds run the same
[forum test source](../cpp-reference/expression_lua_forum_test.cpp) and pass all
38 assertions. The fixed build defines `GD_EXPRESSION_FIXED`, so the small
script's check expects Lua's `x == 12` (its `+=` assigns) instead of GD's `11`.

Measured on **2026-11-13**:

- **Host:** `192.168.0.5`, an otherwise idle Apple M6 (12 cores, 32 GiB) running
  macOS 27.0.1 (26A434). Load average stayed at 2.3 or below during the runs.
- **Toolchain:** Apple clang 21.0.0 (clang-2100.3.34.2), CMake 4.5.0. The CMake
  presets `release` (original) and `release-opt` (optimized and fixed) both use
  `-O3 -DNDEBUG`.
- **Lua:** the pinned 5.4.9 build from this project.
- **Threads:** single-threaded, no CPU pinning.

The original and fixed binaries ran alternately, eight times each. Each cell is
the median of the per-run medians from runs 2–8. Lower is better.

| Benchmark | Original GD | Optimized and fixed | Speed-up | Lua 5.4.9 | Fixed / Lua |
|---|---:|---:|---:|---:|---:|
| Compilation, small | 833 ns | 1,083 ns | 0.77× | 1,667 ns | 0.65× |
| Compilation, large | 27.3 µs | 30.0 µs | 0.91× | 50.2 µs | 0.60× |
| Execution, small | 1,375 ns | 84 ns* | 16.4× | 83 ns* | ~1.0×* |
| Execution, large | 738 µs | 58.8 µs | 12.6× | 64.6 µs | 0.91× |
| Cold start, small | 20.9 µs | 2.46 µs | 8.5× | 4.54 µs | 0.54× |
| Cold start, large | 763 µs | 88.9 µs | 8.6× | 120 µs | 0.74× |

\* `steady_clock` ticks every 41.67 ns, so 83–84 ns is two ticks and that ratio is
coarse.

Execution and cold start are about 9–16 times faster than the original, and the
fixed engine is at or below Lua's time in every execution and cold-start case.
Compilation is 9–23% slower than the original for two reasons. The copy's `compile()`
lowers the program for the fast executor, and it checks every expression's operand
counts, which removes the crashes.

The fixes cost some execution speed. An optimized-only variant, which keeps every
defect, takes 51.1 µs for large execution. The
difference is fix 9. The forum script's `delta` parameter does not exist before
each call, so the fixed engine removes it on every return (about 1,000 times per run) instead
of leaving it behind as null. With `delta` defined beforehand, the fixed engine is
faster than the optimized-only variant.

## Optimized engine

After a successful `compile()` or `compile_lua()`,
the copy's `gd_expression_code.cpp`
lowers the program into one flat instruction stream. `execute()` then runs that
stream instead of walking statements and re-evaluating token vectors:

- **Literals** are converted to values once, not by `std::stoll` on every
  evaluation.
- **Variables** become symbols. `execute()` caches each symbol's runtime slot on
  first use. The cache is dropped after anything that may reorder the runtime's
  variables: runtime methods, the find callback, and fallback statements. Removing
  a parameter on return adjusts the cached slots instead.
- **Operators** become opcodes. Int64/int64 and double/double operands are
  computed in place; every other combination calls the operator template,
  including its type conversion and error logging.
- **Fused instructions** cover `var op const`, `var op var`, assignment of an
  operation result straight into the variable slot (`x = x + 1`), and
  compare-and-branch for conditions.
- **Control flow** and script function calls are instructions too. Parameter
  save and restore uses symbols and an inline frame stack.
- **Fallback:** a token vector that cannot be lowered runs through
  `token::calculate_s` from a fallback instruction. That covers literals that fail
  to convert, for example.

Compile-side changes:

- Runtime `token_type_s("…")` string compares are replaced with their enum
  constants.
- Literals are parsed with `std::from_chars`.
- The infix scratch buffer is reused across expressions.
- The statement vector is reserved from the line count.
- The symbol and segment tables share the instruction allocation.

### Verification

Three checks cover the fixed copy:

1. **Defect tests and a Lua oracle.**
   [`expression_fixes_test.cpp`](cpp/expression_fixes_test.cpp) has one test per
   fix, with exact expected results. It also generates 6,000 programs, each in gd
   and Lua syntax. Their meaning is identical in both languages:
   - wrapping integer `+ - * & | << >>` and unary `-` and `~`;
   - parenthesized comparisons, `&&`/`and` and `||`/`or`;
   - `if`/`else`, `while`, numeric `for` counting up or down;
   - compound assignment, comments, and functions with private parameters.

   gd `compile`, gd `compile_lua` and Lua 5.4.9 must agree on `x`, `y` and `z`.
   All 18 test cases (54,112 assertions) pass.
2. **Unchanged behaviour elsewhere.** The [differential checker](cpp/expression_diff.cpp)
   prints everything observable about each script, including:
   - the compile and execute results and their error text;
   - the last value;
   - every runtime variable, with its variant index;
   - the runtime error log;
   - crashes and timeouts.

   Each script runs twice on one runtime and then on a copy of the code. With 4,800
   random scripts (6,082 cases), all 1,200 forum-style and 4,800 random scripts
   were byte-identical between the original and the fixed copy. The random
   generator avoids only the shapes the fixes change on purpose. The 22
   hand-written cases that differ are each one of the defects; see
   [BUGS.md](BUGS.md#behaviour-differences-in-the-fixed-copy).
3. **Sanitizers.** The fixed copy was built with ASan and UBSan, and both suites
   above ran with no reports. The optimized-only variant
   reports two errors, both from `x = 1 ++ 2`.

With both engines available:

```sh
cd benches/expression_lua/cpp
cmake --preset release && cmake --build --preset release
cmake --preset release-opt && cmake --build --preset release-opt
../../../target/expression-lua/release-opt/gd_expression_fixes_test
../../../target/expression-lua/release/gd_expression_diff 4800 > original.txt
../../../target/expression-lua/release-opt/gd_expression_diff 4800 > fixed.txt
diff original.txt fixed.txt
```

The checks passed on both the M3 Max and the M6.

## Test source fidelity

The six `TEST_CASE` bodies match the forum post. Only `clang-format` and the
include block were changed:

- The post's unused GD includes are dropped: utf8, arguments, cli options, file,
  variant, table, io streams and `gd_expression_method_02.h`. So is its
  project-local `main.h`.
- `catch2/catch_amalgamated.hpp` becomes `catch2/catch_test_macros.hpp` from the
  pinned Catch2 package.
- The standard headers the post got transitively (`<numeric>` for `std::iota`,
  `<iostream>` and so on) are listed explicitly.

The run reports **38 assertions in 6 test cases**, as in the post.

## Build and run

```sh
cd benches/expression_lua/cpp
cmake --preset release
cmake --build --preset release
../../../target/expression-lua/release/gd_expression_lua_forum_test "[benchmark]"
```

The project builds the GD sources through the shared
[GD build recipe](../cpp-reference/cmake/GdCore.cmake). It also fetches two
dependencies, each pinned by SHA-256:

- **Lua 5.4.9** from the [`lua/lua` v5.4.9 tag](https://github.com/lua/lua/tree/v5.4.9),
  built as a static C99 library with `LUA_USE_POSIX`. The interpreter, `luac` and
  `ltests.c` are left out.
- **Catch2 v3.8.1**.

The post says only "Lua 5.x", so the exact Lua version it measured is unknown.

`gd_benchmark.cpp` is compiled from a generated copy, as in
[`arguments_find`](../arguments_find/cpp/CMakeLists.txt). On Darwin, a `size_t`
argument is cast to `uint64_t` to resolve an overload ambiguity. The timing loop
is unchanged.

## Apple M3 Max results

Measured on **2026-11-13**:

- **Host:** Apple M3 Max (12 P-cores and 4 E-cores, 128 GiB), macOS (Darwin 27.2.0).
- **Compiler:** Apple clang 21.0.0 (clang-2100.4.1.1), libc++.
- **Flags:** CMake Release. GD and the test use `-O3 -DNDEBUG` (GD at `-std=c++20`,
  the test at `-std=c++23`). Lua uses `-O3 -DNDEBUG -std=c99`. No `-march` or
  `-mcpu` flags.
- **Threads:** single-threaded, no CPU pinning. The desktop session was running,
  with nothing occupying a core.
- **GD:** [`99f5ec6`](https://github.com/codemopper/gd/tree/99f5ec6).

The binary was run six times. The first run's small-script compile medians were
cold (2.9 µs for gd and 3.6 µs for Lua), so the table uses runs 2–6. The ranges
are the spread of the per-run medians. Lower is better.

| Benchmark | gd-expression | Lua 5.4.9 | gd / Lua | Post: gd / Lua |
|---|---:|---:|---:|---:|
| Compilation, small | 1.38–1.46 µs | 2.67–2.75 µs | 0.52× | 0.55× |
| Compilation, large | 48.8–49.8 µs | 76.8–78.4 µs | 0.63× | 1.1–1.2× |
| Execution, small | 2.21–2.25 µs | 125 ns* | ~18×* | ~16×* |
| Execution, large | 1.15–1.19 ms | 92.2–98.8 µs | 12–13× | 11–15× |
| Cold start, small | 34.2–35.0 µs | 7.71–7.92 µs | 4.4× | ~4.6× |
| Cold start, large | 1.21–1.25 ms | 178–193 µs | 6.5–6.9× | 6–7× |

\* `steady_clock` on Apple Silicon ticks at 41.67 ns (24 MHz). Lua's 125 ns
small-script execution is exactly three ticks in every run, so that ratio is coarse.
The post makes the same caveat about its 100 ns timer.

The post's ratios hold on M3 Max, with one exception. gd compiles the **large**
script about 1.6 times as fast as Lua here, but the post measured it 10–20%
slower. Execution remains the gap: 12–18 times Lua's time. Cold start for the
large script is dominated by that execution cost.
