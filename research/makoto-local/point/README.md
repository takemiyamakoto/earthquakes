# Replay a 150 km forecast at any coordinate

Use the archived forecasts to estimate the chance of **at least one
reported M5+ earthquake within 150 km** over a past interval. From the
repository root, try Tokyo for the first week of 2026.

```sh
point=research/makoto-local/point/query.py
python3 -B "$point" --lat 35.6762 --lon 139.6503 --days 7 --issue 2026-01-01
```

Local Makoto gives **11.36%** with revised reports and **11.43%**
with simulated reporting delays. Among worldwide historical queries
in the same revised probability band (10% to below 25%), 3,929 of
26,045 recorded at least one event. The band frequency of 15.09%
summarizes many locations. Tokyo's own frequency can differ.

The default output hides the selected outcome. Add `--observed` to
count recorded epicenters in the exact circle. Add `--json` for
probabilities as fractions, issue dates, calibration counts and
method names. This example near the date line explicitly permits
rounding down to September 28.

```sh
python3 -B "$point" --lat -17.75 --lon 179.90 --days 30 \
  --issue 2026-10-01 --previous --json --observed
```

## How dates and locations work

- Supply latitude north in [−90, 90] and longitude east in [−180, 180].
  The two representations of the date line are equivalent.
- Select 1, 7 or 30 days. Issues begin at midnight UTC, include the
  start and exclude the end. They restart every even January.
  Only complete intervals from January 1, 2014 through December 21,
  2026 are available. The final issue starts on December 21, December
  10 or October 28 respectively.
- Without `--previous`, an ineligible issue date produces an error
  and suggests a valid start. With it the program reports the latest
  eligible start on or before the requested date, retaining both
  dates. A gap near the end of a block can put the requested day
  outside the chosen forecast. Dates beyond the archive are rejected.
- The [neighborhood study](../neighborhood/README.md) uses the centers
  of the original equal-area forecast cells. A center inside the
  circle includes that entire cell's probability contribution.
  Recorded counts use the catalog epicenters themselves. This
  approximation matters near the boundary.
- Both reporting conditions use revised upstream forecasts. Delays
  apply only to the added corrections. Worldwide calibration uses
  2012–13 for queries in 2014–25 and 2014–25 for 2026 queries.
  Query circles can overlap.

The program evaluates all eight models from stored coefficients and
historical inputs, including the earlier products, matched ridge,
CART and Makoto Learn. The selected method failed the full
reliability test at every horizon. This historical replay cannot
establish hazard, future timing or safety.

## Offline requirements

Use Python 3.12 or later with the standard library, `zstd` on PATH
and the existing [historical archives](../../makoto-first/RUN.md).
The tool needs the original repository layout. It reads Soon grid
chunks and ledgers under `.cache/showcase/v1`, background rows under
`.cache/residual/v1`, dynamic predictors under `.cache/reliability-next/v1`,
and the spatial and history tables in the `makoto-horizons` and
`makoto-first` caches. A clean clone or the compact viewer alone
lacks these grids. The program makes no network requests and fits
nothing. The model files and earlier calibration summaries are
checked against their pinned release manifests. The large local
input caches are trusted. Missing inputs produce an error.

## Verification

```sh
w=research/makoto-local/point
python3 -B -m unittest discover -s "$w"
(cd "$w" && shasum -a 256 -c SHA256SUMS)
```

The tests compare the independent scalar decoder with the sealed
24-city panel, check the antimeridian and poles, verify threshold
and calendar rules and ensure the selected outcome stays hidden
unless requested. Across 40 location-issues and both reporting modes,
all 640 probabilities agreed within 5 × 10⁻⁹, the precision of the
rounded panel. All corresponding observed counts agreed exactly.
