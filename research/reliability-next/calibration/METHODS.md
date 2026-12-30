# From expected counts to daily chances

The [analysis plan](PLAN.md) was hashed before running this analysis.
The [input record](inputs.json) covers the feature tables, source catalogs
and earlier manifests. This experiment reads the existing rolling forecasts
from the [previous release](../../residual/README.md). No count correction
is refitted. Earlier work has already seen these periods and their broad
calibration problems. All comparisons here are exploratory.

## Why more events need not imply the same increase in chance

Two regions can have the same expected number of earthquakes, yet one can
have fewer occupied days with multiple events on each such day. If N is
an integer count, then E[N] = P(N ≥ 1) E[N | N ≥ 1]. We ask whether
a simple monotone curve can allow the mean count on occupied days to rise
with the expected count while retaining the forecast's spatial ordering.

For expected count μ, define Bⱼ(μ) to be the length of the overlap of
[0, μ] with interval j between consecutive knots

    0, 0.001, 0.01, 0.05, 0.25, 1, 4, infinity.

The conversion uses H = Σ sⱼ Bⱼ and p = 1 − exp(−H). Slopes are
nonincreasing between 1 and 0.005. Thus 0 ≤ p ≤ min(μ, 1), p is
monotone and concave, and μ/p is nondecreasing for positive μ. This
argument establishes a shape constraint on the **forecast**. It cannot
identify a true conditional count distribution or a physical cause.

Let Z indicate at least one cataloged event in the target cell and issue.
The penalized negative Bernoulli log likelihood is

    s · Σ B − Σ_{Z=1} [ H + log(1 − exp(−H)) ]
        + 15 Σ [ sⱼ/aⱼ − 1 − log(sⱼ/aⱼ) ].

The first sum spans all eligible cell-issues, including all empty cells.
The second needs only the counts forecast for occupied cell-issues.
The final sum shrinks the slopes toward the fixed initial values
a = (0.95, 0.85, 0.75, 0.65, 0.50, 0.30, 0.15). These are modeling
choices. The objective is strictly convex on the constrained region.
[The solver](run.py) checks first-order optimality against every vertex
of the ordered box to a tolerance of 0.01 total nats. It uses the prior
curve in 2004–05, then all preceding out-of-fold scores beginning in
2004 at each even January. No current outcomes can enter the curve.

The reference uses the immediately preceding two-year block's ratio
(100 + occupied cells)/(100 + events) as a constant slope. The geometric
model uses μ/(1+μ), as for a geometric distribution on nonnegative
counts. The transferred curve uses parameters estimated on revised Deep
histories, applied to delayed Deep's counts. The primary delayed curve
trains on the simulated delayed histories. Soon's count inputs are common
to the two scenarios. Neither the underlying Soon grids nor historical
background features are perturbed, so this does not emulate an end-to-end
reporting outage. For the exact perturbations, horizons, inputs and gaps
see [the original protocol](../../residual/TRIGGERS.md).

## Scoring and uncertainty

[The native scorer](score.cc) evaluates every cell in one pass. It records
squared error of p relative to Z, Bernoulli log score in nats, and for
each of the ten original chance bands the number of cell-issues, expected
occupied cells and recorded occupied cells. The absolute band error sums
the absolute differences within bands, divided by the total number of
occupied cell-issues. This descriptive measure depends on the specified
band edges and on which forecasts cross them. The original ≥50% group
is also evaluated under each alternative with membership held fixed.

[The comparison script](report.py) resamples **calendar quarters globally**,
retaining all cells and synchronized issues together. These ranges differ
from those for space–time blocks in the count experiment. Each of 20,000
paired replicates reconstructs both denominators and the full band error
after pooling, with NumPy seed 3. The extra fixed-high-group ranges
condition on each resample having at least one qualifying forecast and
report the number of usable draws. The main ranges, whole-year sensitivity
and leave-one-quarter-out changes all condition on existing forecasts.
They do not incorporate refitting, catalog measurement uncertainty, or
between-year uncertainty for the single incomplete 2026 extension.

[The supplementary breakdown](tail.py) partitions the reference-minus-
monotone Brier error sum by membership in the reference ≥50% group.
Divide both pieces by the number of all cell forecasts in each sample.
Each paired quarter draw is checked to reproduce its total improvement.
This breakdown was computed after observing the calibration results and
has no role in the decision.

## Reproduce

Run from the repository root with Python 3.12, NumPy 2.2.6, SciPy 1.15.3,
zstd 1.6 and a C++17 compiler. The isolated cache needs only several MB.
The original run used three concurrent chunk workers. Limit each
BLAS implementation to one thread for these audit commands. A complete
[earlier workspace and data](../../residual/RUN.md) is required for the
grid reconstruction and comparison commands. The final command checks
the published point estimates from the archived calendar quarters using
only the Python standard library.

```sh
export OPENBLAS_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1 OMP_NUM_THREADS=1
python3 -B research/residual/release.py
python3 -B research/residual/verify_inputs.py
python3 -B -m unittest discover -s research/reliability-next/calibration
python3 -B research/reliability-next/calibration/run.py --rebuild
python3 -B research/reliability-next/calibration/report.py
python3 -B research/reliability-next/calibration/replay_check.py
python3 -B research/reliability-next/calibration/tail.py
python3 -B research/reliability-next/calibration/verify.py
```

Omit `--rebuild` to reuse completed paired windows after checking
the model, code and input fingerprints. Byte-for-byte comparisons of
floating point reductions can depend on the hardware, compiler or
numerical libraries. On the original machine the numerical environment
was `.cache/loading/py/bin/python`. This implementation uses the Python
interpreter of the invoking environment, with no runtime network calls.
The command examples assume that the stated packages are installed there.

## Execution log

On 29 December 2026 UTC the plan was hashed at 14:00:49. The first
full daily pass ran from 14:02 to 14:06. The paired report followed
before 14:07. A separate NumPy replay checked all ten curves on the
2026 grids, including calendar-quarter totals. The fixed-high-group
contribution analysis followed at 14:10. After arranging environment
initialization and imports for lint, a second complete run through
14:15 reproduced the parameters, sufficient statistics and quarter
summaries in all twelve windows exactly. All six tests and Python lint
passed. No subsequent comparison influenced curve selection.
