#!/usr/bin/env python3
"""Pool the per-process warm/cold workflow means and sample variances."""

import csv
import json
import math
from pathlib import Path
import sys


def summarize(directory):
    result = {}
    for language, methods in [
        ("cpp", ["cpp_gd_key", "cpp_std_index", "cpp_soa"]),
        ("rust", ["rust_key", "gd_rs_view", "gd_rs_materialize"]),
    ]:
        paths = sorted(directory.glob(f"{language}-run-*.csv"))
        if not paths:
            raise ValueError(f"No {language} runs in {directory}")
        groups = {}
        expected = {(method, str(column), mode) for method in methods
                    for column in range(7) for mode in ("warm", "cold")}
        expected.update((f"{language}_probe", "0", mode) for mode in ("warm", "cold"))
        for path in paths:
            text = path.read_text()
            if "# full-row" not in text or "verification passed" not in text:
                raise ValueError(f"Incomplete or unverified run: {path}")
            rows = list(csv.DictReader(line for line in text.splitlines() if not line.startswith("#")))
            keys = [(row["method"], row["column"], row["mode"]) for row in rows]
            if set(keys) != expected or len(keys) != len(expected):
                raise ValueError(f"Missing/duplicate cases: {path}")
            for key, row in zip(keys, rows):
                groups.setdefault(key, []).append({
                    "file": path.name, "n": int(row["samples"]),
                    "mean_ns": float(row["mean_ns"]), "sd_ns": float(row["sd_ns"]),
                })
        for (method, column, mode), values in sorted(groups.items()):
            n = sum(v["n"] for v in values)
            mean = sum(v["n"] * v["mean_ns"] for v in values) / n
            variance = sum((v["n"] - 1) * v["sd_ns"] ** 2 + v["n"] * (v["mean_ns"] - mean) ** 2
                           for v in values) / (n - 1) if n > 1 else 0
            result[f"{method}/{column}/{mode}"] = {
                "samples": n, "processes": len(values), "mean_ns": mean,
                "sd_ns": math.sqrt(variance), "process_stats": values,
            }
    return result


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit(f"Usage: {sys.argv[0]} RESULTS_DIRECTORY")
    print(json.dumps(summarize(Path(sys.argv[1])), indent=2))
