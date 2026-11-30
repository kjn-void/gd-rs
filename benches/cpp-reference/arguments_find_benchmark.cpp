// Workload from https://www.sweclockers.com/forum/post/21316263.
// "post" retains the posted loops; "guarded" adds per-lookup compiler barriers.
#include <cstdint>
#include <iomanip>
#include <iostream>
#include <stdexcept>
#include <string>
#include <string_view>
#include <vector>
#if defined(__APPLE__)
#include <pthread/qos.h>
#endif

#include "gd_arguments.h"
#include "gd_arguments_shared.h"
#include "gd_benchmark.h"

namespace {
constexpr unsigned kRepeat = 200;
constexpr unsigned kWarmups = 3;
volatile std::size_t sink = 0;

void Require(bool condition) {
    if (!condition) throw std::runtime_error("fixture verification failed");
}

template <typename Arguments>
void FillAndVerify(Arguments& arguments, const std::vector<std::string_view>& names) {
    for (unsigned i = 0; i < names.size(); ++i) {
        switch (i % 3) {
        case 0: arguments.append(names[i], static_cast<int>(i)); break;
        case 1: arguments.append(names[i], i * 1.5); break;
        default: arguments.append(names[i], std::string_view("some text value")); break;
        }
    }
    Require(arguments.size() == names.size());
    for (unsigned i = 0; i < names.size(); ++i) {
        Require(arguments.find(names[i]) != nullptr);
        const auto value = arguments.get_argument(names[i]);
        switch (i % 3) {
        case 0: Require(value.as_int() == static_cast<int>(i)); break;
        case 1: Require(value.as_double() == i * 1.5); break;
        default: Require(value.as_string_view() == "some text value"); break;
        }
    }
    Require(arguments.find("key_missing") == nullptr);
    std::cerr << "verified C++: entries=" << arguments.size()
              << " used_buffer_bytes=" << arguments.buffer_size()
              << " reserved_buffer_bytes=" << arguments.buffer_buffer_size()
              << " object_bytes=" << sizeof(arguments) << '\n';
}

template <bool Guarded, typename Arguments>
inline auto Find(const Arguments& arguments, std::string_view name) {
    if constexpr (Guarded) {
        gd::benchmark::do_not_optimize_s(arguments);
        gd::benchmark::do_not_optimize_s(name);
    }
    auto pointer = arguments.find(name);
    if constexpr (Guarded) gd::benchmark::do_not_optimize_s(pointer);
    return pointer;
}

template <bool Guarded, typename Arguments>
void Run(const Arguments& arguments, const std::vector<std::string_view>& names,
         std::string_view implementation, std::string_view scenario,
         std::size_t samples, unsigned batch) {
    const auto all = [&]() {
        std::size_t sum = 0;
        for (auto name : names) {
            sum += reinterpret_cast<std::uintptr_t>(Find<Guarded>(arguments, name));
        }
        sink = sum;
    };
    const auto name = scenario == "first" ? names.front()
        : scenario == "last" ? names.back() : std::string_view("key_missing");
    const auto repeated = [&]() {
        std::size_t sum = 0;
        for (unsigned i = 0; i < kRepeat; ++i) {
            sum += reinterpret_cast<std::uintptr_t>(Find<Guarded>(arguments, name));
        }
        sink = sum;
    };
    const auto result = scenario == "all" ? gd::benchmark::run_s(all, samples, kWarmups)
        : gd::benchmark::run_s(repeated, samples, kWarmups);
    const auto finds = scenario == "all" ? names.size() : kRepeat;
    std::cout << implementation << ',' << (Guarded ? "guarded" : "post") << ','
              << scenario << ',' << names.size() << ',' << samples << ',' << kWarmups << ','
              << finds << ',' << batch << ',' << std::fixed << std::setprecision(9)
              << result.mean() << ',' << result.mean() / static_cast<double>(finds) << ','
              << result.m_dMinTime << ',' << result.m_dMaxTime << ','
              << result.m_dStandardDeviation << '\n';
}
} // namespace

int main(int argc, char** argv) {
    try {
#if defined(__APPLE__)
        if (pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE, 0) != 0 ||
            qos_class_self() != QOS_CLASS_USER_INTERACTIVE) {
            throw std::runtime_error("Cannot establish user-interactive QoS");
        }
        std::cerr << "verified workload_qos=user_interactive affinity=none\n";
#endif
        if (argc != 7) throw std::runtime_error(
            "Usage: arguments_find compact|shared guarded|post SCENARIO SAMPLES COUNT BATCH");
        const std::string_view implementation(argv[1]), mode(argv[2]), scenario(argv[3]);
        const auto samples = std::stoul(argv[4]);
        const auto count = std::stoul(argv[5]);
        const auto batch = static_cast<unsigned>(std::stoul(argv[6]));
        Require(samples > 1 && count > 0 && count <= 2147483647UL);
        Require(mode == "guarded" || mode == "post");
        Require(scenario == "all" || scenario == "first" || scenario == "last" || scenario == "missing");
        std::vector<std::string> strings;
        for (unsigned i = 0; i < count; ++i) strings.push_back("key_" + std::to_string(i));
        const std::vector<std::string_view> names(strings.begin(), strings.end());
        const auto execute = [&](auto& arguments) {
            FillAndVerify(arguments, names);
            if (mode == "guarded") Run<true>(arguments, names, implementation, scenario, samples, batch);
            else Run<false>(arguments, names, implementation, scenario, samples, batch);
        };
        if (implementation == "compact") {
            gd::argument::arguments arguments;
            execute(arguments);
        } else if (implementation == "shared") {
            gd::argument::shared::arguments arguments;
            execute(arguments);
        } else throw std::runtime_error("unknown implementation");
    } catch (const std::exception& error) {
        std::cerr << error.what() << '\n';
        return 1;
    }
}
