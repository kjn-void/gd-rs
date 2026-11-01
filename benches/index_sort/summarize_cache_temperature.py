#!/usr/bin/env python3
"""Pool the upstream harness's per-process sample means and variances."""

import csv
import json
import math
from pathlib import Path
import sys


def summarize(directory):
    groups = {}
    paths = sorted(directory.glob("run-*.csv"))
    if not paths:
        raise ValueError(f"No run-*.csv files in {directory}")
    for path in paths:
        text = path.read_text()
        if "# stable row + metadata verification passed" not in text:
            raise ValueError(f"Incomplete or unverified run: {path}")
        rows = list(csv.DictReader(line for line in text.splitlines() if not line.startswith("#")))
        probe_modes = ["warm", "upstream_walk", "upstream_range"]
        sort_modes = ["warm", "upstream_walk"]
        if "native_range=unavailable" not in text:
            probe_modes.append("native_range")
            sort_modes.append("native_range")
        expected = {("probe", "0", mode) for mode in probe_modes}
        expected.update(("sort", str(column), mode) for column in range(7)
                        for mode in sort_modes)
        keys = [(row["kind"], row["column"], row["mode"]) for row in rows]
        if set(keys) != expected or len(keys) != len(expected):
            raise ValueError(f"Missing or duplicate cases: {path}")
        for key, row in zip(keys, rows):
            groups.setdefault(key, []).append({
                "file": path.name,
                "n": int(row["samples"]),
                "mean_ns": float(row["mean_ns"]),
                "sd_ns": float(row["sd_ns"]),
            })
    result = {}
    for (kind, column, mode), values in sorted(groups.items()):
        if len(values) != len(paths):
            raise ValueError(f"Inconsistent mode availability for {kind}/{column}/{mode}")
        n = sum(v["n"] for v in values)
        mean = sum(v["n"] * v["mean_ns"] for v in values) / n
        variance = sum((v["n"] - 1) * v["sd_ns"] ** 2 +
                       v["n"] * (v["mean_ns"] - mean) ** 2 for v in values) / (n - 1) if n > 1 else 0
        result[f"{kind}/{column}/{mode}"] = {
            "samples": n, "processes": len(values), "mean_ns": mean,
            "sd_ns": math.sqrt(variance), "process_stats": values,
        }
    warm = result["probe/0/warm"]["mean_ns"]
    for mode in ("warm", "upstream_walk", "upstream_range", "native_range"):
        if f"probe/0/{mode}" not in result:
            continue
        entry = result[f"probe/0/{mode}"]
        entry["ns_per_load"] = entry["mean_ns"] / 512
        entry["ratio_to_warm"] = entry["mean_ns"] / warm
    return result


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(f"Usage: {sys.argv[0]} RESULTS_DIRECTORY")
    print(json.dumps(summarize(Path(sys.argv[1])), indent=2))
