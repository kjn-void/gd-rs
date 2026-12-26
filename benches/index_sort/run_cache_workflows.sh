#!/usr/bin/env bash
# Compare all three C++ and three Rust workflows. Build both languages first.
# Each independent process rotates method/mode order; prepare/evict outside timing.
set -euo pipefail

if [[ $# -lt 4 || $# -gt 6 ]]; then
    echo "Usage: $0 CPP_BUILD_DIRECTORY RUST_BINARY OUTPUT_DIRECTORY CPU [SAMPLES=100] [PROCESSES=3]" >&2
    exit 2
fi
build=$(cd "$1" && pwd)
rust_binary=$(cd "$(dirname "$2")" && pwd)/$(basename "$2")
out=$3
cpu=$4
samples=${5:-100}
processes=${6:-3}
only_language=${CACHE_ONLY_LANGUAGE:-all}
[[ $only_language == all || $only_language == cpp || $only_language == rust ]]
platform=$(uname -s)
[[ $platform == Linux || $platform == Darwin ]]
[[ $cpu =~ ^[0-9]+$ && $samples =~ ^[1-9][0-9]*$ && $processes =~ ^[1-9][0-9]*$ ]]
if [[ $platform == Linux && -r /sys/class/thermal/thermal_zone0/temp ]]; then
    # Build/test load is excluded from timing. Let a hot SoC cool first.
    for ((attempt=0; attempt<120; ++attempt)); do
        temperature=$(cat /sys/class/thermal/thermal_zone0/temp)
        if ((temperature < 65000)); then break; fi
        sleep 2
    done
    if ((temperature >= 65000)); then
        echo "SoC remains at/above 65 C; wait for it to cool before timing" >&2
        exit 1
    fi
fi
mkdir -p "$out"
out=$(cd "$out" && pwd)
if [[ -e "$out/environment.txt" ]]; then
    echo "Refusing to overwrite $out" >&2
    exit 1
fi

{
    date -u
    uname -a
    if [[ $platform == Linux ]]; then
        lscpu
        free -h
    else
        sw_vers
        (sysctl -a 2>/dev/null || true) | grep -E '^hw\.(model|memsize|ncpu|perflevel|l[123]|cacheline)'
        pmset -g therm
    fi
    getconf PAGESIZE
    c++ --version
    cmake --version
    if [[ $platform == Linux ]]; then
        echo "Affinity: CPU $cpu; one worker"
    else
        echo "Affinity: none; each workload requests and verifies user_interactive QoS; CPU argument ignored; one worker"
    fi
    echo "$processes processes x $samples samples; 3 warmups per case"
    echo "Languages: $only_language (CACHE_ONLY_LANGUAGE)"
    echo "Command: $0 $build $rust_binary $out $cpu $samples $processes"
    rustc --version --verbose
    cargo --version
    echo "Rust features: gd-rs default-features=false, german-strings; release; no LTO or target-cpu override"
    echo "RUSTFLAGS=${RUSTFLAGS:-}"
    grep -E '^CMAKE_(CXX_COMPILER|CXX_FLAGS|BUILD_TYPE)' "$build/CMakeCache.txt"
    cat "$build/CMakeFiles/cache_workflows_benchmark.dir/flags.make"
    if [[ $platform == Linux ]]; then
      for file in /sys/devices/system/cpu/cpufreq/policy*/scaling_governor \
                /sys/devices/system/cpu/cpu"$cpu"/cache/index*/{level,type,size,coherency_line_size}; do
        if [[ -r "$file" ]]; then echo "$file: $(cat "$file")"; fi
      done
      sha256sum "$build/cache_workflows_benchmark" "$build/cache_workflow_launcher" "$rust_binary" "$build/upstream-benchmark/"gd_benchmark.*
    else
      shasum -a 256 "$build/cache_workflows_benchmark" "$build/cache_workflow_launcher" "$rust_binary" "$build/upstream-benchmark/"gd_benchmark.*
    fi
} > "$out/environment.txt"

# Both languages walk a buffer of the size GD's all_s() flusher derives from the detected caches.
eviction_bytes=$("$build/cache_workflows_benchmark" --eviction-bytes)
[[ $eviction_bytes =~ ^[1-9][0-9]*$ ]]
echo "Eviction buffer: $eviction_bytes bytes (GD all_s(), twice the combined detected cache levels)" >> "$out/environment.txt"

# Allow short-lived login/metadata collection work to finish before timing.
sleep 2

monitor() {
    while :; do
        date -u
        if [[ $platform == Linux ]]; then
          ps -eo pid,pcpu,comm --sort=-pcpu | head -16 || true
          for file in /sys/class/thermal/thermal_zone*/temp /sys/class/hwmon/hwmon*/temp*_input \
                    /sys/devices/system/cpu/cpufreq/policy*/scaling_cur_freq; do
            if [[ -r "$file" ]]; then echo "$file: $(cat "$file")"; fi
          done
        else
          ps -Ao pid,pcpu,comm -r | head -16 || true
          pmset -g therm
        fi
        sleep 5
    done
}
monitor > "$out/load-thermal-frequency.txt" &
monitor_pid=$!
trap 'kill "$monitor_pid" 2>/dev/null || true; wait "$monitor_pid" 2>/dev/null || true' EXIT

for ((i=0; i<processes; ++i)); do
    # Alternate which language runs first between independent processes.
    for ((j=0; j<2; ++j)); do
        if (( (i+j) % 2 == 0 )); then
            language=cpp
            executable="$build/cache_workflows_benchmark"
            extra=()
        else
            language=rust
            executable="$rust_binary"
            extra=("$eviction_bytes")
        fi
        if [[ $only_language != all && $language != "$only_language" ]]; then continue; fi
        "$build/cache_workflow_launcher" "$cpu" "$executable" "$samples" "$i" ${extra[@]+"${extra[@]}"} \
            > "$out/$language-run-$i.csv" 2> "$out/$language-run-$i.stderr"
    done
done
echo "Saved $processes verified processes per language to $out"
