# Do bends and crossings help locate or time earthquakes?

> This is the first study, kept as published. Its location gain came from one
> aftershock sequence. See [why Kamchatka dominated](findings.md#why-kamchatka-dominated-the-first-study).

**The spatial result depends on how we count clusters.** Adding both geometric
features improved the average location score by 0.0296 nats per earthquake.
Giving each occupied cell-month equal weight reversed the sign. Neither
feature improved timing on the main test. These comparisons are exploratory.
The 2024–2025 catalog had already been inspected in the depth study.

## What we measured

| Added terms | Location gain | 2024 | 2025 | Timing gain | 2024 | 2025 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Curvature | +0.0035 | −0.0016 | +0.0072 | −0.0011 | −0.00001 | −0.0018 |
| Crossing proximity | +0.0238 | −0.0025 | +0.0429 | −0.0006 | −0.0013 | −0.0001 |
| Both | +0.0296 | −0.0040 | +0.0540 | −0.0012 | −0.0013 | −0.0011 |

Gain is the mean natural log of the probability assigned to the observed
outcome divided by its baseline probability. A gain of zero is a tie.
A gain of 0.0296 corresponds to a 3.0% increase in the geometric mean
probability assigned to the observed **location**, conditional on an event
occurring somewhere. It says nothing about the absolute chance of an earthquake.

- **Location.** Of 6,382 later earthquakes, 2,833 occurred in cells whose
  centers were within 100 km of a mapped crossing. The 421 qualifying cells
  cover 1.29% of Earth's area. Historical seismicity already concentrates
  the baseline there. Given the same total count, the baseline assigned those
  cells the equivalent of 2,290 events and the joint model assigned 2,550.
  The fitted coefficient on proximity was positive and the coefficient on
  curvature was negative when both entered together.
- **Timing.** The mean log score was −0.6942 for the activity baseline and
  −0.6953 with both interactions. Using only the relative lengths of the
  months gave −0.6932. Even the activity baseline failed to beat this simple
  reference on the test period.
- **Stability.** The joint location gain was −0.0088 over the first 18 test
  months and +0.0997 over July–December 2025. This split was chosen after
  inspecting monthly results. The paired bootstrap ranges were
  [−0.0081, +0.0674] for the full-period spatial gain and
  [−0.0030, +0.0003] for the timing gain. Both include zero.

### Where did the gain come from?

After inspecting these results, we summed each event's joint log score
difference within its local group in the early hierarchy. Group 49, centered
at 54.45° N, 161.69° E near Kamchatka, contributed **+211.97 nats** of
**+189.16 nats** worldwide. Of its 899 test events, 830 came in July–December
2025. The other 5,483 events together scored −22.81 nats, or −0.0042 per
event. This breakdown keeps global probabilities fixed and sums only the
contributions of the remaining events. We chose this region after scoring
all groups. It therefore cannot serve as an independent test.

Open **Results → Inspect Kamchatka** to see the earlier fit alongside only the
test observations. Its modeled crossing ranges from about 10 to 30 km deep.
In either study map, select a local group for its own per-event scores.
The `groups` arrays in the [results data](../public/data/occurrence.json)
contain total gains in nats, event counts (`n`) and counts from July–December
2025 (`last_six`). Divide gains by `n` for per-event values. Each epicenter
determines the group used for this breakdown. The model still scores each
event using features at its cell center. Group numbers are specific to each
geometry fit.

## Timeline and geography

1. Fit the hierarchical sheets with makoto-learn using the 17,424 earthquakes
   in **2015–2020**. Freeze these surfaces and the spatial history at the end
   of 2020. This is a separate, earlier fit than the depth comparison through
   2023. Of its 90 local groups, 44 contain supported intersections.
2. Estimate the occurrence coefficients using 10,083 events in **2021–2023**.
   No test events enter the coefficients, the fitted sheets or the choice
   of cell centers.
3. Score **2024–2025** using the frozen coefficients. Recent activity updates
   from completed months only. There are 2,678 events in 2024 and 3,704 in 2025.

Partition the entire sphere into 160 latitude rings. Ring widths in cells
approximate the circumference at the midpoint divided by 125 km. Set the
boundaries in sine latitude in proportion to these integer widths, then
divide each ring evenly in longitude. This yields 32,596 equal-area cells
of roughly 15,648 km² each. Cell centers are midpoints in sine latitude and
longitude. Neighbors are other cells with centers within 200 km on the sphere.
The spatial model includes cells with no earthquakes, including everywhere
outside the learned footprints.

Evaluate features at **cell centers**, regardless of the events later recorded
there. Use all overlapping local sheets. A sheet contributes inside its
two-RMS ellipse at fitted depths from 0 to 700 km. The curvature term is
`ln(1 + 1000 κ)`, where κ is the largest absolute principal curvature among
supported sheets in inverse km, zero otherwise. The proximity term is
`exp(−d / 100)`, where d is the horizontal distance in km to the nearest
supported crossing trace, with zero contribution if there are no traces.
The 100 km near/far count is descriptive. Fitting uses the continuous distance
term. Traces follow intersections **between two sheets of the same group**.
See [the shared geometry code](../src/manifolds.ts) for clipping, angular
separation and numerical contouring. Distances to these modeled traces depend
on grid resolution and survey coverage.

## Conditional comparisons

**Where.** For each cell, compute `ln(1 + count)` separately for historical
earthquakes inside the cell and in its neighbors, and a binary flag for
support from at least one sheet. These three covariates form the baseline.
Compare adding curvature, proximity, or both in that order. Exponentiate
each fitted linear score and normalize these weights over all cells. This
compares relative spatial intensity given the total event count.

**When.** Within each cell, split each year into fixed pairs of months
(January–February through November–December). Given an earthquake in that
cell and pair, score whether it occurs in the first or second month.
Conditioning removes a fixed rate common to both months. No test pair total
is needed to calculate the probabilities. Pairs without events have zero
weight in this conditional comparison.

For both months, freeze the history at the start of the pair. Compute the
natural logarithm of one plus the **previous full month's** count separately
for the cell and its neighbors. For example, March and April both use February.
For each lag, multiply that value by the vector containing 1 and the spatial
terms above. Concatenate the two vectors, own cell first. The fitted dot
product plus the log ratio of days in the two months is the log odds of the
first month. Geometry therefore tests whether recent activity has a different
association with timing near bends or crossings. If both lagged counts are
zero, the probabilities are proportional to days alone. This comparison
does not estimate the rate of quiet periods or the date of a future event.

For each comparison, fit separate coefficient vectors for the baseline and
three extensions. Maximize the sum of conditional log scores minus half the
squared norm of the coefficient vector by damped Newton steps. This
regularization keeps the fit finite in sparse groups. The output records
the coefficients in the order described above. The regression uses
makoto-learn's fitted geometry as input. The conditional scoring code runs
in [Node](../scripts/occurrence.mjs).

## Sensitivity and limitations

- **Sequence weighting.** Keep the coefficients, predictions and all lagged
  counts fixed. Count at most one event in each cell and calendar month
  during scoring. Across 3,919 occupied cell-months, joint location gain
  falls to −0.0072 nats per occupied cell-month and timing gain to −0.0010.
  This limits the influence of dense sequences without identifying or
  removing individual aftershocks.
- **Depth conventions.** Rerun the entire early geometry fit excluding depths
  of exactly 10 km, which [USGS sometimes assigns](https://earthquake.usgs.gov/data/comcat/data-eventterms.php#depth).
  The remaining 9,937 events produce 46 local groups. Use this new support
  flag in the matched baselines and recalibrate every comparison. Keep all
  events in the historical counts, recent activity and scored outcomes.
  Location gain for proximity alone is +0.0170. Joint location gain changes
  to −0.0108 and timing gain to −0.0012. Exclusion also removes some real
  measurements and changes the geographic grouping.
- **Sampling variation.** Each reported interval spans the central 95% of
  2,000 bootstrap draws. Each draw samples 12 whole two-month test blocks
  with replacement, keeping the models paired, then divides summed score
  differences by sampled event count. These ranges describe variability
  across a small number of blocks. They cannot capture dependence across
  blocks, multiple comparisons, uncertainties in the geometry or coefficient
  estimates, or changes in catalog coverage.
- **Interpretation.** Nearby events can share an aftershock sequence.
  Historical coverage, swarm activity and the shape of the learned footprints
  can all affect these comparisons. This experiment cannot show whether a
  mathematical crossing corresponds to a physical structure or caused an
  earthquake. A useful follow-up would preselect a grid, a declustering method
  and a time window before evaluating untouched data.

## Reproduce

Run `npm run fit` from the repository root to rebuild the Rust geometry and
the occurrence study. With [early.json](../public/data/early.json) already
present, `node scripts/occurrence.mjs` regenerates
[occurrence.json](../public/data/occurrence.json) independently. Run
`node --test tests/occurrence.test.mjs` to check calendar alignment, synthetic
controls, held-out separation and reproduction of both experiments.
