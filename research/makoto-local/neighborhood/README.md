# At least one M5+ report within 150 km

**Accounting for clustering improved on Poisson probabilities. The
new local Makoto adjustment did not reliably beat the strongest
existing forecasts.** In 2014–25, combining the previous two-part
Makoto cell probabilities gave the best worldwide weekly and 30-day
results on both log score and Brier loss. The local Makoto model
won Brier loss at every horizon in partial 2026, but CART scored
better on weekly and 30-day log score. No horizon met all
[predeclared tests](PLAN.md).

## Worldwide results

Each entry is the new local Makoto model's binary log score minus
the column's score in nats per occupied query. Higher is better.
Both reports use the same outcomes. Delays affect the archived
upstream corrections only. The two Poisson controls across all
horizons passed both score comparisons in favor of local Makoto.
The other comparisons failed at least one requirement.

| Period | Reports | Days | Soon Poisson | Soon calibrated | Prior two-part product | State product | Ridge | CART |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 2014–25 | Revised | 1 | +.01512 | +.00463 | −.00256 | −.00276 | −.00074 | +.00140 |
| 2014–25 | Delayed | 1 | +.01530 | +.00481 | −.00303 | −.00344 | −.00089 | +.00125 |
| 2014–25 | Revised | 7 | +.02360 | −.00294 | −.00684 | −.00545 | −.00136 | −.00112 |
| 2014–25 | Delayed | 7 | +.02387 | −.00267 | −.00639 | −.00554 | −.00143 | −.00138 |
| 2014–25 | Revised | 30 | +.04492 | −.00191 | −.00511 | −.00298 | +.00065 | −.00100 |
| 2014–25 | Delayed | 30 | +.04514 | −.00169 | −.00490 | −.00269 | +.00087 | −.00081 |
| 2026 | Revised | 1 | +.04061 | +.02692 | +.00167 | +.00510 | +.00116 | +.00002 |
| 2026 | Delayed | 1 | +.04319 | +.02949 | +.00243 | +.00452 | +.00125 | −.00022 |
| 2026 | Revised | 7 | +.04633 | +.00312 | +.00039 | +.00073 | +.00018 | −.00054 |
| 2026 | Delayed | 7 | +.04693 | +.00373 | +.00051 | +.00078 | +.00019 | −.00014 |
| 2026 | Revised | 30 | +.09297 | +.00906 | +.00562 | +.00279 | +.00117 | −.00026 |
| 2026 | Delayed | 30 | +.09232 | +.00840 | +.00494 | +.00255 | +.00071 | −.00053 |

The main period contained 18,979, 16,867 and 14,164 occupied queries
at one, seven and 30 days. The revised model expected only 17,893,
16,017 and 13,427. Its revised 30-day log gain over ridge had a
paired 95% range of −.00081 to +.00201. Its weekly loss to ridge
had a range of −.00276 to −.00002. We resampled 91.3125-day worldwide
issue groups 2,000 times, keeping all locations and forecasts together.
These are descriptive ranges on previously examined years.
[Replay](replay.json) and [extension](extension.json) include full
scores, expected counts, nine probability bands, Brier loss per
million queries, and paired ranges for all methods and both panels.

## What the new model learns

Each query includes forecast cells whose centers lie inside a 150 km
circle. Outcomes use exact catalog epicenters, so cell boundaries
introduce approximation. The product forecasts multiply the cell
probabilities of no event and take the complement. The prior two-part
and state models each have their own cell probabilities. Soon's
calibrated control applies its previous constant factor to the summed
mean before Poisson conversion.

For the new methods, H is the negative log of the state model's
product of no-event probabilities. Predict 1 − exp(−H exp(f)). Train
on all 8,192 fixed nearly equal-area directions, grouping empty
observations of identical feature codes by summing H. Inputs describe
exposure, duration, relative rate, concentration, previous clustering
adjustment, depth profile, and recent activity. Ridge estimates f.
Matched alternatives add CART or Makoto Learn directions to the same
linear fit. Makoto searches for ReLU, Deep and oblique terms on five
groups of four features. The coefficient fit projects the terms off
the linear predictors. The [saved fits](fits/2026.json) retain every
rule. Each even-year refit uses only earlier completed blocks.

## Offline city panel

[panel.json](panel.json) holds 355 daily, 50 weekly and 11 monthly
historical issues starting January 1, 2026. Select a city and an
issue date at the chosen horizon. Index counts by issue and city and
probabilities by reporting condition, issue, city and method. The
probabilities are fractions. Show the recorded count alongside the
chance of **at least one** event. The final complete 30-day issue
ends November 26 inclusive. In 2014–25 the new Makoto model led
both daily scores on this panel. In partial 2026 only 35, 33 and
28 city-issues were occupied and different methods led.

The 24 named points are outside the fitting rows. Their circles can
overlap fitting circles and other queries. The cities are a selected
sample. Of 1,971 daily catalog events in partial 2026, 99 fell outside
the global circles, 1,531 appeared once and 341 twice. A query count
is therefore distinct from an earthquake count. This is a historical
demonstration. It cannot establish hazard, earthquake timing or a
prospective advantage.

## Reproduction and verification

From the repository root, portable checks require Python 3.12 only.

```sh
w=research/makoto-local/neighborhood
python3 -B "$w"/checks.py
(cd "$w" && shasum -a 256 -c SHA256SUMS)
```

The [choice lock](lock.json) covers the development scores, source,
engine and development inputs. With the earlier [state study's local
archives](../../makoto-first/RUN.md), stored grids, compiled search
and neighborhood cache, run these checks without fitting.

```sh
p=.cache/loading/py/bin/python
export PYTHONDONTWRITEBYTECODE=1 VECLIB_MAXIMUM_THREADS=1
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
"$p" -m unittest discover -s "$w"
"$p" "$w"/experiment.py verify
"$p" "$w"/verify.py
```

For full reproduction on the original toolchain, run
`circles.py` then `experiment.py` with argument `dev`, verify the
existing lock, then run both scripts in that order with `replay`
and finally `extension`. Each stage requires the preceding archives.

The [independent checks](verification.json) matched every partial
2026 query count by direct distance calculation. For all 24 cities
on the first 30-day issue the maximum discrepancy across forecasts
was below 5 × 10⁻⁹ after display rounding. Recomputing the global
30-day paired ranges agreed within 8.6 × 10⁻¹¹. The verification
script initially used a fixed issue denominator for resampled Brier
loss. It now uses the number of issues in each draw, as the locked
scorer already did. No forecast, interval or decision changed.
