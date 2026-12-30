# Converting weekly counts to probabilities

The [analysis plan](PLAN.md) fixes this branch. Use 2012–13 for
training only. The first sequence model starts in 2012. Its forecast
is a rolling archive with current information and 84 days of earlier
activity. Each training row therefore already incorporates a prediction
from a prior model. The target equals one whenever the cell has at
least one reported M5+ earthquake during the next complete seven days.
Every zero contributes to fitting and scoring. The simulation can use
revised catalog entries. Delay assumptions apply to the upstream
corrections while Soon stays fixed.

The [conversion code](coherent.py) uses earlier two-part probabilities
and means A and M, activity means C, the earlier direct binary Makoto
probability B and sequence mean S. It forms the predeclared blend P
and sets the training offset p to min(S, 1−(1−P)^√(S/M)).
The ceiling enforces the necessary inequality
Pr(N≥1) ≤ E[N] for nonnegative integer counts. It does not constrain
a separate magnitude distribution or spatial dependence. The separate
activity-only ablation substitutes C for S in the offset, inputs,
fit and ceiling.

Use the discrete features and four projection groups in the plan.
Bin ties round to the nearest even integer. Let z denote occupancy
and e = 1 + 30p(1−p). Accumulate e(z−p) and ep(1−p) under identical
feature codes, half weight per reporting scenario. Apply a single
Fisher step on the original grid of exposure, then run the pinned
Makoto Learn engine from [the fifth study](../../makoto-first/search/src/main.rs)
on the linear residuals. For each four-coordinate group form 256
equal-information bins with weighted averages and signed gradient
divided by information plus one. Use ReLU and Deep terms and the leaves
of an oblique tree. CART receives the same summaries. Neither sees
later targets.

For each nonlinear family project the new columns off the linear
design using the full information weights with a numerical ridge
of 10⁻⁶. Diagonal penalties are 30 + 3,200 times projected variance,
multiplied by three for the combined Makoto proposal. The linear
correction and the bounded projected terms modify the log odds.
Apply the count ceiling again. This is a bounded one-step procedure.
It does not optimize the post-clipping likelihood exactly.

[Inspect a fit](fits/2026-sequence.json). Four groups in order index
the six features starting at zero. Each ReLU and Deep unit uses the
four standardized coordinates followed by previous rectified outputs
in the same family. A tree compares the larger of its affine forms
with the node threshold and takes the left branch on a tie. The
projected term subtracts the dot product of the intercept and six
standardized variables with the saved removal coefficients.

## Standalone checks

From this directory the commands below use only Python 3.12 or
later and the included results. The second is a synthetic example,
with probabilities as fractions and means per seven days except for
the last argument, which gives the steady daily mean. All inputs
must come from the same issue for an actual replay.

```sh
python3 -B review.py
python3 -B inspect_cell.py --year 2026 \
  --two-probability .05 --two-mean .07 --binary-probability .055 \
  --activity-mean .074 --sequence-mean .072 --soon-mean .065 \
  --daily-steady .002
```

The first command recalculates contrasts from annual score totals,
checks all exact two-year ranges by enumerating 462 weighted
multisets representing 46,656 ordered draws, checks calibration
and ranking identities, and reproduces the decision and tables.
The stored intervals from 20,000 simulated year draws need NumPy
for exact regeneration.

## Numerical reproduction

Use the parent experiment's isolated archives, including its
regenerated 2014–25 weekly sequence rows. Earlier input folders and
models remain read only. The four controls are checked against every
weekly issue of the [previous occupancy study](../../makoto-local/occurrence/README.md).
The full calculation uses the same earlier Python, NumPy, SciPy,
zstd and clang++ toolchain. The development lock includes the exact
binary built by clang++ and earlier compiled Makoto engine. Compiler
or library changes can affect hashes. Use the original environment
for byte comparisons. From the repository root run

```sh
set -e
unset PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1 VECLIB_MAXIMUM_THREADS=1
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
p=.cache/loading/py/bin/python
w=research/makoto-placement/chance
"$p" "$w/coherent.py" train
"$p" "$w/evaluate_chance.py" check
"$p" "$w/evaluate_chance.py" replay
"$p" "$w/evaluate_chance.py" extension
"$p" -m unittest discover -s "$w"
"$p" "$w/review.py"
```

The one-time seal followed the two-year training pass. Keep that
lock intact. Training is deterministic. The year resampling seed
is 3401. The later tests include a separate scalar evaluation on
700 synthetic inputs across all seven model vintages. Ranking
uses decreasing probability with lower cell index winning ties.
The numerical scorer first finds a threshold below which no method
can have a top-6,520 cell. It then partitions all candidates for
each requested area. A separate complete stable sort and direct
NumPy calculation check the first issue of every block.

The two JSON score files contain both reporting conditions. The
first 29 entries of each annual score matrix use the prior model
list, followed by the ten methods in the new comparison. Three
annual denominators are cell forecasts, occupied cells and events.
The two scores stored in each annual row are summed squared errors
and summed Bernoulli log likelihoods. Bands and high-probability
groups list forecasts, expected occupied and recorded occupied.
High groups begin at 10%, 50% and 80%. Hits follow the order 6,520,
652 and 65, with occupied cells then recorded events. Changes
are measured from the primary model's perspective.
