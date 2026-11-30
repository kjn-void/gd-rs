// Reproduction of https://www.sweclockers.com/forum/post/21331166.
// What an `if` costs, by how predictable it is: one loop over 1,048,576 bytes of 0 and 1,
// with the share of zeros as the only difference between scenarios 2 to 5.
//
// Everything below the include block is the forum post's code, unchanged. The include
// block lists the standard headers the post received transitively, and the Catch2
// amalgamated header is replaced by the CMake package header.
// Catch2 supplies the test case and assertions; GD supplies the timing loop.
#include <catch2/catch_test_macros.hpp>

#include <algorithm>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <iomanip>
#include <iostream>
#include <random>
#include <string>
#include <vector>

#include "gd_benchmark.h"

#if defined( __clang__ )
   #define TEST_NOINLINE          __attribute__((noinline))
   #define TEST_MEMORY_BARRIER()  asm volatile( "" : : : "memory" )
   #define TEST_NO_VECTOR         _Pragma( "clang loop vectorize(disable) interleave(disable)" )
#elif defined( __GNUC__ )
   #define TEST_NOINLINE          __attribute__((noinline))
   #define TEST_MEMORY_BARRIER()  asm volatile( "" : : : "memory" )
   #define TEST_NO_VECTOR         _Pragma( "GCC novector" )                      // needs GCC 14 or newer
#elif defined( _MSC_VER )
   #include <intrin.h>
   #define TEST_NOINLINE          __declspec(noinline)
   #define TEST_MEMORY_BARRIER()  _ReadWriteBarrier()
   #define TEST_NO_VECTOR         __pragma( loop( no_vector ) )
#endif



// ---------------------------------------------------------------------------
// What does an "if" cost? Five loops that do the same work. Only the data differs.
//
// The data is a long list of numbers that are either 0 or 1. The loop asks "is it 0?" and does
// a small calculation on one of two paths. Scenario 1 has no if at all (the same calculation,
// always on the same path), scenarios 2 to 5 use the very same loop with different data:
//
//   1  no if at all
//   2  if, but every value is 1 (the if never says "zero")
//   3  5% zeros, 95% ones
//   4  25% zeros, 75% ones
//   5  50% zeros, 50% ones (random)
//
// Both paths contain a volatile store. That stops the compiler from replacing the if with a
// branch-free instruction (cmov), so we measure a real if.
// ---------------------------------------------------------------------------
namespace {

   /// No if: the same work as the loop below, always on the same path.
   TEST_NOINLINE uint64_t branch_none_s(const uint8_t* pbyteData, size_t uCount, volatile uint32_t* puSink)
   {
      uint64_t uAccumulator = 1;
      for(size_t u = 0; u < uCount; ++u)
      {
         const uint32_t uValue = pbyteData[u];
         const uint32_t uIndex = static_cast<uint32_t>(u);
         uAccumulator += (uIndex << 1) + uValue; puSink[0] = uIndex;
      }
      return uAccumulator;
   }

   /// With an if: is the value 0 or not? One of two small calculations is done.
   TEST_NOINLINE uint64_t branch_if_s(const uint8_t* pbyteData, size_t uCount, volatile uint32_t* puSink)
   {
      uint64_t uAccumulator = 1;
      for(size_t u = 0; u < uCount; ++u)
      {
         const uint32_t uValue = pbyteData[u];
         const uint32_t uIndex = static_cast<uint32_t>(u);
         if(uValue == 0) { uAccumulator += uIndex << 1; puSink[0] = uIndex; }
         else { uAccumulator ^= uIndex << 2; puSink[1] = uIndex; }
      }
      return uAccumulator;
   }

} // namespace

TEST_CASE("[benchmark] cost of an if, by how predictable it is", "[benchmark]")
{
   constexpr size_t uDataCount = 1'048'576;                                    // 1 MB of data per scenario, too long for the CPU to memorize
   constexpr unsigned uWarmupCount = 3;
   constexpr unsigned uRunIterations = 40;

   struct scenario
   {
      const char* m_pbszName;
      unsigned m_uZeroPercent;                                                 // how many percent of the values are 0
      bool m_bUseIf;
      std::vector<uint8_t> m_vectorData;
      double m_dNanosecond = 0;                                                // result: time per step
   };

   std::vector<scenario> vectorScenario;
   vectorScenario.push_back({ "1  no if at all",        0, false,{} });
   vectorScenario.push_back({ "2  if, always 1",        0, true,{} });
   vectorScenario.push_back({ "3  if,  5% zeros",       5, true,{} });
   vectorScenario.push_back({ "4  if, 25% zeros",      25, true,{} });
   vectorScenario.push_back({ "5  if, 50% zeros",      50, true,{} });

   // ## Fill every scenario with 0 and 1 in the wanted proportion
   std::mt19937 generatorRandom(12345);
   for(auto& scenario_ : vectorScenario)
   {
      scenario_.m_vectorData.resize(uDataCount);
      size_t uZero = 0;
      for(auto& byte_ : scenario_.m_vectorData)
      {
         const bool bZero = (generatorRandom() % 100) < scenario_.m_uZeroPercent;
         byte_ = bZero ? 0 : 1;
         uZero += bZero ? 1 : 0;
      }
      const double dZeroPercent = 100.0 * static_cast<double>(uZero) / static_cast<double>(uDataCount);
      INFO(scenario_.m_pbszName);
      CHECK(std::abs(dZeroPercent - scenario_.m_uZeroPercent) < 0.5);          // the data must have the proportion we say it has
   }

   volatile uint32_t uSink[4] = {};
   volatile uint64_t uSinkResult = 0;

   auto run_ = [&](const scenario& scenario_)
      {
         auto function_ = [&]()
            {
               TEST_MEMORY_BARRIER();
               const uint8_t* pbyteData = scenario_.m_vectorData.data();
               uSinkResult = scenario_.m_bUseIf ? branch_if_s(pbyteData, uDataCount, uSink) : branch_none_s(pbyteData, uDataCount, uSink);
            };
         return gd::benchmark::run_s(function_, uRunIterations, uWarmupCount);
      };

   CHECK(branch_if_s(vectorScenario[4].m_vectorData.data(), uDataCount, uSink) != 0);

   // ## Run 1,2,3,4,5 and then 5,4,3,2,1 so that a slowly changing clock speed affects all scenarios equally
   std::vector<double> vectorMedianSum(vectorScenario.size(), 0.0);
   for(size_t u = 0; u < vectorScenario.size(); ++u) { vectorMedianSum[u] += static_cast<double>(run_(vectorScenario[u]).median()); }
   for(size_t u = vectorScenario.size(); u-- > 0; ) { vectorMedianSum[u] += static_cast<double>(run_(vectorScenario[u]).median()); }
   for(size_t u = 0; u < vectorScenario.size(); ++u) { vectorScenario[u].m_dNanosecond = vectorMedianSum[u] / 2.0 / static_cast<double>(uDataCount); }

   // ## Print a table that is easy to read
   const double dNone = vectorScenario[0].m_dNanosecond;
   const double dNever = vectorScenario[1].m_dNanosecond;
   double dMax = 0;
   for(const auto& scenario_ : vectorScenario) { dMax = (std::max)(dMax, scenario_.m_dNanosecond); }

   std::cout << "\n==============================================================================\n"
      << " What does an \"if\" cost? Same work every time, " << uDataCount << " steps per run.\n"
      << " The only difference is how predictable the if is.\n"
      << "==============================================================================\n"
      << " scenario             zeros   wrong guesses   time per step   compared to\n"
      << "                              per 100 steps                   no if\n"
      << "------------------------------------------------------------------------------\n";

   for(size_t u = 0; u < vectorScenario.size(); ++u)
   {
      const auto& scenario_ = vectorScenario[u];
      const double dWrongPer100 = scenario_.m_bUseIf ? 100.0 * (std::min)(scenario_.m_uZeroPercent / 100.0, 1.0 - scenario_.m_uZeroPercent / 100.0) : 0.0;
      const size_t uBar = static_cast<size_t>(30.0 * scenario_.m_dNanosecond / dMax + 0.5);

      std::cout << " " << std::left << std::setw(21) << scenario_.m_pbszName << std::right
         << std::setw(4) << (scenario_.m_bUseIf ? std::to_string(scenario_.m_uZeroPercent) + "%" : std::string("-"))
         << std::setw(11) << std::fixed << std::setprecision(0) << dWrongPer100
         << std::setw(15) << std::setprecision(2) << scenario_.m_dNanosecond << " ns"
         << std::setw(10) << std::setprecision(1) << (scenario_.m_dNanosecond / dNone) << " x   "
         << std::string(uBar, '#') << "\n";
   }

   const double dWrongCost = (vectorScenario[4].m_dNanosecond - dNever) / 0.5;  // 50/50: half of the steps are guessed wrong
   std::cout << "------------------------------------------------------------------------------\n"
      << " How to read this:\n"
      << "  * The CPU guesses which way every if will go, and starts working before it knows.\n"
      << "  * A right guess costs nothing. A wrong guess throws the work away and starts over.\n"
      << "  * Scenario 2 has an if but the CPU always guesses right: compare it with scenario 1.\n"
      << "  * The more mixed the data, the more wrong guesses and the slower the loop.\n"
      << "  * The loop body is tiny on purpose. Real code does more work per step, so the same cost matters less.\n"
      << "  * One wrong guess costs roughly " << std::setprecision(1) << dWrongCost << " ns on this computer (from scenario 5).\n"
      << "==============================================================================\n";
}
