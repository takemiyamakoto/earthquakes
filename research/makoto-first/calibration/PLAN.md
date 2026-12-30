# A smooth conventional probability control

29 December 2026 UTC. Prior studies and their results are known.
This is exploratory. Hash this plan before computing new predictions.
Do not change earlier work or consult later catalogs. Keep every result.

The question is whether a conventional, one-dimensional recalibration
improves first-event probabilities **with unchanged expected counts**.
Take the archived Soon and the matched two-part ridge, CART and Makoto
forecasts from makoto-horizons, including the old probability curves.
The two-part Makoto comparison against its own old probabilities is
primary. Controls repeat the same procedure on their own probabilities.
Every issue includes all 130,392 cells and the event means M5+ during
the complete next 1, 7 or 30 days. Keep revised and simulated delayed
reports separate. Delays only affect the archived recent correction.
Soon is identical in both conditions.

## Procedure

Use the original negative log survival h, keeping the finite hazard
even for probabilities that round to one. Replace the exponential
void probability with 1/(1+h), corresponding to a Poisson intensity
mixed with an exponential of mean h. This is a working calibration
curve, with no physical interpretation. The resulting b = h/(1+h)
gives less extreme chances in the upper tail. Learn a smooth
correction to b from occupied indicators z, including all zeros.

Use linear interpolation with constant ends on log2 h knots
−20, −16, −12, −9, −6, −4, −2, 0, 2, 4, 6. Let X denote these hat
functions. Take one Fisher scoring step at b for a logistic offset,
using exact sums Xᵀ(z−b) and Xᵀ diag[b(1−b)] X from **earlier**
complete rolling blocks, starting in 2008. Add 18 I and 44 DᵀD to
the system matrix, D the adjacent difference. Clip coefficients
to ±0.8 and limit each fall relative to the preceding knot to 0.19
per unit of natural log hazard, sweeping from left to right.
Issue the linear probability update b + b(1−b) Xβ bounded above
by the original count mean. The derivative before the count bound
stays positive since 1 − 0.8 − 0.19 > 0. Include the unlearned b
as a diagnostic. The first block uses b alone. No choice or tuning.

For each horizon, method and reporting condition, refit separately
every even January using only earlier windows. Use 2008–13 for checks,
lock source and development results before 2014–25, then replay
partial 2026 separately through the December 21 archive boundary.
Verify original scores and denominators against archived tapes and
check an issue per fit with separate arithmetic.

## Assessment

Report Brier loss per million cell forecasts, Bernoulli log score
per occupied cell and absolute ten-band error per occupied cell.
Keep prior band edges. Positive changes favor recalibration. Tabulate
counts, probabilities and outcomes in the **original** bands as well
as after regrouping, with Brier and log changes for fixed original
rare (<0.0001) and high (≥0.5) forecasts. Evaluate all changes on
matched issues. Group by calendar year of issue and by two-year fit
block. Use 20,000 paired year resamples with seed 1701 and all 6⁶
ordered block resamples, recomputing ratios and band errors for
each draw. Give descriptive central 95% ranges in 2014–25 only.
Do not treat neighboring years or cells as independent observations.

For a horizon and model require, in both scenarios, positive lower
endpoints for both proper scores under both schemes, improvement in
at least eight of twelve years on Brier, pooled band error reduction,
and positive partial-2026 changes in Brier, log and band error.
Require all horizons for a general claim. Report failures without
substitution. These data cannot validate prospective performance,
a latency model or a causal explanation.
