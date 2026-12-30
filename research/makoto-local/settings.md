# Smaller reports and the count correction

[Plan](PLAN.md) · [Source ledger](sources.json) · [Forecast code](kernel.py)

All times are UTC. Use the same Soon grids and earlier forecasts
as [the previous study](../makoto-first/RUN.md). Original code and inputs
remain read-only. The M3 layer does not use depths. The archive gives
origin time and revised catalog entries. Real receipt times were not
available. Two returned preferred magnitudes below 3.0 were discarded,
as was one ID with an earlier catalog entry. The 148 quarterly responses
cover 1990 through December 21, 2026. Counts by year and cells with
records are in [coverage.json](results/coverage.json).

## Predictors

Include origins in the preceding seven days at distances up to 100 km
from each cell center using a spherical radius of 6,371 km. The delayed
case also requires age strictly greater than 24 hours below M3.5 or
six hours otherwise. Give each report of magnitude M total weight
0.0015 × 10^(0.8(M−3.5)) distributed over those centers with normalized
Gaussian weights of width 29 km. Multiply each weight by log(1+h/(a+0.04))
for horizon h and age a in days. Sum as L. This heuristic intensity
can vary with local detection coverage. Where no reports qualify,
retain the original forecast without any adjustment.

The eight coordinates, in order, are

1. log(1+L/S), rounded to quarters and clipped to [0,8], where S is
   the original positive Soon count.
2. Rounded log₂(S/h), clipped to [−22,3].
3. Rounded log₂(1+24a) for the most recent report, capped at 7.
4. Minimum center distance in units of 20 km, rounded.
5. Index of the largest magnitude in 0.2-wide bins starting at M3.
6. Rounded log₂ report count, capped at 7.
7. Rounded log₂(1+count) on the nine nearest centers including self,
   capped at 15. The count uses the eight years ending two days
   before the two-year block. Use 365.25 days per year.
8. log₂(h).

Use ties-to-even rounding. Sum expected and observed counts across
identical rows from earlier complete blocks, divided by six. The
input for the main offset is previous two-part Makoto. Standardize
by expected mass, minimum standard deviation 0.5, except coordinate
one which is divided by two. Clip to ±4 and round to 1/32.

## Fit and transfer

Penalized Poisson fit with intercept penalty 140, slopes 100, except
the first slope centered at 1.5 with penalty 12. Bound log adjustments
at −1 and 5. Fit up to 24 Fisher steps with halving, retaining only
objective improvements. The masked refit zeroes coordinates 1,3,4,5,6.
It still sees where a report qualified. The timing control substitutes
the seven-day history ending 28 days before issue, leaving the base,
block context and forecast horizon fixed.

On each of five groups of four variables, search 256 equal-information
summaries of the remaining score using the [standalone Rust search](search/src/main.rs).
Use the same aggregation and penalized projection as the [previous
mark step](../makoto-first/fit.py) with observed minus expected
counts as gradient and adjusted exposure as information. Search
Geometry, Deep and ReLU terms, or depth-three CART. Fit coefficients
on the full sufficient statistics after projecting off intercept and
linear effects. Bound the nonlinear addition to ±0.8 and the combined
log correction to [−0.7,4.5] before the development-selected scale.
No new hyperparameters are chosen on later data.

If the resulting multiplier is f, change expected count m to fm and
probability p to min(fm, 1−(1−p)^f). Use stable log survival on highly
active cells. Also report the same f applied to unmodified Soon and
its original constant probability conversion. Both strengths and every
alternative use all original cells. Reuse the original arrays for cells
that cannot change. Rerank all affected cells together with the best
6,520 unaffected cells, breaking ties by lower cell number. The
[decision code](decide.py) implements the thresholds in the plan.
One correction's probability can improve while another's count gains.
Comparisons across horizons and reporting assumptions share events.
