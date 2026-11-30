# GD upgrade and cache-flush review

Reviewed on 2026-10-31. The audit upgraded `external/gd` from
`a5b1e3e7eba69a5e2d3fbd8e6a8f057d972cd868` to the then-current upstream main revision,
[`ba919afb0aa3dd20c90aab0c605177ff7c858a19`](https://github.com/codemopper/gd/commit/ba919afb0aa3dd20c90aab0c605177ff7c858a19).
The upstream working tree is unmodified. The checkout subsequently advanced to
`092802ac2518064eefe208786c2e5bb0273d75bc` on 2026-11-01 for the
[cell-assignment review](CELL_ASSIGNMENT_REVIEW.md). That revision changes benchmark
formatting/declarations but leaves the reviewed flusher and measurement loop
unchanged. On 2026-11-02 it advanced to `c8897db009cfba0c0aba227f3164a4a3efcbd0bb`,
whose only change from `092802a` is in `gd_table.h`.
The current checkout is `99f5ec6f608f9ccda93f07b1ea1a583e25ba20c9` (upstream
2026-11-13). It rewrites the flusher's cache-size detection and range flushing:
`flush_range_s` now reports whether it could flush, and the flusher falls back to a
full eviction walk when it can't. This review describes the flusher up to `c8897db`
and has not been repeated for `99f5ec6`. `gd_cache_flush_verify` passes against
`99f5ec6`. The file hashes below identify the original audit snapshot.
Current C++ cases call its native key
sort; timing/eviction code is copied from that same checkout at configure time.
The old bounded key-sort adapter remains for historical reports and verification.

## Verdict

The fixed **64 MiB, two-pass, 64-byte-stride eviction walk** used by our workflow
benchmarks is a useful, tested cache-pressure preparation. The ordering is correct:
setup, eviction, a fence, then the timed operation. Both preparation steps are
excluded from the measured operation. It does **not** guarantee that all cache
levels are empty or that every subsequent access comes from DRAM.

The general upstream flushing API has confirmed edge cases and portability gaps:
ARM range-only flushing silently does nothing; an unaligned empty range can still
issue an x86 cache-line operation; invalid floating-point fractions can reach an
undefined conversion. These findings do not occur in our fixed-size walk settings.

## What the implementation actually does

Sources:
[flusher](../../external/gd/source/gd_benchmark.cpp),
[settings and measurement loop](../../external/gd/source/gd_benchmark.h),
[verification and reproducers](../cpp-reference/gd_cache_flush_verify.cpp).
The upstream benchmark files are byte-for-byte the files used in the earlier
cache experiments, even though those experiments linked the older GD table library:

| File | SHA-256 |
|---|---|
| gd_benchmark.h | `37ad2bdef5b25837fe68923b2949c432bff0d4b3bfaccaf90302b4bb3cbe3ba6` |
| gd_benchmark.cpp | `fb2d7b19260eee18df2a90fddc6c50873451340eda97d8399c09d0020857b74f` |

- `run_prepared_s` invokes setup and the flusher before starting `steady_clock`.
  Warmups use the same ordering. The sample count, mean, sample variance and sum
  of measured call durations were checked. The header's description of total
  duration is inaccurate: it is the sum of the timed calls, excluding setup,
  flushing and statistics overhead, rather than wall time for the whole phase.
- `all_s()` selects the L3-sized **buffer walk**, not `CLFLUSH`. It writes one byte
  every 64 bytes of a scratch buffer. The default is two passes over twice the
  reported cache capacity. Volatile accesses prevent removal of the walk.
- The walk's size and access pattern create pressure; there is no architecture
  operation invalidating every input cache line. Replacement policy, shared
  caches, prefetching, other cached allocations and CPU migration affect the
  result. Evicting a nominal higher cache does not establish that every lower
  cache is empty. The assertion that two capacities necessarily expel all older
  data is stronger than the implementation supports.
- Writes make scratch lines dirty. Their writeback/memory traffic can affect the
  next operation after the timer starts. The resulting slowdown includes more
  than input-cache misses, including allocator state and frequency effects.
- Linux uses `sysconf` cache queries, with fixed fallbacks. On the two tested
  ARM Linux hosts those queries provide no useful size; macOS has no detection
  branch. The fallback L3 size is 32 MiB. Our build now patches its copy of
  `gd_benchmark.cpp` to read macOS `sysctl` sizes (`hw.perflevel0.*`, then the
  plain keys); Apple Silicon has no L3 key, so the fallback remains there. The
  workflows use GD's `all_s()` size in both languages; it is still an eviction
  protocol, not a guarantee.
- A 64-byte walk stride also touches 128-byte Apple lines, sometimes twice. This
  increases preparation work; it does not skip every other line.
- On our x86 host, `CLFLUSH` plus the fence is a reasonable range-maintenance
  sequence. Generic portability still requires a feature check and the reported
  line size. [Intel's optimization manual](https://cdrdv2-public.intel.com/814198/248966-Optimization-Reference-Manual-V1-049.pdf)
  describes CPUID-based cache-line identification. No fence can stop all later
  speculative refills or turn a running sort into an entirely uncached operation.
- The posted lambda returns only row count. The maintained harness additionally
  exposes the actual output table to an optimization barrier, keeping sorted
  contents observable when optimizing the benchmark.

## Confirmed reproducers

The explicit diagnostic modes return nonzero when they expose an upstream issue.
They are separate from CTest's healthy-path `--verify` mode.

### Empty x86 ranges can access memory

In `gd_benchmark.cpp:116`, `flush_range_s` aligns the start downward before testing
the end. With size zero and an unaligned start, that aligned address is still less
than the end, so it issues one `CLFLUSH`.

The reproducer passes an unaligned address in a protected mapping with zero length.
On Ryzen the child exits with SIGSEGV (status 139). The maintained range helper's
early zero-size return passes the same check. The upstream ARM branch returns
without accessing memory because it is a no-op for all ranges.

```sh
gd_cache_flush_verify --empty-range
```

A zero-size early return should precede address calculations and hardware access.

### ARM range-only settings silently perform no eviction

The non-x86 `flush_range_s` implementation discards both parameters. `range_s`
selects no buffer walk, so there is no automatic fallback. A caller can therefore
label a run cold even though nothing was evicted. An unsupported range backend
should be explicit, or the caller must select a different preparation.

The maintained range helper is x86 only. An earlier ARM64 variant was removed:
M1 Linux accepted `DC CIVAC` without a measured eviction, and on macOS (M3 Max)
the `CTR_EL0` line-size read traps with SIGILL while `DC CIVAC` itself runs
without eviction. Execution permission alone is not an effectiveness check. [Arm defines DC CIVAC](https://support.arm.com/documentation/ddi0601/2026-09/AArch64-Instructions/DC-CIVAC--Data-or-unified-Cache-line-Clean-and-Invalidate-by-VA-to-PoC?lang=en)
to the Point of Coherency, subject to system controls; it does not promise that
each later access reaches DRAM. Current workflow cold cases use the scratch walk.

### Invalid fractions are not rejected before conversion

`m_dFraction` is documented to be in 0..1, but the public setting is not validated.
At `gd_benchmark.cpp:158`, NaN, negative or excessively large products can reach
an out-of-range floating-point-to-size_t conversion. This is an invalid-input
robustness gap, rather than a failure of our valid fraction=1 settings.

The NaN reproducer triggers `-fsanitize=float-cast-overflow` on macOS. Check
finiteness, the documented range and representability before converting; invalid
configuration should be reported explicitly.

```sh
# Configure a correctness-only build, never use these timings for comparisons:
cmake -S benches/index_sort/cpp -B target/index_sort/cache-audit-sanitized \
  -DCMAKE_BUILD_TYPE=Release -DINDEX_SORT_CACHE_BENCHMARK=ON \
  -DGD_ENABLE_SANITIZERS=ON \
  -DGD_SANITIZERS=address,undefined,float-cast-overflow
cmake --build target/index_sort/cache-audit-sanitized --target gd_cache_flush_verify
ASAN_OPTIONS=detect_leaks=0 UBSAN_OPTIONS=halt_on_error=1 \
  target/index_sort/cache-audit-sanitized/gd_cache_flush_verify --invalid-fraction
```

## Separate upstream string-comparison issue

The new `variant_view::less(..., tag_same_type{})` in
[`gd_variant_view.cpp:835`](../../external/gd/source/gd_variant_view.cpp) compares
the left length, even when the right view is shorter. A valid 32-byte view compared
to a valid 1-byte view at a guard-page boundary faults on all four hosts. ASan also
reports the invalid read through `memcmp`. The historical bounded helper passes
the same prefix comparison.

```sh
gd_cache_flush_verify --string-overread
```

The comparison should use the minimum length followed by a length tie-break.
The current benchmark's 8-byte and 45-byte keys have equal lengths; native sort
tests for that workload pass, including whole-row/metadata integrity, stable ties,
ascending/descending order, partial ranges, empty tables and metadata larger than
row data. This does not establish safety for general variable-length keys.

ASan-only key-sort verification passes. Strict UBSan of that larger fixture stops
earlier at a pre-existing unaligned uint16_t metadata store in
[`gd_table.cpp:63`](../../external/gd/source/gd_table.cpp). That file is unchanged
between the old and new revisions. A completely UBSan-clean GD table path is not
claimed; the focused cache `--verify` mode passes with ASan/UBSan enabled.

## Larger-working-set eviction check

The [C++ diagnostic](../cpp-reference/gd_cache_flush_verify.cpp) checks randomized
dependent traversals spanning 64 KiB and 1,120,000 bytes, the latter matching the
10,000-row GD data-plus-metadata byte footprint. It reads one position per 128
bytes, not every table field. Before each sample the traversal is warmed four
times; then the selected scratch walk runs outside timing. This is evidence about
that probe, not a proof of every cache line's state in the sorting workload.

Two independent processes request 100 samples each, with three warmups. C++ is
Release `-O3 -DNDEBUG`, C++23, no LTO or architecture override. Ryzen, Rock and M1
use GCC 15.2.0/libstdc++ and CPU 4; M6 uses Apple clang 21.0.0/libc++, foreground
QoS and no affinity. CMake is 4.2.3 on Linux, 4.4.5 on M6. Host CPU/OS details
match the [four-target workflow report](RESULTS.md#warmcold-c-and-rust-workflows-on-four-targets-10000-rows).
There is no Rust counterpart in this diagnostic. Source archives, commands,
compiler flags, load/thermal snapshots, test logs and per-process CSV data are
under `target/index_sort/gd-upgrade-review-20261031/{m6,zen,rock,m1}/`.

The table below is mean ns per dependent load, pooled over 200 samples. Sanitizers
were disabled for these observations. It includes amortized timer overhead.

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

The checked configuration remains a useful eviction-pressure comparison. Use
explicit buffer sizes, keep setup and the walk outside timing, make output
observable, and report the protocol and observed effect. The prior performance
tables retain their original GD revision; this upgrade did not rerun or replace
those sort-duration comparisons.

Reproduce after configuring with `INDEX_SORT_CACHE_BENCHMARK=ON`:

```sh
cmake --build <build-dir> --target gd_cache_flush_verify gd_key_sort_verify \
  soa_row_iterator_verify cache_workflow_launcher --parallel 4
ctest --test-dir <build-dir> --output-on-failure
<build-dir>/cache_workflow_launcher 4 <build-dir>/gd_cache_flush_verify --latency 100
```

The upstream source files were not edited; the upgrade changes the submodule revision.
