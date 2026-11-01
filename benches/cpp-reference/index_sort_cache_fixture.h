// Shared, deterministic 10,000-row fixture for the cache experiments.
#pragma once
#include <cstdint>
#include <cstring>
#include <random>
#include <string>
#include <string_view>
#include "gd_table_column-buffer.h"

namespace index_sort_cache_fixture {
using table = gd::table::dto::table;
constexpr unsigned kRows = 10'000;
constexpr unsigned kWarmups = 3;

inline table EmptyTable() {
    return table((table::eTableFlagNull32 | table::eTableFlagRowStatus),
                 {{"uint64", 0, "C1"}, {"string", 8, "C2"}, {"double", 0, "C3"},
                  {"double", 0, "C4"}, {"int32", 0, "C5"}, {"uint32", 0, "C6"},
                  {"string", 50, "C7"}}, gd::table::tag_prepare{});
}

inline table MakeSource() {
    auto source = EmptyTable();
    source.reserve(kRows);
    std::mt19937_64 generator(42);
    std::uniform_int_distribution<std::uint64_t> integer(0, 1'000'000);
    std::uniform_real_distribution<double> real(0.0, 1'000.0);
    std::uniform_int_distribution<int> character('a', 'z');
    for (unsigned i = 0; i < kRows; ++i) {
        const auto row = source.row_add_one();
        // Set padding and unused inline string bytes deterministically, too.
        std::memset(source.row_get(row), 0, source.size_row());
        std::memset(source.row_get_meta(row), 0, source.size_row_meta());
        std::string short_string(8, ' '), suffix(25, ' ');
        for (auto& c : short_string) c = static_cast<char>(character(generator));
        for (auto& c : suffix) c = static_cast<char>(character(generator));
        const auto long_string = "01234567890123456789" + suffix;
        source.cell_set(row, 0u, integer(generator));
        source.cell_set(row, 1u, std::string_view(short_string));
        source.cell_set(row, 2u, real(generator));
        source.cell_set(row, 3u, real(generator));
        source.cell_set(row, 4u, static_cast<std::int32_t>(integer(generator) % 1000));
        source.cell_set(row, 5u, static_cast<std::uint32_t>(integer(generator) % 1000));
        source.cell_set(row, 6u, std::string_view(long_string));
    }
    return source;
}

}  // namespace index_sort_cache_fixture
