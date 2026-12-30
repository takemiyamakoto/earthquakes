# The ridge comparison

## Pre-existing inputs

This study uses the [earlier locked forecasts](../../reliability-next/README.md)
unchanged. The [main plan](PLAN.md) preceded the decomposition, and
a [single contrast removal](OUTLOOK.md), [discordant-rate check](CONTRAST.md)
and [daily flat substitution](FLAT.md) followed it. These supplements
are descriptive. None was eligible to change the parent model choice.

The earlier [feature definitions](../../reliability-next/settings.md)
describe the 28 inputs for cells with a recent local report or Soon
expectation of at least 0.001 per day. All other cells use the
16 background inputs. The dynamic reporting flags distinguish a
missing local report from a reported zero and identify the simulated
scenario. Both scenarios use the same earlier Soon rates and outcomes.

Each even January fit uses complete earlier blocks from 2000,
with half weight on each scenario. The forecasts operate on nonoverlapping
issues at 1, 7 and 30 days in 130,392 equal-area cells, with no
cross-block labels. The years 2014–25 supply six fitting periods. The
last period ends before December 22, 2026. No new data are downloaded.
The 2026 results were previously examined. All results use historical
revised catalogs. Delays only perturb reports for the extra correction.

## What counts as linear

The correction uses an unpenalized offset log μ for the inherited Soon
forecast. For standardized row x including its constant and fitted
coefficients β, put t = xβ and d = 0.8 clip(t, −0.8, 0.8). The adjusted
count is μ exp(d). A raw ratio, log transformation, spatial kernel or
output of another model can therefore enter a linear predictor.
This is a linear effect in transformed coordinates inside the cap.
The correction can be nonlinear as a function of raw reports.

The improvement over Soon is y d − μ expm1(d). An empty cell contributes
the second term. Fixed-population cells have the same d throughout
a fitting period. Summing their prior exposure and labels over only
their fixed-population issues is exact. This also handles a cell that
changes population over time.

## Attribution

Scale every coefficient together from zero to the fitted value. For
t ≠ 0 a term xⱼβⱼ receives its share of the integrated change,

    xⱼβⱼ [y d − μ expm1(d)] / t.

At zero use xⱼβⱼ × 0.8(y − μ). Contributions cancel exactly in the
sum at zero. This follows by integrating the derivative of the score
with respect to the common path parameter. It respects clipping and
sums to the exact score change. The implementation accumulates the
derivative with matrix products and checks both populations against
all archived gain ledgers to within 10⁻⁷ total nats. The [JSON](attribution.json)
contains a constant at index 0 followed by the contribution of predictor
j at index j+1. All groups use the [prespecified partition](PLAN.md).
Because several features are correlated, changing coordinates or path
could change the allocation.

For an issue with worldwide observed count N, Soon total S and corrected
total M, the total-rate change is N log(M/S) + S − M. Subtract that
from the score change for the distribution across cells within that
issue. Independently compute the first-event log term, all additional
event log terms and the expected-count adjustment, and reconcile their
sum on every issue. Neither the global count term nor the first-event
log term evaluates binary calibration. The previous study separately
[scored occurrence probabilities](../../reliability-next/results/summary.md).

## Refitting reduced models

All reduced fits keep both reporting scenarios, routing, the inherited
Soon offset and original count penalty. Every retained input keeps its
own exposure-weighted centering and scale. Because those transformations
are columnwise, removal of a different predictor leaves the archived
normalization appropriate. The daily flat substitution separately
recomputes the replaced column's normalization from the earlier history.

For β unscaled, fit the clipped Poisson objective. The penalty is half
of 50 times the squared intercept plus half of 120 times the sum of
squared slopes. Start at zero and precondition with the inverse penalized
information matrix at zero on the retained columns. Compute the first
gradient exactly from the weighted design moments. On later steps
[gradient.cc](gradient.cc) sums the objective and gradient in tiles of
512 rows with 16-bit quantized inputs. Mask the count gradient only for
absolute predictors strictly greater than 0.8, retaining the penalty.
Use the earlier limit of 14 evaluations. Bisect a rejected step.
Stop at an accepted improvement below 10⁻⁶. As in the original study,
this is a fixed fitting budget with no assertion of global optimality.
For an intercept-only population the sums of labels and offsets suffice
for every step.

Every block also reruns the full ridge optimizer. Require maximum
coefficient discrepancy below 10⁻⁷ and total gain discrepancy below
10⁻⁶ nats in each population and scenario. Tests compare coefficients
against the original optimizer on full, reduced, degenerate and
intercept-only designs. Results per fit include all retained coefficients
in original order, zeros for omitted columns, and the accepted
objective trace. Global designs combine the appropriate dynamic and
fixed models defined in [refits.py](refits.py). An unchanged population
is refitted once and reused.

A refitted difference and a path contribution answer different
questions. After a predictor is removed, another input can take up some
of its information. Effects of several retrainings cannot be added.
In particular, dropping the direct and engineered summaries keeps the
prior reporting flag, population routing and all upstream forecasts.

## Why distinguish folded and flat Outlook?

[Outlook](../../showcase/METHODS.md) has its own earlier Makoto
directions in addition to a fitted linear tilt. The original dynamic
ridge included input 21, the natural log of the ratio of levelled Soon
to that *folded* forecast. The ratio's nominal multiplier in the fitted
log correction is 0.8β₂₁ divided by the archived scaling standard
deviation. The preceding fixed-unit scale for this input is one.
The slope is only a guide within the quantization and clipping limits.

The [daily census](../../showcase/src/census.rs) also saved a separate
surface estimated on the same input features without those directions.
Read channels 1 and 2 from each 24-issue compressed batch,
reverse the XOR over time, and gather the cells selected by the
original gate. Encoding from channel 1 must exactly reproduce every
original input 21 on the compact tape before substituting channel 2.
Use each original positive Soon rate and the corresponding flat rate,
reapplying the same log, bound ±3.96 and rounding to steps of 1/32.
Only this column changes. All 28 dynamic coefficients are refitted.
No changes are made to the shared background model.

The two Outlook models use different standardization schedules as
documented in the archived methods. This comparison isolates access to
one forecast versus another within the new linear correction. It
cannot assign the entire difference uniquely to the earlier Makoto
directions or exclude every other source of Makoto information.
There is no archived flat surface for the two longer horizons. Channel
2 would supply plain ETAS there, a different control.

## Why an additional rule may help little

The [post hoc increment check](INCREMENTS.md) splits the nonlinear
gain relative to ridge into alignment with the ridge residuals and
a nonnegative cost of moving the rate. With d the change in fitted
log rate and r the ridge count, the exact expression is

    (y − r) d − r [exp(d) − 1 − d].

The two terms use all observations. In particular, the second term
is required by the count score even with no events. It is independent
of the coefficient penalty used in fitting. No alternative weights
were searched. [increments.py](increments.py) reconciles each model's
net difference with the independent archived scores before pooling.

## Uncertainty and verification

Every normalized effect divides a signed total by **all M5+ events**
in the matching period and horizon. The numerator includes empty
exposure. Resample the six two-year fitting periods with replacement,
using the same draw for paired models and for the denominator. Report
the 2.5th and 97.5th percentiles of all 46,656 ordered draws.
[checks.py](checks.py) verifies the gains and independently recomputes
these endpoints using 462 multisets weighted by their exact permutation
counts. This is a small number of distinct historical windows with
shared training histories. The ranges are descriptive, conditional
on frozen fits and unadjusted for multiple diagnostics.

## Reproduce

Start at the project root with the [earlier numerical environment
and archives](../../reliability-next/RUN.md), after its replay phases.
Use the matching Python 3.12, NumPy 2.2.6, zstd and a C++17 compiler
named clang++. Keep assertions enabled and run the commands in order.
The numerical steps each use at most two workers. Shared libraries
and reconstructed input columns are kept only under
`.cache/makoto-horizons/v1/ridge/`.

```sh
w=research/makoto-horizons/ridge
export PYTHONDONTWRITEBYTECODE=1 VECLIB_MAXIMUM_THREADS=1
export OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1 OMP_NUM_THREADS=1
python3 -m unittest discover -s "$w"
python3 "$w"/attribution.py
REFIT_RIDGE=1 python3 "$w"/refits.py
REFIT_RIDGE=1 python3 "$w"/flat.py
python3 "$w"/contrast.py
python3 "$w"/increments.py
python3 "$w"/checks.py
python3 "$w"/render_ridge.py
```

Existing numerical records must agree byte for byte. Floating-point
differences across hardware or numerical libraries can prevent exact
agreement. Without `REFIT_RIDGE`, the refit and flat scripts reuse
existing saved coefficients and block gains. The final two commands
need only Python's standard library and the compact ridge directory.
They check the stored figures without rebuilding the models.

The Zstandard reader in [flat.py](flat.py) uses the installed shared
library when available. Otherwise it invokes the command-line reader.
Both readers check the shape and are covered by a common compressed
fixture. Reconstructing the compact columns also checks the folded
inputs against the saved tape exactly. Cached flat columns are keyed
by year and reporting scenario and checked against their SHA-256
records. Set `REFIT_RIDGE=1` to reconstruct these from the original
grids as well as rerunning the fits.
