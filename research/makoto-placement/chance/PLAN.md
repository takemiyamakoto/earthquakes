# Can the weekly count improvement support more reliable first-event chances?

30 December 2026 UTC. Independent probability branch. Archived historical
scores have already been inspected. All results are exploratory. This plan
precedes the new fits and comparisons. No model selection or tuning.
Only the worldwide seven-day issues, all 130,392 cells including zeros,
all 104 complete weekly intervals per two-year block and 50 in partial
2026 through the earlier archive cutoff. Refit each even January from
preceding complete blocks only. Train initially on 2012–13 and lock
the code, first fit and development statistics before scoring 2014–25.
Report partial 2026 separately afterward. No new external inputs.
Use both prior revised and simulated delayed states. Soon inputs remain
fixed. The outcomes in the two conditions are the same. Exclude no region.

## Hypothesis and forecast

Repeated events can reward a count correction even when the chance
of a first event changes very little. Use the previous two-part
Makoto probability A and mean M, the earlier direct binary Makoto
probability B, activity count C and new sequence count S. B did
better on historical weekly log likelihood but worse on Brier than A.
Use the fixed blend P = A + 0.65 (B − A)/(1 + 10 A), retaining more
of A where the chance is high. Translate the blended log probability
of no event using the square root of S/M. The starting probability is
min(S, 1 − (1−P)^sqrt(S/M)). This anchor has half the log sensitivity
of a proportional cumulative rate. The final probability also cannot
exceed S, so the new counts and occurrence forecasts can coexist.

Fit a bounded correction on the log odds. Aggregate exact weighted
Bernoulli gradient and information at the starting probability over
identical quantized predictors. Weight by 1 + 30 p(1−p) using
starting p. This increases influence of issues relevant to Brier
loss. Both scenarios receive half weight. No time discount.
Use six predictors

1. Rounded log₂ A clipped to [−23, 0].
2. Rounded log₂ ratio of Soon to seven-day steady rate in [−2, 5].
3. Rounded 8 log(S/M) in [−2, 2].
4. Rounded 30 log(S/C) in [−2, 2].
5. Rounded 10 log(A/(1−exp(−M))) in [−3, 1].
6. Rounded 12 log(B/A) in [−2, 2].

Standardize under information weights, floor standard deviations at
0.5, limit at four and quantize to 1/32. Take one linear Fisher step
with penalties 900 on the intercept and 450 on slopes. Give the pinned
Makoto Learn search and matched CART the same weighted summaries of
the remaining gradient in 256 partitions on four overlapping groups
(1,2,3,4), (1,3,5,6), (2,3,4,5) and (1,2,4,6). Use the earlier
binary learner's compressed mark inputs, projected residual design
and coefficient penalties for binary fits. Fit all linear and projected
coefficients with full training exposure. Bound nonlinear additions
at ±0.15, combined step at ±0.30 and then apply 60%. Makoto uses
ReLU, Deep and Geometry proposals together. No randomized training.
Refit the same Makoto procedure with C substituted for S throughout
to isolate the contribution of the new sequence mean.

## Comparisons and decision

Show Soon calibrated, A, activity probability, B, Poisson on S, the
anchor, matched linear and CART, Makoto with C and primary Makoto
with S. Compare on both proper scores, ten bands, high chances,
calibration totals, and occupied and event capture at 65, 652 and
6,520 cells per issue ranked by probability, ties to smaller index.
Also compare proper scores against all 29 earlier archived methods
with identical years, counts and reference scores. Verify previous
reference totals and opening issues independently.

Brier reduction per million cell forecasts and log gain per occupied
cell are positive for improvements. Keep each entire worldwide year
or two-year block intact and paired. Produce central 95% ranges for
2014–25 by 20,000 year draws with seed 3401 and every ordered resample
of six two-year blocks. Require positive lower endpoints on both scores
with both schemes and positive point gains in partial 2026 versus
all nine direct comparisons for both conditions. Also require Brier
gain ≥ 0.01 per million over A, eight Brier year wins against A,
total expected occupied within 5% of recorded and at least as many
occupied hits as A at 652 cells per issue in 2014–25. No promotion if
any check fails. Stop after these tests and arithmetic verification.
No operational or causal conclusion follows.
