#!/usr/bin/env python3
"""Same-M1 compiler/library comparison of the unchanged GD lookup fixture."""
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess
import time

root = Path('/home/kjn/gd-arguments-find-20261102')
review = root / 'target/compiler-review'
toolchain = review / 'toolchain/root'
os.environ['LD_LIBRARY_PATH'] = f'{toolchain}/usr/lib/aarch64-linux-gnu:{toolchain}/usr/lib/llvm-21/lib'
binaries = {
    'clang-libstdcpp': review / 'clang-stdcpp/arguments_find',
    'clang-libstdcpp-apple-m1': review / 'clang-stdcpp-apple-m1/arguments_find',
    'clang-libcpp': review / 'clang-libcpp/arguments_find',
    'clang-libcpp-apple-m1': review / 'clang-libcpp-apple-m1/arguments_find',
}

def capture(command):
    return subprocess.check_output(command, text=True, stderr=subprocess.STDOUT)

out = review / 'measurements-tuned'
out.mkdir(exist_ok=False)
metadata = {
    'utc': time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()),
    'uname': capture(['uname', '-a']),
    'gcc': capture(['g++', '--version']),
    'clang': capture([str(toolchain / 'usr/bin/clang++-21'), '--version']),
    'affinity': 4,
    'governor': Path('/sys/devices/system/cpu/cpu4/cpufreq/scaling_governor').read_text(),
    'tuning': 'apple-m1 variants recompile only gd_arguments.cpp and gd_arguments_shared.cpp with -mcpu=apple-m1',
    'flags': '-O3 -DNDEBUG; no LTO or architecture override; C++23 harness, C++20 GD',
    'clang_compat': '-include clang-compat.h: #include <cstddef>; using std::nullptr_t;',
    'libcpp_flags': '-stdlib=libc++ -nostdinc++ -isystem <toolchain>/usr/lib/llvm-21/include/c++/v1; local-library -L and rpath',
    'packages': [capture(['dpkg-deb', '-f', str(p), 'Package', 'Version']) for p in sorted((review / 'toolchain/packages').glob('*.deb'))],
    'binary_sha256': {name: hashlib.sha256(p.read_bytes()).hexdigest() for name, p in binaries.items()},
    'source_sha256': {str(p.relative_to(root)): hashlib.sha256(p.read_bytes()).hexdigest() for p in [root / 'benches/cpp-reference/arguments_find_benchmark.cpp', *[root / f'external/gd/source/{n}' for n in ('gd_arguments.cpp', 'gd_arguments.h', 'gd_arguments_shared.cpp', 'gd_arguments_shared.h', 'gd_benchmark.cpp', 'gd_benchmark.h')]]},
    'libraries': {name: capture(['ldd', str(p)]) for name,p in binaries.items()},
    'sampling': '2 executions, each 2 rounds; six configurations then mirrored; 8 batch means per configuration and scenario; 10000 samples, 3 warmups, 50 names, 200 finds/sample except all=50',
}
(out / 'environment.json').write_text(json.dumps(metadata, indent=2) + '\n')
for execution in range(2):
    (out / f'processes-before-{execution}.txt').write_text(capture(['top', '-b', '-n', '2', '-d', '1', '-w', '160']))
    subprocess.run(['taskset', '-c', '4', 'python3', '-c', 'import time\nt=time.perf_counter()+2\nwhile time.perf_counter()<t: pass'], check=True)
    combinations = [(name, impl) for name in binaries for impl in ('compact', 'shared')]
    with (out / f'run-{execution + 1}.csv').open('w') as raw, (out / f'verification-{execution + 1}.txt').open('w') as verify:
        writer = csv.writer(raw)
        writer.writerow(['toolchain', 'implementation', 'mode', 'scenario', 'count', 'samples', 'warmups', 'finds_per_sample', 'batch', 'mean_ns_sample', 'mean_ns_find', 'min_ns_sample', 'max_ns_sample', 'stddev_ns_sample'])
        batch = 0
        for round_number in range(2):
            scenarios = ['missing']
            if (round_number + execution) % 2:
                scenarios.reverse()
            order = combinations + list(reversed(combinations))
            if execution:
                order = list(reversed(combinations)) + combinations
            for scenario in scenarios:
                for name, impl in order:
                    result = subprocess.run(['taskset', '-c', '4', str(binaries[name]), impl, 'guarded', scenario, '10000', '50', str(batch)], text=True, capture_output=True, check=True)
                    row = next(csv.reader(result.stdout.splitlines()))
                    if len(row) != 13 or 'verified C++: entries=50' not in result.stderr:
                        raise RuntimeError(f'Unexpected result: {result.stdout} {result.stderr}')
                    writer.writerow([name, *row])
                    raw.flush()
                    verify.write(f'{name} {impl} {scenario} batch={batch}\n{result.stderr}')
                    verify.flush()
                    print(f'execution={execution+1} {batch}: {name} {impl} {scenario}: {row[9]} ns/find', flush=True)
                    batch += 1
    (out / f'processes-after-{execution}.txt').write_text(capture(['top', '-b', '-n', '2', '-d', '1', '-w', '160']))
