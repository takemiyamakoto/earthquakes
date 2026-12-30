# How much should a difference between forecasts matter?

The earlier [two-part model](../../makoto-horizons/README.md)
estimates first and repeat contributions separately. Call its expected
count b and its direct-count counterpart D. Both use Makoto Learn.
All comparisons within this new study start with b. They test the
**additional** contribution of a conditional adjustment. The independent
ridge and CART controls in the older studies test broader alternatives.

## Inputs and model

Use the same full population of reported M5+ cell counts. As in
[the archived input study](../../reliability-next/settings.md),
a dynamic cell has a report of M4+ within 100 km in the past week
or a Soon rate of at least 0.001 per day. Earlier fixed forecasts
stay exactly at b. The delayed scenario changes the correction's
recent inputs and routing. Soon remains fixed. This is a stress
test with simulated delays applied to revised records.

At issue time, let S be the h-day Soon expectation, S₁ the daily
forecast issued that morning, and B the steady daily rate. Use four
signed differences g. For each longer horizon the first one is
the log ratio of S₁/S in the cell to the same ratio of sums across
the entire Grid(18) region. For one day use the log change from the
previous issue, zero at a new block. The others are 2 log(b/S),
2 log(b/D) and ½ log(S/(h B)). Round to the nearest 1/64 and clip
to ±127/64. The first daily and final differences use the compact
archived inputs, which are already rounded.

For each difference, learn a weight depending on four inputs from
the [previous archive](../../reliability-next/archive.py). Use
columns 0, 4, 21 and 23 divided by 32, multiplying column 21 by
2.5 after division. They encode Soon's logged daily rate, logged
one plus recent count, log contrast against folded Outlook and log
regional share. Bin each using floor(8 + 2x), capped to 0–15, then
use the midpoint. The weight is an affine function of these four
values plus optional nonlinear terms. A zero signed difference
contributes zero before the conservation step.

## Estimation and comparisons

Pool 1-, 7- and 30-day rows in both scenarios, each weighted 1/6.
The first rolling fit for 2010 starts with 2008–09. Update every two
years using only completed forecast blocks. An event may inform more
than one horizon, so the scenarios and horizons are dependent.
Each bin has four directional score sums Σ(y−b)g and a 4×4 Fisher
information matrix Σ b ggᵀ. Those are sufficient for one joint
quadratic approximation of the count likelihood around b. Fit 20
parameters, with ridge penalties 70 on intercepts and 120 on slopes.

For each difference k, form 256 equal-information groups using
weights b gₖ² and a Morton ordering of the weighted context ranks.
Interpolate across tied groups using no outcome information. Give
the search the weighted mean coordinates and the remaining signed
score after the ridge step, divided by group information plus six
and clipped to ±2. Invoke [the pinned Rust search](../../makoto-horizons/shapes/src/main.rs)
for ReLU, Deep, Geometry and the matched CART tree. Refit all
resulting terms on the original bin statistics after projecting
off the 20 affine terms. Use the ridge normal-equation penalty
16 + 1800 times the projected term's information divided by total
information (sum of the traces). Triple it for the three Makoto
families. The control fits share the same data, grouping and
linear step. Their parameter counts and search spaces differ.

Propose a log change of 0.65 times the affine contribution plus
0.40 times the nonlinear contribution clipped to ±0.30. Bound the
sum at ±0.42. The direct policy uses this change. The local policy
then rescales the dynamic cells to their previous total in each
region at each issue. Its final changes can exceed ±0.42. Also
refit after removing the first difference and its information.
This leaves other time-varying features in the model.

## Full-grid scores and inference

To the previous complete census add Σ[y log(m/b) + b − m] on dynamic
cells. The increment is exactly zero elsewhere. Scores are in nats per
recorded event. Independently reconstruct the full first issue of
every block, horizon and scenario. Compare area totals with daily
scores and reproduce every stored reference by window. Regional
paired draws use 2,000 samples with replacement of all regions crossed
with 91.3125-day bins anchored to the earlier day index. Retain bins
with no observations. Also enumerate all 6⁶ ordered resamples of
the six two-year windows. The selection used only 2010–13. See the
[plan](PLAN.md) and [decision](results/corrected/decision.json).
These intervals are descriptive, with limited independent blocks
and no multiplicity adjustment.

## Reproduction

Start with the archived caches from [the previous study](../../makoto-horizons/RUN.md)
and its compiled four-input search executable. The exact machine
replay uses the Python environment below, NumPy, zstd and libzstd.
The lock includes hashes of generated inputs and the executable.
Different compilers, compression or floating-point libraries may
preclude a byte-identical replay. Keep those reproductions separate.

```sh
export VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1 OMP_NUM_THREADS=1
export PYTHONDONTWRITEBYTECODE=1
w=research/makoto-first/adaptive
p=.cache/loading/py/bin/python
(cd "$w" && shasum -a 256 -c SHA256SUMS)
for phase in dev replay extension; do
  "$p" "$w/records.py" "$phase" || exit 1
  "$p" "$w/run.py" "$phase" || exit 1
  "$p" "$w/report.py" "$phase" || exit 1
  "$p" "$w/lock.py" || exit 1
done
"$p" "$w/correct.py"
"$p" "$w/attribute.py"
"$p" -m unittest discover -s "$w"
```

The original one-time command was `lock.py seal` after development.
It rejects a second seal. Do not delete or replace existing results.
The evidence of the label collision remains in the original summaries.
Always use [corrected outputs](results/corrected/) for comparison.
