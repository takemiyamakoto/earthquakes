# Can one-day forecasts reveal where the week’s events will be?

**The contrast between today's daily and weekly forecasts helped
in all twelve replay years.** Removing that information and refitting
the same Makoto model cost 0.001940 nats per M5+ event with revised
reports and 0.001927 with simulated delays. The weekly improvement
also appeared in the partial 2026 extension. Monthly attribution was
uncertain and no model established reliable wins over all controls.

[All methods and paired ranges](results/summary.md) · [Fixed plan](PLAN.md)
· [Choice](results/choice.json) · [Decision](results/decision.json)
· [Detailed method and commands](METHODS.md) · [Journal](JOURNAL.md)

## What changed

For a week starting today, only **today’s** one-day forecast is
available. Compare it with the same morning’s expected weekly count
divided by seven. A sharp difference means Soon expects an uneven
time profile. Compare the same rates across the surrounding region.
Could this disagreement identify where an unusually large or small
share of regional activity belongs? The monthly model asks the same
question using thirty days.

Fit a single adjustment pooled over both horizons and two reporting
conditions. Combine these contrasts with information about longer-term
rates, prior activity, historical magnitude mix and past forecast
errors. The matched ridge, CART and Makoto methods see the same data.
Makoto Learn finds nonlinear responses on five pairs using rectified
units, connected Deep units and Geometry partitions. A fixed mix
combines these responses after estimating coefficients on past counts.

The [2004–13 comparison](results/dev.json) favored preserving every
regional count total. The worst gain across horizons and reporting
conditions was +0.001754 for regional conservation and +0.000787
for worldwide conservation.
The chosen rule redistributes expected events within 412 regions.
Every model therefore has **exactly Soon’s expected total** in each
region for each forecast. Differences are due entirely to placement.

## Global M5+ count gains

All entries use nats per recorded event over Soon. Positive favors
the named method. Each cell and issue contributes to the score,
including empty cells. The two columns within a period share events.

| Forecast | 2014–25 revised | Delayed | Partial 2026 revised | Delayed |
| --- | ---: | ---: | ---: | ---: |
| **Seven-day mix** | **+0.002116** | **+0.002125** | **+0.004122** | **+0.003800** |
| Seven-day ridge | +0.002040 | +0.002099 | +0.003783 | +0.003472 |
| Seven-day CART | +0.001249 | +0.001303 | +0.005702 | +0.005804 |
| Seven-day mix without daily inputs | +0.000175 | +0.000197 | +0.000637 | +0.000226 |
| Prior ridge, seven days | +0.001972 | +0.003876 | −0.000268 | −0.000559 |
| **Thirty-day mix** | **+0.000565** | **+0.000419** | **+0.002018** | **+0.002488** |
| Thirty-day ridge | +0.000716 | +0.000609 | +0.001642 | +0.002173 |
| Thirty-day CART | −0.000449 | −0.000448 | +0.001804 | +0.001918 |
| Thirty-day mix without daily inputs | +0.000325 | +0.000051 | +0.001644 | +0.002226 |
| Prior ridge, thirty days | +0.000461 | −0.001165 | +0.004368 | +0.002667 |

The [main replay](results/replay.json) scored 20,761 events at seven
days and 20,550 at thirty days. These observations overlap. Never
pool their denominators. The [extension](results/extension.json)
contains 1,949 and 1,839 events respectively, with each horizon
stopping at its last complete window through December 21.

### Was the gain reliable?

* On the weekly comparison, the mix beat Soon in seven of twelve
  years and four of six two-year windows under both assumptions.
  Paired region-quarter ranges were −0.000074 to +0.004675 revised
  and −0.000020 to +0.004705 delayed. Both include zero.
* The incremental gain over matched ridge was +0.000075 revised
  and +0.000026 delayed. Each range again spans zero. Against matched
  CART, gains were +0.000867 and +0.000822. Both region-quarter and
  whole-window lower bounds were just above zero. In 2026 CART
  reversed the ordering, leading by 0.001580 and 0.002004.
* The 2026 weekly mix beat Soon with region-quarter ranges
  [+0.001377, +0.006813] and [+0.001220, +0.006339]. It also beat
  [the earlier mix](../../reliability-next/README.md). The earlier
  delayed weekly ridge still led in 2014–25.
* At thirty days both pooled main gains fell below matched ridge.
  The revised gain was also below the earlier geometry-b-local
  result of +0.002105. Neither monthly comparison against Soon
  excluded zero. Both new controls trailed the monthly mix in
  2026 but the previous monthly ridge beat all three.

### Where did the weekly improvement come from?

Compare the chosen mix with the same design after removing the two
daily contrasts and retraining every remaining term. The weekly
difference was positive in every year and fitting period under each
reporting condition. Its 95% paired ranges were [+0.001036, +0.002959]
revised and [+0.001027, +0.002927] delayed across region-quarters.
Resampling whole two-year windows gave [+0.001392, +0.002704] and
[+0.001399, +0.002681]. The 2026 differences were +0.003485 and
+0.003574, again with geographic lower bounds above zero. At thirty
days the same ablation differences were small and uncertain.

The [post hoc control experiment](CONTROL.md) repeated the weekly
comparison for the already refitted reduced ridge and CART. The
reimplementation read no daily grids and reproduced all the archived
reduced Makoto region-quarter gains exactly.

| Weekly gain from adding daily contrasts | 2014–25 revised | Delayed | 2026 revised | Delayed |
| --- | ---: | ---: | ---: | ---: |
| Makoto mix | +0.001940 | +0.001927 | +0.003485 | +0.003574 |
| Matched ridge | +0.001392 | +0.001407 | +0.002921 | +0.003100 |
| Matched CART | +0.001350 | +0.001383 | +0.003410 | +0.003633 |

**Makoto benefited more from the new inputs but began from a weaker
baseline.** In the revised replay the reduced Makoto model scored
+0.000175 against Soon and reduced ridge scored +0.000648. Adding
daily contrasts benefited Makoto by 0.000548 more than ridge,
overcoming the initial deficit of 0.000473. That left just +0.000075
over the full ridge. With delays the extra increase was +0.000520.
Region-quarter ranges for the extra increase were [+0.000248,
+0.000885] and [+0.000222, +0.000853]. Both time ranges were also
positive. The two comparisons with CART also favored the increase
for Makoto. The [control results](results/control.json) retain these
contrasts and all intervals.

In 2026 all three models continued to benefit from adding the one-day
contrasts. The paired ranges for the *difference* between these
increases spanned zero. CART led the weekly comparison even before
the daily contrasts entered. These exploratory results cannot justify
replacing the forecast or dropping features with hindsight.

## A cell where the horizons disagree

On January 1, 2026, Soon expected 0.2195 events on the next day
in cell 116372, centered at 51.47° N, 159.70° E. It expected 0.3488
in the week and 1.5791 in thirty days. The daily rate was more than
four times the average daily rate implied by either longer forecast.

| Delayed inputs | Soon | Mix without daily inputs | Mix | Ridge | Recorded |
| --- | ---: | ---: | ---: | ---: | ---: |
| Seven days | 0.3488 | 0.3239 | 0.3719 | 0.3765 | 2 |
| Thirty days | 1.5791 | 1.4346 | 1.6528 | 1.6998 | 4 |

The [example rule](EXAMPLE.md) chose the largest absolute forecast
difference on the first issue before reading counts. Both horizons
selected the same location. The decay pair was the largest nonlinear
term in each. For the week, nonlinear terms reduced the log rate
relative to ridge by 0.03323 before regional normalization. Preserving
the expected regional total restored 0.02092. The final log-rate
difference was −0.01231. The mix thus raised this cell's share relative
to the reduced model but gave it less weight than ridge. The [trace](results/example.json)
shows both histories, cell and region totals, all five terms and the
effect of re-centering.

## Limits and checks

Both historical periods have been used in earlier studies. The
simulated delays change the added recent features, with upstream
historical forecasts held fixed. This study addresses count placement.
It makes no separate claim about calibrated chances or real-time
reporting quality. The two horizons reuse earthquakes. Neither the
models nor the single example establish a physical mechanism.

[Implementation checks](results/verification.json) matched all first
development block training moments exactly under two numerical paths.
The maximum single-issue or regional discrepancy was below 2.65 × 10⁻¹⁰
total nats. Eight tests passed. An independent exhaustive computation
reproduced 112 paired whole-window ranges. See [reproduction commands](METHODS.md),
[all results](results/summary.md) and [earlier reference census](../references/README.md).
