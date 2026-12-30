# What drove the weekly and monthly gains?

**The adjustment for additional events supplied 81% of the 2014–25
monthly gain over matched ridge and 84% of the weekly gain using
revised reports.** That additional-event adjustment remained helpful
against ridge in the partial 2026 replay. A larger loss from the
first-event adjustment reversed the monthly ranking. These are
[post hoc](PLAN.md) descriptions of the same fixed parameters.

[Full breakdown](results.json) · [Subspace effects](pieces.json) ·
[Main method](../settings.md)

## Contributions by model component

The first component adjusts the probability of one or more M5+ events.
The extra component adjusts the expected number beyond the first.
Both feed the forecast of the total count. All columns below are
**total nats** for separate Makoto minus the named reference, summed
over every global cell. Positive values favor Makoto. Rounding can
affect the last digit. Each reporting assumption scores the same events.

| Period | Days | Reference | Revised first | Revised extra | Revised total | Delayed first | Delayed extra | Delayed total |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2014–25 | 7 | Ridge | +4.44 | +22.91 | +27.35 | +4.37 | +23.89 | +28.26 |
| 2014–25 | 7 | Anchor | +6.64 | +76.95 | +83.59 | +6.14 | +80.18 | +86.31 |
| 2014–25 | 30 | Ridge | +8.23 | +35.15 | +43.39 | +8.18 | +35.17 | +43.35 |
| 2014–25 | 30 | Anchor | +7.86 | +124.43 | +132.29 | +7.44 | +125.70 | +133.14 |
| 2026 | 7 | Ridge | −0.20 | +1.03 | +0.83 | −0.19 | +1.00 | +0.81 |
| 2026 | 7 | Anchor | +3.46 | +1.61 | +5.07 | +3.42 | +1.92 | +5.34 |
| 2026 | 30 | Ridge | −2.79 | +0.90 | −1.89 | −2.78 | +0.93 | −1.85 |
| 2026 | 30 | Anchor | −0.82 | −1.23 | −2.06 | −0.83 | −1.05 | −1.88 |

Fix anchor mean m and chance p. The first multiplier changes the count
by p(1 − p) times its change. The extra multiplier changes the count
by (m − p) times its change. For reference mean B and Makoto mean A
use the common slope log(A/B)/(A − B), with limit 1/B. For observed y,
each component receives its own change in expected count times
(y × slope − 1). This is a straight-line allocation in count space.
It exactly reproduces y log(A/B) + B − A and includes all empty cells.

## Which observed events moved the score?

This is a different partition of the **same** total gain. For
2014–25 revised monthly forecasts against ridge, counting one log
term per occupied cell gave −25.855 nats. The remaining observed
events gave +28.904. The expected-count penalty added +40.338 as
Makoto issued fewer expected events. The comparable weekly terms
were −2.416, +27.752 and +2.012. An adjustment to the extra count
can improve the score even on an empty cell. These figures alone
cannot show that the model anticipated the timing of a cluster.

## Geographic concentration

The largest revised monthly contribution over ridge in 2014–25
came from region 383, near 54.91° N, 154.20° E. Its 532 events and
all its empty exposures contributed +9.331 nats. Region 236 near
5.04° N, 124.94° E contributed −4.426 across 1,114 events. Coordinates
summarize the scored cell centers in each region.

After removing the ten regions that helped the most, monthly gain
over ridge remained +0.000458 nats per event revised and +0.000453
delayed. Weekly gain reversed to −0.000462 and −0.000401. Removing
the ten most favorable **region-quarters** instead left +0.000678
and +0.000677 monthly and just +0.000017 and +0.000055 weekly.
These omissions deliberately select by observed score and are
sensitivity checks only. Partial 2026 weekly gains reversed upon
removing just the single most favorable region. Region 168 near
15.17° S, 164.54° E contributed −3.918 nats over 118 events in the
revised monthly extension, larger than the entire net deficit.

## Which Makoto subspaces contributed?

The following are additive total nats against separate ridge, with
the original [eight groups](../spatial.py) numbered from one. The
features overlap. Each term includes that group's projection away
from the full linear predictor. None identifies a physical cause.

| Group | 7 days revised | Delayed | 30 days revised | Delayed | 2026 weekly revised | Delayed | 2026 monthly revised | Delayed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | +1.133 | +1.239 | +1.237 | +1.214 | −2.304 | −2.249 | −1.744 | −1.749 |
| 2 | −3.192 | −2.901 | +0.057 | −0.014 | −0.525 | −0.549 | −1.904 | −1.876 |
| 3 | −0.384 | −0.055 | +3.525 | +3.524 | +0.508 | +0.503 | +0.607 | +0.606 |
| 4 | +9.350 | +9.342 | +10.313 | +10.324 | +1.343 | +1.245 | −0.483 | −0.471 |
| 5 | +1.650 | +1.621 | +4.036 | +3.979 | +0.804 | +0.796 | +1.128 | +1.129 |
| 6 | +10.139 | +10.350 | +14.016 | +14.145 | +0.669 | +0.651 | −0.452 | −0.452 |
| 7 | +3.809 | +3.948 | +6.774 | +6.730 | +1.267 | +1.237 | −0.151 | −0.149 |
| 8 | +4.842 | +4.719 | +3.428 | +3.447 | −0.929 | −0.823 | +1.112 | +1.110 |

Group 6 combines the steady rate with the earlier catalog contrast
and changes over the last four years and the last year. Group 4
combines steady rate, M5.5+ fraction, relative local magnitude mix
and deep share. Together they contributed +24.33 of +43.39 monthly
nats in 2014–25, then −0.94 in 2026 with revised reports. Group 5,
which includes depth reporting features, contributed positively to
all eight aggregates. This retrospective observation should be tested
on fresh data. It may reflect reporting patterns.

Reconstruct the earlier exposure-weighted projection separately
for each group's **already weighted** basis columns. Linearity makes
their sum the archived subtraction, matching it within 1.59 × 10⁻¹².
Scale each group's signed remainder by the full multiplier change
divided by the summed remainder, using the derivative at zero. This
allocates the effects of the common clips proportionally. Apply the
count-score secant above. This is one path-dependent accounting of
fixed fitted rules. It gives no evidence about what refitting without
a group would achieve.

## Reproduce

From the project root, with the [main inputs](../settings.md) and
completed main replay caches, run

```sh
w=research/makoto-horizons/explain
export OPENBLAS_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
export OMP_NUM_THREADS=1 MKL_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1
(cd "$w" && shasum -a 256 -c PLAN.sha256)
python3 "$w"/extract.py
python3 "$w"/explain.py
python3 "$w"/pieces.py
```

No search or model parameters are changed. [Extraction](extract.py)
sums first and extra exposures over the complete grid and evaluates
log terms on occupied cells. [Reconciliation](explain.py) verifies
each score partition against the published comparisons. The largest
disagreement for any complete region within any individual fitting
block was below 4.8 × 10⁻¹⁴ total nats. [Subspace reconstruction](pieces.py)
verifies both component sums separately. In the output, periods run
from the 2014 fitting window through 2026, horizons are 7 then 30,
scenarios are revised then delayed, components are first then extra
and groups follow the order above.
