# Independent checks of the spatial allocation

The [audit plan](PLAN.md) fixes two issue dates before access to the
new results. The comparison uses midnight UTC on 1 January 2014 and
1 January 2026, with 1, 7 and 30 day windows under both reporting
assumptions. Those windows overlap within each date. The two
assumptions score the same observations. These are implementation
checks on historical data. They supply no new evidence for choosing
a method or estimating its future accuracy.

## Results

The [recorded checks](verified.json) passed for all 84 complete
fields across seven methods, covering 10,952,928 cell means.
The 12 combinations of issue date, duration and reporting scenario
contained 31,734 assigned cells across 2,636 groups. Every checked
owner, feature code, target count, ranking set and capture tally
agreed exactly. The largest absolute differences were

| Quantity | Maximum difference |
| --- | ---: |
| Distance | 9.37 × 10⁻¹² km |
| Alignment | 7.30 × 10⁻¹⁴ |
| Corrected mean | 8.88 × 10⁻¹⁶ |
| Group total | 8.88 × 10⁻¹⁶ |
| Global total | 5.68 × 10⁻¹⁴ |
| Count score and decomposition | 2.95 × 10⁻¹³ |
| Regional score | 2.97 × 10⁻¹⁵ |
| Probability scores and bands | 2.27 × 10⁻¹³ |

The separate archive checks reproduced the whole-block intervals
and the decision to keep the earlier forecast at every horizon.

## What is independent

- [Geometry](geometry_check.py) builds the equal-area grid and
  searches by latitude band, haversine distance and bearing. It
  reads the four historical M4+ tables and study six's filtered
  smaller-event archive. It reconstructs weighted covariance, past
  alignments and close pairs directly for each mode, and assigns
  targets from the catalog. Truncating the catalogs and removing
  all future links must preserve inputs.
- [Allocation](predictions.py) processes reports in a loop, resolves
  owner ties and rebuilds all 14 features. It evaluates the saved
  trees and rectifiers with integer arithmetic, then uses a grouped
  softmax for the six corrections. Replacing outcome counts with
  dummy values must leave main predictions unchanged.
- [Scoring](metrics.py) computes the count log scores separately
  for every full field, including exposure in empty cells. It
  checks first and repeat contributions, regional totals, Brier
  and occurrence log scores, and ten probability bands. A stable
  sort of every cell supplies rankings with ties favoring lower
  cell IDs. Compare the selected sets at 130, 1,304 and 6,520 cells
  with the scorer's selection and both event and occupied-cell
  captures with the saved issue records.
- The checks reuse the starting sequence means and occurrence inputs
  from [origins.py](../origins.py), fitted parameters and the same
  historical catalogs. The audit does not retrain models or verify
  survey completeness, delayed arrival times or individual scores
  on later issues.

After the audit plan was written, we added [summary checks](aggregates.py)
for both periods, both scenarios and all horizons. They compare
prior scores and event totals with the study six archive, reconcile
first, repeat and exposure terms, check probability and capture
totals, and rebuild the promotion decision. For the paired intervals
across six blocks the checker uses 462 possible multisets, each
weighted by its number of distinct orderings. This covers all 46,656
ordered draws without simulating them. Regional resampling bounds
are taken from the archived tables. The numerical audit checks
regional score contributions for the opening issues only.

## Extra input diagnostic

After inspecting the two time conversions, we added
[clock_check.py](clock_check.py) to compare the perturbations used in
the delayed scenario. This check uses only catalog times and
magnitudes. The placement layer converts elapsed seconds since
1970 to days. The upstream Rust code adds the fraction of a day to
the day number. Floating point rounding at a half tenth of a second
can change the parity of the rounded time, reversing the ±0.2 shift.

Of 227,414 M4+ rows from 25 December 2011 through 21 December 2026 UTC,
1,574 gave different magnitude signs, all at rounding ties. All
latitude signs agreed. Placement switches back to revised reports at
exactly 48 hours. The upstream perturbation includes that boundary.
No catalog timestamp in this comparison fell exactly at midnight.

Count the first two midnight issues after each origin when within the
study. Among 454,408 daily origin and issue pairs including training,
451 shifted visibility and 1,450 changed magnitude while visible.
These changes affected 1,572 distinct origins. The counts below
respect the separate disjoint issue schedules and two-year resets.

| Period | Days | Affected issues | Visibility changes | Size only |
| --- | ---: | ---: | ---: | ---: |
| 2012–13 | 1 | 311 / 731 | 113 | 308 |
| 2012–13 | 7 | 53 / 104 | 24 | 51 |
| 2012–13 | 30 | 12 / 24 | 3 | 12 |
| 2014–25 | 1 | 1,102 / 4,383 | 335 | 1,134 |
| 2014–25 | 7 | 156 / 624 | 52 | 156 |
| 2014–25 | 30 | 32 / 144 | 12 | 28 |
| Partial 2026 | 1 | 11 / 355 | 3 | 8 |
| Partial 2026 | 7 | 2 / 50 | 0 | 2 |
| Partial 2026 | 30 | 1 / 11 | 0 | 1 |

An affected issue has at least one changed input after filtering.
The last two columns count origin and issue pairs. A changed input
may leave cell ownership, rates or captures unchanged. The check
preserves the locked conventions and tests the implemented
placement clock in the main audit.

## Reproduction

From the repository root, verify the committed record using the
standard library and the local checksum tool.

```sh
python3 -B research/makoto-placement/verification/review.py
(cd research/makoto-placement/verification && shasum -a 256 -c SHA256SUMS)
```

For the numerical audit use the [main study](../README.md) environment
with NumPy and SciPy, both completed replays and all local
intermediate archives. The runner verifies the main lock, checks
the first record from each archived file, then compares against
the recorded audit. It cannot overwrite an existing audit.

```sh
p=.cache/loading/py/bin/python
"$p" -B -m unittest discover -s research/makoto-placement/verification
"$p" -B research/makoto-placement/verification/verify_grids.py
```
