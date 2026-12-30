# Earlier forecasts on the same events

**Soon already improved on Next by 0.063596 nats per event at seven
days and 0.060321 at 30 days in 2014–25.** Subsequent weekly gains were
much smaller. At 30 days, the earlier ridge and CART improved worldwide
totals but lost ground on spatial placement. This census compares
published historical forecasts. It selects no model for the new study.

[Plan](PLAN.md) · [All archived comparisons](references.json) · [Matched
development subset](development-2008.json) · [Fixed-area results](area.json)
· [Methods and commands](METHODS.md)

## Count gains over Soon

Positive numbers favor the named method. Scores include all empty
cells. All entries use reported M5+ events and the identical full-grid
census at each horizon. Revised inputs in 2014–25 give the following
changes in nats per event.

| Archived forecast | 1 day | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Steady | −1.009691 | −0.532824 | −0.312584 |
| ETAS | −0.234285 | −0.145587 | −0.108083 |
| Linear Outlook | −0.187089 | unavailable | unavailable |
| Folded Outlook | −0.165906 | −0.113123 | −0.072999 |
| Next | −0.085219 | −0.063596 | −0.060321 |
| Soon | 0 | 0 | 0 |
| Original Makoto history model | +0.000830 | −0.003587 | −0.002053 |
| Residual Makoto Deep | +0.007231 | +0.000951 | −0.001246 |
| Third study ridge | +0.007354 | +0.001972 | +0.000461 |
| Third study CART | +0.007072 | +0.000945 | +0.000666 |
| Third study Makoto mix | +0.007639 | +0.001189 | −0.000068 |
| Separate Makoto transfer | +0.007889 | unavailable | unavailable |
| Events | 20,821 | 20,761 | 20,550 |
| Complete issues | 4,383 | 624 | 144 |

The partial 2026 extension has only 355 daily issues through December
21, 50 weekly issues through December 16 and 11 thirty-day issues
through November 26. Count gains below compare against Soon within each
column. The largest point gain in each historical set is a descriptive
target. The supplementary column also allows inspection of every saved
diagnostic variant. Comparing across many choices can inflate maxima.

| Period | Days | Reports | Best reference | Best including extra variants |
| --- | ---: | --- | --- | --- |
| 2014–25 | 1 | Revised | Transfer +0.007889 | Transfer with old chains only +0.007892 |
| 2014–25 | 1 | Delayed | Transfer +0.007519 | Transfer with old chains only +0.007541 |
| 2014–25 | 7 | Revised | Ridge +0.001972 | Same |
| 2014–25 | 7 | Delayed | Ridge +0.003876 | Same |
| 2014–25 | 30 | Revised | CART +0.000666 | Residual Geometry B, local +0.002105 |
| 2014–25 | 30 | Delayed | Soon 0 | Same |
| 2026 | 1 | Revised | Mix +0.018192 | ReLU pairs +0.018254 |
| 2026 | 1 | Delayed | Mix +0.020447 | Same |
| 2026 | 7 | Revised | Soon 0 | Residual Deep, background only +0.001706 |
| 2026 | 7 | Delayed | Soon 0 | Geometry pairs +0.000616 |
| 2026 | 30 | Revised | Ridge +0.004368 | Same |
| 2026 | 30 | Delayed | Ridge +0.002667 | Same |

The extra 30-day Geometry result preserves each region's recent
expected count and changes its allocation. Its paired region-quarter
95% range against Soon was −0.001993 to +0.006865. In 2026 the estimate
reversed to −0.002761. The delayed setting perturbs recent inputs only
for the added corrections. All earlier forecasts and outcomes retain
revised historical data in both scenarios.

## Where the longer forecasts failed

The first two numeric columns separate a score change into the gain on
worldwide counts at each issue and the gain on allocating them across
the grid. The next two split the same gain by the model's routing.
Each pair sums to the total apart from rounding. Units are nats per
event across all cells.

| Third study ridge | Worldwide | Placement | Fixed | Dynamic | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2014–25, 1 day revised | +0.000087 | +0.007267 | +0.001469 | +0.005885 | +0.007354 |
| 2014–25, 7 days revised | +0.000177 | +0.001795 | +0.002169 | −0.000197 | +0.001972 |
| 2014–25, 7 days delayed | +0.000505 | +0.003371 | +0.002272 | +0.001604 | +0.003876 |
| 2014–25, 30 days revised | +0.000831 | −0.000370 | +0.000527 | −0.000067 | +0.000461 |
| 2014–25, 30 days delayed | +0.000831 | −0.001995 | +0.001002 | −0.002167 | −0.001165 |
| 2026, 7 days revised | −0.001249 | +0.000981 | +0.002314 | −0.002581 | −0.000268 |
| 2026, 30 days revised | +0.000621 | +0.003747 | +0.000170 | +0.004198 | +0.004368 |

- Revised weekly ridge gained **40.95 total nats** in 2014–25.
  The log-rate terms were +3.32 on first events and +92.27 on repeats.
  Increased expected counts cost 54.65. Omitting the ten busiest
  region-quarters reduced the gain to +0.000133 per event. Its paired
  region-quarter range ran from −0.000823 to +0.005203 on all issues.
  With delayed reports it gained +0.003876 [0.001284, 0.006617].
  In 2026 both weekly comparisons favored Soon.
- At 30 days, revised CART improved worldwide counts in all six
  two-year blocks and placement in two. Its gain fell to −0.000955
  after dropping ten busy region-quarters. With delays, every main
  correction lost to Soon. In 2026 there were just 1,839 events and
  several signs changed. These are sensitivity checks on reused years.

## Calibration and fixed area

The mix's calibrated weekly Brier loss × 10⁶ was 196.0377 in 2014–25
with revised reports, against Soon's 196.0887 and 196.2919 on the same
mix counts under the original conversion. At 30 days these losses
were 768.1616, 767.7855 and 767.8202. The calibration step hurt the
monthly comparison on this measure. Its absolute band error also rose
from 0.0361 to 0.0493 on those counts.

[Reconstructing rankings](CAPTURE.md) shows how the answers differ at
fixed coverage. Each issue keeps exactly 6,520 cells. The values below
count individual M5+ events **missed** by that forecast.

| Period | Days | Reports | Soon | Residual Deep | Ridge | CART | Mix |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 2014–25 | 7 | Revised | 1,668 | 1,650 | 1,662 | 1,661 | 1,666 |
| 2014–25 | 7 | Delayed | 1,668 | 1,650 | 1,658 | 1,659 | 1,662 |
| 2014–25 | 30 | Revised | 1,738 | 1,732 | 1,736 | 1,727 | 1,734 |
| 2014–25 | 30 | Delayed | 1,738 | 1,728 | 1,734 | 1,732 | 1,736 |
| 2026 | 7 | Revised | 155 | 145 | 145 | 151 | 146 |
| 2026 | 7 | Delayed | 155 | 145 | 145 | 151 | 145 |
| 2026 | 30 | Revised | 143 | 142 | 141 | 144 | 145 |
| 2026 | 30 | Delayed | 143 | 142 | 141 | 144 | 145 |

Against Soon, revised weekly mix in 2014–25 recovered 60 events and
lost 58. Counting occupied cells once, it missed 1,429 versus Soon's
1,420. The extra hits were sensitive to repeats.

A separate division of the **count score** uses the same top 5% of
cells from Soon for every method. The mix gained outside this set in
all eight longer-horizon comparisons. Within it, delayed monthly mix
lost 0.002701 nats per event in 2014–25 while the rest gained 0.000556.
Revised weekly mix in 2026 lost 0.003049 inside and gained 0.001935
outside. These post hoc patterns motivate testing where a model should
change rates. They cannot show that a rule chosen from those cells
will improve future forecasts.
