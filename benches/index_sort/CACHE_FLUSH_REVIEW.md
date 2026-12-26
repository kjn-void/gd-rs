# GD cache-flush review

Reviews `gd::benchmark::flusher` in the pinned GD revision,
[`99f5ec6f608f9ccda93f07b1ea1a583e25ba20c9`](https://github.com/codemopper/gd/commit/99f5ec6f608f9ccda93f07b1ea1a583e25ba20c9).
The index-sort cache benchmarks compile `gd_benchmark.h` and `gd_benchmark.cpp` from that
checkout. The upstream files are unmodified.

Sources: [flusher](../../external/gd/source/gd_benchmark.cpp),
[settings and measurement loop](../../external/gd/source/gd_benchmark.h),
[verification and reproducers](../cpp-reference/gd_cache_flush_verify.cpp), and
[workflow benchmark](cpp/cache_workflows_benchmark.cpp).

## Verdict

The eviction walk that the workflow benchmarks use is a useful, tested way to create cache
pressure. The order is correct: setup, eviction, a fence, then the timed operation. Setup and
eviction are outside the measured time. The walk does **not** guarantee that every cache level
is empty or that every later access comes from DRAM.

The flusher has three defects, listed in the
[GD bug list](../../docs/port/cpp-gd-issues.md#plt-6-flushing-l2-has-no-effect-on-apple-silicon):

- `l2_s()` has no effect on Apple Silicon, because the L2 size is that of the efficiency cores;
- an empty, unaligned range still flushes one cache line;
- an invalid fraction reaches an undefined conversion.

The benchmarks use `all_s()` with valid settings, which none of these affect.

## How the flusher works

- `run_prepared_s` runs setup and the flusher before it starts `steady_clock`. Warmups use the
  same order. The total duration is the sum of the timed calls; it excludes setup and flushing.
- `all_s()`, `l1_s()`, `l2_s()`, and `l3_s()` select a **buffer walk**, not a flush instruction.
  The walk covers `m_dOvershoot` (2) times the combined size of all levels up to the selected
  one, for `m_uPasses` (2) passes, and touches one byte per cache line.
- By default, the walk reads the lines in a scattered order that a stream prefetcher cannot
  follow. `m_eMode = write` makes every line dirty, and `m_bScatter = false` walks in address
  order. Volatile accesses keep the compiler from removing the walk.
- Cache sizes come from `GetLogicalProcessorInformation` on Windows, `sysctl` on macOS, and
  `sysconf` on Linux. Undetected levels use 32 KiB, 1 MiB, and 32 MiB. Apple Silicon has no L3
  key, and `sysconf` returned no sizes on the two tested ARM Linux hosts, so both use the
  32 MiB L3 fallback.
- `range_s` flushes an address range with `CLFLUSH` on x86 and `DC CIVAC` on ARM64 Linux.
  `flush_range_s` returns `false` on other platforms, including macOS, and the flusher then
  walks all levels instead.
- Replacement policy, shared caches, prefetching, other allocations, and CPU migration affect
  the result of a walk. With `m_eMode = write`, writeback traffic can also slow the first part
  of the timed operation.

The [workflow benchmark](cpp/cache_workflows_benchmark.cpp) uses the size of `all_s()` in both
languages, with two read/modify/write passes in address order. The Rust walk has a 64-byte
stride. It touches every 128-byte Apple cache line twice, which costs preparation time but does
not skip lines.

## Reproducers

The diagnostic modes return nonzero when they expose an upstream defect. CTest runs only the
`--verify` mode, which checks setup order, sample counts, statistics, and unchanged input.

### An empty x86 or ARM64 Linux range accesses memory

`flush_range_s` aligns the start downward before it compares it with the end
(`gd_benchmark.cpp:183`). With size zero and an unaligned start, the aligned address is below
the end, so the loop runs once.

```sh
gd_cache_flush_verify --empty-range
```

The reproducer passes an unaligned address in a protected mapping with zero length. On a Ryzen
host the child exits with SIGSEGV; that run used GD `c8897db`, which has the same loop. macOS on ARM64 has no range flush, so the reproducer passes there. The
[range helper](../cpp-reference/cache_flush.h) used by the benchmarks returns early for size zero.

### An invalid fraction is not rejected

`m_dFraction` is documented as 0..1 but is not checked. NaN, negative, and very large products
reach a floating-point to `size_t` conversion that is undefined (`gd_benchmark.cpp:219`).

```sh
# A correctness-only build. Never use its timings for comparisons.
cmake -S benches/index_sort/cpp -B target/index_sort/cache-audit-sanitized \
  -DCMAKE_BUILD_TYPE=Release -DINDEX_SORT_CACHE_BENCHMARK=ON \
  -DGD_ENABLE_SANITIZERS=ON \
  -DGD_SANITIZERS=address,undefined,float-cast-overflow
cmake --build target/index_sort/cache-audit-sanitized --target gd_cache_flush_verify
ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 \
  target/index_sort/cache-audit-sanitized/gd_cache_flush_verify --invalid-fraction
```

UBSan reports that NaN is outside the range of `unsigned long`.

### ARM64 range flushing

On ARM64 Linux, `flush_range_s` reports success after `DC CIVAC`, so no fallback walk runs. A
separate test on an M1 running Linux found that the kernel accepts `DC CIVAC` but measured no
eviction. That test used our own helper, not the pinned GD function, which has not been measured
there. [Arm defines DC CIVAC](https://support.arm.com/documentation/ddi0601/2026-09/AArch64-Instructions/DC-CIVAC--Data-or-unified-Cache-line-Clean-and-Invalidate-by-VA-to-PoC?lang=en)
to the Point of Coherency; it does not promise that a later access reaches DRAM. The
benchmarks use a range flush on x86 only, and the eviction walk everywhere else.

### Text comparison reads past the shorter value

`variant_view::less(..., tag_same_type{})` compares the left length even when the right value is
shorter ([`gd_variant_view.cpp`](../../external/gd/source/gd_variant_view.cpp)). A 32-byte value
compared with a 1-byte value at a guard page faults on all tested hosts:

```sh
gd_cache_flush_verify --string-overread
```

The benchmark's keys have equal lengths within each column, so they do not trigger it. The
bounded [comparison helper](../cpp-reference/gd_table_key_sort.h) passes the same test.

ASan-only key-sort verification passes. UBSan stops earlier, at an unaligned `uint16_t` store
in [`gd_table.cpp:63`](../../external/gd/source/gd_table.cpp), so a GD table path without
undefined behavior is not claimed. The `--verify` mode passes with ASan and UBSan.

## Eviction check

The [diagnostic](../cpp-reference/gd_cache_flush_verify.cpp) follows randomized dependent
pointers over 64 KiB and over 1,120,000 bytes, which is the size of the 10,000-row GD table data
and metadata. It reads one position per 128 bytes. Before each sample, the probe is warmed four
times and the walk runs outside the timed part. The result is evidence about this probe, not
about every cache line in a sort. There is no Rust counterpart.

```sh
cmake --build <build-dir> --target gd_cache_flush_verify --parallel 4
<build-dir>/gd_cache_flush_verify --latency 100
```

### Pinned flusher on M3 Max

Scattered reads, the default of the pinned revision. Mean ns per load over two processes with
100 samples each, measured on 2026-12-26 on an Apple M3 Max (macOS 27.2.1, Apple clang 21.0.0,
`-O3 -DNDEBUG`, C++23, no LTO, user-interactive QoS, no affinity). The machine was in normal
desktop use, with a load average of about 4 on 16 cores.

| Probe span | Warm | 2 MiB walk | 64 MiB walk | 128 MiB walk |
|---|---:|---:|---:|---:|
| 64 KiB | 1.1 | 1.3 | 38.1 | 36.9 |
| 1,120,000 B | 5.9 | 5.8 | 36.3 | 35.1 |

### Address-order writes on four hosts

The recorded [warm and cold results](RESULTS.md#warmcold-c-and-rust-workflows-on-four-targets-10000-rows)
use address-order writes from GD
[`ba919af`](https://github.com/codemopper/gd/commit/ba919afb0aa3dd20c90aab0c605177ff7c858a19).
This table measures that walk: mean ns per load over two processes with 100 samples each,
including timer overhead. The build is Release `-O3 -DNDEBUG`, C++23, without LTO or an
architecture override. Ryzen, Rock, and M1 use GCC 15.2.0 and CPU 4; M6 uses Apple clang 21.0.0,
foreground QoS, and no affinity.

| Host | Probe span | Warm | 2 MiB walk | 64 MiB walk | 128 MiB walk |
|---|---|---:|---:|---:|---:|
| M6 | 64 KiB | 0.9 | 4.1 | 23.3 | 25.6 |
| M6 | 1,120,000 B | 2.6 | 4.3 | 22.3 | 24.2 |
| Ryzen 3900X | 64 KiB | 2.5 | 5.0 | 90.8 | 91.1 |
| Ryzen 3900X | 1,120,000 B | 9.0 | 9.3 | 92.1 | 91.9 |
| Cortex-A76 | 64 KiB | 3.5 | 20.9 | 74.4 | 87.4 |
| Cortex-A76 | 1,120,000 B | 24.2 | 46.4 | 83.3 | 98.1 |
| M1 | 64 KiB | 1.9 | 6.0 | 34.3 | 34.8 |
| M1 | 1,120,000 B | 6.2 | 6.2 | 35.2 | 35.5 |

In both tables a 64 MiB walk evicts the probe, and a 2 MiB walk does not evict the larger one.
Use explicit buffer sizes, keep setup and the walk outside the timed part, make the output
observable, and report the protocol with the result.
