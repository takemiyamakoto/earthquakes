# Reference census and verification

[Results](README.md) · [Count plan](PLAN.md) · [Area plan](CAPTURE.md) ·
[Development subset](SUBSET.md) · [Input hashes](inputs.json)

## Population and scope

The common source is the [original showcase](../../showcase/METHODS.md).
A count forecast uses cells of equal area on the global 320-ring
grid. Issues start at midnight UTC on January 1 of even years.
Only complete, nonoverlapping windows within each two-year block are
scored. The boundary at the end of the data is December 22, 2026 UTC,
exclusive. Keep every cell, including cells with zero recorded events.
The two reporting scenarios share all labels. Upstream historical
systems remain fixed and reported magnitudes and locations can reflect
later revisions. This cannot measure end-to-end operational performance.

The reference file combines the original showcase, the [residual
study](../../residual/METHODS.md), the [third study](../../reliability-next/README.md)
and its [transfer](../../reliability-next/transfer/README.md),
[calibration](../../reliability-next/calibration/README.md) and
[capture](../../reliability-next/capture/README.md) supplements. The
loop reads only earlier results and score tapes. Checks cover 29
published records, three release manifests and 36 historical score tapes.
Every published record is checked against its study's checksum file.
The three released score series agree on horizon, issue and event
counts and occupied cells. The raw Soon score and exposure totals must
agree within 0.00001. Historical score tapes are checked against
reported scores, single-block statistics and a reconstructed issue
calendar before use. The extra [area calculation](area.py) reuses
saved coefficients directly and checks each model against these scores.

The original Soon study's sampled exposure is an estimator on different
rows. [Latent](../../../docs/latent.md) compares against a different
earlier forest, and [Sky](../../../docs/sky.md) likewise uses sampled
rows. [Robust](../../../docs/robust.md) and the other conditional
location studies use different magnitudes, event selection or known
occurrence. The historical Outlook variant with linear terms only
exists in this archive just for the daily horizon. Its folded version,
named Outlook, includes Makoto directions. We include no unsupported
monthly linear comparison and no real-time method that updates during
an issue.

## Data layout

[references.json](references.json) is keyed by period, reporting
scenario and horizon in days, as in `["replay"]["revised"]["7"]`.
Periods are `dev` (2004–13 in earlier studies), `replay` (2014–25)
and `extension` (partial 2026). The [separate development subset](development-2008.json)
starts in 2008 and uses just scenario and horizon as the first keys.
It reuses the three saved two-year blocks. It excludes early issues
from scoring while retaining their role in training. The person
comparing a new forecast must match period, horizon and scenario.

Each main record contains `issues`, `cellIssues`, `events`, `occupied`
and `models`. A total of 732 method entries includes repeated controls
and diagnostic alternatives. These are dependent measurements.
The `leader` key gives the largest point gain among the upstream
systems, the original showcase's history and physical models and
their primary affine, ridge and boosting controls, residual ridge,
CART, axis tree, Geometry, Deep, the third study's ridge, CART and
mix, and the primary daily transfer and its own matched controls.
The explicit list is `MAIN` in [census.py](census.py). The `maximum`
key also admits recorded alternative seeds, leave-one-term-out fits,
per-partition and local adjustments, the [nested controls](../../residual/diagnosis/CONTROL.md),
ablation fits and standalone pair families. For delays only include
forecasts actually evaluated that way plus unchanged upstream systems.
These point rankings carry selection bias and do not define a tested
forecast.

The `models` names `ridge`, `cart`, `mix`, `relu`, `deep` and `geometry`
refer to the third study. Prefixes `showcase.`, `residual.`, `nested.`
and `transfer.` identify other studies. Numeric fields are included
where the sources permit.

- `gain` gives the difference from Soon per recorded M5+ event. For
  expected count μ and observed count y, `score` sums y log μ − μ.
  Where only a gain was stored, recover the score by adding gain
  times all events to Soon's score. `expected` sums all predicted
  counts. `first` and `repeat` are total changes in log-rate terms
  for the first event per occupied cell-issue and all additional
  events. They share the exposure change. Sum both plus expected
  count for Soon minus expected count for the method to reproduce
  the total change in score.
- For observed count N, forecast total M and Soon total S worldwide
  on each issue, sum N log(M/S) + S − M to obtain the total-rate
  term. The difference between overall gain and this term measures
  spatial placement. Both `totalGain` and `placementGain` use the
  overall event denominator. Each `windowComponents` pair gives
  these quantities in time order per event in the corresponding
  two-year block. `fixed` and `dynamic` partition the same gain by
  the third study's routing. `positiveYears` counts issue years with
  positive net gain.
- `regionRange` and `windowRange` are archived paired 95% ranges
  against Soon obtained by resampling region-quarters or entire
  fitting windows. `mixMinusRange` compares the third study's mix
  against that named row directly using region-quarters.
  `transferRegionRange` uses region by fitting period. The nested
  `timeRange` uses time blocks. `omitOne` and `omitTen` give the
  gain left after excluding the busiest region-quarters.
- `brier` is occurrence Brier loss times one million per cell-issue.
  `log` is the summed Bernoulli log score. `bandError` is the sum
  of absolute observed minus expected occupancies across fixed bands
  divided by occupied cell-issues. The third study's ridge, CART and
  mix use their own calibrated probabilities, with the earlier
  conversion for the same mix counts in `previousConversion`.
  Supplemental daily conversions on fixed counts are under `monotone`
  and `geometric`. The original ratings of residual Deep and Soon
  retain the previous conversion.
- [area.json](area.json) uses period, horizon, scenario and model.
  Rank positive expected counts every issue, break ties by ascending
  cell index and take 6,520 of 130,392 cells. Verify the selection
  against full stable sort on each block's first issue. `gained` and
  `lost` are individual events changing inclusion relative to Soon.
  `inside` and `outside` partition the change in count score by
  membership in **Soon's** selected set, dividing each by all events.
  Sum them to recover `gain`. They measure score changes in the same
  cells across all models, independent of membership in the model's
  own selected area.

## Reproduction

Use the [previous study's environment and prepared historical
inputs](../../reliability-next/RUN.md), including its cached scores,
features and earlier full grids. The standalone JSONs require no
training or download. From the project root run

```sh
w=research/makoto-horizons/references
(cd "$w" && shasum -a 256 -c PLAN.sha256 CAPTURE.sha256 SUBSET.sha256)
python3 -B "$w"/census.py
python3 -B "$w"/subset.py
python3 -B "$w"/area.py
python3 -B -m unittest discover -s "$w"
```

The first calculation records inputs and cross-checks the scores. The
second checks the development subset and the third reconstructs the
longer-horizon rankings in two processes. Existing results must match
byte for byte on the original platform. No historical result is written.
