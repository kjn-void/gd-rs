#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 || $# -gt 2 ]]; then
    echo "usage: $0 CPU [ROWS]" >&2
    exit 2
fi

cpu=$1
rows=${2:-500000}
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

# Cargo names the executable, whose directory depends on the Cargo version.
rust_bin=$(
    env -u RUSTFLAGS -u CARGO_ENCODED_RUSTFLAGS CARGO_TERM_COLOR=never \
        cargo bench --bench price_total_500k --no-run 2>&1 |
        tee /dev/stderr |
        sed -n 's/^ *Executable .*(\(.*\))$/\1/p'
)
if [[ -z "$rust_bin" ]]; then
    echo "could not locate the Rust benchmark executable" >&2
    exit 1
fi

cxx=${CXX:-g++}
cpp_bin=target/price_total_500k_cpp
"$cxx" -std=c++20 -O3 -ffast-math -DNDEBUG -fno-exceptions -fno-rtti \
    ${CXXFLAGS_EXTRA:-} \
    benches/cpp-reference/price_total_500k_benchmark.cpp \
    -o "$cpp_bin"

run=(taskset -c "$cpu")

echo "Rust SoA timing"
"${run[@]}" "$rust_bin" timing "$rows"
echo "C++ AoS unrestricted timing"
"${run[@]}" "$cpp_bin" unrestricted timing "$rows"
echo "C++ AoS restricted timing"
"${run[@]}" "$cpp_bin" restricted timing "$rows"

if [[ -n ${PERF_EVENTS:-} ]]; then
    perf_repeat=${PERF_REPEAT:-3}
    for workload in rust unrestricted restricted; do
        echo "perf: $workload"
        if [[ $workload == rust ]]; then
            command=("$rust_bin" perf "$rows")
        else
            command=("$cpp_bin" "$workload" perf "$rows")
        fi
        perf stat -r "$perf_repeat" -e "$PERF_EVENTS" -- \
            "${run[@]}" "${command[@]}"
    done
fi
