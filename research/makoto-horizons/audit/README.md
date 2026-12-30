# Independent checks of the multi-horizon replay

[First-issue plan](PLAN.md) · [Aggregate plan](POOL.md) · [Rule
decoder](reconstruct.py) · [Period verification](pooled.py) ·
[Removal test](DELETION.md) · [Batch size control](PADDING.md)

The audit found a development issue before the new choice was locked.
The earlier two-variable helper returned every column following the
first two. When passed four inputs it included input columns three
and four alongside the learned units. Two network families in each
of eight groups added 32 unintended columns. The 2008 occurrence
fit had 135 coefficients for 103 learned terms. The main study
corrected its basis extraction and rebuilt development before locking
the choice. The new decoder counts activations and distinct terminal
columns directly. It rejects additional or missing coefficients.
The corrected 2008 occurrence, extra-count and direct-count fits
used 103, 104 and 101 Makoto terms respectively. The audit does not
estimate an accuracy effect from the correction.

## Arithmetic on complete grids

For each horizon, take the first full issue in every fitting window
and evaluate the entire grid in both reporting conditions. Use the
recorded earlier feature files and past-only probability parameters.
The independent program checks the time cutoffs and recomputes the
fitted exposure, counts, predictor means and scales from earlier
blocks. It then interprets the stored linear coefficients, activations
and tree rules directly, including those in the three older controls.
Integer arithmetic at scale 512 evaluates every signed affine form.
Doubled comparisons retain half-step CART thresholds. Equality takes
the left branch. This decoder does not call the main study's learning,
inference or native scoring routines.

For an anchor mean m and occupancy probability p, the occurrence
adjustment at multiplier r becomes p × (p + (1 − p) r). The extra
count adjustment multiplies m − p by a separate ratio. The direct
method scales m itself, using its own ratio in the occurrence formula
and capping the resulting probability at the expected count. The
calculation recovers log survival probabilities directly to retain
precision near one. Recompute all 38 fields on each of 11 methods
using NumPy. Rank all 130,392 cells by expected count with a stable
full sort to assess hits, keeping 6,520 cells. Require exact event
and occupancy counts in the selected cells and each probability band.
Continuous totals must agree within 10⁻⁶.

## Period summaries

The second program checks the saved score tapes across **all issues**
against historical ledgers and pooled results. It reconciles counts,
first and repeat terms, expected counts, worldwide rate and placement
gains, Brier losses, Bernoulli scores, bands and capture. It compares
the three previous third-study forecasts and Soon with the independent
[reference census](../references/README.md). For development it uses
the aligned 2008–13 subset. Fixed-area capture counts of these controls
are also verified in the main replay and extension.

To check whole-window ranges, use the combinations of windows with
replacement. Give each multiset weight n! divided by the product of
the factorials of its multiplicities. This recovers the distribution
of the 46,656 ordered draws for six windows from only 462 multisets.
At each endpoint interpolate the observations on either side of the
desired rank. Check the marginal and paired ranges for each method
to within 10⁻¹⁰ nats per event. The short extension has no whole-window
interval. This procedure checks the reported whole-window ranges
without repeating the original bootstrap implementation.

The tests cover the multiset calculation, ties, signed branches,
chained activations, extraneous coefficients, forecast and occupancy
adjustments, empty cells and the choice guard. These are checks of
evaluation and aggregation, conditional on common historical data.
They cannot establish the validity of individual source records,
the availability of issue-time data, global optimality of the fits
or prospective performance.

## Results

All discrete checks agreed. The table shows upper bounds on the largest
absolute difference across components in their original units. Each
first-issue evaluation covers one method on one full grid. The pooled
checks cover 66 model summaries per period and include every issue.
The last column covers whole-window interval endpoints in nats per event.

| Period | First-issue evaluations | First issue | Pooled | Prior records | Endpoints |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2008–13 | 198 | [4.80 × 10⁻¹⁰](dev.json) | [3.21 × 10⁻¹⁰](pooled-dev.json) | 8.74 × 10⁻¹⁰ | 1.73 × 10⁻¹³ |
| 2014–25 | 396 | [2.44 × 10⁻¹⁰](replay.json) | [5.24 × 10⁻¹⁰](pooled-replay.json) | 6.13 × 10⁻⁸ | 8.82 × 10⁻¹⁴ |
| Partial 2026 | 66 | [1.51 × 10⁻¹⁰](extension.json) | [1.46 × 10⁻¹¹](pooled-extension.json) | 7.38 × 10⁻⁹ | — |

The largest error in the reconstructed fitting moments was below
5.96 × 10⁻¹¹. All corrected fits passed the coefficient count check.

## Removing later rows

The [supplementary test](deletion.py) calls the study's own fit and
feature routines in memory. At midnight UTC on 1 January 2012 it
withheld 227,197 catalog rows dated at or after issue, restricted
training to prior blocks and masked labels in the current predictors.
The new spatial matrix and all three fits reproduced byte for byte.
The new multipliers agreed exactly. These checks reuse the upstream
Soon grids, archived past masses and previous probability curves.

Across six new models, two reporting conditions and three horizons,
the [test](deletion.json) compared 4,694,112 cell count and probability
pairs. Shortening the older model's dynamic input changed its offsets
by at most 4.45 × 10⁻¹⁶. In the resulting forecasts 8,392 individual
numbers changed, by at most 1.12 × 10⁻¹⁶, below the 10⁻¹² tolerance.
The [size control](padding.py) replaced the removed dynamic rows with
zeros and a later time marker. All [prior offsets](padding.json)
then agreed exactly. This supports a numerical effect of batch size.
The test only addresses one historical issue and cannot establish
that the archived inputs were available at the time.

## Reproduction

Use the study environment, archived inputs, prior score records,
corrected development files, locked choice and score tapes. Run from
the project root. The later audit phases check the original choice
seal before evaluating their results. Existing files must match
exactly on the reference platform.

```sh
w=research/makoto-horizons/audit
(cd "$w" && shasum -a 256 -c PLAN.sha256 POOL.sha256 DELETION.sha256 PADDING.sha256)
python3 -B -m unittest discover -s "$w"
for phase in dev replay extension
do
  python3 -B "$w"/reconstruct.py "$phase"
  python3 -B "$w"/pooled.py "$phase"
done
python3 -B "$w"/deletion.py
python3 -B "$w"/padding.py
```
