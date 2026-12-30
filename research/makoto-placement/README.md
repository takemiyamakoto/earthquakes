# Where the count goes

**Keep the current forecast.** In 2014–25 the new placement model
beat Soon on global count score in all six comparisons. The existing
sequence forecast and the matched placement ridge were ahead of it
in all six. The strongest result for the new method was a weekly
gain in partial 2026. It did not generalize across the earlier years
or translate into wider capture. No duration passed the locked tests.

[Open the offline replay](index.html) · [Full score tables](results/summary.md) ·
[Coordinate query](query/README.md) · [Reproduce](RUN.md) · [Journal](JOURNAL.md)

This is an exploratory analysis of global M5+ earthquake reports.
All years have been examined before. Catalog locations, computed
allocation groups and possible physical mechanisms are different
things. The study establishes no individual earthquake time, local
hazard or unique fault geometry. No published forecast changed.

## Try the comparison

1. Open [index.html](index.html) locally. Compare the same centers
   on both maps. Each orange disk represents expected count for
   the next seven days. Change the selected center to see its
   estimated probability of at least one report and the extra
   contribution beyond ridge after normalization.
2. Start with the middle week, then use the gain and loss buttons.
   The [display rule](DISPLAY.md) ranks **all** 50 weeks by their
   worldwide score change. Within each week the default map shows
   the group with the largest total absolute redistribution regardless
   of outcomes. The initial selection has the largest absolute change in the group.
   The featured group need not explain the worldwide difference.
3. Choose Tokyo or any of the 24 fixed cities. Check the box to show
   observations. Compare a circle counting actual epicenters with
   the cells centered in it. Across 1,200 city-weeks those two rules
   count 38 and 34 incidences. The city selection illustrates cases.
   Only the global census determines the verdict.
4. Change the area budget and compare events with occupied cells.
   Then switch period and duration in the score section. Exact
   ranks include empty cells. An event repeated ten times in a
   weekly cell contributes ten reports but one occupied cell.

The [command line tool](query/README.md) also takes arbitrary
coordinates on all three schedules with the original repository
caches. The browser replay is self-contained.

## Count score

Gains over Soon in nats per M5+ report. The final column compares
placement with sequence. Higher is better. Values are rounded
independently. Each scenario scores every one of 130,392 cells per
issue, including cells where nothing occurred. An issue starts at
00 UTC. Complete 1-, 7- and 30-day windows restart every even
January. The latest permissible end is 22 December 2026 at 00 UTC.
This leaves 355 daily, 50 weekly and 11 monthly issues in 2026.

| Period | Reports | Days | M5+ | Sequence | Ridge | CART | Placement | Δ vs sequence |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2014–25 | Revised | 1 | 20,821 | +0.009056 | +0.008790 | +0.008089 | +0.007821 | -0.001235 |
| 2014–25 | Revised | 7 | 20,761 | +0.008453 | +0.008772 | +0.008189 | +0.008266 | -0.000186 |
| 2014–25 | Revised | 30 | 20,550 | +0.008096 | +0.007574 | +0.007124 | +0.006992 | -0.001105 |
| 2014–25 | Delayed | 1 | 20,821 | +0.009084 | +0.009019 | +0.008439 | +0.008375 | -0.000708 |
| 2014–25 | Delayed | 7 | 20,761 | +0.010129 | +0.010661 | +0.009978 | +0.010023 | -0.000105 |
| 2014–25 | Delayed | 30 | 20,550 | +0.007411 | +0.006859 | +0.006380 | +0.006376 | -0.001035 |
| 2026 | Revised | 1 | 1,971 | +0.015444 | +0.015289 | +0.015272 | +0.015297 | -0.000147 |
| 2026 | Revised | 7 | 1,949 | +0.007374 | +0.008988 | +0.008385 | +0.009039 | +0.001665 |
| 2026 | Revised | 30 | 1,839 | +0.005503 | +0.004589 | +0.003199 | +0.004595 | -0.000908 |
| 2026 | Delayed | 1 | 1,971 | +0.019396 | +0.019895 | +0.019625 | +0.019784 | +0.000388 |
| 2026 | Delayed | 7 | 1,949 | +0.007794 | +0.008847 | +0.009445 | +0.009121 | +0.001327 |
| 2026 | Delayed | 30 | 1,839 | +0.005070 | +0.004283 | +0.003580 | +0.004378 | -0.000691 |

Ridge and CART in this table redistribute the **same** sequence
means with the same groups and inputs as placement. All three
inherit earlier Makoto terms. [The ledger](results/summary.md)
also compares earlier ridge and CART (`prior`), two-part models
(`old`), activity (`halfMakoto`), regional and direct (`adaptive`)
and the controls from the [sequence study](../makoto-local/sequence/README.md).
The strongest earlier 2014–25 point estimates among these were
sequence ridge on revised daily reports, activity Makoto on delayed
daily reports, sequence Makoto for both weekly comparisons and
regional Makoto for both monthly comparisons. Picking a different
winner in each column after inspection would give an optimistic
estimate of a combined forecast.

**The evidence for Makoto is strongest one step earlier.** In
2014–25, at seven days, learning from forecast history beat the
corresponding sequence ridge and CART by +0.001570 and +0.001578
with revised reports, +0.001821 and +0.001413 under delays.
[Both paired ranges](../makoto-local/sequence/README.md) were
positive for each of those comparisons. Adding geographic placement
then trailed placement ridge by 0.000505 and 0.000638 respectively.
The new model's total gain over Soon cannot be credited to its
additional nonlinear terms.

The [predeclared rule](PLAN.md) required a gain of 0.002 over
sequence and positive paired lower bounds against six controls,
plus consistency, calibration and capture checks. All six main
region-quarter ranges for placement versus sequence include zero,
as do the exhaustive two-year ranges. The revised weekly estimate
was −0.000186 with intervals [−0.001542, +0.001025] and
[−0.001507, +0.001204]. Placement won six of twelve weekly issue
years in each reporting mode. Daily placement trailed ridge even
at the upper end of the region-quarter ranges. There is no basis
for treating these exploratory intervals as confirmation.

## Why the results differ

**Count accuracy and capture answer different questions.** In the
earlier weekly comparison, 94.7% of the revised 2026 count gain
over activity came from cells inside both 5% selections. Of 326,000
slots only 452 were exchanged, with zero recorded events gained or
lost. Of the 24 extra events over Soon, 18 came from two cells on
8 October that activity had already selected. See the [rank and
cutoff audit](threshold/README.md).

**The new method put extra weight in active areas.** In the 2014–25 weekly replay
with revised reports it shifted 38.69 expected events toward centers
with at least one prior M5+ within 100 km in the previous 30 days.
In the weekly score those 6,170 recorded events gained 0.002289 per
event over sequence. The 14,591 events in the quiet complement lost
0.001233. Ridge did better in both. The deep Slab2 evaluation
footprint gained 0.000850 across 5,713 reports at seven days but
lost 0.000638 at 30 days. These are descriptive partitions of the
same observations, including the change in exposure penalty.
The [subsets](results/profiles.json) use revised historical
coordinates for evaluation alone, even in the delayed replay.

**First events were expensive.** Revised weekly placement lost
11.18 total nats in the first log term per occupied cell and gained
7.31 in repeat terms. Total expected count is fixed. Revised 30-day
placement lost 20.54 and 2.16 respectively. A first log term by
itself is not a binary score. The fixed probability conversion
improved weekly Brier loss by 0.0179 and 0.0204 per million cell
forecasts in the two main scenarios but predicted only 15,382 and
15,316 occupied cell-weeks against 16,357. Both weekly binary log
score gain intervals include zero. The calibrated bands, raw scores
and misses at all three budgets appear in the [tables](results/summary.md).

**Partial 2026 was different.** The revised weekly point gain over
sequence was +0.001665 [+0.000318, +0.003165] with a paired
region-quarter interval. Matched ridge gained about 97% as much.
The extra +0.000051 for the nonlinear correction has range
[−0.000193, +0.000371]. In the delayed replay placement gained
+0.001327 over sequence and lost 0.000324 to matched CART.
At 1,304 cells per week placement captured 1,210 of 1,949 revised
events against 1,213 for sequence and 1,227 for Soon. At 6,520
cells it lost two to sequence. The single partial year provides no
between-block replication.

## What did Makoto learn?

[The implementation](SETTINGS.md) assigns each eligible center to
one M4+ report from the past week. The report has to be within
150 km and win a fixed distance, age and magnitude comparison.
The model learns relative weights among its centers, conditional
on the total number of reports. It preserves that group's entire
sequence mean. Unsupported centers retain their old estimates.
Every group and center is scored. The objective gives zero gradient
to groups with no reports and to one-center groups. The probability
calculation reuses the earlier two-part survival per expected count.

A concrete [2026 rule](results/fits/2026.json) is the first ReLU of
the first input group. On the transformed and rounded inputs it
returns `max(0, size + radius + 1.876953125)`. The
[Rust search](search/src/main.rs) proposed that direction and
threshold. The downstream conditional fit gave its activation a
coefficient of −0.0061026665. Other terms, the affine projection,
clipping and group normalization also affect the final estimate.
The 2026 model used 636,315 informative cell exposures in 47,911
groups from 2012–25. Both reporting assumptions and all durations
share a fit. These are dependent records.

Removing the M3 input and its associated rule groups improved the
point score in all six main comparisons. Removing signed alignment
helped at one and seven days and hurt at 30. The quarter-turn
placebo weakened the monthly result but sometimes improved the
weekly score. These observations cannot identify a fault axis or
establish a mechanism. No ablation replaces the chosen candidate.

### Why the 2026 fit often reproduced ridge

Conditional likelihood identifies relative log weights, so adding a
constant to a group's log weights cancels on normalization. Absolute
clipping before normalization breaks that invariance. In 2026 a
large shared negative offset pushed many different values to the
same floor. In the informative weekly population, the mean raw
nonlinear term was −0.838. The group of four inputs comprising
magnitude, age, same-cell status and distance scale contributed
−1.187 before combining all terms. The previous fit's corresponding
contribution was −0.274 on its own block. These [averages](results/offsets.json)
combine changes in data and fitted rules.

Of the 1,320 multi-center weekly groups with reports across both
2026 scenarios, 1,135 ended with ridge's estimates to within 10⁻¹²
throughout the group. In 2014–25 only 12 of 13,995 did.
A [post hoc sensitivity check](CLIPPING.md) subtracted the
sequence-weighted mean nonlinear term before clipping. This
eliminated the exact ties. The pooled weekly gain over sequence
fell from +0.001496 to +0.001073 in 2026 and from −0.000146 to
−0.000167 in 2014–25. Restoring variation alone did not improve
weekly accuracy. See [all durations and blocks](results/clipping.json).
This diagnostic has no role in selection or deployment.

## Checks and limits

- The [independent audit](verification/README.md) reproduced all
  selected sets, captures, probability bands and group allocations
  on both opening dates. The maximum difference over 10,952,928
  means was below 10⁻¹⁵.
- The [weekly probability experiment](chance/README.md) gained
  33 and 45 occupied hits at 652 places per week versus two-part
  Makoto. A fixed combination already gained 31 and 38. The new
  nonlinear terms worsened Brier relative to matched ridge and
  the combined forecast failed the separate acceptance rule.
- The delayed scenario simulates changes to additional reports
  with a fixed upstream Soon forecast. Both scenarios rely on
  revised catalogs and historical coverage is incomplete. The
  placement calculation rounds some provisional magnitude ties
  differently from the upstream Rust code. The [clock audit](clock/README.md)
  aligned these signs at inference. It moved the main gains by
  at most 0.00002238 per event, with no reversals. The effect of
  training under another clock is unknown.
- No future test has been registered. The [proposal](PROSPECTIVE.md)
  requires owner review, genuinely unseen data and actual report
  vintages. The full [decision record](results/verdict.json)
  preserves every acceptance check.
