# Conditional occupancy from completed cell forecasts

29 December 2026 UTC. Exploratory after viewing earlier historical
scores and their upper-tail reversals. Freeze this plan before
computing new probabilities. No data or choices from future catalogs.
Use an isolated study and leave all older files unchanged.

## Forecast

Use prior issued probabilities A from the earlier two-part Makoto and
B from the fifth study's half-strength Makoto count and first-mark
model. Both are past-fitted on historical inputs. B was strong at one
day. The two-part model generally had the better longer log score.
Use P = 0.35 A + 0.65 B for one day and P = A at seven and thirty days.
This choice uses known results and is not a blind selection. Include
P unchanged to isolate the effect of new learning.

Forecast a binary outcome directly, any reported M5+ origin during
each complete issue. All 130,392 cells contribute, including empty
ones. No new count mean is issued. Unlike the separate mark procedure,
a missing first event supplies a negative training gradient even when
no events occurred. No implicit constraint from earlier count forecasts.
Report how often the probability exceeds the old mean.

Group by powers of two in A, activity relative to the quiet rate,
recent report class, spatial history, forecast horizon and whether B
is at least about 8% above or below A. Retain exact sums of the
Bernoulli gradient z−P and information P(1−P) at this offset, weighted
by 1 + 5 P(1−P) to give greater emphasis to more actionable chances.
Use both archived reporting conditions and all horizons with weight
1/6 each. Downweight each older two-year block by 0.68. Take a single
regularized Fisher step, common to each comparison. Estimate linear
ridge, then additional CART or Makoto Learn terms after projecting
off the linear terms. Use the pinned four-variable search, overlapping
groups, 256 information-balanced partitions, ReLU and Deep activations
and oblique geometry together. Use identical inputs and residuals
for CART. Bound the final logit adjustment. Issue one model per family.
The primary is Makoto. No tuning or choice after evaluation.

## Clock and comparison

Use 2010–11 for initial training and 2012–13 for development.
Seal source, settings and development records before 2014–25. Apply
the same method to partial 2026 after replay, using complete windows
through December 21. A refit uses only earlier complete blocks. Retain
both historical reporting scenarios. They perturb only part of the
pipeline. Neither the paired scenarios nor the three horizons amount
to independent catalogs.

Score every issue and cell on Brier loss per million cell forecasts
and binary log score per occupied cell. Positive gains favor Makoto.
Compare all probability streams in the fifth study, including Soon,
both earlier Makoto models and earlier ridge and CART, plus the anchor
and matched ridge and CART. Verify the old probability and log totals.
Report ten-band error, the high groups at 10%, 50% and 80%, and fixed
original ≥50% group outcomes as well as membership after conversion.
Compare occupied-cell capture and event capture among the top 6,520
**probabilities** per issue, breaking ties by cell index, for Soon,
A, B and the new forecasts.

Use 20,000 paired calendar year resamples with seed 3401 and the
46,656 ordered resamples of the six two-year blocks on 2014–25.
Recompute ratios in each draw, quote central 95% ranges, count Brier
year wins and keep 2026 separate. Require for each horizon under both
scenarios positive lower endpoints for both proper scores and both
resampling methods against Soon, A, B, P, matched ridge and CART,
at least eight years of Brier wins and positive point changes for
both scores in partial 2026 against each. Require all horizons for a
general claim. Report any stronger historic score. Exploratory only,
with no claim about actual historical availability or future success.
