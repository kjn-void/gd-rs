// Reproduce https://www.sweclockers.com/forum/post/21315646 against pinned GD.
// This diagnostic returns 1 if proxy assignment fails to write the destination.
// CTest passes only when the assignment and the explicit-value control work.
#include <concepts>
#include <cstdint>
#include <iostream>
#include <stdexcept>
#include <string_view>
#include <type_traits>

#include "gd_table_column-buffer.h"

namespace {
using gd::table::dto::table;
using Proxy = gd::table::cell<table>;

void Require(bool value, const char* message) {
    if (!value) throw std::runtime_error(message);
}

void Initialize(table& source, table& target) {
    source.row_add(5);
    target.row_add(5);
    for (std::uint64_t row = 0; row < 5; ++row) {
        source[row, "C1"] = {"100", "100", "100"};
        target[row, "C1"] = {"1", "1", "1"};
    }
}

bool AllEqual(const table& target, std::uint64_t expected) {
    for (std::uint64_t row = 0; row < target.size(); ++row)
        for (unsigned column = 0; column < 3; ++column)
            if (target.cell_get_variant_view(row, column).as_uint64() != expected)
                return false;
    return true;
}

void Print(const char* label, const table& target) {
    std::cout << label << ": ";
    for (unsigned column = 0; column < 3; ++column)
        std::cout << target.cell_get_variant_view(0, column).as_uint64() << (column == 2 ? '\n' : ' ');
}
}  // namespace

// Keep the exact expression in a named function so Clang's AST can show the
// selected overload independently of the runtime destination-content checks.
void forum_assign(table& tableSet, table& tableGet, std::uint64_t uRow) {
    tableSet[uRow, "C1"] = tableGet[uRow, "C1"];
    tableSet[uRow, "C2"] = tableGet[uRow, "C2"];
    tableSet[uRow, "C3"] = tableGet[uRow, "C3"];
}

int main() {
    try {
        table tableGet(table::eTableFlagNull32 | table::eTableFlagRowStatus,
                       {{"string", 32, "C1"}, {"string", 32, "C2"}, {"string", 32, "C3"}},
                       gd::table::tag_prepare{});
        table tableSet(table::eTableFlagNull32 | table::eTableFlagRowStatus,
                       {{"uint64", 0, "C1"}, {"uint64", 0, "C2"}, {"uint64", 0, "C3"}},
                       gd::table::tag_prepare{});
        Initialize(tableGet, tableSet);
        Require(AllEqual(tableSet, 1), "Initializer-list assignment did not initialize the target");
        for (std::uint64_t row = 0; row < tableGet.size(); ++row) {
            for (unsigned column = 0; column < 3; ++column)
                Require(tableGet.cell_get_variant_view(row, column).as_string_view() == "100",
                        "Source is not initialized to 100");
        }

        Print("Before assignment", tableSet);
        for (std::uint64_t row = 0; row < tableGet.size(); ++row) forum_assign(tableSet, tableGet, row);
        Print("After exact forum assignment", tableSet);
        const bool assigned = AllEqual(tableSet, 100);
        if (!assigned) Require(AllEqual(tableSet, 1), "Unexpected partial writes in proxy assignment");

        // Observe a named lvalue proxy independently of the table. A built-in
        // proxy copy can make this handle point into the source table while
        // leaving the original target cell untouched.
        auto destination = tableSet[0, "C1"];
        const auto source = tableGet[1, "C2"];
        destination = source;
        std::cout << std::boolalpha
                  << "Named proxy now points into source table: " << (destination.m_ptable == &tableGet) << '\n'
                  << "Proxy is trivially copy-assignable: " << std::is_trivially_copy_assignable_v<Proxy> << '\n'
                  << "Proxy is trivially move-assignable: " << std::is_trivially_move_assignable_v<Proxy> << '\n'
                  << "is_table_cell recognizes its own proxy: " << gd::table::is_table_cell<Proxy> << '\n';

        // Explicitly extract a variant_view, selecting the existing value setter.
        for (std::uint64_t row = 0; row < tableGet.size(); ++row) {
            tableSet[row, "C1"] = tableGet[row, "C1"].get();
            tableSet[row, "C2"] = tableGet[row, "C2"].get();
            tableSet[row, "C3"] = tableGet[row, "C3"].get();
        }
        Print("After explicit .get() assignment", tableSet);
        Require(AllEqual(tableSet, 100), "Explicit value extraction did not write all 15 cells");
        std::cout << "Explicit .get() conversion verified for all 15 destination cells\n";
        if (!assigned) {
            std::cout << "BUG: proxy-to-proxy assignment left the destination table unchanged\n";
            return 1;
        }
    } catch (const std::exception& error) {
        std::cerr << error.what() << '\n';
        return 2;
    }
}
