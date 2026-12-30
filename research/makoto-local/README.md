# Makoto Local

[Open the offline atlas](index.html) · [Reproduce the work](RUN.md) ·
[Journal](JOURNAL.md) · [Proposed future test](PROSPECTIVE.md)

**The strongest new result is a modest improvement in seven-day
counts.** Makoto Learn beat Soon and matched ridge and CART on
20,761 reported M5+ earthquakes in 2014–25. It kept all three leads
in 50 complete weeks of 2026. The main advantage over the previous
regional Makoto forecast remains uncertain. Daily and monthly
rankings changed across periods. None of the four new experiments
passed its complete acceptance rule. Keep the current forecast unchanged.

## Use the atlas

Open the single HTML file directly. It needs no server or network.
Tokyo is the starting example. Every place uses the same 150 km
radius. This is a research tool for reported earthquake occurrence.
These estimates cannot establish local shaking, safe conditions,
a particular fault or the time of a future earthquake.

The [compact atlas](index.html) supports any point in the snapshot
and 24 cities in the historical views. The optional **Makoto Worldwide**
file also accepts any pair of coordinates in **Weekly counts**.
It contains both reporting scenarios for all 50 complete weeks of
2026. The [large file is generated separately](RUN.md#worldwide-weekly-maps)
to keep the compact ZIP small.

* **Snapshot** accepts a city, coordinates or a point on the map.
  Switch between one, seven and 30 days. The 2026-12-30 00 UTC
  calculation uses a saved USGS feed ending 57 minutes 49 seconds
  earlier. It uses the public FirstWeek model with a historical Soon
  clustering factor. There are no outcome scores or automatic updates.
  The experimental smaller-report correction appears alongside it.
  Its historical transfer underperformed Soon, so it stays separate.
* **City replay** compares eight probability forecasts using the same
  24 locations and 416 historical issues across horizons in partial
  2026. Change report availability, move the date slider and reveal
  outcomes. Check how often forecasts in the same probability band
  came true across 8,192 worldwide locations in 2014–25. Overlapping
  locations make those frequencies dependent. They are not a personal
  probability interval. The [historical query tool](point/README.md)
  supports arbitrary coordinates and earlier years with the local archives.
* **Weekly counts** compares nine expected counts, with synchronized
  maps for Soon and sequence Makoto. Select an amber mark or use the
  cell menu to compare exact values. The initial highlight picks the
  largest absolute change in mean count. The displayed decomposition
  starts at activity Makoto. Select the gain, middle and loss examples
  to see the [ranking rule and all cases](weekly/README.md).
  The map uses grid centers. The city outcome uses epicenters.
  These disagree in 12 of 1,200 city-weeks at the boundary.
* **See evidence** gives all three horizons, periods and reporting
  conditions, with paired ranges. **Export data** saves the current
  selection as JSON. Outcomes stay hidden until revealed. A
  [standalone Python reader](snapshot.py) uses the same snapshot.

## What improved

The question in the [sequence study](sequence/README.md) is whether
the recent *path* of a forecast adds information. Two places with
similar activity today may differ in earlier daily rates, weekly counts
or the divergence between past counts and expectations. Makoto Learn
searches for nonlinear combinations of those features going back
84 days. The comparison holds the fifth study's activity Makoto
forecast fixed. Each learner already benefits from that earlier model.

The table gives gains against Soon in nats per reported M5+ event.
Higher is better. These are count scores, not percentage changes in
accuracy. Each row compares matched learners on identical inputs.

| Period | Reports | Days | Events | Activity | Ridge | CART | Sequence Makoto |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2014–25 | Revised | 1 | 20,821 | +0.009755 | +0.009820 | +0.009548 | +0.009056 |
| 2014–25 | Revised | 7 | 20,761 | +0.006628 | +0.006883 | +0.006875 | +0.008453 |
| 2014–25 | Revised | 30 | 20,550 | +0.007052 | +0.007337 | +0.008271 | +0.008096 |
| 2014–25 | Delayed | 1 | 20,821 | +0.009608 | +0.009429 | +0.009508 | +0.009084 |
| 2014–25 | Delayed | 7 | 20,761 | +0.007702 | +0.008308 | +0.008716 | +0.010129 |
| 2014–25 | Delayed | 30 | 20,550 | +0.006322 | +0.006375 | +0.006930 | +0.007411 |
| 2026 | Revised | 1 | 1,971 | +0.014089 | +0.015804 | +0.016540 | +0.015444 |
| 2026 | Revised | 7 | 1,949 | +0.004617 | +0.006010 | +0.006649 | +0.007374 |
| 2026 | Revised | 30 | 1,839 | +0.004941 | +0.002658 | +0.003192 | +0.005503 |
| 2026 | Delayed | 1 | 1,971 | +0.016605 | +0.018444 | +0.019810 | +0.019396 |
| 2026 | Delayed | 7 | 1,949 | +0.004421 | +0.006049 | +0.007183 | +0.007794 |
| 2026 | Delayed | 30 | 1,839 | +0.004130 | +0.002174 | +0.002717 | +0.005070 |

**Incremental value.** With revised weekly reports, Makoto added
+0.001570 over ridge and +0.001578 over CART. The 95% region-quarter
ranges were [+0.000492, +0.002753] and [+0.000970, +0.002182].
Resampling whole two-year windows also gave positive lower bounds,
as did both tests with simulated delays. Makoto led CART in 11 of
12 years in either scenario. The partial-2026 revised margins shrank
to +0.001364 and +0.000725. Both partial-year ranges include zero.
The whole-window ranges against Makoto refitted without history
include zero. Evidence for nonlinear fitting is stronger than evidence
that the new history itself is essential.

**Practical effect.** Over the 624 historical weeks the top 6,520
cells per issue missed 1,636 events, versus 1,668 for Soon. Activity
Makoto already missed just 1,637 with revised reports and 1,636 with
delays. Of 1,949 partial-2026 events, sequence Makoto missed 131 or
133 versus 155 for Soon and 131 or 132 for activity. Most of the new
gain reflects count changes within familiar areas. Revised 2026
weekly means summed to 1,939.85 versus 1,965.23 for Soon. See the
[coverage results](sequence/results/coverage.json).

**Concentration.** In a [supplementary analysis](STABILITY.md) the
weekly lead over Soon and both matched controls survived dropping any
single region, worldwide quarter or issue in each period. Main
intervals also stayed positive using three random seeds and separately
resampling regions and quarters. Against the earlier regional forecast,
dropping one of 412 regions could reverse the main revised lead from
+0.001421 to −0.000106. The delayed region-quarter lower bound against
that forecast even changes sign across seeds. Treat the advantage as
unresolved. This [diagnostic](results/stability.json) leaves fits
fixed and cannot establish transfer to untrained regions.

## Why the other ideas fell short

1. **Smaller earthquakes.** The [primary plan](PLAN.md) tested recent
   M3.00–3.99 reports on top of two-part Makoto. Only 852 of 20,821
   daily events lay in supported cells in the revised replay. The
   added ridge gained +0.000762. Makoto's nonlinear terms gave back
   0.000551. The net +0.000211 became −0.000178 under delays, far
   below the +0.005 materiality threshold. Revised partial 2026
   improved by +0.002202 but could not establish a stable result.
   Brier loss worsened at every horizon in the main period. The
   [full ledger](results/summary.md) includes 21 forecasts, the
   timing placebo, exposure-only control, transfer, score breakdowns,
   all bands, sectors, years and omissions. The separate
   [regional comparison](results/compare-regional.json) also favors
   the earlier regional model at seven and 30 days.
2. **Predicting at least one event directly.** The [binary model](occurrence/README.md)
   led 29 methods on both 30-day log and Brier scores in 2014–25.
   Its revised Brier advantage over the best earlier model was
   0.007182 per million cell forecasts. Whole-window ranges included
   zero. The Brier comparison with two-part Makoto reversed across
   the eleven complete monthly issues in 2026.
3. **A more useful geographic target.** The [circle model](neighborhood/README.md)
   improved on raw Poisson conversion. The previous two-part
   probability product was stronger worldwide at seven and 30 days
   on both measures in 2014–25. Local Makoto led partial 2026 Brier
   loss at all horizons but lost to CART on weekly and monthly binary
   log score. Distinguish estimating a count from asking whether any
   event will occur.

## Limits and record

All results are exploratory. The historical years have been inspected.
Issues are disjoint within each horizon, restart each even January
and use every cell, including zeros. The historical target ends before
December 22, 2026 UTC. Reporting scenarios and horizons share events.
ComCat revisions remain in the inputs. Simulated delays change the
corrections while the upstream Soon forecasts remain fixed. Ranges
are descriptive and unadjusted for multiple studies. No 2027 events
were acquired, examined or scored.

The [independent audit](audit/README.md) checked 1,134 model and
opening-issue pairs. The [methods](settings.md), [source ledger](sources.json),
[sequence fit](sequence/results/model-2026.json) and [decision](results/verdict.json)
are portable. The previous studies cover [physical signals](../showcase/README.md),
[residual forecasts](../residual/README.md), [reporting reliability](../reliability-next/README.md),
[two-part models](../makoto-horizons/README.md) and [activity and regional controls](../makoto-first/README.md).
The current work adds independent experiments and leaves those records,
the website and every frozen test unchanged.
