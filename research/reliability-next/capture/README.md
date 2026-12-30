# How many daily M5+ events did the top 5% include?

**Mixed tied ridge on the 2014–25 revised replay and missed four more
events than ridge under delayed reporting.** It missed fewer events
than Soon under both assumptions, but the 2026 replay reversed that
comparison. There is no consistent advantage at this area cutoff.

Supplement to the [main comparison](../README.md) using existing fitted
models. The [plan](PLAN.md) was [hashed](PLAN.sha256) before calculating
these rankings. The count-score comparisons were already known.
[Machine-readable results](capture.json) include every issue year and both
reporting assumptions.

## What counts as a hit?

At every midnight UTC, rank 130,392 equal-area cells by expected M5+
count over the next 24 hours. Keep exactly 6,520 cells, taking the lower
cell index first on ties. This follows [the earlier convention](../../showcase/METHODS.md).
Area coverage is 5.0003% and time coverage is every complete daily issue.
Score each origin inside a selected cell as a hit. Also count hits once
per occupied cell per day to reduce the influence of repeats. An occupied
cell can contain several earthquakes.

The new probability conversion and the original one are each increasing
functions of expected count within an issue. They leave a model's ordering
unchanged. Only rate differences can change the selected cells. The delayed
scenario perturbs recent reports for the additional correction, leaving
the underlying historical Soon grids fixed. This is a comparison on
revised historical data. It does not reproduce issue-time data availability
in the whole system. All four forecasts face the same events and exposure.

## 2014–25 replay

Across 4,383 daily issues, 20,821 events occupied 17,664 cell-issues.
Revised Mixed recovered 54 events outside Soon’s selected area and
lost 46 that Soon included. Its net gain of eight events is 0.038
percentage points. With delayed reports the difference narrowed to
five events. In each scenario Mixed beat Soon in six years and
trailed in six. The earlier [Deep correction](../../residual/README.md)
missed 1,485 on the revised replay. We compare the three new fits and
unchanged Soon without selecting by capture.

The last two columns count events captured only by Mixed or only by
the named alternative in each pairwise comparison. The JSON contains
these counts for occupied cell-issues as well.

| Reports | Model | Hits | Misses | Events hit | Occupied hits | Occupied misses | Mixed only | Other only |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Revised | Soon | 19,317 | 1,504 | 92.777% | 16,303 | 1,361 | 54 | 46 |
| Revised | Ridge | 19,325 | 1,496 | 92.815% | 16,312 | 1,352 | 20 | 20 |
| Revised | CART | 19,320 | 1,501 | 92.791% | 16,308 | 1,356 | 25 | 20 |
| Revised | Mixed | 19,325 | 1,496 | 92.815% | 16,312 | 1,352 | — | — |
| Delayed | Soon | 19,317 | 1,504 | 92.777% | 16,303 | 1,361 | 52 | 47 |
| Delayed | Ridge | 19,326 | 1,495 | 92.820% | 16,313 | 1,351 | 18 | 22 |
| Delayed | CART | 19,318 | 1,503 | 92.781% | 16,306 | 1,358 | 28 | 24 |
| Delayed | Mixed | 19,322 | 1,499 | 92.801% | 16,310 | 1,354 | — | — |

## Separate 2026 replay

Through 21 December, 355 daily issues covered 1,971 events in 1,649
occupied cell-issues. Mixed missed two more events than Soon, one
more than CART and four or five more than ridge. Only six events
changed status between Mixed and Soon in either scenario. A single
partial year and small numbers of changed captures cannot establish
generalization.

| Reports | Model | Hits | Misses | Events hit | Occupied hits | Occupied misses | Mixed only | Other only |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Revised | Soon | 1,842 | 129 | 93.455% | 1,525 | 124 | 2 | 4 |
| Revised | Ridge | 1,844 | 127 | 93.557% | 1,525 | 124 | 1 | 5 |
| Revised | CART | 1,841 | 130 | 93.404% | 1,523 | 126 | 1 | 2 |
| Revised | Mixed | 1,840 | 131 | 93.354% | 1,522 | 127 | — | — |
| Delayed | Soon | 1,842 | 129 | 93.455% | 1,525 | 124 | 2 | 4 |
| Delayed | Ridge | 1,845 | 126 | 93.607% | 1,526 | 123 | 1 | 6 |
| Delayed | CART | 1,841 | 130 | 93.404% | 1,523 | 126 | 1 | 2 |
| Delayed | Mixed | 1,840 | 131 | 93.354% | 1,522 | 127 | — | — |

## Annual event misses

Soon is shared across both conditions. The last row is the partial
extension. These are paired descriptions using a single area cutoff.
The primary count score measures all forecast rates, including small
differences inside and outside the selected area that can leave the
ranking unchanged.

| Year | Soon | Revised ridge | Revised CART | Revised Mixed | Delayed ridge | Delayed CART | Delayed Mixed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2014 | 116 | 117 | 117 | 119 | 117 | 117 | 119 |
| 2015 | 107 | 109 | 110 | 109 | 107 | 108 | 109 |
| 2016 | 135 | 138 | 139 | 138 | 139 | 142 | 139 |
| 2017 | 135 | 133 | 137 | 137 | 132 | 136 | 137 |
| 2018 | 137 | 133 | 135 | 130 | 133 | 135 | 132 |
| 2019 | 123 | 121 | 119 | 118 | 121 | 119 | 118 |
| 2020 | 103 | 106 | 106 | 108 | 106 | 106 | 108 |
| 2021 | 145 | 145 | 146 | 148 | 146 | 147 | 148 |
| 2022 | 116 | 116 | 113 | 114 | 116 | 113 | 114 |
| 2023 | 125 | 123 | 125 | 123 | 123 | 125 | 123 |
| 2024 | 113 | 111 | 112 | 110 | 111 | 112 | 110 |
| 2025 | 149 | 144 | 142 | 142 | 144 | 143 | 142 |
| 2026 | 129 | 127 | 130 | 131 | 126 | 130 | 131 |

## Implementation checks

The [script](capture.py) loads each complete grid, applies the main
study's fixed and dynamic corrections and forms a separate ranking for
each model and scenario. A deterministic shortcut preserves the full
ordering at the boundary. Let c be the 6,520th largest Soon rate. Every
correction factor is above 0.52 and below 1.90, checked explicitly in
both populations. At least 6,520 corrected rates are therefore above
0.52c. A cell starting below 0.27c cannot reach that level, since
0.27 × 1.90 < 0.52. The script only needs to partition the remaining
rates. Every omitted cell counts as a miss if it had an event.

The first issue of each forecast block also uses a full stable sort for
each model and scenario to verify the selected sets exactly. The script
checks the raw observations and exposure of every dynamic cell, all issue
totals against the ledgers and all four Soon totals per period against
the earlier replay. The [tests](test_capture.py) cover ties, low-rate
omissions, a boundary case, empty issues, multiplicity and paired
differences.

From the repository root, after reconstructing the main study's models
and archives, use Python with NumPy, SciPy and zstd available. The script
starts three processes. It checks the choice seal before loading forecasts.
The output file is created once, then verified byte for byte on reruns.

```sh
(cd research/reliability-next/capture && shasum -a 256 -c PLAN.sha256)
python3 -B -m unittest discover -s research/reliability-next/capture
python3 -B research/reliability-next/capture/capture.py
```
