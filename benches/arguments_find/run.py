#!/usr/bin/env python3
"""Run verified C++/Rust hot-cache lookups sequentially on Linux or macOS."""

import argparse
import csv
import datetime
import hashlib
import json
from pathlib import Path
import subprocess
import sys


def capture(command):
    result = subprocess.run(command, text=True, capture_output=True, check=True)
    return result.stdout.strip()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cpp", type=Path)
    parser.add_argument("rust", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--cpu", type=int, default=4)
    parser.add_argument("--samples", type=int, default=10000)
    parser.add_argument("--count", type=int, default=50)
    parser.add_argument("--rounds", type=int, default=2)
    parser.add_argument("--cpp-compiler", default="c++",
                        help="C++ compiler used for this build, recorded in provenance")
    args = parser.parse_args()
    if args.samples < 2 or args.count < 1 or args.rounds < 1:
        parser.error("samples >= 2, count >= 1 and rounds >= 1 required")
    linux = sys.platform.startswith("linux")
    if not linux and sys.platform != "darwin":
        parser.error("Linux or macOS required")
    prefix = ["taskset", "-c", str(args.cpu)] if linux else []
    process_command = ["ps", "-eo", "pid,pcpu,args", "--sort=-pcpu"] if linux else ["ps", "-Ao", "pid,pcpu,comm", "-r"]
    args.output.mkdir(parents=True, exist_ok=False)
    metadata = {
        "utc": datetime.datetime.now(datetime.timezone.utc).isoformat(),
        "command": sys.argv,
        "hostname": capture(["hostname"]),
        "uname": capture(["uname", "-a"]),
        "cpp_toolchain": capture([args.cpp_compiler, "--version"]),
        "rust_toolchain": capture(["rustc", "--version", "--verbose"]),
        "rust_features": "default-features=false; no optional features",
        "workers": 1,
        "affinity": args.cpu if linux else None,
        "workload_qos": "inherited" if linux else "user_interactive, set and verified by each executable",
        "binary_sha256": {
            str(binary.resolve()): hashlib.sha256(binary.read_bytes()).hexdigest()
            for binary in (args.cpp, args.rust)
        },
        "order": "compact shared rust-linear rust-ahash rust-ahash rust-linear shared compact; C++ post loops separately ABBA",
    }
    if linux:
        metadata["lscpu"] = capture(["lscpu"])
        metadata["cpu_governor"] = Path(f"/sys/devices/system/cpu/cpu{args.cpu}/cpufreq/scaling_governor").read_text().strip()
    else:
        metadata["sw_vers"] = capture(["sw_vers"])
        metadata["sysctl"] = capture(["sysctl", "hw.model", "hw.ncpu", "hw.memsize", "hw.perflevel0.name", "hw.perflevel0.physicalcpu", "hw.perflevel1.name", "hw.perflevel1.physicalcpu", "hw.perflevel2.name", "hw.perflevel2.physicalcpu"])
        metadata["thermal_before"] = capture(["pmset", "-g", "therm"])
    (args.output / "environment.json").write_text(json.dumps(metadata, indent=2) + "\n")
    (args.output / "processes-before.txt").write_text(
        capture(process_command) + "\n"
    )
    if linux:
        # Bring the governor up on the selected CPU before the first batch.
        subprocess.run([
            *prefix, sys.executable, "-c",
            "import time\nend=time.perf_counter()+2\nwhile time.perf_counter()<end: pass",
        ], check=True)
    else:
        # Use the actual workload's verified QoS for untimed preconditioning.
        subprocess.run([str(args.cpp.resolve()), "compact", "guarded", "all", "10000", str(args.count), "0"], text=True, capture_output=True, check=True)
    with (args.output / "raw.csv").open("w", newline="") as raw, (args.output / "verification.txt").open("w") as verification:
        writer = csv.writer(raw)
        writer.writerow([
            "implementation", "mode", "scenario", "count", "samples", "warmups",
            "finds_per_sample", "batch", "mean_ns_sample", "mean_ns_find",
            "min_ns_sample", "max_ns_sample", "stddev_ns_sample",
        ])
        batch = 0
        for mode in ("guarded", "post"):
            order = ("compact", "shared", "rust-linear", "rust-ahash", "rust-ahash", "rust-linear", "shared", "compact") if mode == "guarded" else ("compact", "shared", "shared", "compact")
            for round_number in range(args.rounds):
                # Reverse scenario order in the second round as another order check.
                scenarios = ["all", "first", "last", "missing"]
                if round_number % 2:
                    scenarios.reverse()
                for scenario in scenarios:
                    for implementation in order:
                        common = [scenario, str(args.samples), str(args.count), str(batch)]
                        command = [str(args.rust.resolve()), implementation.removeprefix("rust-"), *common] if implementation.startswith("rust-") else [str(args.cpp.resolve()), implementation, mode, *common]
                        result = subprocess.run(
                            [*prefix, *command],
                            text=True, capture_output=True, check=True,
                        )
                        row = next(csv.reader(result.stdout.splitlines()))
                        if len(row) != 13:
                            raise RuntimeError(f"Invalid output: {result.stdout}")
                        if not linux and "verified workload_qos=user_interactive" not in result.stderr:
                            raise RuntimeError("Workload did not confirm user-interactive QoS")
                        writer.writerow(row)
                        raw.flush()
                        verification.write(f"batch={batch} round={round_number} {implementation} {mode} {scenario}\n{result.stderr}")
                        verification.flush()
                        print(f"{batch}: {implementation} {mode} {scenario}: {row[9]} ns/find", flush=True)
                        batch += 1
        for _ in range(args.rounds * 2):
            result = subprocess.run(
                [*prefix, str(args.rust.resolve()), "build", "build", str(args.samples), str(args.count), str(batch)],
                text=True, capture_output=True, check=True,
            )
            writer.writerow(next(csv.reader(result.stdout.splitlines())))
            verification.write(f"batch={batch} index build + drop\n{result.stderr}")
            batch += 1
    (args.output / "processes-after.txt").write_text(
        capture(process_command) + "\n"
    )
    if not linux:
        (args.output / "thermal-after.txt").write_text(capture(["pmset", "-g", "therm"]) + "\n")


if __name__ == "__main__":
    main()
