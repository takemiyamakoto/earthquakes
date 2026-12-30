# What transfers and how to check it

This [supporting plan](PLAN.md) was hashed separately after the broad
development results of the [main study](../PLAN.md) were known. Its
candidate is the same procedure throughout. No score in this directory
enters the parent study's selection or changes the earlier forecasts.
Only **daily counts** are evaluated here.

## Historical predictions as training observations

For each issue, use the previous study's [Makoto Deep and CART rules](../../residual/SEARCH.md)
fitted before the corresponding two-year block. Evaluate each in its
own feature space on the same historical inputs that it originally
received. The ordinary and perturbed reporting masks give two scenarios.
Recompute the actual capped log correction of each learner and
subtract its earlier ridge log correction. This captures the realized
nonlinear change in the issued rate, including the effect of any cap.

Separately, use all pairs in the current [daily models](../settings.md)
with the saved basis coefficients. Each Makoto pair column is the
weighted combination of Deep (40%), rectified (30%) and Geometry (30%)
predictions after per-pair residualization and clipping. Each CART column
uses just that pair's matched regression tree. The 0.8 factor common to
the new model is included. The result lets us estimate how useful each
pair's contribution has been on past, forward-scored data.

Every cell is eligible. The current dynamic gate is a superset of the
old activity gate under each reporting scenario. An earlier active
correction applies only to rows with an available recent report. In
all other rows the earlier correction uses background history. A cell
outside the new dynamic gate has fixed log multipliers within a block,
so its observations and exposures can be aggregated over the issues
where it was outside this gate without changing the count score. The
fallback composition for a dynamic cell without a recent report is
therefore different from the earlier active fit. The original Soon
forecast grid stays fixed as the underlying reference.

## One regularized fit with matched controls

With new ridge log correction a, start from w = Soon × exp(a). The
first feature is the original ridge correction minus a. It allows the
earlier feature set to contribute to every variant. Other features are
the old nonlinear change and the new per-pair fields. The columns are
all in units of log expected count. Fit one coefficient per column for
each of the two populations. Each coefficient is shared between the
two reporting scenarios. They receive half weight each to avoid
double-counting the same forecast targets.

For a block starting in year Y, accumulate Xᵀ(y − w) and Xᵀ diag(w) X
from forward predictions in 2004 through Y−1 only. The first block
uses prior centers. The [solver](basis.py) performs constrained
coordinate updates to maximize a penalized quadratic approximation
to the Poisson count likelihood. For example, with all other
coefficients fixed, a feature with a nonpositive adjusted gradient at
zero receives weight zero. Unreliable pairs must overcome an additional
threshold equal to the square root of the corresponding diagonal
curvature. This is a shrinkage choice. Clustering makes an independent
Poisson standard error inappropriate for scientific inference here.

Weights are in [0,1]. Starting values and penalties are specified in
[the plan](PLAN.md). Cap the total added log change at ±0.35 and
the final log change at ±0.64. Compute all final gains from actual
counts and exact exponential penalties, including empty cells. The
solver checks the box-constrained stationarity conditions. The result
cannot use later scores to change which arms are allowed.

| Output name | Inputs transferred onto the new ridge |
| --- | --- |
| transfer | Old ridge difference, old Makoto Deep change, all new mixed Makoto pair fields |
| linear | Old ridge difference |
| tree | Old ridge difference, old CART change, all new CART pair fields |
| chainsOnly | Old ridge difference and old Makoto Deep change |
| oldTreeOnly | Old ridge difference and old CART change |
| pairsOnly | Old ridge difference and all new mixed Makoto pair fields |
| pairTreeOnly | Old ridge difference and all new CART pair fields |

Each removal refits the remaining coefficients. The six unmodified
references are new ridge, new CART, new mixed Makoto and the earlier
ridge, CART and Deep. All seven fits and six references are also
compared against Soon.

## Validation

The [main runner](study_transfer.py) checks the active mask, historical
cutoffs, labels, exposure and exact scores of the earlier reference
models. The earlier delayed contrasts are checked after scoring the
extension. The current daily CART, ridge and mixed forecasts must
reconcile in each population and scenario to within 10⁻⁷ total nats.
The [score report](report.py) sums geographic blocks before dividing
by events. It resamples all geographic blocks, including those with no
events, in pairs across all models. The second comparison resamples
entire fit periods to test time dependence. For 2026 we reconstruct
the exact weekly counts and exposure on the global grid before
resampling weeks. The time range in the single partial year does not
capture year-to-year variation. None of the resampling schemes
eliminates dependence induced by rolling training sets.

In the block reports, weights and training moments have a shared order.
Index 0 is the prior ridge difference, 1 the old Deep change and 2
the old CART change. The new mixed Makoto fields appear in the recorded
axis order, followed by CART in that order. Excluded features have
zero coefficients. Regional and weekly rows hold event count followed
by total gains in the order of `NAMES` in [basis.py](basis.py).

## Reproduction

Use the same archived workspace and dependencies as the main study.
The original run used Python 3.12 and NumPy 2.2.6 on ARM macOS with
two workers and one numerical library thread per worker. From the
repository root, after completing the respective main study phases,
run these commands.

```sh
(cd research/reliability-next/transfer && shasum -a 256 -c PLAN.sha256)
python3 -B -m unittest discover -s research/reliability-next/transfer
python3 -B research/reliability-next/transfer/study_transfer.py dev
python3 -B research/reliability-next/transfer/study_transfer.py check
python3 -B research/reliability-next/transfer/study_transfer.py replay
python3 -B research/reliability-next/transfer/study_transfer.py extension
```

The original `seal` invocation captured the source, development inputs
and outputs before replay. The normal `check` command verifies the
existing [manifest](results/choice.json) instead. Reruns require
byte-identical numerical artifacts. The scripts do not overwrite
existing reports.

## Separate arithmetic check

[check.py](check.py) reads the stored sufficient statistics directly
with the Python standard library. For every coefficient of all seven
procedures it sums the gradients of the earlier blocks at the reported
fit. It verifies stationarity in the interior and the appropriate
one-sided derivative at each box boundary. It also checks that omitted
columns are inactive. The score check sums component gains before
normalizing. For 2004–13 and 2014–25 it independently generates the
whole-window endpoints using multisets of blocks weighted by their
exact permutation counts. It shares the stored training moments and
block gains. It does not rerun the underlying feature search or verify
the independent validity of the historical inputs.

```sh
python3 -B research/reliability-next/transfer/check.py extension
python3 -B research/reliability-next/transfer/tables.py
```

The check and display scripts were added after the choice was locked.
They have no role in making, fitting or selecting a forecast.

For the post hoc single-cell accounting, run
`python3 -B research/reliability-next/transfer/focal.py` after the
extension. It checks the original rates in the earlier CART audit and
the parent mixed model, then reconstructs the fixed transfer and the
remaining score after omitting the one cell. It cannot alter a model.
