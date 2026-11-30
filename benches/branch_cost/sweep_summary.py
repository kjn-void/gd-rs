#!/usr/bin/env python3
"""Summarize branch_pattern_sweep logs: a Markdown table, 50% crossings and an SVG chart.

Usage: sweep_summary.py RESULTS_DIR [SVG_OUT]
RESULTS_DIR holds one log per core (the file stems in CPUS), each with the CSV output
of several seeds. Every value is the median across seeds.
"""

import math
from pathlib import Path
import statistics
import sys

CPUS = [  # file stem, label, colour
    ("m6", "M6 S-core", "#2f6fdf"),
    ("m4", "M4 P-core", "#7b4fd0"),
    ("225h-e", "Skymont", "#d9822b"),
    ("225h-p", "Lion Cove", "#c23b3b"),
    ("3900x", "Zen 2", "#8a6d3b"),
    ("a76", "Cortex A76", "#3a9a5b"),
    ("a55", "Cortex A55", "#2a9d9d"),
]
TABLE_PERIODS = [2, 8, 64, 512, 1024, 2048, 4096, 6144, 8192, 12288, 16384,
                 32768, 49152, 65536, 98304, 131072, 262144, 1048576, 4194304]


def load(path):
    rows = {}
    for line in path.read_text().splitlines():
        parts = line.split(",")
        if len(parts) == 4 and parts[0].isdigit():
            rows.setdefault(int(parts[0]), []).append((float(parts[2]), float(parts[3])))
    return {period: (statistics.median(v[0] for v in values), statistics.median(v[1] for v in values),
                     min(v[1] for v in values), max(v[1] for v in values), len(values))
            for period, values in rows.items()}


def crossing(series, level=0.5):
    points = sorted(series.items())
    for (a, ra), (b, rb) in zip(points, points[1:]):
        if ra[1] < level <= rb[1]:
            x = math.log2(a) + (level - ra[1]) / (rb[1] - ra[1]) * (math.log2(b) - math.log2(a))
            return 2 ** x
    return None


def svg(data, out):
    width, height, left, right, top, bottom = 760, 430, 64, 20, 28, 102
    plot_w, plot_h = width - left - right, height - top - bottom
    x_of = lambda period: left + (math.log2(period) - 1) / 21 * plot_w
    y_of = lambda fraction: top + (1 - max(-0.05, min(1.05, fraction))) * plot_h
    parts = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" font-family="system-ui, sans-serif" font-size="12">',
             f'<rect width="{width}" height="{height}" fill="#ffffff"/>']
    for fraction in (0, 0.25, 0.5, 0.75, 1):
        y = y_of(fraction)
        parts.append(f'<line x1="{left}" x2="{width - right}" y1="{y:.1f}" y2="{y:.1f}" stroke="#e3e3e3"/>')
        parts.append(f'<text x="{left - 8}" y="{y + 4:.1f}" text-anchor="end" fill="#555">{fraction:g}</text>')
    for exponent in range(1, 23, 3):
        period = 2 ** exponent
        x = x_of(period)
        label = f"{period // 1048576}M" if period >= 1048576 else f"{period // 1024}k" if period >= 1024 else str(period)
        parts.append(f'<line x1="{x:.1f}" x2="{x:.1f}" y1="{top}" y2="{top + plot_h}" stroke="#f0f0f0"/>')
        parts.append(f'<text x="{x:.1f}" y="{top + plot_h + 18}" text-anchor="middle" fill="#555">{label}</text>')
    parts.append(f'<text x="{left + plot_w / 2}" y="{top + plot_h + 38}" text-anchor="middle" fill="#333">Length of the repeating pattern (branches, log scale)</text>')
    parts.append(f'<text transform="translate(16 {top + plot_h / 2}) rotate(-90)" text-anchor="middle" fill="#333">0 = fully learned, 1 = random</text>')
    for index, (stem, label, colour) in enumerate(CPUS):
        series = data[stem]
        path = " ".join(f"{'M' if i == 0 else 'L'}{x_of(p):.1f},{y_of(series[p][1]):.1f}" for i, p in enumerate(sorted(series)))
        parts.append(f'<path d="{path}" fill="none" stroke="{colour}" stroke-width="2.2"/>')
        lx = left + (index % 4) * 170
        ly = height - 34 + (index // 4) * 18
        parts.append(f'<line x1="{lx}" x2="{lx + 22}" y1="{ly - 4}" y2="{ly - 4}" stroke="{colour}" stroke-width="3"/>')
        parts.append(f'<text x="{lx + 28}" y="{ly}" fill="#222">{label}</text>')
    parts.append('</svg>')
    out.write_text("\n".join(parts) + "\n")


def main():
    results = Path(sys.argv[1])
    data = {stem: load(results / f"{stem}.txt") for stem, _, _ in CPUS}
    print("| Period | " + " | ".join(label for _, label, _ in CPUS) + " |")
    print("|---:|" + "---:|" * len(CPUS))
    for period in TABLE_PERIODS:
        print(f"| {period:,} | " + " | ".join(f"{data[stem][period][0]:.2f} ({data[stem][period][1]:.2f})" for stem, _, _ in CPUS) + " |")
    print()
    for stem, label, _ in CPUS:
        seeds = data[stem][2][4]
        print(f"{label}: 50% crossing at about {crossing(data[stem]):,.0f} branches ({seeds} seeds)")
    if len(sys.argv) > 2:
        svg(data, Path(sys.argv[2]))


if __name__ == "__main__":
    main()
