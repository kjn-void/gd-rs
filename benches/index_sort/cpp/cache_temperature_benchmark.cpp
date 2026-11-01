// Review/reproduction of https://www.sweclockers.com/forum/post/21315519.
// Uses gd_benchmark.h/.cpp and native key sort from the same pinned GD checkout.
// The additional range mode is x86 only (CLFLUSH); elsewhere it is skipped.
#include <algorithm>
#include <array>
#include <atomic>
#include <chrono>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <iomanip>
#include <iostream>
#include <numeric>
#include <random>
#include <stdexcept>
#include <string>
#include <string_view>
#include <vector>

#if defined(__linux__)
#include <sched.h>
#elif defined(__APPLE__)
#include <pthread/qos.h>
#endif
#include <sys/resource.h>
#include <sys/wait.h>
#include <unistd.h>

#include "gd_benchmark.h"
#include "cache_flush.h"
#include "index_sort_cache_fixture.h"

namespace {
using namespace index_sort_cache_fixture;

enum class Mode { warm, walk, original_range, native_range };
constexpr std::array kModes{Mode::warm, Mode::walk, Mode::native_range};
const char* Name(Mode mode) {
    switch (mode) {
        case Mode::warm: return "warm";
        case Mode::walk: return "upstream_walk";
        case Mode::original_range: return "upstream_range";
        case Mode::native_range: return "native_range";
    }
    std::abort();
}

bool CheckRangeAccess() {
    // Probe in a child, then skip unavailable range cases while retaining the
    // independent warm/eviction-walk cases.
    if (!cache_flush::kAvailable) {
        std::cerr << "No address-based cache flush on this architecture; skipping native_range cases\n";
        return false;
    }
    const auto pid = fork();
    if (pid == -1) throw std::runtime_error("fork failed");
    if (pid == 0) {
        const rlimit no_core{0, 0};
        setrlimit(RLIMIT_CORE, &no_core);
        alignas(256) std::array<unsigned char, 1024> data{};
        cache_flush::Range(nullptr, 0);
        cache_flush::Range(data.data() + 3, 1);
        cache_flush::Range(data.data() + 3, data.size() - 7);
        _exit(data[0]);
    }
    int status = 0;
    if (waitpid(pid, &status, 0) != pid) throw std::runtime_error("waitpid failed");
    if (!WIFEXITED(status) || WEXITSTATUS(status) != 0) {
        std::cerr << "Address-based cache flush unavailable";
        if (WIFSIGNALED(status)) std::cerr << " (signal " << WTERMSIG(status) << ')';
        std::cerr << "; skipping native_range cases\n";
        return false;
    }
    return true;
}

void Pin(unsigned cpu) {
#if defined(__linux__)
    if (cpu >= CPU_SETSIZE) throw std::runtime_error("Invalid CPU");
    cpu_set_t mask;
    CPU_ZERO(&mask);
    CPU_SET(cpu, &mask);
    if (sched_setaffinity(0, sizeof(mask), &mask) != 0) {
        throw std::runtime_error("sched_setaffinity failed");
    }
#elif defined(__APPLE__)
    (void)cpu;
    // macOS has no public equivalent of Linux CPU pinning. Request foreground
    // QoS and report the absence of affinity instead of claiming a chosen core.
    if (pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE, 0) != 0) {
        throw std::runtime_error("pthread_set_qos_class_self_np failed");
    }
#endif
}

void Verify(const table& source, const table& target, unsigned column) {
    std::vector<std::uint64_t> order(source.size());
    std::iota(order.begin(), order.end(), std::uint64_t{0});
    std::stable_sort(order.begin(), order.end(), [&](auto a, auto b) {
        return source.cell_get_variant_view(a, column) < source.cell_get_variant_view(b, column);
    });
    if (target.size() != source.size()) throw std::runtime_error("Row count changed");
    for (std::size_t i = 0; i < order.size(); ++i) {
        if (std::memcmp(source.row_get(order[i]), target.row_get(i), source.size_row()) != 0 ||
            std::memcmp(source.row_get_meta(order[i]), target.row_get_meta(i), source.size_row_meta()) != 0) {
            throw std::runtime_error("Sorted row or metadata differs from stable reference");
        }
    }
}

void Print(const char* kind, unsigned column, Mode mode, const gd::benchmark::result& r) {
    std::cout << kind << ',' << column << ',' << Name(mode) << ',' << r.iterations() << ','
              << r.mean() << ',' << r.min_time() << ',' << r.max_time() << ','
              << r.standard_deviation() << '\n' << std::flush;
}

// One dependent random traversal through 512 cache lines (64 KiB). Preparation
// warms the same chain; compare the walk, original range and native range next.
// This is a sanity check on eviction effectiveness, independent of the sort.
void Probe(gd::benchmark::flusher& walk, unsigned iterations, unsigned rotation,
           bool range_available) {
    constexpr std::size_t count = 512;
    constexpr std::size_t stride = 128 / sizeof(std::uint64_t);
    std::vector<std::uint64_t> data(count * stride);
    std::vector<std::size_t> order(count);
    std::iota(order.begin(), order.end(), 0);
    std::mt19937 random(42);
    std::shuffle(order.begin(), order.end(), random);
    for (std::size_t i = 0; i < count; ++i) data[order[i] * stride] = order[(i + 1) % count] * stride;
    auto traverse = [&] {
        std::uint64_t index = 0;
        for (std::size_t i = 0; i < count; ++i) index = data[index];
        asm volatile("" : "+r"(index) : : "memory");
        return index;
    };
    constexpr std::array modes{Mode::warm, Mode::walk, Mode::original_range, Mode::native_range};
    for (unsigned n = 0; n < modes.size(); ++n) {
        const auto mode = modes[(n + rotation) % modes.size()];
        if (mode == Mode::native_range && !range_available) continue;
        auto setup = [&] {
            for (unsigned repeat = 0; repeat < 4; ++repeat) gd::benchmark::do_not_optimize_s(traverse());
            if (mode == Mode::original_range) gd::benchmark::flusher::flush_range_s(data.data(), data.size() * sizeof(data[0]));
            if (mode == Mode::native_range) cache_flush::Range(data.data(), data.size() * sizeof(data[0]));
        };
        Print("probe", 0, mode, gd::benchmark::run_prepared_s(setup, traverse,
              mode == Mode::walk ? &walk : nullptr, iterations, kWarmups));
    }
}
}  // namespace

int main(int argc, char** argv) {
    try {
        const unsigned cpu = argc > 1 ? std::stoul(argv[1]) : 4;
        const unsigned iterations = argc > 2 ? std::stoul(argv[2]) : 100;
        const unsigned rotation = argc > 3 ? std::stoul(argv[3]) : 0;
        if (iterations == 0) throw std::runtime_error("Need at least one sample");
        Pin(cpu);
        const bool range_available = CheckRangeAccess();
        std::cout << std::fixed << std::setprecision(3);
#if defined(__APPLE__)
        std::cout << "# affinity=none qos=user_interactive";
#else
        std::cout << "# cpu=" << cpu;
#endif
        std::cout << " native_range=" << (range_available ? "available" : "unavailable");
        if (range_available) std::cout << " line_bytes=" << cache_flush::LineSize();
        std::cout << " l1=" << gd::benchmark::flusher::cache_size_s(1)
                  << " l2=" << gd::benchmark::flusher::cache_size_s(2)
                  << " l3=" << gd::benchmark::flusher::cache_size_s(3)
                  << " rows=" << kRows << " warmups=" << kWarmups << '\n';
        std::cout << "kind,column,mode,samples,mean_ns,min_ns,max_ns,sd_ns\n";
        gd::benchmark::flusher walk(gd::benchmark::flush_settings::all_s());
        // Allocate/touch the eviction buffer before collecting any timings.
        walk.flush();
        Probe(walk, iterations, rotation, range_available);
        const auto source = MakeSource();
        auto target = EmptyTable();
        target.reserve(source.size());
        std::cout << "# row_bytes=" << source.size_row() << " meta_bytes=" << source.size_row_meta() << '\n';
        for (unsigned column = 0; column < 7; ++column) {
            for (unsigned n = 0; n < kModes.size(); ++n) {
                const auto mode = kModes[(n + rotation + column) % kModes.size()];
                if (mode == Mode::native_range && !range_available) continue;
                auto setup = [&] {
                    target.row_clear();
                    target.append(source);
                    if (mode == Mode::native_range) {
                        cache_flush::Range(target.row_get(0), target.size() * target.size_row());
                        cache_flush::Range(target.row_get_meta(0), target.size() * target.size_row_meta());
                    }
                };
                auto sort = [&] {
                    target.sort(column, true, 0, target.size(), gd::table::tag_sort_key{});
                    // Escape the actual table, as well as its constant row count.
                    gd::benchmark::do_not_optimize_s(target);
                    return target.size();
                };
                Print("sort", column, mode, gd::benchmark::run_prepared_s(setup, sort,
                      mode == Mode::walk ? &walk : nullptr, iterations, kWarmups));
                Verify(source, target, column);
            }
        }
        std::cout << "# stable row + metadata verification passed\n";
    } catch (const std::exception& e) {
        std::cerr << e.what() << '\n';
        return 1;
    }
}
