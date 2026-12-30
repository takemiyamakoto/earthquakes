# Why the previous 30-day model lost to two ridges in 2026

The [previous choice](../../makoto-horizons/README.md) gained against
both ridges in all six two-year blocks in 2014–25. The two reversals
in partial 2026 have different explanations. **Against the earlier
ridge, pulling its dynamic correction toward Soon was costly. Against
the matched ridge, eleven cells with large counts erased the gain on
all other cells.** Both 2026 differences are small compared to the
variation across issues. This post hoc diagnosis keeps every forecast
and observation in the comparison.

## How much did the ranking change?

The 144 historical issues cover 20,550 reported M5+ events in 15,195
occupied cell-issues. Eleven complete 30-day issues in 2026 cover
January 1 through November 26 UTC, with 1,839 events in 1,305 occupied
cell-issues. All 130,392 cells enter each time. Figures are Makoto
minus reference in nats per event. Ranges use 20,000 paired resamples
of whole worldwide issues with seed 3.

| Reports | Reference | 2014–25 [95% range] | 2026 [95% range] | 2026 issues won |
|---|---|---:|---:|---:|
| Revised | Earlier ridge | +.007246 [.003363, .011914] | −.003361 [−.010945, .004794] | 4/11 |
| Delayed | Earlier ridge | +.008588 [.004121, .013906] | −.001924 [−.010453, .006690] | 5/11 |
| Revised | Matched ridge | +.002111 [.000678, .003648] | −.001027 [−.007026, .003996] | 7/11 |
| Delayed | Matched ridge | +.002109 [.000676, .003642] | −.001007 [−.006966, .003998] | 8/11 |

Sequences can span issues, so the ranges are descriptive. Both
conditions use revised upstream grids. Simulated delays affect the
earlier added correction and its routing. The two scenarios share
outcomes. No prospective inference or operational change follows.

## From the earlier forecast to the matched comparison

These are successive changes in **total** count log score, in nats.
The initial switch from the earlier negative-binomial conversion to
the anchor's simpler occupancy conversion leaves counts unchanged.
Shrinkage keeps one quarter of the earlier ridge log adjustment relative
to Soon. The matched model then adjusts the probability of at least
one event and the expected number of extra events separately. Makoto
Learn adds nonlinear terms to this linear model.

| Change | 2014–25 revised | 2014–25 delayed | 2026 revised | 2026 delayed |
|---|---:|---:|---:|---:|
| Shrink dynamic correction | +15.533 | +49.383 | −4.498 | −1.867 |
| Shrink fixed correction | +1.081 | −6.047 | +0.373 | +0.207 |
| Anchor → matched ridge | +88.903 | +89.790 | −0.167 | −0.026 |
| Matched ridge → Makoto | +43.386 | +43.350 | −1.889 | −1.852 |
| **Earlier ridge → Makoto** | **+148.903** | **+176.476** | **−6.181** | **−3.538** |

For issue total M and recorded count Y, the worldwide part of the
score is Y log M − M. The remaining part measures placement. In
2026 the earlier ridge expected 1,923.5 / 1,922.4 events, matched
ridge 1,942.6 / 1,942.1 and Makoto 1,935.2 / 1,934.6. Relative to
earlier ridge, Makoto lost 0.745 / 0.572 nats on worldwide totals
and 5.436 / 2.965 on placement. Relative to matched ridge it **gained**
0.728 / 0.714 on totals and lost 2.617 / 2.565 on placement.
The earlier-ridge comparison lost 5.560 / 5.431 in cells where
Soon expected at least one event, and 12.594 / 14.560 in cells
recording exactly one. The expected and observed groups overlap.

## Which part of the matched comparison went wrong?

Write the forecast mean as m = p + e, with p the chance of at least
one event and e the unconditional mean of extras. Replace p and e
in both orders, averaging their separate effects. Split each change
in y log m − m into the log term for the first observed event,
the log term for the remaining events, and the change in −m.
Here is that accounting for revised 2026, Makoto minus matched ridge.

| Forecast component changed | First log | Extra logs | Change in −m | Total |
|---|---:|---:|---:|---:|
| Probability p | +2.561 | −2.754 | −2.598 | −2.790 |
| Expected extras e | −7.207 | −1.928 | +10.037 | +0.901 |
| Combined | −4.645 | −4.682 | +7.439 | −1.889 |

The row totals were −2.775 and +0.923 under delays. In 2014–25 both
rows helped, adding +8.273 / +8.222 from p and +35.113 / +35.128
from e. A learned change in p affects the count score of **every**
event in the cell. The extra logs can therefore lose even when
the model's forecast of extras helps overall.

A [follow-up](BRIDGE.md) prompted by the differing score signs
groups cell-issues by observed multiplicity. All eleven with ten or
more events contributed 180 of 1,839 events. Together they cost
5.284 nats under either reporting condition. All other cells combined
gained 3.395 / 3.432. In 2014–25 the 106 such cell-issues gained
24.488 / 24.482. The grouping uses outcomes and is unavailable at
issuance.

| Recorded count | Cell-issues, 2026 | Count gain, revised | Binary log gain, revised |
|---|---:|---:|---:|
| 0 | 1,433,007 | +6.693 | −2.374 |
| 1 | 1,111 | −3.634 | +3.329 |
| 2–4 | 158 | +0.541 | +0.833 |
| 5–9 | 25 | −0.204 | −0.182 |
| 10 or more | 11 | −5.284 | −0.295 |
| **Total** | **1,434,312** | **−1.889** | **+1.311** |

For an exact reconciliation let Δ denote new minus reference and z
indicate occupancy. To binary log gain add, cell by cell,

    (y − z) Δlog p + y Δlog(m/p) − Δm − (1 − z) Δlog(1 − p).

The four sums in revised 2026 are −4.393, −8.619, +7.439 and +2.374
nats. A separate working Poisson score of y−1 at mean e/p on occupied
cells gained +11.264 / +11.268. It evaluates a different target.

## Probability performance was mixed

In 2026 Makoto's binary log gain was +3.688 / +4.942 nats over the
earlier ridge and +1.311 / +1.320 over the matched ridge. All four
issue ranges span zero. Brier losses per million were 852.918 / 852.999
for Makoto, 853.149 / 853.516 for earlier ridge and 853.057 / 853.141
for matched ridge. The absolute ten-band error per occupied cell was
**higher** than matched ridge's, 5.39% / 5.37% versus 4.31% / 3.98%.
In the 39 cells per scenario where matched ridge gave at least 50%
chance, it expected 27.61 / 27.47 occupied and Makoto 27.80 / 27.66.
Only 23 were occupied. Neither aggregate score establishes reliable
calibration at high probabilities.

## One issue changed the comparison

The September 28 issue cost 4.485 / 4.448 nats against matched ridge
and 4.848 / 5.613 against earlier ridge. A fixed cell centered at
14.343° S, 165.774° E recorded 12 events. Soon expected 0.002279,
earlier ridge 0.002377, matched ridge 0.002287 and Makoto 0.001892.
The two matched models assigned 0.144% and 0.120% occupancy. The
small absolute change cost 2.273 nats against matched ridge because
the log ratio entered twelve times.

- Within 300 km of this center in this issue, 51 events occupied eight
  of 69 cells. Omitting only this neighborhood leaves +0.001638 /
  +0.001659 nats per event against matched ridge and −0.000766 /
  +0.000765 against earlier ridge. Omitting region 168 for all issues
  would flip both comparisons in both scenarios.
- The strongest cell against earlier ridge, April 1 at 1.406° N,
  126.281° E, recorded 26. Revised expected counts rose from 0.2724
  to 0.3112, gaining 3.430 nats. The strongest against matched ridge,
  July 30 at 8.156° S, 121.230° E, recorded 19 and gained 0.506.

These cases were selected by score after inspection. They explain
sensitivity and establish no physical cause. No omissions affect the
reported comparisons.

## Reproduction

The [original plan](PLAN.md) and follow-up were hashed before their
respective calculations. [Results](results.json) include individual
issues, years, periods, strata, bands, influences and both score
decompositions. [Cross terms](bridge.json) reconcile the head effects
with observed terms. The portable checks use only Python 3.12.

```sh
w=research/makoto-first/why
python3 -B "$w"/checks.py
(cd "$w" && shasum -a 256 -c SHA256SUMS)
```

For full reproduction use the [previous archives](../../makoto-horizons/RUN.md)
including stored forecast grids, fitted coefficients and replay tapes.
No refitting is needed. From the repository root with Python 3.12.16,
NumPy 2.2.6, SciPy 1.15.3 and zstd 1.6.0, run

```sh
unset PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1 VECLIB_MAXIMUM_THREADS=1
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
w=research/makoto-first/why
p=.cache/loading/py/bin/python
"$p" -m unittest discover -s "$w"
"$p" "$w"/evaluate.py
"$p" "$w"/summarize.py
"$p" "$w"/bridge.py
"$p" "$w"/checks.py
```

The independent NumPy reconstruction checked all 38 issue quantities
for four archived forecasts in each scenario, region-quarter differences
and the published totals. Maximum discrepancies were below 3.1×10⁻¹⁰
on issue and regional records and 2.1×10⁻⁹ on summaries. Existing
results must reproduce byte for byte with the reference environment.
Only the new study's why cache receives scratch files.
