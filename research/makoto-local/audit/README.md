# Does the sparse update reproduce a full-grid score?

[Audit plan](PLAN.md) · [Development](dev.json) · [Replay](replay.json) ·
[Partial 2026](extension.json) · [Full-grid calculation](full_grid.py)

**All 1,134 model and issue comparisons passed.** The earlier tapes
matched exactly for 486 control rows. For 648 full-grid reconstructions
of the sparse alternatives the largest discrepancy in any of 38 score
fields was below 2.10 × 10⁻¹⁰, against a tolerance of 10⁻⁶. All integer
counts agreed exactly. Recomputed support totals agreed to within
8.89 × 10⁻¹⁶. Of 54 grids, 30 contained a recorded M5+ event inside
the new correction's support.

## What is independently checked

Take the first complete 1-, 7- and 30-day issues at each even January
from 2010 through 2026. Check both reporting assumptions and every
one of 130,392 cells. These are 54 grid evaluations of the same nine
calendar starts. Horizons overlap and the scenarios share outcomes.

* Compare the nine inherited controls directly with their earlier
  score tapes. Independently recover the Soon and two-part Makoto
  rates and log survival probabilities used as bases.
* From the archived M3 catalog and stored historical coverage field,
  rebuild both the seven-day support and the 28-day timing placebo.
  Search latitude strips and apply the haversine formula. Compare
  center IDs, origin times, magnitudes, distances and normalized
  contributions with the recorded neighborhood inputs. The delayed
  scenario requires age strictly greater than the relevant delay.
* Round each predictor directly by cell. Use the [earlier integer
  decoder](../../makoto-horizons/audit/reconstruct.py) to interpret
  the stored CART, ReLU, Deep and Geometry fits. Apply both strengths
  to full vectors, retaining a multiplier of one outside support.
  The transfer uses Soon as its base. Scale log survival by the
  multiplier and cap the resulting chance by the new count mean.
* Recompute all 38 fields for all twelve alternatives. Use full stable
  sorting by count mean, retaining 6,520 cells with lower cell ID
  breaking ties. This bypasses the sparse shortlist and score
  differences. Check event and occupied counts in the selected set,
  ten three-column probability bands, expected counts, gains, first
  and repeat terms, Brier losses and binary log scores. Compare the
  six support totals separately. Counts must agree exactly.

The audit uses the recorded catalog, upstream data and model files.
It does not refit any estimator, check later issues in each block,
or validate historical reporting times. This is an arithmetic check
and cannot establish generalization or physical causes.

## Reproduction

From the project root, the portable check uses Python 3.12 and the
recorded study results. It verifies digests, sample coverage, exact
control agreement and recorded tolerances. The optional tapes check
requires the score archives.

```sh
w=research/makoto-local/audit
(cd "$w" && shasum -a 256 -c PLAN.sha256)
python3 -B "$w"/review.py
```

For a full replay, keep the new sparse tapes, previous historical
inputs, compiled forecasts and all archived fits. Use the study
environment on the reference platform. Existing audit outputs must
match exactly. The later steps verify the sealed development inputs.

```sh
set -e
export PYTHONDONTWRITEBYTECODE=1
export OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1
export OMP_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1
w=research/makoto-local/audit
p=.cache/loading/py/bin/python
"$p" -B -m unittest discover -s "$w"
for part in dev replay extension
do
  "$p" -B "$w"/full_grid.py "$part"
done
"$p" -B "$w"/review.py tapes
```

The method error vector begins with Soon, prior ridge and CART,
the two-part ridge, CART and Makoto, then the fifth study’s ridge,
CART and Makoto. The following six entries cover the masked model,
ridge, CART, Makoto, timing placebo and transfer at half strength.
The final six repeat them at full strength.
