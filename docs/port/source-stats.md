# Source size and complexity

This page measures the `gd-rs` source tree and the pinned C++ GD source,
`99f5ec6f608f9ccda93f07b1ea1a583e25ba20c9`. It measures source shape, not implementation
quality or feature parity. The C++ tree contains systems that this crate does not port,
including ODBC, logging, console, filesystem, and COM-style routing. The inclusive C++ scope
adds the maintained benchmarks. The pinned GD revision has no `tests` directory, so its
test-inclusive scope equals the product scope.

Measured on 2026-12-26.

## Results

SLOC below means Lizard's non-comment source lines (`NLOC`): blank and comment-only
lines are excluded. Average cyclomatic complexity is the sum of per-function CCN
divided by the number of functions recognized by Lizard.

| Tree | Files | SLOC | Functions | Total CCN | Average CCN |
|---|---:|---:|---:|---:|---:|
| Rust product (`src`) | 36 | 10,704 | 370 | 982 | 2.65 |
| Rust product + tests (`src`, `tests`) | 57 | 17,113 | 594 | 1,435 | 2.42 |
| Rust product + tests + benchmarks (`src`, `tests`, `benches`) | 93 | 23,551 | 855 | 2,233 | 2.61 |
| C++ product (`source`) | 149 | 67,335 | 8,983 | 20,678 | 2.30 |
| C++ product + tests (`source`, `tests`; `tests` absent) | 149 | 67,335 | 8,983 | 20,678 | 2.30 |
| C++ product + tests + maintained benchmarks | 201 | 74,479 | 9,448 | 22,267 | 2.36 |

The Rust totals are **10,704 SLOC in `src`** and **23,551 SLOC including `tests` and
`benches`**. The `tests` tree has 6,409 SLOC and `benches` has 6,438 SLOC. Inline unit tests and
the doctest-only guide bridge inside `src` count in every Rust scope; the included Markdown
text does not. The maintained C++ benchmarks and verification programs have 7,144 SLOC. The
standalone cache-latency fixture has no Rust counterpart.

These totals do not establish the source size of an identical product. The Rust
crate implements a deliberately smaller surface, while
the C++ measurement includes unrelated and excluded subsystems. The figures are
useful as repository baselines and for tracking growth, but a subsystem-by-subsystem
comparison is required before attributing a size difference to language or design.

## Method

The measurement uses Lizard 1.17.31 for both languages. The selected files are:

- Rust: `*.rs` below `src`, optionally adding `tests` and `benches`;
- C++: `*.h`, `*.hpp`, `*.c`, `*.cc`, `*.cpp`, and `*.cxx` below the
  `external/gd/source`, optionally adding `external/gd/tests` and the matched references in
  `benches/cpp-reference` and `benches/index_sort/cpp`;
- excluded from both: documentation, manifests, build scripts, generated build
  output (including any `target` directory below `benches`), vendored dependencies, and every directory not named above.

Measure a clean checkout or Git export of the source being reported so unrelated
untracked files and local edits do not enter the published totals.

The product-only Rust measurement can be reproduced with:

```sh
python3 -m pip install --target /tmp/gd-code-metrics lizard==1.17.31
find src -type f -name '*.rs' | LC_ALL=C sort > /tmp/gd-rs-files.txt
PYTHONPATH=/tmp/gd-code-metrics python3 -m lizard \
  --languages rust --input_file /tmp/gd-rs-files.txt
```

Add `tests` and `benches` to the `find` roots for the inclusive Rust result. For C++,
run from `gd-rs`, replace the roots with
`external/gd/source benches/cpp-reference benches/index_sort/cpp` (add
`external/gd/tests` only when that directory exists), select the C/C++ suffixes listed
above, and use `--languages cpp`. The maintained C++ benchmark scope includes matched GD
references and standalone host fixtures; reports identify fixtures that have no Rust
counterpart.

If the GD working-tree checkout differs from the pinned revision above, export the
pinned `source` tree with `git archive` and measure that export instead. This keeps
the product scope tied to the committed submodule pointer.

Lizard assigns CCN 1 to a straight-line function and adds paths for recognized branches
and loops. Its parsers are language-aware but not compiler front ends. Macros can hide
control flow—especially Google Benchmark bodies—and generated or macro-expanded
complexity is not represented. Parser recovery can also change after a purely mechanical
file split without a change in behavior. Smaller modules can let Lizard recognize
functions it missed in larger files. Lizard 1.17.31's Rust parser also stops
recognizing functions after a lifetime parameter such as `<'a>`: it finds 1 of the 11
functions in `benches/string_transport.rs` and only 3 in `src/table/views.rs`. Rust
function counts and total CCN are therefore lower bounds, while SLOC is unaffected.
Consequently, the average is a repeatable
static-analysis indicator, not an exact count of runtime paths. Function count and total
CCN are included so rounding and shifts in the average remain visible.
