# Historical reporting and network coverage

[The generator](../scripts/gate-quality.mjs) produces 12 spatial contrasts
for each even January from 2004 through 2024. These features describe
how ComCat has recorded earthquakes near each cell. They can help the
learner distinguish variation in depth reporting from variation in the
fitted sheets. They carry no direct measurement of fault motion. A
catalog alone cannot establish how many earthquakes went unreported.

## Which reports enter each map

The generator checks each of the 128 quarterly M4+ files from 1992–2023
against the SHA-256 in the [pinned metadata](../data/footprint-history.meta.json)
and checks the deduplicated annual counts. It reads the same cached
files as [footprint_history.py](../scripts/footprint_history.py),
including the strictly bounded final quarter of 2023. The derived
history CSV omits the network fields, so the original slices are needed.
No new data is downloaded.

A map for year Y uses origin times from 1 January Y−12 inclusive through
1 January Y exclusive. The 2024 map therefore uses 2012–2023. Changes
to reporting practices in later years cannot affect the historical
standardization. The archived ComCat rows include revisions made after
the origin time. This is a retrospective simulation with revised data.

Assign each event to a cell by latitude and longitude. Keep the first
report per cell and UTC month separately for M4.0 to below M4.8 and
M4.8 or above. Break equal-time ties by event ID. Keep reports at
exactly 10 km in this historical sample to learn the frequency of that
catalog value. For the forecast evaluation, the first M4.8+ event in
the cell-month is chosen before excluding exact 10 km outcomes. A
later event never replaces an excluded first report.

## Columns

Each number is a standardized contrast. Positive means the observed
value or fraction tends to be higher than the corresponding worldwide
average. For instance, positive `depthError` indicates larger reported
errors. The direction that improves the score is left to the learner.

| Index | Column | Input for each selected report |
|---:|---|---|
| 0 | `nst` | log(1 + station count) |
| 1 | `gap` | Azimuthal gap in degrees divided by 180 |
| 2 | `dmin` | log(1 + nearest station distance in degrees) |
| 3 | `rms` | log(1 + reported RMS residual in seconds) |
| 4 | `depthError` | log(1 + reported depth error in km) |
| 5 | `horizontalError` | log(1 + reported horizontal error in km) |
| 6 | `magNst` | log(1 + magnitude station count) |
| 7 | `hasDepthError` | Indicator that a depth error was supplied |
| 8 | `smallLow` | Fraction below M4.4 among the smaller reports |
| 9 | `smallShare` | Fraction of occupied cell-month and magnitude-band pairs in the smaller band |
| 10 | `largeNonTen` | Fraction with depth other than 10 km among larger reports with a valid depth |
| 11 | `smallNonTen` | Same fraction among smaller reports |

For columns 0–7, use separate global means and standard deviations per
historical year and magnitude group. Group boundaries are M4, 4.4,
4.8, 5.2 and 5.6 inclusive at the lower edge. The last group contains
all M5.6+ events. For 8–11, use the annual worldwide fraction within
each column's denominator. A valid depth is between 0 and 700 km.

Skip missing, nonfinite and negative measurements. For columns 0–6
set the contrast to zero in a group with fewer than 20 measurements
or less than 10% coverage. This keeps sparsely populated metadata from
dominating the early maps. In the 2004 map, `dmin` and
`horizontalError` are zero everywhere. In 2024 those columns have
nonzero values in 38,170 and 37,377 cells respectively. Divide by at
least 0.05 for the transformed measurements or 0.25 for the binary
features. Clip the resulting contrasts to [−3, 3].

## Pooling and reproduction

Weight past reports by a 36-month half-life measured from the midpoint
of the report month. Multiply by a Gaussian spatial weight
exp(−0.5 × (distance / 100 km)²), truncated at 300 km between cell
centers. Use weight 2 for the same cell. Divide each weighted sum by
its weight total plus four neutral observations. Cells with no
information receive zero.

With the pinned raw archive available, run from the repository root

```sh
node scripts/gate-quality.mjs
node scripts/gate-quality.mjs --check
node --test tests/gate-quality.test.mjs
```

Each `.cache/footprint/conditional/quality-YEAR.bin` contains 73,336
rows of 12 Float32 values in cell-major order, 3,520,128 bytes in all.
The 2024 file on the little-endian build host had SHA-256
`2e0bfec2c1e494c139ec0b89ebd20235af8fbd6425f799677d4e2853a4816364`.
The check rebuilds every map in memory and validates it against the
local files. The synthetic tests run independently of the archive.
