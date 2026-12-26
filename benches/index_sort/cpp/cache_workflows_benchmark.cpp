// The three published C++ workflows, with preparation outside the timer.
// Both languages evict with two read/modify/write passes, in address order, over
// a buffer of the size that GD's all_s() flusher derives from the detected caches.
// Run with --eviction-bytes to print that size for the Rust benchmark.
#include <algorithm>
#include <array>
#include <bit>
#include <cstdint>
#include <cstdlib>
#include <iostream>
#include <iomanip>
#include <numeric>
#include <optional>
#include <stdexcept>
#include <string_view>
#include <tuple>
#include <vector>
#if defined(__APPLE__)
#include <pthread/qos.h>
#endif

#include "gd_benchmark.h"
#include "gd_table_row_iterator.h"
#include "index_sort_cache_fixture.h"
#include "soa_table_key_sort.h"

namespace {
using namespace index_sort_cache_fixture;
using Soa = soa_rows::Table<std::uint64_t, std::string, double, std::optional<double>,
                            std::optional<std::int32_t>, std::optional<std::uint32_t>, std::string>;
using Row = Soa::row_type;
// all_s() reads in scattered order by default. The Rust walk writes in address order.
gd::benchmark::flush_settings EvictionSettings() {
    auto settings = gd::benchmark::flush_settings::all_s();
    settings.m_eMode = gd::benchmark::enumFlushMode::write;
    settings.m_bScatter = false;
    return settings;
}

// The bytes that all_s() walks per pass: twice the combined size of all cache levels.
std::size_t EvictionBytes() {
    std::size_t levels = 0;
    for (int level = 1; level <= 3; ++level) levels += gd::benchmark::flusher::cache_size_s(level);
    return static_cast<std::size_t>(static_cast<double>(levels) * EvictionSettings().m_dOvershoot);
}

Row Read(const table& source, std::size_t r) {
    return {source.cell_get_variant_view(r, 0u).as_uint64(),
            std::string(source.cell_get_variant_view(r, 1u).as_string_view()),
            source.cell_get_variant_view(r, 2u).as_double(),
            source.cell_get_variant_view(r, 3u).as_double(),
            source.cell_get_variant_view(r, 4u).as_int32(),
            source.cell_get_variant_view(r, 5u).as_uint32(),
            std::string(source.cell_get_variant_view(r, 6u).as_string_view())};
}

std::uint64_t Text(std::string_view text) {
    if (text.empty()) return 0;
    const volatile char* data = text.data();
    std::uint64_t sum = static_cast<unsigned char>(data[text.size() - 1]);
    for (std::size_t i = 0; i < text.size(); i += 64) sum += static_cast<unsigned char>(data[i]);
    return sum;
}

void Warm(const table& source) {
    std::uint64_t sum = 0;
    for (std::uint64_t row = 0; row < source.size(); ++row) {
        sum += source.cell_get_variant_view(row, 0u).as_uint64();
        sum += Text(source.cell_get_variant_view(row, 1u).as_string_view());
        sum += std::bit_cast<std::uint64_t>(source.cell_get_variant_view(row, 2u).as_double());
        sum += std::bit_cast<std::uint64_t>(source.cell_get_variant_view(row, 3u).as_double());
        sum += static_cast<std::uint64_t>(source.cell_get_variant_view(row, 4u).as_int32());
        sum += source.cell_get_variant_view(row, 5u).as_uint32();
        sum += Text(source.cell_get_variant_view(row, 6u).as_string_view());
        gd::benchmark::do_not_optimize_s(source.row_get_meta(row)[0]);
    }
    gd::benchmark::do_not_optimize_s(sum);
}

void Warm(const Soa& source) {
    std::uint64_t sum = 0;
    for (std::size_t row = 0; row < source.size(); ++row) {
        sum += source.cell<0>(row) + Text(source.cell<1>(row));
        sum += std::bit_cast<std::uint64_t>(source.cell<2>(row));
        sum += std::bit_cast<std::uint64_t>(*source.cell<3>(row));
        sum += static_cast<std::uint64_t>(*source.cell<4>(row)) + *source.cell<5>(row);
        sum += Text(source.cell<6>(row));
    }
    gd::benchmark::do_not_optimize_s(sum);
}

std::vector<Row> Rows(const table& t) {
    std::vector<Row> rows;
    rows.reserve(t.size());
    for (std::size_t r = 0; r < t.size(); ++r) rows.push_back(Read(t, r));
    return rows;
}
std::vector<Row> Rows(const Soa& t) {
    std::vector<Row> rows;
    rows.reserve(t.size());
    for (auto row : t) rows.push_back(static_cast<Row>(row));
    return rows;
}

template <std::size_t Column, typename T>
void Verify(const T& target, const std::vector<Row>& reference) {
    auto rows = Rows(target);
    if (!std::is_sorted(rows.begin(), rows.end(), [](const Row& a, const Row& b) {
        return std::get<Column>(a) < std::get<Column>(b);
    })) throw std::runtime_error("Unsorted output");
    std::sort(rows.begin(), rows.end());
    if (rows != reference) throw std::runtime_error("Row loss or split columns");
    if constexpr (std::is_same_v<T, table>) {
        for (std::uint64_t r = 0; r < target.size(); ++r) {
            for (std::uint64_t b = 0; b < target.size_row_meta(); ++b) {
                if (target.row_get_meta(r)[b] != 0) throw std::runtime_error("Changed metadata");
            }
        }
    }
}

table IndexMaterialize(const table& input, unsigned column) {
    std::vector<std::uint64_t> order(input.size());
    std::iota(order.begin(), order.end(), std::uint64_t{0});
    table_rows::WithLess(input, column, [&](auto less) {
        std::sort(order.begin(), order.end(), [&](auto a, auto b) {
            return less.Key(input.row_get(a)) < less.Key(input.row_get(b));
        });
    });
    auto output = EmptyTable();
    output.reserve(input.size());
    output.set_row_count(input.size());
    for (std::size_t r = 0; r < order.size(); ++r) {
        std::memcpy(output.row_get(r), input.row_get(order[r]), input.size_row());
        std::memcpy(output.row_get_meta(r), input.row_get_meta(order[r]), input.size_row_meta());
    }
    return output;
}

void Print(const char* method, unsigned column, bool cold, const gd::benchmark::result& result) {
    std::cout << method << ',' << column << ',' << (cold ? "cold" : "warm") << ','
              << result.iterations() << ',' << result.mean() << ',' << result.min_time() << ','
              << result.max_time() << ',' << result.standard_deviation() << '\n' << std::flush;
}

template <std::size_t Column>
void RunColumn(const table& source, const Soa& soa, const std::vector<Row>& reference,
               gd::benchmark::flusher& eviction, unsigned samples, unsigned rotation) {
    auto target = EmptyTable();
    target.reserve(source.size());
    Soa soa_target;
    soa_target.reserve(soa.size());
    soa_rows::KeySortWorkspace<Column, Soa> workspace(soa.size());
    workspace.sort_into(soa, soa_target); // Establish reusable output capacity before timing.
    for (unsigned m = 0; m < 3; ++m) {
        const unsigned method = (m + rotation) % 3;
        for (unsigned n = 0; n < 2; ++n) {
            const bool cold = (n + rotation + Column + method) % 2 != 0;
            auto setup = [&] {
                if (method == 2) { Warm(soa); Warm(soa_target); }
                else { target.row_clear(); target.append(source); Warm(target); }
            };
            auto run = [&] {
                if (method == 0) target.sort(Column, true, 0, target.size(), gd::table::tag_sort_key{});
                else if (method == 1) target = IndexMaterialize(target, Column);
                else workspace.sort_into(soa, soa_target);
                gd::benchmark::do_not_optimize_s(target);
                gd::benchmark::do_not_optimize_s(soa_target);
            };
            const auto result = gd::benchmark::run_prepared_s(setup, run, cold ? &eviction : nullptr, samples, kWarmups);
            Print(std::array{"cpp_gd_key", "cpp_std_index", "cpp_soa"}[method], Column, cold, result);
            if (method == 2) Verify<Column>(soa_target, reference);
            else Verify<Column>(target, reference);
        }
    }
}

void Probe(gd::benchmark::flusher& eviction, unsigned samples, unsigned rotation) {
    constexpr unsigned count = 512, stride = 16;
    std::vector<std::uint64_t> data(count * stride);
    std::vector<unsigned> order(count);
    std::iota(order.begin(), order.end(), 0);
    std::mt19937 random(42);
    std::shuffle(order.begin(), order.end(), random);
    for (unsigned i = 0; i < count; ++i) data[order[i] * stride] = order[(i + 1) % count] * stride;
    auto traverse = [&] {
        std::uint64_t position = 0;
        for (unsigned i = 0; i < count; ++i) position = data[position];
        asm volatile("" : "+r"(position) : : "memory");
        return position;
    };
    auto warm = [&] { for (unsigned n = 0; n < 4; ++n) gd::benchmark::do_not_optimize_s(traverse()); };
    for (unsigned n = 0; n < 2; ++n) {
        const bool cold = (n + rotation) % 2 != 0;
        Print("cpp_probe", 0, cold, gd::benchmark::run_prepared_s(warm, traverse, cold ? &eviction : nullptr, samples, kWarmups));
    }
}
}  // namespace

int main(int argc, char** argv) {
    try {
        if (argc > 1 && std::string_view(argv[1]) == "--eviction-bytes") {
            std::cout << EvictionBytes() << '\n';
            return 0;
        }
        const unsigned samples = argc > 1 ? std::stoul(argv[1]) : 100;
        const unsigned rotation = argc > 2 ? std::stoul(argv[2]) : 0;
        if (samples == 0) throw std::runtime_error("Need measured samples");
#if defined(__APPLE__)
        if (pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE, 0) != 0 ||
            qos_class_self() != QOS_CLASS_USER_INTERACTIVE) {
            throw std::runtime_error("Cannot establish user-interactive QoS");
        }
        std::cout << "# workload_qos=user_interactive\n";
#endif
        std::cout << std::fixed << std::setprecision(3)
                  << "# rows=10000 eviction_bytes=" << EvictionBytes() << " passes=2 stride=" << gd::benchmark::flusher::line_size_s() << " warmups=3"
                  << " l1=" << gd::benchmark::flusher::cache_size_s(1)
                  << " l2=" << gd::benchmark::flusher::cache_size_s(2)
                  << " l3=" << gd::benchmark::flusher::cache_size_s(3) << '\n'
                  << "method,column,mode,samples,mean_ns,min_ns,max_ns,sd_ns\n";
        gd::benchmark::flusher eviction(EvictionSettings());
        eviction.flush();
        Probe(eviction, samples, rotation);
        const auto source = MakeSource();
        Soa soa;
        soa.reserve(source.size());
        auto reference = Rows(source);
        for (const auto& row : reference) soa.push_back(row);
        std::sort(reference.begin(), reference.end());
        [&]<std::size_t... C>(std::index_sequence<C...>) {
            (RunColumn<C>(source, soa, reference, eviction, samples, rotation), ...);
        }(std::make_index_sequence<7>{});
        std::cout << "# full-row and metadata verification passed\n";
    } catch (const std::exception& error) {
        std::cerr << error.what() << '\n';
        return 1;
    }
}
