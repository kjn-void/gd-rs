// The two loops from SweClockers post 21331166, unchanged, for codegen comparison.
// Header-free so any Clang can cross-compile it for x86-64 and AArch64 with -c.
// The callers pass the forum test's constant count, as the test binary does after
// interprocedural constant propagation. Clang 18 replaces the if with selects on
// AArch64 with or without that constant; on x86-64 it does so only with it (after
// unrolling by two). Clang 21 and GCC 13/15 keep the branch in every case tried.
typedef unsigned long size_t;
typedef unsigned char uint8_t;
typedef unsigned int uint32_t;
typedef unsigned long uint64_t;
#define TEST_NOINLINE __attribute__((noinline))
static TEST_NOINLINE uint64_t branch_none_s(const uint8_t* pbyteData, size_t uCount, volatile uint32_t* puSink)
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
static TEST_NOINLINE uint64_t branch_if_s(const uint8_t* pbyteData, size_t uCount, volatile uint32_t* puSink)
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
// Callers like the forum test: the count is the constant 1'048'576, so IPSCP propagates it.
uint64_t call_if(const uint8_t* p, volatile uint32_t* s) { return branch_if_s(p, 1'048'576, s); }
uint64_t call_none(const uint8_t* p, volatile uint32_t* s) { return branch_none_s(p, 1'048'576, s); }
