# Sequence study methods

All issue times are 00:00 UTC. Use the historical caches from the
[fifth study](../../makoto-first/RUN.md), including its separate
[regional experiment](../../makoto-first/adaptive/METHODS.md).
Every method starts at the same count from the fifth study’s selected
activity Makoto. Over the previous dynamic population, the new
models may change this count. Elsewhere the increment is exactly zero.
A cell is dynamic if it has an available M4+ report within 100 km
in the previous week or Soon expects at least 0.001 events per day.

## What the learner sees

Inputs are rounded to half units and clipped to [−3.5, 4]. Store the
15 inputs as four bits each. The groups in [trail.py](trail.py) all
include a horizon code, −1.5, 0 and 1.5 for 1, 7 and 30 days.

* The first two groups use same-issue inputs. Compare the daily
  Soon forecast with the horizon-average rate and that average
  with the steady rate, plus log recent count, maximum magnitude
  and recency in the current report tape. The no-history refit
  retains only these six inputs, including the horizon code.
* Two groups contrast the daily rate now with daily rates issued
  1, 7, 28 and 84 days ago. These are old forecasts for their own
  windows, including on the first day after a model update.
* Three groups describe activity over weeks 2–4 and 5–12, recent
  versus earlier weekly counts, and realized M5+ counts compared
  with the sum of past daily forecasts over 28 days. For issue
  day t, those past daily origins are t−29 through t−2. The newest
  window ends at t−1. Testing perturbs more recent labels and
  checks that the inputs remain unchanged.

The revised and delayed cases take their M4+ counts from their own
quantized weekly archives. Delay and revision of reports affect the
new layer. Soon itself remains fixed. The 28-day comparison uses the
matured research labels after an extra day, with no true vintage
record available. A conservative time cutoff cannot undo later
catalog revisions. This is an idealized historical comparison.

## Fitting and evaluation

Use completed two-year blocks from 2010, with weight 1/6 per horizon
and reporting case. Fit at each even January. For all dynamic rows
with offset b, design vector x including an intercept and observed
count y, accumulate Σ b xxᵀ and Σ (y−b)x with those weights. Fit
a ridge step, penalizing the mean effect by 850 and each slope by
140 + 450 times its exposure-weighted variance. These are normal
equation penalties. The single step is an approximation to a count
likelihood fit. It uses all empty dynamic rows.

Compress each four-variable group into 256 summaries of equal
exposure using the earlier weighted rank ordering. Give the pinned
[Makoto executable](../../makoto-horizons/shapes/src/main.rs)
the mean coordinates and remaining signed score divided by exposure
plus three, capped at ±2. Use the ReLU, Deep and Geometry proposals
together. Compare with CART on exactly the same summaries. For each
group separately, project off the full affine design. Estimate
the remaining terms from exact group statistics using penalty
55 + 3800 times the projected variance, tripled for the three
Makoto families. The models have different effective capacity.

Use 0.70 times the clipped ridge effect (±0.65) plus 0.42 times the
sum of projected nonlinear effects (clipped at ±0.45). Limit the
combined log change to ±0.58 before the final half or full multiplier.
The [development lock](results/choice.json) selected half strength
from the worst improvement across six 2012–13 scenarios. A single
development block gives little information about year-to-year stability.

To the complete archived census add y log(m/b) + b − m on each
dynamic row. Report paired scores per event. Resample all regions
crossed with the 91.3125-day bins using 2,000 draws, seed 3.
Separately enumerate all 46,656 resamples of the six whole two-year
fit periods. Retain zeros and recompute the denominator per draw.
Bounds are descriptive and unadjusted for multiple comparisons.
The six scenarios share events. Count them separately.

The secondary area test recomputes every activity rate on the
full grid. Keep all dynamic rows and the 6,520 highest fixed cells,
which suffices because lower fixed cells cannot enter the global
top 6,520. Break ties by increasing cell index. Verify the baseline
score and exact event and occupied-cell hit counts against the
archived outputs issue by issue. These are area comparisons, with
no probability calibration or operational threshold implied.

## Reproduce

For the portable standard-library checks, run
`python3 -B research/makoto-local/sequence/verify.py` from the root.
For a numerical rerun, install the dependencies and generate earlier
caches as documented above. The selection hash includes the actual
compiled binary and generated archives. A different compiler,
compression library or numerical implementation may change bytes.
Keep such reruns separate.

```sh
set -e
export PYTHONDONTWRITEBYTECODE=1
export OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1
w=research/makoto-local/sequence
c=.cache/makoto-local/v1/sequence
p=.cache/loading/py/bin/python
mkdir -p "$c"
"$p" "$w"/trail.py dev
"$p" "$w"/learner.py dev
"$p" "$w"/score_path.py dev
"$p" "$w"/sequence_report.py dev
"$p" -m unittest discover -s "$w"
"$p" "$w"/seal_sequence.py
TMPDIR="$PWD/$c" clang++ -std=c++17 -O3 -Wall -Werror -fno-modules -fPIC -shared "$w"/coverage.cc -o "$c"/coverage.so
PYTHONPATH="$w" "$p" -c "from coverage_path import census; census(2012)"
"$p" "$w"/memory.py
"$p" "$w"/coverage_report.py
"$p" "$w"/verify.py
```

The original one-time command `seal_sequence.py seal` wrote the
development choice before replay. The regular command checks it.
The [memory driver](memory.py) runs the sealed functions and keeps
later feature rows in RAM to conserve disk space. Only the sufficient
statistics and scores need a local cache. Coverage code implements
a [separate predeclared endpoint](COVERAGE.md), added before the
first score and excluded from selection.

## Inspect an individual 2026 forecast

Run the following after generating the earlier caches and study scores.

```sh
"$p" "$w"/trail.py extension
"$p" "$w"/example.py
```

In a new Python process with the sequence folder on the module
path, use `example.frame(k, h=7, i=0)`. Issue k is zero-based.
Scenario 0 is revised and 1 delayed. The result includes all
observations and full-grid forecasts. The dynamic cell indices
align with each row of features and signed log changes in terms.
Column zero is the ridge step and the other seven correspond to
the fixed groups in trail.py. If a cap binds, divide the clipping
factor proportionately among the terms it limits. Their sum equals
the final log ratio of sequence to activity Makoto. All other cells
retain the activity estimate. Each call checks the total score and
expected count of every returned forecast against the archived
issue. The assignments depend on correlated groups and have no
unique causal interpretation.
