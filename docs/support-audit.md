# Where the earlier 3D forecast spent too much probability

The [first-event forecast](clean.md) assigned too much probability near
the selection cutoff to cells with little fitted geometry. The difference
was small in 2016–17 and pronounced in the next three windows. This
diagnostic uses only development years and fits no new weights.

We replayed the uniform rule trained through 2015. At each UTC midnight
it selected 3,667 of 73,336 equal-area cells. We counted the first M4.8+
report per cell each UTC month, then excluded it if the reported depth
was exactly 10 km. Of 9,857 qualifying reports in 2016–23, 9,389 were
hits. Of the 468 misses, 35 were within 0.1 natural log units of the
cutoff, 87 within 0.25 and 145 within 0.5. Those counts are cumulative.

## Compare cells near the cutoff

For every day with qualifying reports, we included all cells within
0.5 log units on either side of the lowest selected probability. Each
cell contributed its probability times the day's qualifying count to
the expected total, including cells with no earthquakes. The observed
count is how many qualifying reports actually landed there.

| 3D support | 2016–17 | 2018–19 | 2020–21 | 2022–23 | Pooled observed / expected |
|---|---:|---:|---:|---:|---:|
| Below 0.25 | 42 / 43.9 | 6 / 38.7 | 3 / 37.5 | 10 / 35.9 | 61 / 156.1 |
| At least 0.75 | 48 / 42.2 | 33 / 40.4 | 39 / 35.5 | 35 / 33.2 | 155 / 151.3 |
| All levels | 133 / 136.8 | 73 / 126.8 | 79 / 115.9 | 76 / 109.9 | 361 / 489.5 |

Support is the fitted patch mass in a cell divided by that mass plus
1/73,336. Among cells just outside the cutoff, high support accounted
for 50 reports against 41.9 expected and low support for 28 against
80.5 expected. This suggests testing whether the forecast should give
more weight to well-supported cells near the cutoff.

The **size** of the rolling adjustment was more informative here than
its sign. Observed counts were 88% of expected for both negative and
positive adjustments beyond ±0.005 log units, and 56% for adjustments
in between. This is the contribution of the six rolling coefficients
before clipping and normalization. A small effect may simply reflect
a lack of fitted geometry. These comparisons cannot establish that
moving a patch improves forecasts.

## Other signals in the same cells

- **Reporting history.** When the local share of M4.8+ reports away
  from 10 km was low relative to its region, 108 reports occurred
  against 218.2 expected. A recent decline in this share also tracked
  overestimation. We grouped the [reporting features](../scripts/clean-prior.mjs)
  by sign outside ±0.05 log units. The trend averages the regional
  and local changes. When support was below 0.25 and trend below
  −0.05, only 32 of the expected 113.6 reports occurred. In the
  other low-support cells, 29 occurred against 42.5 expected.
  With support at least 0.25, the corresponding counts were 78
  against 99.9 and 222 against 233.6.
- **Smaller events.** Within 30 km of an earlier M4.0 to below M4.8
  epicenter, 200 reports occurred against 235.0 expected. At least
  60 km away, 29 occurred against 72.0 expected. A cell with no months
  containing smaller events had 53 against 114.7 expected. With at
  least three such months, the counts were 143 against 158.9.
  The larger-event month counts showed little separation.

Distances are measured from cell centers. For each window the history
covers the preceding 12 years and omits missing, invalid and pinned
depths for the proximity and monthly counts. The [full table](../public/data/support-audit.json)
also groups smaller events by summed Gaussian weights with a 50 km
scale truncated at 150 km, and [fitted depth mark](../src/clean-geometry.ts)
by sign outside ±0.1 log units. Bin boundaries for nonnegative counts
and distances include their lower endpoint. Factors overlap, and
clusters can span cells and months. The table describes conditional
location errors in this catalog. It cannot identify physical causes.

## Reproduce

With Node 24 and the [earlier training caches](clean.md#reproduce),
run `node scripts/support-audit.mjs --check` from the project root.
Omit `--check` to regenerate the table. Each two-year window is keyed
by its starting year. The script verifies target cells, issue days,
hits and mean log scores against the labels and published validation
record before checking the saved bytes.
