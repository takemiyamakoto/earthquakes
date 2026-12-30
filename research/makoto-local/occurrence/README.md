# Direct probabilities of at least one event

**Binary Makoto had the best 30-day Brier and log scores among all
29 alternatives in 2014–25 under both reporting conditions. No horizon
passed the reliability rule.** The 30-day Brier advantage over the
strongest earlier model was just 0.007182 per million cell forecasts
with revised reports and 0.011978 with delays. The paired two-year
ranges included zero. The advantage over the earlier two-part Makoto
reversed in the eleven complete 2026 issues.

[Plan](PLAN.md) · [Lock](lock.json) · [Comparisons and capture](tables.md)
· [Development](dev-scores.json) · [Main replay](replay-scores.json)
· [Partial 2026](extension-scores.json)

## Which gains came from the new learner?

Positive values favor binary Makoto. Pairs give Brier reduction per
million cell forecasts and binary log gain in nats per occupied cell.
The first three comparisons below hold the binary inputs and anchor
fixed. At 7 and 30 days the anchor equals the earlier two-part model.

| Days | Reports | Against anchor | Against binary ridge | Against binary CART | 2026 against anchor |
| ---: | --- | ---: | ---: | ---: | ---: |
| 1 | Revised | −0.002445 / +0.001554 | −0.002740 / +0.001393 | −0.001841 / +0.000433 | −0.004276 / +0.000775 |
| 1 | Delayed | −0.001062 / +0.001294 | −0.000587 / +0.001584 | −0.000871 / +0.000477 | −0.003533 / +0.001115 |
| 7 | Revised | −0.005615 / +0.001859 | −0.006463 / +0.001848 | −0.004168 / −0.000219 | −0.018782 / −0.000431 |
| 7 | Delayed | −0.002527 / +0.002051 | −0.006637 / +0.001964 | −0.005132 / −0.000155 | −0.013665 / −0.000129 |
| 30 | Revised | +0.080374 / +0.002150 | +0.043105 / +0.001833 | +0.019611 / +0.000722 | −0.074623 / +0.001661 |
| 30 | Delayed | +0.084513 / +0.002158 | +0.053990 / +0.001914 | +0.025654 / +0.000766 | −0.097899 / +0.001428 |

With delayed reports the monthly log gain over matched CART was
positive in 11 of 12 years. Its two-year range was +0.000236 to
+0.001375. The Brier range was −0.028334 to +0.076905. Ridge
beat binary Makoto on monthly Brier in six years. Against Soon,
the delayed 30-day gains were +0.411548 and +0.007639. Daily log
score also led all methods in the main replay. Weekly log score
trailed binary CART and earlier methods retained better daily and
weekly Brier scores. Both scores beat Soon in all six main and
six extension comparisons.

## How the chances behaved

Among 18,776,448 monthly cell forecasts with simulated delays in
2014–25, 15,195 contained at least one reported M5+ event. Ranking
the top 6,520 **probabilities** each issue captured 13,786 occupied
cells, compared with 13,782 for two-part Makoto and 13,769 for Soon.
At chances of at least 50%, 127 of 177 were occupied (71.75%) against
70.36% expected. At 80% or higher, 41 of 48 were occupied. In 2026
the ≥50% group fell to 23 of 39 occupied against 70.68% expected.
These small groups change membership. The tables also show mean
chances within the original two-part model's fixed ≥50% group.

These are standalone occupancy probabilities. Combining them with an
earlier count forecast can be inconsistent. For example, 9,825 monthly
and 101,494,499 daily probabilities exceeded the old two-part expected
count with delays in 2014–25. The model supplies no replacement mean.

## Method and limits

Use the previous two-part Makoto probability A and the fifth study’s
half-strength Makoto probability B. Based on already known historical
results, anchor daily forecasts at 0.35 A + 0.65 B and longer forecasts
at A. Every cell, including every empty cell, contributes to the
Bernoulli likelihood at this anchor P. Retain sums of z−P and P(1−P)
weighted by 1+5 P(1−P), where z indicates any event. This gives the
exact score and information needed for a single logistic Fisher step.
No realized event count enters a forecast.

Group by power-of-two probability and relative activity, report class,
spatial profile and agreement of A with B. Pool scenarios and horizons
with weight 1/6 and discount each older block by 0.68. In each refit
standardize using information weights, clip at four standard deviations
and round to 1/32. Fit ridge with penalties 1,100 on the intercept
and 650 on slopes. Search six four-variable projections of grouped
residuals using the prior pinned Makoto Learn engine and matched CART.
Estimate projected nonlinear terms on the uncompressed score sums.
Clip their logit contribution to ±0.20, the total to ±0.40 and
multiply by 0.80. See [layers.py](layers.py) and [binary.cc](binary.cc).

The 2010–11 forecasts initialize learning. Use 2012–13 for development,
refit on earlier blocks each even January and keep 2026 separate.
The plan fixed the primary before computing new scores. An initial
development check incorrectly expected two diagnostics tied to A
to agree between scenarios for Soon. Development restarted after
restricting that equality check to scenario-invariant fields.
The lock predates the 2014–25 run. All periods were previously
examined. Delays affect only part of the archived pipeline.

Paired 95% ranges use 20,000 year resamples and all 46,656 ordered
two-year resamples. They keep forecasts fixed and do not address all
dependence or prior model selection. The [decision](PLAN.md) requires
positive lower endpoints for both scores under both schemes, at least
eight Brier year wins and positive 2026 gains against every specified
control in both scenarios. This experiment does not establish future
performance or issue-time data availability.

## Verification and reproduction

The portable check needs only Python 3.12 and this directory.
It recomputes all two-year intervals from 462 weighted multisets,
checks scores, bands, capture totals and decisions, and rebuilds
the tables in memory. The full calculation also checked each issue
against the prior tapes and independently rescored the first issue
of every block with NumPy, including full stable sorting. Maximum
absolute discrepancies were below 2.28 × 10⁻¹³ and 2.85 × 10⁻¹⁰
respectively.

```sh
w=research/makoto-local/occurrence
(cd "$w" && shasum -a 256 -c PLAN.sha256 lock.sha256)
python3 -B "$w"/review.py
```

For the full replay use the [fifth study environment](../../makoto-first/RUN.md)
with its archived scores, inputs, compiled marks search and fits.
Run from the repository root with assertions enabled. Existing output
and cache files must reproduce exactly on the reference platform.

```sh
set -e
unset PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1
export OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1
export OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
w=research/makoto-local/occurrence
p=.cache/loading/py/bin/python
"$p" -B -m unittest discover -s "$w"
"$p" -B "$w"/occupy.py dev
"$p" -B "$w"/binary_scores.py dev
"$p" -B "$w"/occupy.py lock
for phase in replay extension
do
  "$p" -B "$w"/occupy.py "$phase"
  "$p" -B "$w"/binary_scores.py "$phase"
done
"$p" -B "$w"/review.py
```
