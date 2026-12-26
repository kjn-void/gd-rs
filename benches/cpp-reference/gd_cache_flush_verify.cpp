// Contract checks, explicit upstream bug reproducers, and eviction diagnostics.
// --verify is deterministic; --latency records observations, not a cache guarantee.
#include "gd_benchmark.h"
#include "gd_table_key_sort.h"
#include "cache_flush.h"

#include <array>
#include <cmath>
#include <cstdint>
#include <cstring>
#include <iomanip>
#include <iostream>
#include <limits>
#include <numeric>
#include <random>
#include <stdexcept>
#include <string_view>
#include <vector>
#include <sys/mman.h>
#include <sys/resource.h>
#include <sys/wait.h>
#include <unistd.h>
#if defined(__APPLE__)
#include <pthread/qos.h>
#endif

namespace {
using Bench = gd::benchmark;

void Require(bool valid, const char* message) {
    if (!valid) throw std::runtime_error(message);
}

struct Pages {
    std::size_t page = static_cast<std::size_t>(sysconf(_SC_PAGESIZE));
    unsigned char* data = static_cast<unsigned char*>(mmap(
        nullptr, 2 * page, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0));
    Pages() { Require(data != MAP_FAILED, "mmap failed"); }
    ~Pages() { munmap(data, 2 * page); }
    Pages(const Pages&) = delete;
    Pages& operator=(const Pages&) = delete;
};

template <typename Function>
int Child(Function run) {
    std::cout << std::flush;
    const auto pid = fork();
    Require(pid != -1, "fork failed");
    if (pid == 0) {
        const rlimit no_core{0, 0};
        setrlimit(RLIMIT_CORE, &no_core);
        try { run(); _exit(0); }
        catch (...) { _exit(70); }
    }
    int status;
    Require(waitpid(pid, &status, 0) == pid, "waitpid failed");
    if (WIFSIGNALED(status)) return 128 + WTERMSIG(status);
    return WEXITSTATUS(status);
}

void Verify() {
    auto settings = Bench::flush_settings::l1_s();
    settings.m_uL1Size = 32 * 1024;
    Bench::flusher eviction(settings);
    std::vector<unsigned char> input(4096, 0xa5);
    const auto expected = input;
    unsigned setups = 0, calls = 0;
    bool ready = false;
    auto setup = [&] {
        Require(!ready, "Previous function did not run");
        ++setups;
        ready = true;
    };
    auto function = [&] {
        Require(ready && setups == calls + 1, "Setup/function order is wrong");
        ready = false;
        ++calls;
        return input.size();
    };
    const auto result = Bench::run_prepared_s(setup, function, &eviction, 7, 3);
    Require(setups == 10 && calls == 10 && result.iterations() == 7, "Warmup/sample counts differ");
    Require(result.min_time() <= result.mean() && result.mean() <= result.max_time(), "Invalid timing statistics");
    Require(std::isfinite(result.standard_deviation()), "Invalid variance");
    Require(std::abs(result.total_duration() - 7 * result.mean()) < 0.01, "Total is not the sum of timed calls");
    Require(input == expected, "Eviction changed input contents");
    // The maintained range helper must not touch memory for an empty range,
    // including an inaccessible address.
    const auto status = Child([] {
        Pages pages;
        Require(mprotect(pages.data, pages.page, PROT_NONE) == 0, "mprotect failed");
        cache_flush::Range(pages.data + 1, 0);
    });
    Require(status == 0, "Maintained empty-range guard accessed memory");
    std::cout << "Prepared setup/count/statistics, input integrity, and maintained empty-range guard: passed\n";
}

int EmptyRange() {
    const auto status = Child([] {
        Pages pages;
        Require(mprotect(pages.data, pages.page, PROT_NONE) == 0, "mprotect failed");
        Bench::flusher::flush_range_s(pages.data + 1, 0);
    });
    std::cout << "Upstream empty, unaligned, inaccessible range: child status " << status << '\n';
    if (status != 0) std::cout << "BUG: a zero-byte range accessed memory\n";
    return status == 0 ? 0 : 1;
}

int InvalidFraction() {
    // Build with -fsanitize=float-cast-overflow to make this conversion failure
    // deterministic. This is an explicit invalid-input reproducer, not a test
    // used in ordinary performance runs or in CTest's healthy-path verification.
    auto settings = Bench::flush_settings::partial_s(
        Bench::enumCacheLevel::l3, std::numeric_limits<double>::quiet_NaN());
    Bench::flusher eviction(settings);
    eviction.flush();
    std::cout << "NaN fraction was not rejected before conversion\n";
    return 1;
}

int StringOverread() {
    const auto status = Child([] {
        Pages pages;
        Require(mprotect(pages.data + pages.page, pages.page, PROT_NONE) == 0, "mprotect failed");
        auto* short_text = reinterpret_cast<char*>(pages.data + pages.page - 1);
        *short_text = 'a';
        std::array<char, 32> long_text;
        long_text.fill('a');
        gd::variant_view longer(long_text.data(), long_text.size());
        gd::variant_view shorter(short_text, std::size_t{1});
        Require(!table_key_sort::SameTypeLess(longer, shorter), "Bounded helper comparison failed");
        Require(table_key_sort::SameTypeLess(shorter, longer), "Bounded helper prefix comparison failed");
        const bool less = longer.less(shorter, gd::variant_type::tag_same_type{});
        Bench::do_not_optimize_s(less);
    });
    std::cout << "Upstream same-type comparison, 32 bytes against a valid 1-byte view: child status " << status << '\n';
    if (status != 0) std::cout << "BUG: comparison read beyond the shorter view\n";
    return status == 0 ? 0 : 1;
}

void Latency(unsigned samples) {
    Require(samples != 0, "Need at least one measured sample");
#if defined(__APPLE__)
    Require(pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE, 0) == 0,
            "Cannot set foreground QoS");
#endif
    std::cout << "# Upstream eviction walk with its default scattered reads; no range-maintenance opcodes\n"
              << "footprint_bytes,eviction_bytes,samples,mean_ns_per_load,sd_ns_per_load\n";
    for (std::size_t footprint : {std::size_t{65536}, std::size_t{1'120'000}}) {
        const std::size_t count = footprint / 128;
        constexpr std::size_t stride = 128 / sizeof(std::uint64_t);
        std::vector<std::uint64_t> data(count * stride);
        std::vector<std::size_t> order(count);
        std::iota(order.begin(), order.end(), 0);
        std::mt19937 random(42);
        std::shuffle(order.begin(), order.end(), random);
        for (std::size_t i = 0; i < count; ++i) data[order[i] * stride] = order[(i + 1) % count] * stride;
        auto traverse = [&] {
            std::uint64_t position = 0;
            for (std::size_t n = 0; n < count; ++n) position = data[position];
            asm volatile("" : "+r"(position) : : "memory");
            return position;
        };
        auto warm = [&] {
            for (unsigned n = 0; n < 4; ++n) Bench::do_not_optimize_s(traverse());
        };
        for (std::size_t bytes : {std::size_t{0}, std::size_t{2 << 20}, std::size_t{64 << 20}, std::size_t{128 << 20}}) {
            auto settings = Bench::flush_settings::all_s();
            // GD walks twice the sum of the three levels, and a zero means "detect".
            settings.m_uL1Size = settings.m_uL2Size = 1;
            settings.m_uL3Size = bytes / 2 - 2;
            Bench::flusher eviction(settings);
            if (bytes != 0) eviction.flush(); // Allocate and touch outside timing.
            const auto result = Bench::run_prepared_s(warm, traverse, bytes ? &eviction : nullptr, samples, 3);
            std::cout << footprint << ',' << bytes << ',' << samples << ','
                      << result.mean() / static_cast<double>(count) << ','
                      << result.standard_deviation() / static_cast<double>(count) << '\n' << std::flush;
        }
    }
}
}  // namespace

int main(int argc, char** argv) {
    try {
        const std::string_view command = argc > 1 ? argv[1] : "--verify";
        std::cout << std::fixed << std::setprecision(3);
        if (command == "--verify") Verify();
        else if (command == "--empty-range") return EmptyRange();
        else if (command == "--invalid-fraction") return InvalidFraction();
        else if (command == "--string-overread") return StringOverread();
        else if (command == "--latency") Latency(argc > 2 ? static_cast<unsigned>(std::stoul(argv[2])) : 100);
        else throw std::invalid_argument("Unknown diagnostic");
    } catch (const std::exception& error) {
        std::cerr << error.what() << '\n';
        return 1;
    }
}
