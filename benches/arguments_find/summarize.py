#!/usr/bin/env python3
"""Summarize equally sized batches; spread is between batch means."""

import csv
import statistics
import sys
from collections import defaultdict
from pathlib import Path

groups = defaultdict(list)
for filename in sys.argv[1:]:
    with Path(filename).open() as source:
        for row in csv.DictReader(source):
            groups[(row["mode"], row["scenario"], row["implementation"])].append(float(row["mean_ns_find"]))

for mode in ("guarded", "post"):
    print(f"\n{mode}: ns/find, arithmetic mean [min–max batch mean]")
    print("| Scenario | C++ compact | C++ shared | gd-rs linear | gd-rs ahash | Linear vs compact | Linear vs shared | ahash vs linear |")
    print("|---|---:|---:|---:|---:|---:|---:|---:|")
    for scenario in ("all", "first", "last", "missing"):
        means = {}
        cells = []
        for implementation in ("compact", "shared", "rust-linear", "rust-ahash"):
            values = groups.get((mode, scenario, implementation), [])
            if values:
                mean = statistics.mean(values)
                means[implementation] = mean
                cells.append(f"{mean:.2f} [{min(values):.2f}–{max(values):.2f}]")
            else:
                cells.append("—")
        changes = [f"{(means['rust-linear'] / means[cpp] - 1) * 100:+.1f}%" if "rust-linear" in means else "—" for cpp in ("compact", "shared")]
        changes.append(f"{(means['rust-ahash'] / means['rust-linear'] - 1) * 100:+.1f}%" if "rust-linear" in means else "—")
        print(f"| {scenario} | {' | '.join(cells + changes)} |")

builds = groups.get(("guarded", "build", "rust-build"), [])
if builds:
    print(f"\nAhash index build + drop: {statistics.mean(builds):.2f} ns [{min(builds):.2f}–{max(builds):.2f}], {len(builds)} batches")
