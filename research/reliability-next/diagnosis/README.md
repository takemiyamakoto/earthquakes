# Why CART edged past the earlier Makoto Deep model in 2026

**A small difference in spatial allocation was amplified by a burst of
earthquakes on 17 July.** In one grid cell all models expected fewer
than 0.003 M5+ events, and ten occurred. CART assigned slightly more
weight than Deep. That cell alone contributed **1.015 of CART's 1.321
total nats** over Deep. Removing it leaves a small CART lead with the
revised catalog. The record does not establish that CART can identify
such bursts in advance.

This [post hoc diagnosis](PLAN.md) concerns the [previous daily fits](../../residual/README.md).
A positive difference here favors **CART over Deep**. We use the same
global equal-area grid of 130,392 cells, including all cells with zero
events. The extension covers 355 daily issues from 1 January through
21 December 2026 UTC, with 1,971 M5+ events in 1,649 occupied cells
across 46,289,160 cell forecasts. No new parameters were fitted. The
two reporting scenarios share archived Soon forecasts and outcomes.

[Grouped contrasts and learned rules](comparison.json) ·
[All daily contrasts and local windows](daily.json) ·
[Occurrence scores](occupancy.json)

## Where the difference arose

Both methods start from the same full ridge correction to Soon.
They differ through two nonlinear proposals each, with their linear
overlap projected out. Use the [earlier count score](../../residual/METHODS.md).
For observed count y, CART expected count c and Deep expected count d,
the gain is y log(c/d) + d − c, summed across all cells.

| CART minus Deep | 2014–25 revised | 2026 revised | 2014–25 delayed | 2026 delayed |
| --- | ---: | ---: | ---: | ---: |
| Recently active, total nats | −2.409 | +1.393 | −6.000 | +1.092 |
| Outside, total nats | −12.122 | −0.072 | −12.492 | −0.340 |
| All cells, total nats | −14.531 | +1.321 | −18.492 | +0.753 |
| Nats per M5+ event | −0.000698 | +0.000670 | −0.000888 | +0.000382 |

For the revised 2026 reports the first-event log term favors CART by
2.971 nats and the repeat log term by 1.786 nats. The shared expected
count penalty costs CART 3.436 nats, of which 1.552 came from empty cells.
There is no separate penalty allocated to repeats. An alternative
decomposition uses the daily world totals C and D and recorded daily
count N. Summing N log(C/D) + D − C gives **−0.250 nats**. The remaining
**+1.571 nats** came from the distribution of those expected events
within each day. Under delayed reports, the same two components were
+0.356 and +0.397.

Most of the earlier Deep advantage came from cells outside recent
activity. In the partial year that advantage nearly vanished, and
the ordering reversed in the recent group. Its 997 events occurred in
cells with at least one local M4+ report within 100 km during the
preceding seven days. The [delay scenario](../../residual/TRIGGERS.md)
rebuilds this membership and the associated features. It leaves 929
events in that group. All 1,971 events still contribute globally.

## Which recent cells mattered?

Each row reports the full gain in the named subset in **total nats**.
The age rows and the rate rows form separate partitions and cannot be
added across partitions. The 2014–25 replay had 20,821 global events
over twelve years. Compare signs and context rather than the absolute
size of totals across periods of differing duration.

| Last local report or Soon count | 2026 revised events | 2026 revised | 2026 delayed | 2014–25 revised | 2014–25 delayed |
| --- | ---: | ---: | ---: | ---: | ---: |
| Less than 6 h | 325 | −0.631 | −0.019 | +1.385 | −1.942 |
| 6 to under 24 h | 159 | −0.394 | −0.375 | −4.437 | −4.145 |
| At least 24 h | 513 | +2.419 | +1.486 | +0.643 | +0.087 |
| Less than 0.001 | 126 | +0.164 | +0.142 | −2.224 | −1.144 |
| 0.001 to under 0.01 | 402 | +2.027 | +1.590 | +2.559 | +1.233 |
| 0.01 to under 0.1 | 222 | −0.268 | −0.026 | −5.159 | −4.537 |
| 0.1 to under 1 | 182 | −0.373 | −0.070 | +1.332 | +0.878 |
| At least 1 | 65 | −0.157 | −0.544 | +1.082 | −2.430 |

CART gained in cells whose last local report was at least a day old.
The two models assigned nearly identical totals there (446.36 for CART,
446.19 for Deep, 513 recorded). CART gained 1.303 nats over ridge in
these cells, while Deep lost 1.116. In the 0.001–0.01 daily count band,
CART gained 0.639 nats over ridge and Deep lost 1.388. The July example
belongs to **both** groups. It also belongs to the group where the
largest prior report was at least M5 and below M6. That group gained
1.383 nats in 2026 and lost 0.330 in the earlier replay. When the latest
week contained an M7+ nearby, CART lost 0.857 in 2026.

The direction of disagreement also reversed. Where CART raised ridge
while Deep lowered it, the 2026 gain was +1.615 nats from 175 events
versus −4.133 across 1,872 events in 2014–25. Neither switching to CART
in a particular regime nor assigning physical significance to a learned
split is warranted by these exploratory groups.

## Two traces with opposite effects

**17 July, 14.34° N, 93.19° W, cell 81186.** This cell saw the largest
single contribution to CART's lead. The most recent local report was
48.25 hours old. Two reports lay in the previous seven-day aperture,
with maximum M5.0. The fitted tree from partition A split on strong
alignment with the local activity axis and the concentration of the
spatial loading. Partition B followed greater local persistence, shorter
distance and greater deep fraction. Both adjustments raised the ridge
forecast. Deep responded in the opposite direction. In its first chain,
short distance and high local persistence shut off the first unit.
The weighted sum of activations was +0.0871 before subtracting +0.2241
of overlap with the linear fit. This left −0.1370. The second chain
contributed −0.0293. Neither the input geometry nor the split identifies
a fault or implies a measured triggering process.

| Date | Soon | Ridge | CART | Deep | Recorded | CART minus Deep, nats |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 17 July | 0.002729 | 0.002872 | 0.002987 | 0.002698 | 10 | +1.01455 |
| 2 April | 9.6071 | 9.0655 | 8.9223 | 8.4142 | 1 | −0.44952 |

For 17 July CART's +0.0337 and +0.0705 remainders were averaged, added
to the linear term and shrunk by 0.75. Deep used the same procedure.
The difference between their final log rates was 0.101484. The ten
events included M7.3 (USGS identifier us7000t1bu) followed by nine
other events. The nine repeat terms alone contributed +0.91336 nats.
The local expected count penalty cost CART 0.00029. The data in the
[traces](comparison.json) include each tested threshold, chain input,
activation and downstream count coefficient.

**2 April, 0.84° N, 126.28° E, cell 66380.** This was the recent
cell with the strongest contribution in favor of Deep. The revised input history
included an M7.4, and its latest report was about five minutes old. The first two units of Deep's
first chain were inactive. The third used the large share of six-hour
activity, with a negative fitted coefficient. Its two chains reduced
the rate more than either tree. Both models still substantially
overestimated the recorded count. The archived forecasts could not
have incorporated the later outcome.

## How stable was the lead?

CART scored higher on 175 of 355 days, 24 of 51 weeks and 6 of 12 months
including partial December. With delayed inputs those counts were 176,
26 and 6. Worldwide weeks start on 1 January, with the last five days
retained. With seed 3, 20,000 paired resamples gave these descriptive
ranges. The ratio is always summed gain divided by summed events.

| Nats per event | Revised | Delayed |
| --- | ---: | ---: |
| All issues | +0.000670 | +0.000382 |
| Paired 95% week range | −0.001194 to +0.002486 | −0.001473 to +0.002223 |
| Omit one week, minimum to maximum | +0.000208 to +0.001115 | −0.000096 to +0.000712 |
| Omit ten busiest days | +0.000496 | +0.000404 |
| Omit 17 July worldwide | +0.000175 | −0.000130 |

For a separate spatial sensitivity check, consider each of the 1,623
occupied cell-days followed by a complete seven-day window including
that day. Score all cell centers within 300 km of the anchor cell.
These windows overlap. They are outcome-selected proxies for local
activity and do not attempt to identify individual sequences.

| Window starting in 2026 | Center | Events | Revised nats | Delayed nats | Revised nats/event after omission | Delayed nats/event after omission |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Busiest, 14 August | 8.72° S, 121.14° E | 47 | −0.584 | −0.658 | +0.000990 | +0.000733 |
| Most favorable to CART, 14 July | 14.34° N, 92.61° W | 25 | +0.809 | +0.838 | +0.000263 | −0.000044 |
| Most favorable to Deep, 2 April | 0.84° N, 126.28° E | 26 | −0.767 | −0.667 | +0.001074 | +0.000730 |

The July window includes the influential 17 July cell. Other cells and
days in that local week offset some of its contribution. The busiest
local week actually favored Deep. A single partial year with such
clustered variation cannot establish a reliable CART advantage.

The apparent age and rate patterns also varied across earlier windows.
Among six earlier two-year blocks, CART won only two for age at least
24 hours and three for Soon rates from 0.001 to below 0.01 per day.
Under delayed inputs these counts were three and four. Both groups
favored Deep in 2024–25 under either assumption. Neither the size nor
the sign of the 2026 difference can safely be transferred to future years.

## Does the result survive counting occupancy once?

The [secondary check](OCCURRENCE.md) was specified **after** inspecting
the ten events in the July cell. Use the previous study's conversion
p = 1 − exp(−qμ), with q = 0.837483 from the preceding two years. Each
occupied cell contributes log p once. Empty cells contribute −qμ.
The table gives total log scores over the same 46,289,160 cell forecasts.
Higher log scores and lower Brier losses and band errors are better.

| Method | Count score | Occupancy score | Brier × 10⁶ | Band error |
| --- | ---: | ---: | ---: | ---: |
| Soon | −13703.591 | −12375.277 | 34.97265 | 0.13719 |
| Ridge | −13677.381 | −12353.927 | 34.88258 | 0.12721 |
| CART | −13675.868 | −12353.190 | 34.87813 | 0.13017 |
| Deep | −13677.189 | −12354.620 | 34.87910 | 0.12833 |
| Ridge delayed | −13692.923 | −12364.720 | 34.92470 | 0.12203 |
| CART delayed | −13691.803 | −12364.307 | 34.92245 | 0.12367 |
| Deep delayed | −13692.556 | −12364.975 | 34.92177 | 0.12201 |

The July cell contributed just 0.101 nats of CART's 1.429-nat
occupancy lead. Omission of this cell leaves **+1.328 nats** for
occupancy and **+0.306 nats** for counts. Its reports were already
over 48 hours old, so this cell had the same rates under both
assumptions. With delays, omission leaves **+0.567 nats** for occupancy
and **−0.262 nats** for counts. Repeat events explain much of the count
lead, but cannot fully explain the ranking on a different scoring rule.

The occupancy advantage per occupied cell was +0.000867 [−0.000454,
+0.002150] and +0.000405 [−0.000834, +0.001626] with delays. The
paired worldwide week ranges both span zero. The Brier ordering
reversed under delays and both Brier ranges also span zero. Both models
overstated their highest probabilities. With delayed reports, CART
assigned a mean 71.3% chance and Deep 71.0% in their respective ≥50%
bands. Both registered occupancy on only 20 of 49 forecasts (40.8%).
Band membership can differ. The [machine-readable results](occupancy.json)
include all ten bands, with the sum of absolute differences between
forecast and recorded occupancy by band divided by total occupied cells.
There are few high-probability forecasts in this single partial year.

## Reproduction and scope

Use the [earlier study's archives and environment](../../residual/RUN.md),
including NumPy 2.2.6 and zstd. Run from the repository root.

```sh
(cd research/reliability-next/diagnosis && shasum -a 256 -c PLAN.sha256 OCCURRENCE.sha256)
python3 -B research/residual/release.py
python3 -B research/residual/study.py check
python3 -B -m unittest discover -s research/reliability-next/diagnosis
python3 -B research/reliability-next/diagnosis/diagnose.py
python3 -B research/reliability-next/diagnosis/occurrence.py
```

Both scripts verify existing reports. Their initial invocations used
`--record` to create the JSON files once. Strict numerical equality
assumes the original environment. The first script uses two workers and
both limit numerical libraries to one thread. No new catalog downloads
or parameter changes are involved.

* [Grouped contrasts](diagnose.py) use the previous NumPy evaluator and
  cached historical rows. Labels are reconstructed from the three
  earlier ComCat tables. For the outside group, counts and baseline
  exposure can be aggregated per cell because the log multipliers are
  constant within a fit period. The script restores full exposure and
  subtracts the scenario-specific recent mask. It verifies 126 old
  total and component contrasts against the original seven fit periods,
  two scenarios, three learners and three populations. Group labels
  use inclusive lower bounds, and the directional pair lists CART first.
* [Full daily contrasts](world.py) independently decode each 2026 grid
  and check the exposure, event log contributions and total difference
  against that calculation. Calendar labels refer to issue midnight
  UTC. Local windows include the issue date and the following six days.
  The search uses all cell centers inside the stated radius, with
  earliest day and lowest cell index breaking ties. The largest
  magnitude in a window is an outcome, separate from any pre-issue
  magnitude.
* [Binary checks](occurrence.py) recalculate the same count difference,
  Brier and band errors and compare them with the released values when
  available. In the score arrays, the last field uses **negative** Brier
  loss to make a positive contrast favor CART throughout. Archived
  predictors are shared across checks. These sensitivity results use
  revised records and simulated perturbations, so they cannot establish
  the performance of a fully live forecasting system.
