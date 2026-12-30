# How ridge obtained 96% of the daily gain

[Results by horizon](tables.md) · [Methods and reproduction](METHODS.md) ·
[Plan](PLAN.md) · [Earlier study](../../reliability-next/README.md)

**Most of the daily improvement came from placing expected events
more accurately across cells.** Ridge could compare two already
sophisticated forecasts, learn a steady spatial adjustment and use
engineered descriptions of the recent sequence. Its inputs included
an earlier Makoto forecast. The 96% comparison measures the increment
from adding new Makoto rules after supplying all this information to
both models.

## What the percentage measures

In the 2014–25 replay with revised historical reports, matched ridge
improved the daily count log score over Soon by +0.007354 nats per M5+
event. The full Makoto mix reached +0.007639. Their ratio was **96.27%**.
With delayed reports it was **96.26%**, from +0.007128 and +0.007405.
The remaining gains of +0.000285 and +0.000277 came from the added
nonlinear rules. The [original uncertainty analysis](../../reliability-next/results/summary.md)
found intervals spanning zero for these small increments.

The ratio concerns a change in score. It says nothing about the
percentage of individual earthquakes anticipated, the proportion of
the Earth's behavior that is linear, or the share that a model trained
without any Makoto input could achieve. The corresponding ratios were
91.12% and 93.64% through December 21, 2026. A ratio becomes unstable
when the full forecast's gain approaches zero.

## Where the daily gain came from

The populations are mutually exclusive at issue time. Dynamic inputs
apply where there is an eligible recent report **or** Soon expects at
least 0.001 events per day. A fixed spatial multiplier applies elsewhere.
Both retain the full Soon offset. The main daily replay covered 20,821
events and 571,508,136 cell forecasts in each reporting scenario.

| Daily score decomposition, nats per event | Revised | Delayed |
| --- | ---: | ---: |
| Dynamic population | +0.005885 | +0.005619 |
| Fixed population | +0.001469 | +0.001509 |
| **Total ridge gain** | **+0.007354** | **+0.007128** |
| Worldwide daily totals | +0.000087 | −0.000063 |
| Within-day placement | +0.007267 | +0.007191 |

The last two rows give a second decomposition of the same total.
The dynamic population contained 12,928 events with revised reports
and 12,793 with delayed reports. Both rows were divided by **all**
20,821 events. Fixed spatial corrections improved the score in every
two-year window in both scenarios. The worldwide total term is a count
score for one daily total, distinct from the probability of occurrence.

The [additive calculation](attribution.json) turns on all linear terms
together, integrating the score derivative until each forecast reaches
its fitted value or hits its cap. Daily contributions in the dynamic
population, again normalized by all events, were as follows.

| Group | Revised | Delayed |
| --- | ---: | ---: |
| Forecast levels, contrasts, change and regional share | +0.004399 | +0.003132 |
| Direct summaries of recent reports | −0.000258 | +0.000252 |
| Engineered sequence features | +0.001434 | +0.001551 |
| Historical spatial information | +0.001514 | +0.001318 |
| Report availability and delay indicators | −0.000794 | −0.000189 |
| Intercept | −0.000410 | −0.000444 |

One input, log Soon divided by folded Outlook, received +0.004298 and
+0.003664 in that allocation. Its nominal log slope ranged from −0.100
to −0.089. Within the range where both predictors and output are
unclipped, doubling this ratio reduces the correction by about 6–7%
at fixed values of the other inputs. The model therefore leans back
toward Outlook when the two rates disagree. This is a local
description because other predictors also contain Soon.

The relative importance changes. That same term received +0.012676
and +0.011762 in partial 2026. The combined engineered sequence
contribution reversed to −0.001313 and −0.001903. Correlated features
can substitute for one another after refitting. An additive share
at fixed coefficients cannot establish what removing a feature costs.

## Why the horizon matters

| Period | Days | Reports | Dynamic | Fixed | Ridge | Earlier mix |
| --- | ---: | --- | ---: | ---: | ---: | ---: |
| 2014–25 | 7 | Revised | −0.000197 | +0.002169 | +0.001972 | +0.001189 |
| 2014–25 | 7 | Delayed | +0.001604 | +0.002272 | +0.003876 | +0.003342 |
| 2026 | 7 | Revised | −0.002581 | +0.002314 | −0.000268 | −0.001114 |
| 2026 | 7 | Delayed | −0.002680 | +0.002121 | −0.000559 | −0.000554 |
| 2014–25 | 30 | Revised | −0.000067 | +0.000527 | +0.000461 | −0.000068 |
| 2014–25 | 30 | Delayed | −0.002167 | +0.001002 | −0.001165 | −0.002145 |
| 2026 | 30 | Revised | +0.004198 | +0.000170 | +0.004368 | +0.001470 |
| 2026 | 30 | Delayed | +0.002370 | +0.000297 | +0.002667 | −0.000051 |

At seven days the fixed spatial part helped in all six earlier
two-year windows in both scenarios. Dynamic corrections helped in
only two with revised reports and four under delays. They more than
offset the fixed gain in the partial 2026 replay. The seven-day
2014–25 gains used 20,761 events. The extension used 1,949.

At 30 days the worldwide total term improved by about +0.000831 nats
per event in each scenario, while placement gave back 0.000370 with
revised reports and 0.001995 with delays. This comparison used 20,550
events. Placement recovered in 2026 on 1,839 events. The earlier
nonlinear mix trailed the full ridge on every 30-day comparison.
Short-lived report summaries and the steady spatial correction have
different behavior as the forecast window lengthens.

## Removing information and fitting again

These comparisons retrain all retained slopes on earlier blocks.
Population routing, the inherited Soon forecast and the issue-time
reporting flags stay in place. Positive differences favor the complete
ridge over the indicated reduced fit. Each row is a **separate**
comparison. Brackets give 95% whole-window resampling ranges from
all 46,656 ordered draws of six two-year windows. The years share
training history, so the ranges are descriptive.

| Removed input group, 2014–25 daily | Revised | Delayed |
| --- | ---: | ---: |
| Dynamic forecast terms | +0.003532 [0.002655, 0.004913] | +0.003232 [0.001428, 0.005510] |
| Only the ratio to folded Outlook | +0.001112 [0.000448, 0.001779] | +0.000951 [0.000230, 0.001640] |
| All direct and engineered sequence terms | +0.002110 [0.000871, 0.003346] | +0.001885 [0.001000, 0.003056] |
| Only engineered sequence terms | +0.002080 [0.001336, 0.002895] | +0.001986 [0.001444, 0.002883] |
| Historical spatial features, both populations | +0.001387 [0.000160, 0.002637] | +0.001501 [0.000275, 0.002754] |
| Only earlier fixed-population forecast errors | +0.000413 [−0.000163, 0.000963] | +0.000445 [−0.000143, 0.001024] |

Keeping only an intercept in each population **lost** 0.000312 nats
per event against Soon with revised reports and 0.000334 with delays.
A common adjustment for each population failed to explain the gain.
In contrast, removing the engineered sequence summaries alone cost
accuracy in all six windows under both assumptions. Those summaries
include a magnitude-dependent spatial kernel, relative concentration,
timing, depth, alignment and persistence.

This also explains why a ranking of individual coefficients would be
misleading. The ratio relative to folded Outlook received +0.004298 in
the revised path decomposition, but removing it cost only +0.001112
after refitting. The remaining columns recovered much of the score.
The difference between an allocation and a conditional effect is
especially visible at seven days. There, dropping historical spatial
features cost 0.002076 revised and 0.002261 delayed, with losses in
all six blocks. For 30 days, almost every removal range crossed zero.
See the [full reduced comparisons](refits.json) for every result.

The seven-day result illustrates a failure to transfer over time.
Spatial history helped again in 2026, by +0.002194 revised and
+0.001751 delayed. Removing both direct and engineered sequence inputs
increased the seven-day score by +0.002515 and +0.002782 respectively
in that partial year. The same removal had cost +0.000748 and +0.002330
in 2014–25. At 30 days, where placement shifted from a loss to a gain,
the effect of spatial history on refitting went from positive in both
main-period comparisons to slightly negative in the extension.
These are descriptive comparisons of previously inspected years.

## Does the correction inherit a Makoto advantage?

The [archived daily grids](../../showcase/METHODS.md) let us replace
folded Outlook with an independently fitted surface without Makoto's
bends, called flat Outlook. The [new diagnostic](FLAT.md) changed only
the contrast input, re-estimated its scale on earlier data, then refitted
all dynamic coefficients. The original channel reproduced every one of
32,305,645 stored dynamic inputs across both reporting scenarios and
all training and evaluation blocks. The fixed spatial model does not
use this contrast.

| Daily ridge gain over Soon | 2014–25 revised | 2014–25 delayed | 2026 revised | 2026 delayed |
| --- | ---: | ---: | ---: | ---: |
| Folded Outlook contrast | +0.007354 | +0.007128 | +0.016577 | +0.019148 |
| Flat Outlook contrast | +0.007209 | +0.006964 | +0.014919 | +0.017684 |
| Contrast omitted | +0.006241 | +0.006177 | +0.012804 | +0.015385 |
| Folded minus flat | +0.000144 | +0.000164 | +0.001658 | +0.001463 |

Refitted ridge with the flat contrast retained **94.38% and 94.05%** of the previous full mix's
gains in the main period. Relative to dropping the input, it added
+0.000968 [0.000390, 0.001599] revised and +0.000786 [0.000228,
0.001373] delayed. Access to an additional reference forecast helped
even when it lacked the learned bends. The incremental advantage of
the folded input was less certain. It won four of six earlier windows
in each scenario, with ranges [−0.000148, 0.000468] revised and
[−0.000203, 0.000608] delayed. Its advantage grew in partial 2026.
The two surfaces used different input standardization schedules.
The difference cannot be assigned uniquely to Makoto. No corresponding
flat control exists in the longer-horizon grids.

**Where the forecasts disagreed, large Soon rates often needed
shrinking.** Among dynamic cells where the compact Soon-to-folded
ratio exceeded two, the revised Soon forecast expected 2,493.5 events
in 2014–25. Only 2,046 occurred. Ridge reduced the expectation to
2,173.5. With delayed inputs those figures were 2,467.3, 2,030 and
2,051.5 respectively. In the opposite direction, where the ratio was
below one half, revised ridge raised 526.6 to 575.3 against 628 events.
These are the cumulative effects of the entire fitted ridge model.
[Disagreement bins](contrast.json) report all three ranges at each
horizon and the [flat comparison](flat.json) records all contrasts.

## Why was the extra gain small?

For each already fitted correction, let d be its log-rate change
relative to ridge, r the ridge expectation, and y the observed count.
The gain over ridge splits exactly into residual alignment, (y − r)d,
less the cost of changing the rates, r[exp(d) − 1 − d]. The cost is
nonnegative and comes from the score itself. It is distinct from any
training penalty.

| 2014–25 forecast above ridge | Reports | Alignment | Cost | Net |
| --- | --- | ---: | ---: | ---: |
| Makoto mix, 24 hours | Revised | +0.001250 | 0.000965 | +0.000285 |
| Makoto mix, 24 hours | Delayed | +0.001166 | 0.000889 | +0.000277 |
| CART, 24 hours | Revised | +0.001397 | 0.001678 | −0.000281 |
| CART, 24 hours | Delayed | +0.001248 | 0.001605 | −0.000357 |
| Makoto mix, 7 days | Revised | +0.000647 | 0.001430 | −0.000784 |
| Makoto mix, 7 days | Delayed | +0.000764 | 0.001298 | −0.000534 |
| Makoto mix, 30 days | Revised | +0.000497 | 0.001026 | −0.000529 |
| Makoto mix, 30 days | Delayed | −0.000012 | 0.000969 | −0.000981 |

The new nonlinear rules were directionally useful on average over
the daily replay. About three quarters of that first-order advantage
was lost to the size of the changes. CART aligned a little better with
the daily residuals but moved rates at a higher cost. At seven days,
the mix's alignment was too small to cover the cost. For both 30-day
comparisons in partial 2026 the alignment itself was negative.
These [post hoc calculations](increments.json) hold every parameter
fixed. They cannot establish how a differently trained model would
perform.

## Evidence limits

The strong daily baseline already had forecast disagreement, nonlinear
sequence summaries and learned spatial adjustments available to it.
The extra rules had to improve the remaining residuals on later data.
Their small daily advantage varied over fitting periods. It did not
translate to consistent longer-horizon gains. The altered reference,
feature-removal and score decompositions answer different questions.
They cannot be added to estimate a unique causal share.

We verified 42 original ridge coefficient vectors, maximum discrepancy
less than 6.21 × 10⁻¹³, and checked all reported increments against the original
score ledgers. Twelve tests cover the numerical kernel, retained
columns, clipping, attribution, compression and resampling. The
[standard-library check](checks.py) independently recomputes summary
contrasts from compact per-block records. All analysis uses historical
data, with simulated delays applied only to the extra predictors. No
frozen forecast was changed.
