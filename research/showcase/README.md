# Where Makoto Learn improved earthquake forecasts

**Makoto Learn helped an earlier daily model. The new correction fell
short against the stronger Soon forecast.** In the 2014–25 replay,
Outlook with Makoto bends gained **0.02118 nats per event** over its
linear control. Soon then beat Outlook by **0.16591**. Adding a new
Makoto correction to Soon gained just **0.00083** for 24 hours, lost
ground at seven days and failed to beat matched ridge regression.
Keep the existing forecast unchanged.

[Open the offline replay](replay/index.html) · [Inspect all comparisons](results/summary.md)
· [Reproduce the study](RUN.md) · [Research journal](JOURNAL.md)

All results are **exploratory**. These years were previously studied.
Revised catalogs do not recover everything known at issue time. The
comparisons measure forecast quality across many observations. They
establish neither a physical cause nor the time of an individual earthquake.

## What was tested

At each midnight issue, forecast a count and the chance of at least one
reported M5+ earthquake in each of 130,392 equal-area cells worldwide.
Advance by the forecast horizon and drop incomplete windows. Use
Σ(y log μ − μ) over all cells, including empty ones. A positive difference
per event favors the first method. Brackets give central 95% ranges from
2,000 paired geographic and quarterly block resamples.

The [dated plan](PLAN.md) preceded new comparisons. After two warmup
blocks, rolling 2004–13 development favored adding physical inputs by
0.000414 nats per daily event, below the required 0.001. The
[locked choice](results/choice.json) was therefore history alone for
all three horizons. Each two-year refit used past out-of-fold forecasts.
The preceding block chose strength using an earlier fit. The same procedure
continued forward. No later comparison changed the choice.

| New fit vs Soon, 2014–25 | Issues | Recorded | Soon expected | New expected | Gain per event [95% range] |
| --- | ---: | ---: | ---: | ---: | --- |
| [24 hours](results/scores-replay-1.json) | 4,383 | 20,821 | 20,512 | 20,385 | +0.00083 [−0.00005, +0.00165] |
| [7 days](results/scores-replay-7.json) | 624 | 20,761 | 20,194 | 20,242 | −0.00359 [−0.00700, −0.00078] |
| [30 days](results/scores-replay-30.json) | 144 | 20,550 | 19,951 | 20,055 | −0.00205 [−0.00528, +0.00031] |

These 671,649,192 cell-issues reuse many of the same earthquakes across
horizons. The [decision](results/verdict.json) missed three of ten gates.
Daily gain fell short of +0.005, the daily lower bound was negative and the
weekly gain was negative. The monthly point estimate stayed above −0.005.

### The separate 2026 extension

Through 21 December, the [daily fit](results/scores-extension-1.json)
gained +0.00915 [+0.00300, +0.01539] over Soon on 1,971 events. Both
missed 129 events at 5% area. The gain survived removing the largest block
(+0.01085), but fell to +0.00409 [−0.00188, +0.00987] with simulated
delays. Matched ridge gained +0.01221 and boosting +0.01336. The new
fit trailed boosting by 0.00420 [−0.00795, −0.00073]. Its
[weekly](results/scores-extension-7.json) and [monthly](results/scores-extension-30.json)
gains were −0.00018 and −0.00053. The relatively strong daily result
does not reverse the earlier decision or isolate a Makoto advantage.

## Separating Makoto from its baseline

**Earlier Outlook.** Its daily gain over ETAS was +0.06838
[+0.05479, +0.08303]. That includes a linear tilt. The closer test of
Makoto's contribution compares the folded and linear fits on the same
inputs. The gain was +0.02118 [+0.01463, +0.02903], positive in 11 of
12 years and all four longitude sectors. Removing the busiest regional
quarter left +0.01817. The gain was larger during active sequences
(+0.05162) than quiet exposure (+0.00398). Both fits estimated final
coefficients on past records, with slightly different standardization
windows. This limits attribution to the bends alone. The historical
linear control exists only at 24 hours.

**New correction.** The pinned Makoto Learn search proposed affine
directions and rectified hinges from two deterministic training draws.
The count likelihood then re-estimated coefficients using all earlier
eligible exposure. Log multipliers were shrunk for limited history and
bounded at ±0.8 before the final strength adjustment. Only 6,111,277
of 571,508,136 daily cell-issues qualified, with 9,946 events. Elsewhere
the model returned Soon exactly. Completely isolated starts cannot benefit.

On identical history inputs, daily gains over Soon were +0.00152 for
ridge, +0.00101 for Makoto affine, +0.00083 for rectified Makoto and
+0.00073 for boosted trees. The locked fit trailed ridge by 0.00069
[−0.00127, −0.00009] and led boosting by 0.00010 [−0.00080, +0.00094].
Both lower bounds had to exceed zero to claim a Makoto advantage.
Seeds 731, 1731 and 2731 gave +0.00083, +0.00155 and +0.00064.
All three lost at both longer horizons.

The physical variant gained +0.001025 over Soon, versus +0.00075 with
shuffled tides and +0.00054 with the shifted clock. Its paired advantage
over history was +0.00019 [−0.00058, +0.00099]. Ridge with physical inputs
had the highest daily point estimate (+0.00165) among the 18 designs.
These are secondary comparisons without a correction for choosing the
best one. None reached the primary target. [All variants, ablations,
seeds and controls](results/summary.md) · [Fitted rules](results/rules)

![Gains and paired ranges for all eighteen corrections](results/forecast.svg)

## What the small daily gain bought

* **Counts.** The score moved from −149,865.48 to −149,848.19. Reducing
  total expected counts saved 127.45 nats in the penalty. Event log terms
  fell by 76.21 nats on 17,664 first arrivals and 33.95 on 3,157 repeats.
  These terms share the exposure penalty. A first arrival means the first
  event in an occupied cell-issue, including ongoing regional sequences.
* **Generalization.** Gains were positive in 8 of 12 years and 3 of 4
  longitude sectors. Omitting the busiest block (369 events) left +0.00082.
  The ten single omissions ranged from +0.00079 to +0.00092. Delaying and
  perturbing recent reports only in the correction erased its advantage
  (−0.00004). Real-time performance remains unknown.
* **Sequences.** The daily gain was +0.00159 on quiet exposure (13,302
  events), −0.00051 on active exposure (7,519) and −0.00029 on the deep
  slab footprint (5,726). The weekly loss was concentrated in active cells
  (−0.01109). Active requires an M5+ within 100 km in the prior 30 days.
  The deep footprint can overlap both groups.
* **Occurrence.** The daily Brier score fell from 30.279 to 30.269 per
  million cell-issues, a 0.033% improvement. Using the previous block's
  occupied-cell fraction to adjust for clustering improved on plain Poisson
  (30.312). Absolute band error per occupied cell was 0.07972 against
  Soon's 0.07924. Calibration at high odds remained poor. Among 459
  cell-issues with at least a 50% stated chance, the new fit averaged
  70.16% and 262 recorded an event (57.08%). At fixed 5% area each day
  it missed 1,505 events, one more than Soon.

## Inspect a learned direction

In the [2024 daily fit](results/rules/1/2024/history.json) the second
Makoto draw found a bend in seven-day activity minus mean recent magnitude
above four. For the two clipped standardized features, its activation was

    max(0, z_activity − z_size − 990 / 512) / √2

Makoto proposed integer output weight −75. The count likelihood instead
estimated −0.25871 on the normalized activation. With the other terms held
fixed, many small reports can reduce the rate relative to Soon. The
support factor, cap and half strength still apply. Earlier fits found
different directions. This example describes the computation, without
establishing a physical law.

## Three days in the replay

[Open both maps](replay/index.html). Select a comparison and a ranked day,
then move over either map or use the arrow keys. The sample includes
1 July every year. Examples use the maximum, median and minimum worldwide
daily gain among all 4,383 issues. The map centers on the cell with the
largest absolute contribution that day. Choosing examples by outcomes
makes them unsuitable for estimating typical accuracy.

| Outlook vs ETAS | Global gain, nats | Center | 24 h chance, ETAS → Outlook | Recorded there |
| --- | ---: | --- | ---: | ---: |
| 30 Jul 2025 | +74.599 | 51.47° N, 159.70° E | 32.57% → 62.51% | 24 |
| 10 Nov 2016 | +0.200 | 20.53° S, 178.50° W | 0.346% → 0.231% | 1 |
| 1 Sep 2016 | −13.764 | 37.41° S, 179.65° E | 0.480% → 0.168% | 5 |

Even on the best day, Outlook expected only 1.15 events in the central
cell. Linear Outlook gave a 36.82% chance there. The folded model's
intercept and linear terms added 9.21 log units, while Makoto hinges
subtracted 8.30, for a net +0.91 relative to ETAS. These terms were fitted
jointly. Deleting one from the formula differs from retraining without
bends. On the median day the central cell lost score despite the small
global gain. Switching to the new fit shows its own best, middle and worst
days, including 31 March 2022, when the central cell's chance fell from
57.27% to 49.12% and six events were recorded.

## Why the apparent tidal pattern did not transfer

The [interactive tidal study](tides/viewer.html) tracks 272 eligible Global
CMT centroids in eleven cells, including 45 at 2° N and 35 at 6° N along
127° E. It conditions on an earthquake and a possible receiver. Its timing
scores cannot be added to global count gains.

* **Two early events matter.** At 6° N the change in mean lunar M2 stress
  cosine between eras, comparing reinforcement with opposition to S2, was
  +0.714. Omitting 8 October 1993 gave +1.440. Omitting 20 April 1995 gave
  −0.012. A 10° buffer around the 90° boundary left +0.059. The unbuffered
  north–south contrast was +0.993 [−0.650, +2.409]. The local opposing
  vector rotated 14.09 minutes, with errors spanning −2.58 to +4.53 hours.
  Concentration accounted for most of the cosine change. [Circular estimates and exposure](tides/README.md)
* **Replication failed.** All seven selected late cases with a smaller
  neighbor, including five at the two sites, occurred in the negative
  M2 half-cycle. Only 13 of 27 counterparts elsewhere did. On 1,630
  previously inspected targets in buffered slab tests, the continuous
  interaction lost 0.0120 nats per target [−0.0190, −0.0056 by year].
  Calendar shifts and synthetic clocks gave search-adjusted tail fractions
  of 0.130 and 0.0165. Neither accounts for every earlier search.
  [Slab fits](tides/results/external.json) · [Selection and power](tides/results/selection.json)
* **Coverage changes the labels.** In 24 matched recording windows the
  same detector recovered two of five known M4 predecessors with modern
  sites and neither with either historical network. It triggered at none
  of 180 control times. Blinded M4.3 packet recovery fell from 88.8% to
  22.9% on recent recordings with the 1993 station mask. A test centered
  on known sources cannot establish catalog completeness. [Waveforms, errors and missing reports](detection/README.md)
* **The ocean data leave several mechanisms open.** Neither coastal gauge
  resolved a relative M2 timing change. No adequate early and late local
  pressure or altimetry pair was available. Spatial pressure changed
  modeled M2 stress by 0.33% RMS versus the matched disk mean, below the
  0.85% change with a finer rock mesh. A pore-pressure scenario moved
  the pooled cosine contrast from +0.0630 to −0.0485. Holding phase
  categories fixed gave +0.0674. One 9 November 2017 event switched
  category. No scenario had two resolved constituent rotations.
  [Ocean observations and 94 stress variants](ocean/README.md)

The station tests and reconstructed stresses use information available
after events. The forecast instead uses recent activity, past reporting
proxies and, in the physical variants, integrated equilibrium forcing
averaged over a lagged receiver population. These experiments leave open
whether a better measured process could help.

## What can be reproduced

* [Methods](METHODS.md) · [Original plan and digest](PLAN.sha256) ·
  [Historical inputs](PREPARE.md) · [Source credits](CREDITS.md).
  Reproduced the 18 earlier sampled estimates before fitting. On the
  daily 2014–25 sample Soon beat Next by +0.09506 using six controls per
  event and +0.08555 with sixty. The census gave +0.08522 with exact
  exposure and its own rolling level. The [archive audit](PARENTS.md)
  explains the different ETAS parent cutoffs. The full-grid Next version
  uses newer sequence routines. Its raw daily sampled difference was
  −0.00000123 nats per event. [All residuals](results/reconciliation.json)
* [Runtime measurement](results/benchmark.json). A fresh 2024 daily
  correction fit on 10,881,234 cached eligible rows took 15.78 seconds
  on ARM macOS and reproduced the 2,473-byte rule exactly. Scoring
  1,024,052 eligible rows took 0.157 seconds, about 0.22 ms per issue.
  Peak memory was 2.10 GiB. These timings exclude baseline and feature
  construction and reflect a shared machine.
* [Future deletion](results/future-check.json) left counts and chances
  unchanged across 160,326 predictions on one issue at fixed baseline.
  A [clean replay](results/recheck.json) from the archived grids and rules
  reproduced all 126 feature tables and ledgers and 25 reports byte for
  byte. Across the three horizons from 2000 through 21 December 2026,
  the scorer evaluated 1,509,548,184 cell-issues including warmup.
  An [independent implementation](results/independent.json) checked the
  selected fit and both matched controls on all 14,574,435 eligible rows.
  The largest difference in any issue's score change was below
  3.12 × 10⁻¹¹ nats. Full upstream reconstruction needs the recorded
  local archives. A second build from live source downloads was not attempted.

## What could change the verdict

A future comparison would need a genuine as-of feed, independently
deposited forecasts, a worthwhile stable daily gain, adequate calibration,
no weekly loss and a clear advantage over both matched learners.
The [prospective proposal](PROSPECTIVE.md) suggests 2029–32 only if
those dates are unseen and unreserved. It awaits owner approval. No
forecast, data reservation or registration follows from this study.
