// Address-based data-cache flush for the warm/cold benchmark: x86 CLFLUSH by
// line, then MFENCE. Other architectures have no implementation (kAvailable is
// false); they use GD's eviction walk instead.
// This operates on mapped, readable memory owned by the caller. It does not
// flush instructions, TLBs or branch predictors.
#pragma once

#include <cstddef>
#include <cstdint>
#include <stdexcept>

#if defined(__x86_64__) || defined(__i386__)
#include <cpuid.h>
#include <emmintrin.h>
#endif

namespace cache_flush {

#if defined(__x86_64__) || defined(__i386__)
inline constexpr bool kAvailable = true;

inline std::size_t LineSize() {
    unsigned eax, ebx, ecx, edx;
    if (!__get_cpuid(1, &eax, &ebx, &ecx, &edx) || !(edx & (1u << 19))) {
        throw std::runtime_error("CLFLUSH is unavailable");
    }
    return ((ebx >> 8) & 255) * 8;
}

inline void Range(const void* begin, std::size_t bytes) {
    if (bytes == 0) return;
    const auto line = LineSize();
    const auto first = reinterpret_cast<std::uintptr_t>(begin);
    auto position = first & ~(static_cast<std::uintptr_t>(line) - 1);
    const auto last = (first + bytes - 1) & ~(static_cast<std::uintptr_t>(line) - 1);
    for (;;) {
        _mm_clflush(reinterpret_cast<const void*>(position));
        if (position == last) break;
        position += line;
    }
    _mm_mfence();
}
#else
inline constexpr bool kAvailable = false;

inline std::size_t LineSize() { throw std::runtime_error("No address-based cache flush for this architecture"); }

inline void Range(const void*, std::size_t bytes) {
    if (bytes != 0) throw std::runtime_error("No address-based cache flush for this architecture");
}
#endif

}  // namespace cache_flush
