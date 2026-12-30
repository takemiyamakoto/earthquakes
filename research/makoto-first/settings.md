# What is fitted and what is scored

The [plan](PLAN.md) defines the only selection and acceptance tests.
The previous [archive](../makoto-horizons/settings.md) supplies
unmodified out-of-fold rates, time boundaries, levels, earlier
probability parameters, the static historical record and reporting
scenarios. Issue labels enter only scoring and training of later
blocks. The input coverage limits of the earlier study still apply.
All times are UTC. No new observation source enters this study.

## Conditional expected counts

Let m₀ be the geometric mean of the earlier two-part Makoto forecast
with exponent 0.6 and the previous full ridge forecast with exponent
0.4. In both cases use that issue's scenario. This choice reflects
earlier historical comparisons. The same m₀ is used for all new
controls. It already contains Makoto information.

Using the original Soon mean divided by the horizon in days, flag a
cell as elevated if that daily rate exceeds three times its archived
steady rate. There are two possible rows per cell and two-year block.
Within each row sum m₀ and y, weighting all three horizons and both
scenarios by 1/6 each. Rows with no exposure cannot have events and
are dropped. The model's log multiplier is constant within a row, so
this reduction preserves the count gain including the empty cells.
A shared refit removes the distinction by summing both rows and
setting the indicator to zero before estimating all parameters.

[The fields and groups](history.py) combine seven earlier catalog
features, earlier annual persistence, monthly activity and pooled
forecast deviations. Use M4.5+ reports from 1995, the fixed input
tables and the earlier history cutoff. Occupancy means a distinct
30-day bin since the Unix epoch containing a report in the cell.
Compare active bins with all origins, active M5+ bins with a third
of M4.5+ bins, activity in the preceding three years with a uniform
time profile and M5.5+ counts with one third of M5+ counts. Use
log ratios with 1.5 added on each side in the cell, 8 for neighbors.

For earlier first and extra forecast errors use the archived
2004-onward [historical exposures](../makoto-horizons/common.py)
and compare recorded to expected by log ratio. Add 3 at the cell,
12 close by, 45 regionally. The close filter uses the nearest 52
other centers with Gaussian width 68 km. The regional filter uses
300 other centers with width 220 km. Use great-circle distances,
a 6,371 km radius and unnormalized weights. The central cell is
excluded from both. As in earlier work, a proxy for catalog quality
can describe reporting patterns. Geological attribution is unsupported.

Fit the earlier penalized Poisson offset with penalties of 700 on
slopes and 2,200 on the intercept, linear limit ±0.6. Denote the
new nonlinear residual by u. The issued count is

    m = m₀ exp(s × clip(0.65 × (linear + clip(u, ±0.32)), ±0.47)).

Use s = 0.5 or 1 chosen on development. The penalty and clipping
are shared by ridge, CART and Makoto. Set u = 0 for ridge.

## Conditional first mark

Select an event uniformly from all reported events in a feature
population. Its probability of being first within its cell and
interval is the number of occupied cell-issues divided by the total
events, estimating P(Y > 0) / E(Y). This motivates a separate model.
The target says nothing about causation or aftershock classification.

Write q = logistic(logit(0.92) + η) and v = q(1 − exp(−m₀))/m₀.
For each occupied training row with count y, add one log v and
y−1 log(1−v) terms, weighted by 1/6. There is no term for a zero
count. This is a working conditional likelihood for the marks.
The marks within a cell are dependent. Do not infer uncertainty
from a fictitious sample of independent events. With respect to η,
the unweighted gradient and working information are

    g = (1 − yv)(1 − q)/(1 − v)
    w = yv(1 − q)²/(1 − v).

Use up to 18 penalized Fisher steps with halving and penalties 10
on the intercept and 35 on slopes. The issued probability is
q × (1 − exp(−m)), recomputing the rate feature with the forecast
mean m. The linear plus nonlinear logit offset is clipped at ±4,
with the nonlinear part clipped first at ±0.8. This guarantees a
probability no greater than either one or the expected count. The
Poisson ceiling can be too restrictive where events are unusually
regular. The procedure cannot increase a forecast's expected count
just by raising its estimated probability.

[The lookup key](observations.py) uses the nearest half-bit of
log₂ mean in [−18, 6], log₂ horizon, nearest integer log₂ of Soon
relative to steady in [−3, 8], and a three-level steady rate split
at 0.00008 and 0.0005 per day. The archived deep share is split at
0.12 and 0.45. Four nested recent-report indicators distinguish
presence, multiple or larger reports, reconstructed maximum ≥5 and
reconstructed maximum ≥6. The latter uses the earlier quantized
code ≥22. A catalog 6.0 can reconstruct as 5.984375. These are
archived feature thresholds. Missing profiles retain zero indicators.
For each horizon the resulting conversion has 26,460 table entries
per model. Only issued predictors index a probability.

## What Makoto Learn supplies

Standardize on historical exposure for counts and event weight
for marks. Floor standard deviations at 0.01, round to the nearest
1/32 and limit to ±4. Interleave four marginal information ranks
as in the previous [grouping](../makoto-horizons/learn.py). Allocate
ties proportionally across 256 equal-information groups. For counts
use the previous log observed-to-fitted ratio with six pseudo-events.
For marks use summed gradient divided by summed information plus one.
Clip both to ±2. The search sees only those groups. The final
coefficient fits return to every sufficient-statistic row.

The [Rust search](search/src/main.rs) calls pinned Makoto Learn with
integer scales 512 for inputs and 65,536 for responses. Use the
highest available capacity up to three in each of ReLU, Deep and
Geometry. Recover the actual chained activations and leaf indicators.
The CART alternative uses depth three, at least six groups per leaf
and least-squares axis splits. Both see the same groups but may return
different numbers of columns.

Project each full set of columns off the intercept and all linear
inputs in the fitted information metric, with 10⁻⁶ diagonal
stabilization. Jointly solve one Fisher update on the projected
columns. For column variance V in this metric the diagonal penalty
is 30 + 3,200 V for counts and 2 + 160 V for marks, multiplied by
three for Makoto's three overlapping families. The saved coefficients
in `alpha` and projection in `remove` are likelihood-stage estimates.
The fitted directions and partition rules in `rules` are search
outputs. There are no random search seeds.

## Comparisons

Keep both strengths in the record. Reuse exact upstream scores for
the first eight forecasts, including the previous two-part ridge,
CART and Makoto. Score the blend with the previous block's constant
probability factor. For each new Makoto mean compare its conditional
mark conversion with refitted ridge and CART conversions evaluated at
that same mean, a plain Poisson conversion, and the earlier two-part
probability capped at the new mean. The exact original probability
is recorded with its original model. The comparison of matched mean
models uses their corresponding conversion families.

Every score includes empty cells and every issue. Mean ranking breaks
ties by ascending cell index. The highest 6,520 cells define top-area
coverage. The native scorer checks that every new mean lies strictly
between 0.2 and 4.95 times Soon, which permits exact pruning below
4% of Soon's cutoff for the ranking only. Report binary log gain per
occupied cell, Brier reduction per million forecasts and summed absolute
error across ten probability bands divided by occupied cells.
Quarterly probability comparisons resample whole worldwide sets of
issues grouped in 91.3125-day bins from the epoch, 2,000 draws with
seed 3. The short extension has no two-year uncertainty interval.
The [decision code](evidence.py) uses positive differences to favor
the selected model. All intervals are descriptive.
