// How long a repeating pattern can the branch predictor learn?
//
// Follow-up to https://www.sweclockers.com/forum/post/21331166. That test feeds
// the branch independent random bytes, which no predictor can learn, so it
// measures only the cost of a miss. Here the data is a random pattern of period
// L that repeats end to end. Every period holds exactly L/2 zeros, so guessing
// the majority is always wrong half the time; the only way to do better is to
// memorize the sequence. Sweeping L shows how long a sequence each CPU can
// memorize before it falls back to 50% misses.
//
// Output (stdout), one CSV row per period:
//   period,steps,ns_per_step,fraction
// `fraction` is (time - floor) / (ceiling - floor): 0 means the pattern is
// fully learned (as fast as all ones), 1 means nothing was learned (as slow as
// the longest period).
//
// Usage: branch_pattern_sweep [SEED]
#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <random>
#include <stdexcept>
#include <string>
#include <vector>
#if defined(__APPLE__)
#include <pthread/qos.h>
#endif

#include "gd_benchmark.h"

#if !defined(__GNUC__)
#error "GCC or Clang required: the kernel uses inline asm to keep its branch"
#endif

namespace {

// At least 1M steps per timed call.
constexpr std::size_t kMinSteps = std::size_t{1} << 20;
// 4M: assumed beyond every predictor.
constexpr std::size_t kMaxPeriod = std::size_t{1} << 22;
constexpr unsigned kWarmupCount = 3;
constexpr unsigned kRunIterations = 15;

// One step per byte, one data-dependent branch per step.
// Each path ends in its own `asm volatile` with a different template. The
// compiler may not execute such a statement speculatively and cannot merge two
// different ones, so it can neither turn the if into selects nor sink both
// paths into one. The branch stays real on every compiler, unlike the forum
// loop, which Clang 18 makes branch-free.
__attribute__((noinline)) uint64_t BranchKernel(const uint8_t* data,
                                                std::size_t count,
                                                uint64_t accumulator) {
  for (std::size_t i = 0; i < count; ++i) {
    const uint64_t index = i;
    if (data[i] == 0) {
      accumulator += index << 1;
      asm volatile("" : "+r"(accumulator));
    } else {
      accumulator ^= index << 2;
      asm volatile(" " : "+r"(accumulator));
    }
  }
  return accumulator;
}

// Periods 2, 4, 6, 8, 12, 16, 24, ... 4M: 2^k and 1.5 * 2^k, all even.
std::vector<std::size_t> Periods() {
  std::vector<std::size_t> periods{2};
  for (std::size_t period = 4; period <= kMaxPeriod; period *= 2) {
    periods.push_back(period);
    if (period * 3 / 2 < kMaxPeriod) {
      periods.push_back(period * 3 / 2);
    }
  }
  std::sort(periods.begin(), periods.end());
  return periods;
}

// A shuffled period with exactly half zeros, repeated whole until at least
// kMinSteps long.
std::vector<uint8_t> MakeData(std::size_t period, std::mt19937_64& generator) {
  std::vector<uint8_t> pattern(period, 1);
  std::fill(pattern.begin(),
            pattern.begin() + static_cast<std::ptrdiff_t>(period / 2), 0);
  std::shuffle(pattern.begin(), pattern.end(), generator);

  const std::size_t repeat =
      std::max(std::size_t{1}, (kMinSteps + period - 1) / period);
  std::vector<uint8_t> data;
  data.reserve(repeat * period);
  for (std::size_t i = 0; i < repeat; ++i) {
    data.insert(data.end(), pattern.begin(), pattern.end());
  }
  return data;
}

// Median nanoseconds per step over kRunIterations calls.
double MeasureNsPerStep(const std::vector<uint8_t>& data) {
  uint64_t accumulator = 1;
  const auto result = gd::benchmark::run_s(
      [&]() {
        accumulator = BranchKernel(data.data(), data.size(), accumulator);
        return accumulator;
      },
      kRunIterations, kWarmupCount);
  return result.median() / static_cast<double>(data.size());
}

void Require(bool condition, const char* message) {
  if (!condition) {
    throw std::runtime_error(message);
  }
}

}  // namespace

int main(int argc, char** argv) {
  try {
#if defined(__APPLE__)
    Require(pthread_set_qos_class_self_np(QOS_CLASS_USER_INTERACTIVE, 0) == 0 &&
                qos_class_self() == QOS_CLASS_USER_INTERACTIVE,
            "Cannot establish user-interactive QoS");
#endif
    const uint64_t seed = argc > 1 ? std::stoull(argv[1]) : 1;
    std::mt19937_64 generator(seed);

    // Build every data set first, and check the share of zeros in each.
    const std::vector<std::size_t> periods = Periods();
    std::vector<std::vector<uint8_t>> data_sets;
    for (std::size_t period : periods) {
      data_sets.push_back(MakeData(period, generator));
      const std::vector<uint8_t>& data = data_sets.back();
      const auto zeros = static_cast<std::size_t>(
          std::count(data.begin(), data.end(), uint8_t{0}));
      Require(data.size() % period == 0 && zeros * 2 == data.size(),
              "every period must hold exactly half zeros");
    }
    const std::vector<uint8_t> all_ones(kMinSteps, 1);

    // Measure forward then backward so slow clock drift affects all periods
    // alike. Each pass starts and ends with the all-ones floor.
    std::vector<double> ns_sums(periods.size(), 0.0);
    double floor_sum = 0.0;
    for (int pass = 0; pass < 2; ++pass) {
      floor_sum += MeasureNsPerStep(all_ones);
      for (std::size_t i = 0; i < periods.size(); ++i) {
        const std::size_t index = pass == 0 ? i : periods.size() - 1 - i;
        ns_sums[index] += MeasureNsPerStep(data_sets[index]);
      }
      floor_sum += MeasureNsPerStep(all_ones);
    }
    const double floor_ns = floor_sum / 4.0;
    const double ceiling_ns = ns_sums.back() / 2.0;

    // A missing branch would show as no cost: refuse to report a flat line.
    Require(ceiling_ns - floor_ns > 0.5,
            "the longest period costs less than 0.5 ns per step more than "
            "all ones: is the branch missing?");

    std::printf("# seed=%llu floor_ns=%.4f ceiling_ns=%.4f compiler=\"%s\"\n",
                static_cast<unsigned long long>(seed), floor_ns, ceiling_ns,
                __VERSION__);
    std::printf("period,steps,ns_per_step,fraction\n");
    for (std::size_t i = 0; i < periods.size(); ++i) {
      const double ns = ns_sums[i] / 2.0;
      std::printf("%zu,%zu,%.4f,%.4f\n", periods[i], data_sets[i].size(), ns,
                  (ns - floor_ns) / (ceiling_ns - floor_ns));
    }
    return 0;
  } catch (const std::exception& e) {
    std::fprintf(stderr, "branch_pattern_sweep: %s\n", e.what());
    return 1;
  }
}
