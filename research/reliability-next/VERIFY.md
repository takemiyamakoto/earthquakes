# Checking the count forecasts

The [independent evaluator](verify.py) reads the saved parameters and the same
compressed data as the main study. It does not import the fit, predictor,
lookup tables or score calculation in `model.py`. It verifies inference and
the count-score totals conditional on those parameters and archived inputs.
It cannot establish that a historical reporting scenario reproduces actual
data vintages.

## What is checked

* For every horizon, build the schedule in complete steps between even
  January boundaries, with the extension ending before 22 December 2026
  UTC. Require unique, ordered dynamic cells on this schedule. Check the
  reported subset against the original study's active or delayed table.
  Check the presence and reporting indicators and require the additional
  cells to have forecast exposure at least 0.001 per day.
* Reconstruct the prior study's total number of M5+ events and total
  Soon exposure in each of the 130,392 cells. Require agreement after the
  new division into fixed and dynamic rows, and compare the global totals
  to the issue ledgers. This tests conservation. It shares the feature
  extraction and archived forecasts with the main analysis.
* Accumulate training moments in chronological order, weighting the two
  scenarios equally. Check each model's block identifier, sample size,
  observed counts, exposure, means and standard deviations against only
  the earlier complete blocks before incorporating the current block.
* Reconstruct each [exported rule](directions/README.md) directly for each
  forecast row. Store signed standardized inputs at scale 32 with
  half-to-even ties and clipping at ±128 integer units. Evaluate activations
  and splits with integer arithmetic at scale 512. Double both sides for
  CART midpoint cuts. Use left branches on equality. Read coefficients
  directly at leaves and add the refitted activation terms. Apply each
  pair's linear subtraction and bound, combine mixed terms before clipping
  the family sum and apply the common log-rate bounds and strength.
* For label n, exposure μ and log change d, independently sum
  n d + μ − μ exp(d) over the cells. For a fixed multiplier this identity
  holds after aggregating the labels and exposures of all relevant issues.
  Require agreement within 10⁻⁷ **total** nats for the two components
  separately and their sum, for every family and horizon in each scenario.
  Empty cells and zero-event days contribute to the score.

## Commands

Run from the repository root with the numerical environment and prepared
blocks for the corresponding phase. `verify.py` uses two workers and one
numerical library thread per worker. The last two runs require the sealed
development choice and call the study's integrity check first. A first
run creates a file exclusively. Later runs verify it in place. To require
an existing file append `--check`.

```sh
python3 -B -m unittest discover -s research/reliability-next -p test_verify.py
python3 -B research/reliability-next/verify.py dev
python3 -B research/reliability-next/verify.py replay
python3 -B research/reliability-next/verify.py extension
```

The tests cover rounding boundaries, signed and folded cuts, chained
activations, clipping order, empty-cell scores, the pre-lock guard,
incomplete tails and tampered training means. The resulting files contain
the following comparisons, each with two component checks.

| Phase | Two-year starts | Horizons | Scenarios | Models | Total gains checked |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Development](results/verification-dev.json) | 5 | 3 | 2 | 6 | 180 |
| [Main replay](results/verification-replay.json) | 6 | 3 | 2 | 6 | 216 |
| [Partial 2026](results/verification-extension.json) | 1 | 3 | 2 | 6 | 36 |

Each file's `maxError` covers both components and their sum across all
comparisons. The study-wide decision and calibration analyses use their
own scores. Two scenarios of the same events are paired comparisons,
with no doubling of the original event count.
