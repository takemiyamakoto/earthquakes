# How the calibration control works

[Study](README.md) · [Plan](PLAN.md) · [Numbers](tables.md) ·
[Prior forecasts](../../makoto-horizons/settings.md)

## Data and target

Each forecast unit is one of 130,392 equal-area cells at an issue
time. The outcome z is one if at least one reported M5+ origin falls
in that cell during the complete next 1, 7 or 30 days. Within a horizon
the windows do not overlap. They begin anew every even January. Count
means stay exactly as issued by the previous models. The archived
latency simulation changes recent reports used in one added correction.
Soon, archive revisions and historical outcome data remain fixed. The
second scenario for Soon serves as an equality check. It contributes
no additional evidence.

Use each of Soon and the earlier two-part ridge, CART and Makoto
forecasts separately. Write a for the original chance and h for its
negative log survival. Compute h from the earlier curve and signed
adjustment, retaining finite values even if a rounds to one. All four
models inherit information from the earlier forecast pipeline.

## A conventional alternative

Consider a Poisson event rate drawn from an exponential distribution
of mean h. Its probability of no event is the integral of exp(−rate)
against that exponential density, or 1/(1+h). Hence the initial
chance b is h/(1+h). Because exp(h) ≥ 1+h, b never exceeds a. The
new curve compresses large probabilities while preserving the
first-order behavior at zero. It is a reference transformation.
The count forecasts do not come from that hypothetical mixture.

At eleven knots in log₂ h, use weights X that interpolate linearly
between adjacent knots and saturate at the endpoints. For a logistic
model with offset log h, the score at coefficient zero is Xᵀ(z−b)
and the Fisher matrix is Xᵀ diag[b(1−b)] X. Each row touches at
most two consecutive columns. Retain only that score, the diagonal
and the next diagonal. These exact moments suffice for the single
penalized step. They would not suffice for a full nonlinear refit.

Fit the [specified](PLAN.md) penalized system on complete earlier
blocks. Calibration is separate by horizon, reporting condition and
model. With no earlier blocks use b. After limiting coefficients and
slopes, apply the linearized update

    c = min(count mean, b + b(1−b) Xβ).

Before the cap its derivative with respect to log h is
b(1−b) times [1 + (1−2b) Xβ + d(Xβ)/d log h]. The coefficient and
slope bounds keep the bracket at least 0.01. The cap enforces
consistency with the mean, but may change the order across different
means. Count placement, count scores and count-ranked capture cannot
improve under this intervention.

## Evaluation

All proper scores use actual individual probabilities at every issue,
including every empty cell. Report the mean squared error times one
million and the sum of Bernoulli log scores divided by occupied cells.
Absolute band error is the sum over ten bands of the absolute
difference between expected and observed occupancy divided by total
observed occupancy. For each new conversion recompute membership.
The separate fixed-group calculation keeps the original memberships
to expose changes in the rare and high tails.

A [supplementary protocol](TAILS.md) was hashed after development
and while the main replay was in progress. It attributes the two
proper-score changes to groups below 0.01%, from 0.01% to below 50%
and at least 50% on the original probabilities. Contributions have
the same full-grid denominators, so they add to the overall changes.
The [group records](tails.json) also report the reduction in absolute
mean calibration gap within each group, in percentage points. These
are descriptive and do not enter the decision.

The 2014–25 ranges use the same year or block indices for both sides
of every comparison. Sum outcomes and exposures within each draw
before computing scores. Years use 20,000 draws from NumPy's default
generator seeded with 1701. For two-year blocks enumerate all 46,656
ordered replacements. The central endpoints use linear interpolation
at 2.5% and 97.5%. These sensitivity checks keep fitted models fixed.
They do not refit bootstrap histories or address all dependence.
Neither the selection history nor multiple comparisons are corrected.

## Reproduction

From the repository root, a portable check needs only Python 3.12
and the files in this folder. It independently solves the tridiagonal
fit systems and checks score arithmetic, decisions and the printed
tables. The NumPy assessment below also regenerates the uncertainty
ranges from the saved yearly records.

```sh
w=research/makoto-first/calibration
python3 -B "$w"/review.py
(cd "$w" && shasum -a 256 -c PLAN.sha256 lock.sha256 TAILS.sha256)
```

For the complete computation use the [prior environment and
archives](../../makoto-horizons/RUN.md), including its historical
grids, fits and score tapes. Keep assertions enabled and match the
reference platform for exact record comparisons. No earlier code,
inputs or caches are rewritten. Calibration writes a shared library
and interim records only in the ignored calibration cache. On a
replay existing output files must match their regenerated contents.

```sh
set -e
unset PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1
export OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1
export VECLIB_MAXIMUM_THREADS=1 OMP_NUM_THREADS=1
w=research/makoto-first/calibration
p=.cache/loading/py/bin/python
"$p" -B -m unittest discover -s "$w"
"$p" -B "$w"/recalibrate.py dev
"$p" -B "$w"/assess.py dev
"$p" -B "$w"/recalibrate.py lock
for stage in replay extension
do
  "$p" -B "$w"/recalibrate.py "$stage"
  "$p" -B "$w"/assess.py "$stage"
done
"$p" -B "$w"/tails.py
"$p" -B "$w"/review.py upstream
```

The first run scored development with one worker per horizon. Before
the lock, independent issues were scheduled on five threads for the
later periods to share spatial multipliers across horizons. The same
native scorer writes disjoint rows and all reductions keep their
original issue order. Serial and threaded paths agreed on synthetic
full grids. The score check against the prior tape covers every issue,
including old counts, Brier, log and all ten bands. The first issue
of each block also has an independent NumPy probability and moment
calculation conditional on common upstream fields. The upstream option
checks every score tape hash and all four original summaries against
the earlier published audit and results.

## Record layout

Use [development](dev-scores.json), [main](replay-scores.json) and
[extension](extension-scores.json) for summaries. The raw [development
record](dev.json), [main record](replay.json) and [extension
record](extension.json) use days and fit year as keys. Mode order is
revised then delayed. Model order is Soon, ridge, CART, Makoto.
Each fit stores coefficients, the prior score tape digest and the
three training moments per knot for the next fit.

The annual array has eight totals followed by ten rows of thirteen
totals. The first eight are expected count, squared loss and log
score for the original, fitted and initial curves in that order,
then the number of fitted probabilities capped at the mean. The
first seven band entries hold original membership fixed and give
cell count, original summed probability, occupied count, fitted
and initial summed probabilities, squared loss saved and log gain.
The two remaining triples are count, summed probability and occupied
count regrouped by fitted and initial chances. The score files use
the gain convention that positive always favors the fitted curve.
