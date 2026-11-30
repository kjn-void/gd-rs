# GD cell-to-cell assignment check

Checked on 2026-11-02 against upstream main
[`c8897db009cfba0c0aba227f3164a4a3efcbd0bb`](https://github.com/codemopper/gd/commit/c8897db009cfba0c0aba227f3164a4a3efcbd0bb),
using the five-row, three-column setup from
[forum post 21315646](https://www.sweclockers.com/forum/post/21315646).
Upstream source files are unmodified. On 2026-11-30, `gd_cell_assignment_verify`
also passed against the current submodule revision,
[`99f5ec6f608f9ccda93f07b1ea1a583e25ba20c9`](https://github.com/codemopper/gd/commit/99f5ec6f608f9ccda93f07b1ea1a583e25ba20c9).

## Result

The direct proxy-to-proxy assignments write and convert the source values into
`tableSet`. All 15 destination cells become uint64 value 100. The explicit
`.get()` form also works.

```cpp
tableSet[uRow, "C1"] = tableGet[uRow, "C1"];
tableSet[uRow, "C2"] = tableGet[uRow, "C2"];
tableSet[uRow, "C3"] = tableGet[uRow, "C3"];
```

Both variables have the same C++ type, `gd::table::dto::table`, even though their
runtime schemas differ. The source columns contain strings and the destination
columns contain uint64 values.

## Assignment behavior

[`cell<TABLE>`](../../external/gd/source/gd_table.h) defines an explicit
non-template copy assignment operator:

```cpp
cell& operator=(const cell& source) {
    m_ptable->cell_set(m_uRow, m_uColumn, source.get(), tag_convert{});
    return *this;
}
```

It writes through the destination proxy rather than copying the proxy's table
pointer and coordinates. Declaring this copy assignment also suppresses implicit
move assignment. The defaulted copy constructor still copies a handle when a
proxy is constructed.

The diagnostic checks destination table storage directly through
`cell_get_variant_view`. It also confirms that assigning named lvalue proxies
preserves the destination proxy's table identity.

The separate cross-proxy-type assignment template is not exercised by the forum
example. Its `is_table_cell` constraint still does not recognize `cell<TABLE>`
because that proxy lacks the required `table_type` alias. The template also
still lacks a returned reference. The successful same-type operation does not
establish that cross-type proxy assignment works.

## Explicit value assignment

```cpp
tableSet[uRow, "C1"] = tableGet[uRow, "C1"].get();
tableSet[uRow, "C2"] = tableGet[uRow, "C2"].get();
tableSet[uRow, "C3"] = tableGet[uRow, "C3"].get();
```

`.get()` returns a `gd::variant_view`, selecting the value assignment overload.
Both forms call the destination table's setter with conversion enabled. The
sort fixtures use direct setters and are independent of this proxy syntax.

## Reproduction

[Diagnostic source](../cpp-reference/gd_cell_assignment_verify.cpp), built with
C++23 and Apple clang 21.0.0/libc++. It returns 1 if assignment fails, 2 if setup
or explicit value assignment fails, and 0 on success. It is registered in CTest.

```sh
cmake -S benches/index_sort/cpp -B target/index_sort/cache-macos \
  -DCMAKE_BUILD_TYPE=Release
cmake --build target/index_sort/cache-macos --target gd_cell_assignment_verify
target/index_sort/cache-macos/gd_cell_assignment_verify
ctest --test-dir target/index_sort/cache-macos --output-on-failure
```

Current validation logs are under `target/arguments-find/gd-upgrade-20261102/`.
The earlier revision's diagnostic outputs remain archived under
`target/index_sort/gd-proxy-review-20261101/` as historical reproduction evidence.
