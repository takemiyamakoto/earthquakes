# First events and repeats

The [plan](PLAN.md) fixes the forecasts, comparison and choice. The
implementation of the new spatial layer uses only the five input
catalogs listed in [spatial.py](spatial.py). The parent study supplies
its rolling predictions, calibration parameters and grid. No current
or future target counts enter a forecast's feature vector. All years
were examined in earlier studies. The choice to attenuate the previous
ridge was motivated by those studies and the earlier score breakdown.

## Issue and anchor

Keep the earlier reliability study's forecasts, with one log-scale
change for the common anchor. At one day take the preceding ridge
model unchanged. At seven days take one quarter of its log correction
in the dynamic population, all of it elsewhere. At 30 days take one
quarter in both populations. Let μ be the resulting mean. Dynamic means
that Soon expected at least 0.001 per day or that a local M4+ report
qualified within 100 km and seven days. The archived delay scenario
perturbs this additional correction only. It leaves the historical Soon
grids and the revisions already present in the older records in place.

At 1 and 7 days use p = 1 − (1 + k a μ)^(−1/k) from the historical
ridge curve with its earlier fitted group rate a and dispersion k. At
30 days use p = 1 − exp(−q μ) with q the previous block's number of
occupied cell forecasts plus 100 divided by total events plus 100.
The code reads these fields from the previous study's rolling records.
The old forecast rates are reconstructed at each issue. The old model
already uses Makoto information through folded Outlook.

## Spatial history

For each even January use origins strictly earlier than midnight two
days before the start of the block. Keep the fixed historical tables
including their known completeness changes and magnitude gap below
M4.8. No external geology or extrapolation of network completeness is
used. Convert positions to unit-sphere coordinates. Distribute one unit
per origin to its 48 nearest cell centers with Gaussians of 26 and 76 km
using great-circle distances, separately normalizing each origin.
Keep exact cell assignments in addition. The spatial scale is fixed.
The pre-block steady rate is the archived background input at one day.

[The 20 inputs](spatial.py) include contrasts among these densities,
active 91.3125-day and 365.25-day bins since the Unix epoch, magnitude
mix, the fractions with deep, shallow or default depth, depth spread and
activity at four time scales. The years before 1990 enter only through
the older catalog density. Exclude 5, 10, 33 and 35 km and multiples of
50 from 100 km upward when estimating free depth summaries. This is
a filter on reported numbers. No fitted relationship identifies
physical causes. Cells with little history get smoothed ratios and
the same linear and nonlinear bounds as well observed cells.

## Objectives

Each earlier cell and two-year block supplies the sum of p and μ−p
and the sums of 1[y>0] and y−1[y>0] over its complete issues. Combine
both scenarios and three horizons with weight 1/6 each. The direct fit
uses their sum, i.e. μ and y. These aggregates preserve the linear
Poisson-offset training objective for a static multiplier. The first
head uses an occurrence exposure with a Poisson working objective.
The final bounded probability update below differs from that objective.
All performance measures use the actual issued probabilities and
rates, with no aggregation approximation or sampled empty cells.

At each refit standardize on the target's earlier exposure, floor the
standard deviation at 0.01, clip at ±4 and round to 1/32. Fit a ridge
log offset using the Hessian at zero as preconditioner for up to twelve
updates. Half-squared penalties are 2,200 on the intercept and 700 on
slopes. Clip at ±0.6. Accept only improvements with step sizes from
one down to 1/32. No convergence or optimality claim is needed.

## Learning the nonlinear response

Use the eight overlapping four-dimensional subspaces in GROUPS.
Interleave 10-bit marginal ranks weighted by fitted exposure to form
a Morton ordering. Merge tied codes before dividing into 256 groups of
equal fitted exposure. Allocate all ties proportionately. Supply group
means and log observed-to-fitted ratios, smoothed by six pseudo-events
and clipped to ±2. This compression is solely for structure discovery.

The [Rust search](shapes/src/main.rs) uses the pinned Makoto Learn
accuracy objective with integer input and target scales 512 and 65,536.
Each architecture supplies its largest accepted model up to capacity
three. Rectified, Deep and folded Geometry bases are combined across
all subspaces. The CART control makes ordinary least-squares splits
to depth three with at least six groups per leaf. Both procedures see
the same inputs. They can supply different numbers of basis columns.

Return to all historical cell exposures. Project the full basis off
all 20 linear columns and the intercept in the fitted exposure metric
with diagonal stabilizer 10⁻⁶. Jointly solve one penalized Fisher update
on the projected columns. For projected Gram matrix G and fitted total W,
add 25 + 3,200 Gⱼⱼ/W to each diagonal for CART. Multiply this penalty by
three for the three Makoto families. Bound the nonlinear contribution
at ±0.32. Multiply the combined linear and nonlinear log adjustment
by 0.65, bound at ±0.47 and exponentiate. No feature, family, penalty
or random seed was chosen by inspecting the later comparisons.

## Inference and evaluation

For first-event multiplier r and repeat multiplier t the new probability
is p′ = p + p(1−p)(r−1). The expected count is p′ + (μ−p)t.
Since exp(0.47) is below two, p′ stays in [0,1]. The direct alternative
uses μr with a single fitted multiplier and the same adjusted probability
capped by μr. Each new reference refits the corresponding targets using
ridge or CART. Archived controls retain their published probabilities.

The [native census](census.cc) accumulates every cell's likelihood,
first and repeat log-rate terms, probability scores and ten bands.
The top 6,520 cells at each issue break ties by ascending index. Scores
still include all other cells. The ranking first excludes cells below
0.09 times Soon's rank cutoff. All ratios are checked between 0.30 and
3.10, so such a cell cannot enter any model's top area. The [decision
code](judge.py) uses paired draws of whole Grid(18) regions by quarter,
with complete annual and fitting-period sensitivity checks. The two
reporting scenarios and three horizons overlap in outcomes. Never add
their sample sizes as if they were independent.
