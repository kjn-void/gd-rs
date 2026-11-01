# GD cell-to-cell assignment check

Checked on 2026-11-01 against latest upstream
[`092802ac2518064eefe208786c2e5bb0273d75bc`](https://github.com/codemopper/gd/commit/092802ac2518064eefe208786c2e5bb0273d75bc),
using the exact five-row, three-column setup from
[forum post 21315646](https://www.sweclockers.com/forum/post/21315646).
The submodule revision is updated; upstream source files are unmodified.

## Result

The three proxy-to-proxy assignment statements do **not** write the values into
`tableSet`. All 15 destination cells remain at 1. Explicitly extracting the source
value with `.get()` writes and converts all 15 cells to uint64 value 100.

```text
Before assignment: 1 1 1
After exact forum assignment: 1 1 1
Named proxy now points into source table: true
Proxy is trivially copy-assignable: true
Proxy is trivially move-assignable: true
is_table_cell recognizes its own proxy: false
After explicit .get() assignment: 100 100 100
Explicit .get() conversion verified for all 15 destination cells
```

## Why

Both variables are `gd::table::dto::table`. Their different runtime schemas do
not change their C++ types. Their multidimensional subscript operators return the
same [`cell<table_column_buffer>` proxy](../../external/gd/source/gd_table_column-buffer.h).

[`cell<TABLE>`](../../external/gd/source/gd_table.h) does not declare a non-template
copy assignment operator. Its new assignment template does not suppress implicit
copy/move assignment; this follows the
[C++ special-member rules](https://eel.is/c%2B%2Bdraft/class.copy.assign).
For the exact expressions, Clang's AST selects:

```cpp
cell<table_column_buffer>& operator=(cell<table_column_buffer>&&) noexcept;
```

That implicit move assignment copies the table pointer, row and column members
into the temporary left proxy. It never calls `cell_set`. The temporary then goes
away. Assigning named lvalue proxies similarly copies the handle with implicit
copy assignment, which is why the diagnostic observes the destination handle
pointing into `tableGet` while the actual `tableSet` storage remains unchanged.

The new templated setter has two additional defects:

- Its constraint requires `T::table_type`, but `cell<TABLE>` has no such alias.
  Consequently `is_table_cell<cell<TABLE>>` is false, disabling that template.
- Its body lacks `return *this;`. That must be fixed before enabling the template;
  flowing off the end of this non-void function would be undefined behavior.

Adding only the missing alias or return does not fix same-type proxy assignment.
GD needs an explicit non-template copy assignment that writes the referenced cell
value, with appropriate self-assignment handling. It must not retain a defaulted
move assignment that merely rebinds the proxy; declaring the value-writing copy
assignment suppresses implicit move assignment. An explicitly defaulted copy
constructor can preserve intentional handle-copy construction without deprecated
implicit-copy-constructor warnings. Cross-table templates need a valid constraint
and a returned reference as well.

## Working workaround

```cpp
tableSet[uRow, "C1"] = tableGet[uRow, "C1"].get();
tableSet[uRow, "C2"] = tableGet[uRow, "C2"].get();
tableSet[uRow, "C3"] = tableGet[uRow, "C3"].get();
```

`.get()` returns a `gd::variant_view`, selecting the existing value assignment
operator, which calls `cell_set(..., tag_convert{})`. In this example it performs
the intended string-to-uint64 conversion. The original edit benchmark therefore
does not measure the intended cell transfer. The sort benchmarks use direct cell
setters and are separate from this proxy-assignment issue.

## Reproduction

[Diagnostic source](../cpp-reference/gd_cell_assignment_verify.cpp), built with
C++23 and Apple clang 21.0.0/libc++. It checks destination storage through
`cell_get_variant_view`, not through a potentially rebound proxy. An optimized
Release driver and an O0 driver reproduce the issue, using the upgraded Release
GD library. The diagnostic returns 1 to report the bug, 2 for a failed setup or
workaround check, and 0 if the intended assignment works.

```sh
cmake -S benches/index_sort/cpp -B target/index_sort/cache-macos \
  -DCMAKE_BUILD_TYPE=Release
cmake --build target/index_sort/cache-macos --target gd_cell_assignment_verify
target/index_sort/cache-macos/gd_cell_assignment_verify
```

The manual diagnostic is not registered as a passing CTest assertion of the broken
behavior. Existing sort/SoA/cache CTests pass against the updated checkout. Logs,
the exact selected-overload AST and outputs are retained under
`target/index_sort/gd-proxy-review-20261101/`. No GD source fix or commit was made.
