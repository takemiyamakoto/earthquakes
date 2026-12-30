# Where Makoto Learn improved earthquake forecasts

[Open the interactive replay](index.html) · [Full scores](results/summary.md) ·
[Reproduction](RUN.md) · [Journal](JOURNAL.md) · [Decision](results/verdict.json)

**The new model beat Soon on both weekly and 30-day counts in every
year from 2014 through 2025, under both reporting assumptions.** It
also beat both earlier and newly matched ridge and CART on average.
**No horizon cleared the full reliability test.** Weekly gains over
CART were uncertain. At 30 days the advantage over ridge reversed
in partial 2026. Keep the operational forecast unchanged.

These are exploratory historical results on years examined in earlier
work. The target is a count of reported M5+ events in a cell over
a fixed time window. No finding identifies a physical cause, estimates
hazard or establishes the time of a future earthquake.

## How large were the gains?

Each number is the change in count log score from Soon in nats per
recorded M5+ event. Higher is better. Matched controls use the new
model's targets, inputs, initial forecast and training periods. The
earlier controls retain their original design. The 2026 extension
includes only complete windows through December 21.

| Period | Reports | Days | Earlier ridge | Earlier CART | Matched ridge | Matched CART | Two-part Makoto |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2014–25 | Revised | 7 | +0.001972 | +0.000945 | +0.005424 | +0.005753 | **+0.006742** |
| 2014–25 | Delayed | 7 | +0.003876 | +0.003589 | +0.005982 | +0.006336 | **+0.007343** |
| 2014–25 | Revised | 30 | +0.000461 | +0.000666 | +0.005596 | +0.006193 | **+0.007707** |
| 2014–25 | Delayed | 30 | −0.001165 | −0.002551 | +0.005314 | +0.005908 | **+0.007423** |
| 2026 | Revised | 7 | −0.000268 | −0.000831 | +0.004491 | +0.001601 | **+0.004919** |
| 2026 | Delayed | 7 | −0.000559 | −0.001308 | +0.004397 | +0.001537 | **+0.004813** |
| 2026 | Revised | 30 | **+0.004368** | +0.003802 | +0.002034 | +0.000357 | +0.001007 |
| 2026 | Delayed | 30 | **+0.002667** | −0.000077 | +0.001750 | +0.000078 | +0.000743 |

The [reference census](references/README.md) includes the steady
model, ETAS, Outlook, Next, Soon and previous research variants.
The strongest earlier revised weekly result was ridge at +0.001972.
Even including earlier diagnostic alternatives, the best revised
monthly gain was +0.002105 for a locally normalized Geometry model.
These maxima are descriptive. All models are scored against the same
outcomes at a given horizon.

**Daily check.** On 20,821 events the selected model gained +0.009368
revised and +0.009459 delayed, ahead of the earlier daily transfer
model at +0.007889 and +0.007519. The revised increments over matched
ridge and CART were only +0.000552 and +0.000304, with ranges spanning
zero. In the 1,971-event extension, gains of +0.012375 and +0.015243
trailed the preceding mix at +0.018192 and +0.020447.

## Why did ridge capture 96%?

The ratio in the [previous study](../reliability-next/README.md)
was +0.007354 for daily ridge divided by +0.007639 for the daily
Makoto mix, or **96.27%** with revised reports and **96.26%** with
simulated delays. This ratio concerns improvements in score. Both
models received highly processed information. Ridge inherited Soon,
a comparison to Makoto-enhanced Outlook, nonlinear descriptions of
recent activity and historical spatial information.

- **Placement dominated.** Of ridge's revised gain, +0.007267 came
  from distributing expected events across cells within each day.
  Changes to worldwide totals supplied +0.000087. When Soon's rate
  exceeded twice folded Outlook's in the dynamic population, Soon
  expected 2,493.5 events, 2,046 were recorded and ridge reduced the
  expectation to 2,173.5.
- **Retraining reveals redundancy.** Removing dynamic forecast terms
  cost 0.003532, engineered sequence terms 0.002080 and spatial history
  0.001387 in separate refits. These effects overlap. Keeping only the
  two intercepts lost 0.000312 against Soon. Replacing folded Outlook
  with its independently fitted flat control retained **94.38%** of
  the earlier mix's gain. The folded input added +0.000144 over flat
  with a whole-window range of −0.000148 to +0.000468. Standardization
  also differed between those inputs. The archived flat grids cover
  only the daily comparison.
- **The previous nonlinear adjustment often moved too far.** Relative
  to daily ridge, the adjustment aligned with the remaining errors by
  +0.001250. The count score charged 0.000965 for changing rates,
  leaving +0.000285. At seven days alignment fell to +0.000647 and
  the cost rose to 0.001430. The previous dynamic correction struggled
  at a week and the previous monthly model lost ground on placement.

The [ridge study](ridge/README.md) reproduces all 42 original
coefficient vectors and separates retrained comparisons from
accounting for a fixed model's score.

## What the new model learns

A cell expecting one event could have a high chance of one isolated
event or a much smaller chance of a cluster. Learn separate
corrections to the probability of any event and the expected number
of additional events. The first event here means the first within a
cell and forecast interval. It has no geological classification.

The common starting forecast retains the old daily ridge correction,
shrinks its dynamic log adjustment to one quarter at seven days and
shrinks both adjustments to one quarter at 30 days. These choices
reflect earlier studies. Static histories end two days before each
refit. The new layer pools past forecast exposures across all three
horizons and both reporting scenarios, using 20 spatial features.
[Makoto Learn](shapes/src/main.rs) discovers oblique partitions and
rectified and Deep responses in eight groups of four features. We
remove the portion explained by the linear predictors and fit the
remaining responses jointly on all historical cell exposures. CART
uses the same groups with ordinary axis-aligned splits. The two
searches may yield different numbers of terms. See the [equations
and bounds](settings.md).

**A specific rule.** The [worked example](TRACE.md) uses the first
30 days of 2026 at 52.59° N, 161.03° E, the largest absolute difference
in revised expected count from matched ridge on that issue, selected
without outcomes. A Deep unit in the [extra-count fit](results/fits/2026-extra.json)
takes the positive part of steady log rate minus the older-to-modern
activity contrast plus 2.625. On standardized inputs 0.25 and −2.28125
it outputs 5.15625. Two subsequent units output 1.24609375 and 3.734375.
The [trace](results/trace.json) and the viewer show their weights.
The joint fit raises the expected count from ridge's 1.049 to 1.123,
with 0.0624 of that change coming from the extra-count component.
CART assigned 1.142 and three events were recorded. This single
illustration cannot establish a general advantage.

## What Makoto added beyond the new inputs

Paired 95% ranges below resample region-quarters in the revised
2014–25 replay. Differences use unrounded scores. The [ledger](results/summary.md)
also gives whole fitting-window and year ranges, delayed reports,
absolute scores and all rejected models.

| Days | Makoto minus Soon | Minus matched ridge | Minus matched CART |
| ---: | ---: | ---: | ---: |
| 7 | +0.006742 [0.003473, 0.010552] | +0.001317 [0.000113, 0.002564] | +0.000989 [−0.000103, 0.002142] |
| 30 | +0.007707 [0.003875, 0.012789] | +0.002111 [0.000838, 0.003528] | +0.001514 [0.000298, 0.002803] |

- The revised weekly and monthly starting forecasts gained +0.002715
  and +0.001269 over Soon. Ridge and CART also benefited from the
  new spatial information. The last two columns isolate the effect
  of changing learners within this design. Compared with directly
  learning just one count, the two-part Makoto fit gained +0.000703
  and +0.001370. Both paired ranges include zero.
- The [component analysis](explain/README.md) allocated 84% of the
  weekly and 81% of the monthly advantage over matched ridge to the
  extra-count adjustment. Changes in this component also affect empty
  cells. The allocation holds the fitted parameters fixed.
- Weekly gains beat the point comparisons in partial 2026 but remained
  uncertain against CART in both main reporting scenarios. Under
  delays, whole-window ranges also overlapped zero against both
  earlier controls. Removing the ten most favorable regions reversed
  the revised weekly gain over matched ridge to −0.000462.
- Monthly results passed the main comparisons in both scenarios.
  In 2026 the extra-count adjustment still helped by 0.90 total nats,
  while the occupancy adjustment lost 2.79, leaving a deficit of 1.89
  against matched ridge. Region 168 near 15.17° S, 164.54° E alone
  cost 3.92 nats. Dropping a single issue could reverse the ordering.
  The [time sensitivity](SENSITIVITY.md) also found that dropping
  any one of the twelve earlier years left both longer-horizon
  advantages over both matched controls positive.

## Probability and area

In the revised replay, Brier loss per million cell forecasts fell
from 196.0887 to 195.9524 at seven days and from 767.7855 to 767.4428
at 30 days against Soon. The [worldwide quarter resampling](results/sensitivity.json)
gave reductions of 0.1363 [0.0382, 0.2338] and 0.3426 [0.2014, 0.4872].
Both matched controls had slightly smaller Brier losses than Makoto
at both horizons. Monthly Makoto expected 19,791 events against
20,550 observed. Good count scores can coexist with underestimation.

Ranking the top 6,520 cells at each issue reduced missed events
relative to Soon from 1,668 to 1,645 weekly and 1,738 to 1,727
monthly. Matched monthly ridge missed only 1,716. The corresponding
Soon to Makoto changes in 2026 were 155 to 135 and 143 to 141.
[Keeping Soon unchanged in its top area](guard/README.md) helped
on development weeks but reduced the main revised gains to +0.001471
and +0.000858. It failed the comparison.

## A second approach using the daily forecast

The [independent cross-horizon experiment](scale/README.md) uses
today's daily forecast and the average day in today's longer forecast
to move expected counts within regions while preserving their totals.
Its own locked model gained +0.002116 weekly and +0.000565 monthly
over Soon with revised reports.

**A useful weekly input survived every replay year.** Adding the daily
contrasts and refitting Makoto gained +0.001940 [0.001036, 0.002959]
revised and +0.001927 delayed over the same method without them.
This contrast stayed positive in 2026. In a supplementary comparison
Makoto benefited by +0.000548 more than ridge from adding the inputs
with revised reports, but started lower. Its full weekly lead over
ridge was only +0.000075. Matched CART led in 2026. Monthly input
effects remained uncertain. The [maps](VIEW.md) show gains and losses
for this distinct model. Neither study replaces the other's choice.

## Design, limits and verification

The [hashed plan](PLAN.md) used 2004–07 for initial exposures and
[2008–13 for development](results/dev.json). Both candidates lost
on development weeks. The [locked choice](results/choice.json) used
the better worst gain across the four longer-horizon conditions,
−0.004530 against −0.005768. No later substitution was allowed.

The [2014–25 replay](results/replay.json) has 624 complete weekly
issues covering 20,761 events and 144 complete 30-day issues covering
20,550. The [2026 extension](results/extension.json) has 50 and 11
issues covering 1,949 and 1,839 events. Issues begin at midnight UTC
on nonoverlapping schedules reset each even January. Cross-horizon
events overlap. We sum `y log μ − μ` over all 130,392 cells per issue,
including empty cells. Count gain can be split exactly into changes
to worldwide totals and conditional placement. The intervals are
descriptive because of prior inspection, repeated experiments,
shared training history and limited independent blocks.

Simulated reporting delays apply only to the added correction.
They shift provisional latitude by ±10 km and magnitude by ±0.2 and
withhold smaller reports for a day and larger ones for an hour. The
inherited Soon forecast and revised historical catalogs remain fixed.
Actual issue-time data vintages could change these results.

The [independent audit](audit/README.md) caught 32 unintended input
columns before selection. We corrected the implementation and reran
development before viewing new comparative scores. The independent
decoder checked 660 full forecast grids, 198 pooled summaries and the
whole-window ranges. Withholding 227,197 later rows left new features,
fits and multipliers identical in the deletion test. An isolated
rebuild matched ten 2026 records byte for byte. The [future test](PROSPECTIVE.md)
is a proposal for genuinely unseen, unreserved data. Only results from
such a test could support a prospective claim.
