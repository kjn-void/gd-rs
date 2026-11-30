
guarded: ns/find, arithmetic mean [min–max batch mean]
| Scenario | C++ compact | C++ shared | gd-rs linear | gd-rs ahash | Linear vs compact | Linear vs shared | ahash vs linear |
|---|---:|---:|---:|---:|---:|---:|---:|
| all | 50.01 [49.73–50.73] | 68.93 [66.41–73.06] | 43.62 [42.74–45.71] | 6.77 [5.57–7.59] | -12.8% | -36.7% | -84.5% |
| first | 2.30 [2.11–2.38] | 2.23 [2.16–2.36] | 2.53 [2.40–2.72] | 3.74 [3.66–3.78] | +10.0% | +13.3% | +47.9% |
| last | 94.64 [92.07–98.68] | 106.86 [102.77–118.13] | 88.67 [86.82–95.38] | 4.06 [3.87–4.48] | -6.3% | -17.0% | -95.4% |
| missing | 64.38 [62.36–69.26] | 101.89 [88.49–117.48] | 27.45 [27.31–28.02] | 2.33 [2.13–2.69] | -57.4% | -73.1% | -91.5% |

post: ns/find, arithmetic mean [min–max batch mean]
| Scenario | C++ compact | C++ shared | gd-rs linear | gd-rs ahash | Linear vs compact | Linear vs shared | ahash vs linear |
|---|---:|---:|---:|---:|---:|---:|---:|
| all | 58.00 [57.66–58.65] | 69.97 [67.79–76.55] | — | — | — | — | — |
| first | 2.32 [2.14–2.51] | 2.34 [2.21–2.51] | — | — | — | — | — |
| last | 99.09 [97.43–101.30] | 107.88 [104.76–109.20] | — | — | — | — | — |
| missing | 68.74 [61.89–70.83] | 92.00 [79.55–105.26] | — | — | — | — | — |

Ahash index build + drop: 382.76 ns [374.38–388.60], 8 batches
