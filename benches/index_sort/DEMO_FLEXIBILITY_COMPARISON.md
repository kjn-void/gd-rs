# GD flexibility compared with standard C++ SoA

The five examples in [forum post 21315646](https://www.sweclockers.com/forum/post/21315646)
set ten `C1` values to one. Examples 1–4 have direct equivalents using standard
containers and algorithms. Example 5 also parses a schema at runtime; a fixed
SoA struct has no such operation.

The schema is three nullable `uint64` columns named `C1`, `C3` and `C4`, plus row
status storage. The SoA below represents those explicitly. It initializes unused
cells to null; the posted GD examples do not all initialize unused cells.

## Shared setup

The repeated GD construction in examples 1–4 is abbreviated as:

```cpp
using gd::table::dto::table;
using U64 = std::uint64_t;

auto make_table = [] {
    return table(table::eTableFlagNull32 | table::eTableFlagRowStatus,
                 {{"uint64", 0, "C1"}, {"uint64", 0, "C3"}, {"uint64", 0, "C4"}},
                 gd::table::tag_prepare{});
};
```

The standard-library version uses a separate vector for each column:

```cpp
#include <algorithm>
#include <charconv>
#include <cstdint>
#include <optional>
#include <stdexcept>
#include <string_view>
#include <vector>

using U64 = std::uint64_t;
using Cell = std::optional<U64>;

struct SoA {
    std::vector<Cell> C1, C3, C4;
    std::vector<std::uint32_t> row_status;

    explicit SoA(std::size_t n = 0)
        : C1(n), C3(n), C4(n), row_status(n) {}

    void add_row(Cell c1 = {}, Cell c3 = {}, Cell c4 = {}) {
        C1.push_back(c1);
        C3.push_back(c3);
        C4.push_back(c4);
        row_status.push_back(0);
    }
};

U64 parse_u64(std::string_view text) {
    U64 value{};
    auto [end, error] = std::from_chars(text.data(), text.data() + text.size(), value);
    if (error != std::errc{} || end != text.data() + text.size())
        throw std::invalid_argument("invalid uint64");
    return value;
}
```

`parse_u64` preserves the string conversion performed in examples 1 and 3 for
valid unsigned decimal text. Its rejection of malformed input is explicit; it
is not a reproduction of GD's complete conversion rules. If the input is already
an integer, assign `U64{1}` directly on either side.

`std::optional` preserves nullability, but its memory layout differs from GD's
null bitmap. `add_row` is a small illustrative helper; a reusable container would
also encapsulate column lengths and handle partial allocation failure when
appending across multiple vectors.

## Side by side

Each row starts with a fresh table. Examples 1, 2 and 4 use `auto t = make_table();
t.row_add(10);` on the GD side and `SoA t(10);` on the standard-library side.
Example 3 starts empty on both sides.

| Example | GD | Standard C++ with the fixed SoA |
|---|---|---|
| 1. Assign converted text | `for (U64 i = 0; i < 10; ++i) t[i, "C1"] = "1";` | `for (std::size_t i = 0; i < 10; ++i) t.C1[i] = parse_u64("1");` |
| 2. Fill a column | `t.column_fill("C1", gd::variant_view(U64{1}));` | `std::ranges::fill(t.C1, U64{1});` |
| 3. Append a partial row with conversion | `for (int i = 0; i < 10; ++i) t.row_add({{"1"}}, gd::table::tag_convert{});` | `for (int i = 0; i < 10; ++i) t.add_row(parse_u64("1"));` |
| 4. Copy from a vector | `t.plant("C1", vOnes);` | `t.C1.assign(vOnes.begin(), vOnes.end());` |
| 5. Parse schema text and fill | Runtime schema constructor, then `t.column_fill(0, gd::variant_view(U64{1}));` | `SoA t(10); std::ranges::fill(t.C1, U64{1});` gives the same `C1` values for this fixed schema. Runtime schema parsing requires additional code. |

In example 4, both sides use `std::vector<U64> vOnes(10, 1);`. The destination
already has ten rows, so assigning its first column preserves the column lengths.
The assignment copies and converts `U64` elements to `std::optional<U64>`; it does
not transfer ownership of the vector's storage.

## What each example demonstrates

### Cell assignment

GD resolves the string column name at runtime and converts the supplied variant
to the column's declared type. The fixed struct selects the member at compile
time, and text conversion is an explicit function call. Both express this
particular assignment in one statement inside a loop.

Scalar assignment in the demo works. The separate proxy-to-proxy assignment
problem at GD revision `092802a` does not affect these string-literal assignments;
see [the cell assignment review](CELL_ASSIGNMENT_REVIEW.md).

### Column fill

Both calls perform a loop internally. The post's phrase “no loop at all” means
no loop written at the call site. GD's `column_fill` iterates through rows and
calls `cell_set`; `std::ranges::fill` assigns each element of the selected vector.

### Row append

The posted `row_add({{"1"}}, tag_convert{})` supplies the first column by
position. It contains no column name, despite the comment saying “by name”.
The SoA helper takes the same first-column value and appends nulls for the other
two columns.

### Copy a vector

`plant` handles runtime column selection and conversion. For the fixed schema,
`assign` is the standard-library equivalent of copying the input values into
the selected column. GD owns the common row-count invariant; this public struct
relies on the caller to preserve it.

### Runtime schema

The fifth GD example is:

```cpp
table t(table::eTableFlagNull32 | table::eTableFlagRowStatus,
        "uint64,C1;uint64,C3;uint64,C4",
        gd::table::tag_parse{}, gd::table::tag_prepare{});
t.row_add(10);
t.column_fill(0, gd::variant_view(U64{1}));
```

A fixed struct cannot acquire new member names or member types from a runtime
string. To support a runtime list of named, all-`uint64` columns with standard
containers, the representation could instead be:

```cpp
struct NamedColumn {
    std::string name;
    std::vector<Cell> values;
};

struct DynamicSoA {
    std::vector<NamedColumn> columns;
    std::vector<std::uint32_t> row_status;
};
```

That representation still needs a schema parser and name lookup. Mixed runtime
column types also need a `std::variant` of column vectors or type erasure. These
are capabilities GD supplies. Constructing `SoA t(10)` and filling `C1` matches
the fixed example's intended values, but does not reproduce that capability.

## The unused columns differ

Against GD revision `092802ac2518064eefe208786c2e5bb0273d75bc`, the null flags of
row zero are:

| Posted example | C1 | C3 null flag | C4 null flag |
|---|---|---|---|
| 1 | 1 | false | false |
| 2 | 1 | false | false |
| 3 | 1 | true | true |
| 4 | 1 | false | false |
| 5 | 1 | false | false |

For examples 1, 2, 4 and 5, `row_add(10)` does not initialize the numeric payloads
of `C3` and `C4`. Zero values observed in fresh allocation are not a guarantee.
Example 3 sets those cells to null. The demo checks the row count and only the
first and last `C1` values, so its assertions do not establish that all five
complete tables contain identical data.

For a defined comparison of all three columns, add GD rows using
`t.row_add(10, gd::table::tag_null{});` in examples 1, 2, 4 and 5. Then the unused
columns are null on both sides. Explicit null initialization is the chosen SoA
behavior throughout this comparison.

The original five GD examples and the five fixed-schema SoA counterparts were
compiled and run with Apple clang 21, C++23 and `-O3 -DNDEBUG`. All ten `C1`
values were checked in every table. The GD null flags were inspected without
reading untouched numeric payloads. No performance measurements are implied.
