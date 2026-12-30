# Transferring Makoto's earlier rules to a stronger ridge forecast

**The locked daily transfer gained +0.007889 nats per M5+ event over
Soon with revised reports and +0.007519 under simulated delays in
2014–25.** It outscored CART with the same transfer procedure in all
six two-year windows in both scenarios. Several other paired comparisons
remained uncertain. The experiment missed its full reliability criterion.

[All contrasts and ranges](results/summary.md) · [Fixed design](PLAN.md) ·
[Development analysis](DEVELOPMENT.md) · [Methods and commands](METHODS.md)

This is a separate exploratory comparison. It follows inspection of
the previous Makoto Deep study, including its 2026 CART result, and
the new study's development comparison. This procedure has its own
[development seal](results/choice.json). It does not change the
main study's choice. No frozen forecasts or operational models use it.

## What was learned

Start from the stronger daily ridge forecast and ask how much of
the old nonlinear correction still helps. Evaluate Makoto's earlier
three-unit chains on their original historical inputs. Measure their
change relative to the earlier ridge on each cell and issue. Reuse this
difference alongside the separate new Makoto pair contributions. Every
two years, learn how much of each log-rate adjustment to retain from
**earlier forward predictions** only. An original ridge difference
is available to all variants. Fit the same procedure with ordinary
CART rules in place of both generations of Makoto rules as a matched
tree control, and retain a linear-only transfer as a second control.

This separates three questions. Does the stronger forecast improve on
Soon? Do the historical nonlinear adjustments still help? Do the newly
discovered pair terms contain further information after transfer?

## 2014–25 daily count replay

There were 20,821 recorded M5+ events. Each column is the gain over
Soon in nats per event, including the expected-count penalty for all
empty cells. All measures use identical forecast windows and labels.

| Forecast | Revised | Delayed |
| --- | ---: | ---: |
| Earlier Makoto Deep | +0.007231 | +0.004826 |
| New ridge | +0.007354 | +0.007128 |
| New CART | +0.007072 | +0.006771 |
| New Makoto mix with uniform pair weights | +0.007639 | +0.007405 |
| Matched linear transfer | +0.007349 | +0.006945 |
| Matched CART transfer | +0.007333 | +0.006856 |
| **Complete Makoto transfer** | **+0.007889** | **+0.007519** |
| Refit without the old chains | +0.007441 | +0.006991 |
| Refit without the new Makoto pairs | +0.007892 | +0.007541 |

**The old chains account for most of the incremental gain.** Compared
with the matched linear transfer, the complete procedure gained
+0.000539 with revised histories and +0.000575 with delayed ones.
In the revised scenario this is 11.23 total nats split nearly equally
between the dynamic population (5.62) and fixed population (5.61).
In the delayed scenario the split was 6.19 and 5.77. The estimated
nonlinear increments are about 7% and 8% of the gains over Soon.

Removing the old chains and refitting the remaining weights cost
0.000448 and 0.000528 per event respectively. Removing only the new
pair fields improved the score by 0.000003 and 0.000021. These latter
differences were tiny and both paired ranges covered zero. These
ablations measure the effect of refitting a procedure. They do not
yield independent additive contributions for correlated features.

From 2014 through 2024 the weight assigned to the older nonlinear
effect varied from 0.684 to 0.913 in dynamic cells and from 0.547 to
0.786 in fixed cells. Of the 60 available dynamic pair weights over
the six fits, only 18 were positive. Of 48 fixed ones, 21 were
positive. The uniform mixed model itself behaved differently here
than in [development](DEVELOPMENT.md). Averaging the scenarios equally,
its dynamic pairs gained 5.71 total nats over ridge and fixed pairs
gained 0.14. The dynamic gain followed a loss of 19.33 in development.
This reversal is evidence against assuming that a given pair's relative
skill remains constant.

## What the evidence supports

The paired 95% geographic range resamples Grid(18) regions crossed with
two-year windows. The time range uses all 46,656 ordered resamples of
six complete fitting windows. Each contrast below favors the Makoto
transfer when positive.

| Reference and inputs | Gain | Geographic range | Time range |
| --- | ---: | ---: | ---: |
| Soon, revised | +0.007889 | +0.005937 to +0.009828 | +0.005102 to +0.010831 |
| Soon, delayed | +0.007519 | +0.005359 to +0.009739 | +0.004538 to +0.010670 |
| Linear transfer, revised | +0.000539 | +0.000082 to +0.000981 | −0.000078 to +0.001139 |
| Linear transfer, delayed | +0.000575 | +0.000155 to +0.000980 | +0.000178 to +0.000965 |
| CART transfer, revised | +0.000555 | +0.000167 to +0.000941 | +0.000339 to +0.000849 |
| CART transfer, delayed | +0.000663 | +0.000240 to +0.001079 | +0.000323 to +0.001044 |

The two matched controls test whether the Makoto rules earned credit
under the same transfer procedure. The original new ridge and CART
forecasts are additional required references. Against new ridge both
intervals were positive for revised inputs, though the geographic lower
bound was only +0.000007. Under delays the geographic range crossed
zero. Against new CART both ranges crossed zero in both scenarios.
Against the earlier ridge the time range also crossed zero for revised
reports. The predeclared criterion required positive lower endpoints
in **every** such comparison against Soon and the six controls, under
both reporting scenarios. See [the full decision](results/replay.json).

The daily comparison does not evaluate occurrence calibration or the
longer horizons. Both reporting scenarios leave the upstream forecast
grids fixed. The delay test is a sensitivity analysis of the corrections,
with no genuine operational data vintages.

## Separate 2026 replay

The complete transfer improved on Soon across the 355 daily issues
through 21 December, with 1,971 recorded events. **The additional
advantage over the new ridge and CART did not replicate.** Both
comparisons were negative in both scenarios. The matched CART transfer
also scored higher. Each entry below is a gain per recorded event
relative to Soon.

| Forecast | Revised | Delayed |
| --- | ---: | ---: |
| Earlier Makoto Deep | +0.013395 | +0.005599 |
| New ridge | +0.016577 | +0.019148 |
| New CART | +0.016397 | +0.018471 |
| New Makoto mix with uniform pair weights | +0.018192 | +0.020447 |
| Matched linear transfer | +0.016106 | +0.017152 |
| Matched CART transfer | +0.016442 | +0.017399 |
| **Complete Makoto transfer** | **+0.016052** | **+0.017257** |

The revised difference against the unmodified mix was −0.002140 per
event. Its time range was −0.005678 to +0.001507. Under delays this
difference was −0.003191, with a time range of −0.006440 to −0.000008
and geographic range of −0.006889 to +0.000014. With one partial year
the time range resamples worldwide weeks. These intervals cannot
measure year-to-year variation.

The [saved 2026 estimates](results/2026.json) gave the earlier ridge
difference weight 0.192 and its Deep component weight 0.872 in dynamic
cells. Only four of the ten new dynamic pairs received positive
weight. The mix uses 0.55 for each before its caps. Two effects
explain why transfer lagged in the delayed scenario.

1. In dynamic cells the uniform mix earned **2.992 total nats** over
   the new ridge. The linear transfer of the older ridge signal lost
   **3.587 nats** relative to the new ridge. Adding the Makoto terms
   and refitting helped by 0.518 nats over linear transfer, leaving a
   3.069-nat loss to new ridge.
2. Combining those differences, the delayed transfer lost 6.060 of
   its 6.289 nats against the mix in dynamic cells (1,280 events).
   The rest came from fixed cells. With revised histories the dynamic
   loss was 3.912 of 4.219 total nats. The comparisons share raw
   predictors and include every empty exposure.

**Did the unusually busy July cell cause this result?** A [post hoc
check](results/focal.json) used the 17 July cell selected by the
[earlier CART audit](../diagnosis/README.md), with no change to weights.
This cell actually favored transfer. Ten M5+ events were recorded.
With revised reports the transfer expected 0.002531 events against
0.002400 from the mix. That difference earned +0.532 total nats for
transfer. With delayed reports the respective counts were 0.002595
and 0.002475, earning +0.473 nats. Dropping just this cell-issue leaves
1,961 events and makes the transfer deficit **larger**, at −0.002423
and −0.003448 nats per event. All four rates severely underestimated
the local count.

## Verdict and verification

The candidate passed neither the [all-reference replay criterion](results/replay.json)
nor the [extension sign check](results/extension.json). The 2014–25
advantage against matched CART is encouraging, but the evidence does
not support promoting this procedure ahead of all the references.
The stronger direct mixed model in 2026 and the weak pair effect in
development illustrate why replacing the locked choice after seeing
later scores would be misleading.

The independent [arithmetic check](check.py) verified all 168
coefficient fits against the stored earlier moments and all 52
whole-window ranges in development and replay. The largest violation
of a constrained derivative condition was below 2 × 10⁻¹¹. Recomputed
score and interval differences were below 2 × 10⁻¹⁷ nats per event.
This check shares the underlying sufficient statistics. A second
complete run from cached features and fitted source models reproduced
all transfer results byte for byte.

On 29 December 2026 UTC, the development seal was created at 14:15:22.
The later replay started at 14:22:20. The 2026 extension started at
14:25:09 after the full replay. The additional July description was
computed only after the extension and remains separate from all
forecast fitting and selection.
