#!/usr/bin/env bash
# Run after building with -DINDEX_SORT_CACHE_BENCHMARK=ON. Each process rotates
# mode order; all preparation/maintenance is outside the upstream timer.
set -euo pipefail

if [[ $# -lt 3 || $# -gt 5 ]]; then
    echo "Usage: $0 BUILD_DIRECTORY OUTPUT_DIRECTORY CPU [SAMPLES=100] [PROCESSES=3]" >&2
    exit 2
fi
build=$(cd "$1" && pwd)
out=$2
cpu=$3
samples=${4:-100}
processes=${5:-3}
platform=$(uname -s)
[[ $platform == Linux || $platform == Darwin ]]
[[ $cpu =~ ^[0-9]+$ && $samples =~ ^[1-9][0-9]*$ && $processes =~ ^[1-9][0-9]*$ ]]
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
        echo "Affinity: none; user_interactive QoS; CPU argument ignored; one worker"
    fi
    echo "$processes processes x $samples samples; 3 warmups per case"
    echo "Command: $0 $build $out $cpu $samples $processes"
    grep -E '^CMAKE_(CXX_COMPILER|CXX_FLAGS|BUILD_TYPE)' "$build/CMakeCache.txt"
    cat "$build/CMakeFiles/cache_temperature_benchmark.dir/flags.make"
    if [[ $platform == Linux ]]; then
      for file in /sys/devices/system/cpu/cpufreq/policy*/scaling_governor \
                /sys/devices/system/cpu/cpu"$cpu"/cache/index*/{level,type,size,coherency_line_size}; do
        if [[ -r "$file" ]]; then echo "$file: $(cat "$file")"; fi
      done
      sha256sum "$build/cache_temperature_benchmark" "$build/upstream-benchmark/"gd_benchmark.*
    else
      shasum -a 256 "$build/cache_temperature_benchmark" "$build/upstream-benchmark/"gd_benchmark.*
    fi
} > "$out/environment.txt"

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
    "$build/cache_temperature_benchmark" "$cpu" "$samples" "$i" \
        > "$out/run-$i.csv" 2> "$out/run-$i.stderr"
done
echo "Saved $processes verified runs to $out"
