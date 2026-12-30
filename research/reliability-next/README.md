# Can Makoto improve on a strong earthquake forecast?

[Explore the comparisons offline](index.html) · [All scores](results/summary.md) · [Frozen decision](results/verdict.json) · [Journal](JOURNAL.md) · [Reproduce](RUN.md)

**The new daily Makoto mix beat Soon in both historical periods. Its
smaller leads over matched ridge and CART did not clear the reliability
test.** Accounting for clustering made high daily chances substantially
more realistic under simulated delays. Performance at longer horizons
was mixed. Keep the existing forecast unchanged.

This study of global M5+ earthquake counts and occurrence probabilities
uses previously examined years. No new data were reserved. No results
establish prospective performance, geological causes or when a particular
earthquake will occur.

## Why CART led Deep in 2026

From January 1 through December 21, the earlier CART model gained
**1.321 total nats** over Makoto Deep on 1,971 events. The improvement
was +0.000670 nats per event, with a paired 95% worldwide week range
of −0.001194 to +0.002486. CART won 175 of 355 days and 24 of 51 weeks.
Its placement of the daily totals added 1.571 nats, while its forecast
of the totals themselves cost 0.250. In 2014–25, Deep had gained
14.531 nats over CART, including 12.122 outside recently active cells.
That last advantage shrank to 0.072 nats in the shorter 2026 period.

**One cell on July 17 supplied 77% of CART’s lead.** At 14.34° N,
93.19° W the most recent local report was 48.25 hours old. The trees
raised the common ridge rate in response to alignment, concentration,
persistence and nearby activity. After removing overlap with the linear
fit, both Deep chains lowered it. CART expected 0.002987 events and
Deep 0.002698. Ten occurred, including an M7.3 followed by nine others.
The small log-rate difference counted ten times. Neither model
anticipated a count of that size.

Omitting that single cell-day leaves +0.000156 nats per event for
CART using revised reports. With simulated delays, the contrast flips
from +0.000382 to −0.000134. This is a descriptive omission made
after examining the scores. On the separate question of any event,
the cell supplied only 0.101 of the 1.429 total nats favoring CART.
Both occupancy ranges also include zero. The [diagnosis](diagnosis/README.md)
traces the actual branches and activations and includes a counterexample
favoring Deep. Try switching reports and omitting the cell in the
[weekly chart](index.html).

## The new comparison

At each midnight UTC the models issue positive counts for 130,392
equal-area cells. Score each complete 1, 7 or 30 day window, including
every empty cell. Sum y log μ − μ over cells, then divide the difference
between models by all recorded events. Positive values favor the model
named first. Shared constants cancel. Use 2000–03 for initial history
and 2004–13 for selection. Refit every even January on strictly earlier
blocks. The [plan](PLAN.md) and [choice](results/choice.json) fixed the
method before the new 2014–25 predictions. Report partial 2026 separately.

A missing recent report could route an elevated cell to the background
model. The new design retains dynamic inputs when a recent report
qualifies **or** Soon expects at least 0.001 events per day. Other cells
use a learned fixed spatial adjustment. The dynamic model combines past
activity with differences among forecasts, changes since the last issue
and a reporting indicator. The same inputs and exposures go to ridge,
CART and Makoto. Both reporting scenarios receive half weight in fitting.

After a penalized Poisson correction, [Makoto Learn](directions/README.md)
searches pairs of variables for bends, connected Deep units and oblique
partitions. The 16 by 16 groups on each pair carry equal earlier fitted
exposure. Remove each proposed rule’s linear trend and estimate its
weight on the original events and exposures. The [settings](settings.md)
specify the bounds, inputs and shrinkage. Among four Makoto options,
the blend of 40% Deep, 30% ReLU and 30% Geometry had the largest gain
in its worse development scenario. Ridge did better than all four on
development. The same blend stayed fixed across every later comparison.

### Daily count gains over Soon, nats per M5+ event

| Forecast | 2014–25 revised | 2014–25 delayed | 2026 revised | 2026 delayed |
| --- | ---: | ---: | ---: | ---: |
| Earlier ridge | +0.006519 | +0.004078 | +0.013298 | +0.005412 |
| Earlier CART | +0.006533 | +0.003938 | +0.014065 | +0.005981 |
| Earlier Makoto Deep | +0.007231 | +0.004826 | +0.013395 | +0.005599 |
| Matched ridge | +0.007354 | +0.007128 | +0.016577 | +0.019148 |
| Matched CART | +0.007072 | +0.006771 | +0.016397 | +0.018471 |
| **Locked Makoto mix** | **+0.007639** | **+0.007405** | **+0.018192** | **+0.020447** |
| Separate Makoto transfer | +0.007889 | +0.007519 | +0.016052 | +0.017257 |

In 4,383 daily issues, 20,821 events occupied 17,664 cells across
571,508,136 cell forecasts per scenario. The mix beat Soon in 12 of 12
years with revised reports and 11 with delays. It beat ridge in 6 of 12
years in each case. All four longitude sectors improved over Soon.
Under delays the mix expected 20,320 events compared with Soon’s 20,512.
Its count score was −149711.308 against −149865.479. Of the 154.17
total nats gained, **152.34 came from spatial placement** within days.
The [decomposition](results/placement.json) also compares worldwide
totals and placement against each other reference.

### How much did Makoto itself add?

Paired 95% ranges below use 2,000 resamples of geographic regions by
quarter in 2014–25. The rows subtract each named control from the mix.

| Reference | Revised | Delayed |
| --- | ---: | ---: |
| Soon | +0.007639 [0.005431, 0.010038] | +0.007405 [0.005036, 0.009859] |
| Matched ridge | +0.000285 [−0.000749, 0.001310] | +0.000277 [−0.000648, 0.001245] |
| Matched CART | +0.000566 [−0.000493, 0.001636] | +0.000633 [−0.000428, 0.001712] |
| Earlier Deep | +0.000408 [−0.001074, 0.001979] | +0.002579 [0.000698, 0.004525] |

**About 96% of the improvement over Soon was already present in
matched ridge.** The difference from that model isolates the new
nonlinear rules. Nearly all of their remaining contribution came from
the dynamic model. In 2026 the dynamic terms gained +0.001833 revised
and +0.001518 delayed over ridge. The fixed model gave back about
0.000218 in both cases.

Resampling whole years or all 46,656 ordered draws of six two-year
windows also leaves both matched comparisons uncertain. The point gains
over all three references in 2026 passed the replication condition.
The [decision](decision.py) requires both rolling and replication
criteria. The paired lower endpoints against matched ridge and CART
failed under both region-quarter and fitting-window resampling, for
both reporting scenarios. Omitting any one worldwide week leaves the
mix ahead, but [resampling weeks](PLACEMENT.md) gives similar uncertainty
in the main period. Rolling fits share training history.

The [individual rule analysis](pairs/README.md) identified three pairs
with positive contributions under both reporting assumptions in both
periods. They combine Soon and steady activity, acceleration and spatial
alignment, and distance and persistent local activity. The first
contributed +0.000172 to +0.000193 nats per event, with the largest
share from Geometry. Other pairs canceled much of this. Recent count
and productivity hurt in all four comparisons. These post hoc
attributions hold fitted parameters fixed.

The [second approach](transfer/README.md) learned weights from the
earlier forecasts’ performance, combining the old Deep correction with
new pair rules. It beat a matched transfer using CART in all six
2014–25 windows. Dropping the new pairs while retaining the old chains
slightly improved its pooled scores. It failed the full uncertainty test
and trailed both new controls in 2026. The July cell actually favored
transfer over the mix. No method was substituted after evaluation.

## Did delayed probabilities improve?

A forecast of several events can represent one cluster. For each
scenario and horizon, fit a negative binomial model for the number
of groups from earlier out-of-fold rates. For mean count μ, group
rate fraction a and dispersion k, the probability of any event is
1 − (1 + k a μ)^(−1/k). Compare against 1 − exp(−q μ) from the
preceding block on **the same counts**. This changes no count score.

| Daily mix with delays | 2014–25 original | Calibrated | 2026 original | Calibrated |
| --- | ---: | ---: | ---: | ---: |
| Brier loss × 10⁶ | 30.249511 | 30.234602 | 34.841571 | 34.789186 |
| Absolute band error per occupied cell | 0.068717 | 0.061145 | 0.118332 | 0.059382 |
| Bernoulli log score | −135531.24 | −135516.77 | −12342.87 | −12329.53 |
| Mean on original ≥50% group | 69.17% | 57.87% | 71.70% | 56.01% |
| Observed in that same group | 251/445 | 56.40% | 20/47 | 42.55% |

The Brier reduction in 2014–25 was 0.014910 per million cell forecasts
[0.005525, 0.025123]. Whole-quarter ranges for log gain per occupied
cell, +0.000819 [−0.000487, 0.002118], and band error reduction,
+0.007571 [−0.003362, 0.014681], include zero. All three point estimates
improved again in 2026, though the original high group remained
overconfident. Restricting to the **new** ≥50% group yields 180/287
in 2014–25 and 18/31 in 2026. That changes the denominator.

Compared with Soon, the delayed calibrated mix improved all three
daily measures in the main replay with positive quarter lower bounds.
Matched CART and ridge had slightly lower Brier losses than the mix.
The probability conversion is separate from Makoto’s count adjustment.
An [independent monotone curve](calibration/README.md) on archived Deep
cut its original high-group gap from 12.93 to 3.70 percentage points
in the main replay, with a log-gain interval narrowly spanning zero.

## Limits, failures and verification

- **Delayed means simulated.** The [earlier protocol](../residual/TRIGGERS.md)
  delays provisional M5+ reports one hour and smaller ones one day,
  perturbing recent magnitudes by ±0.2 and latitudes by ±10 km. It
  affects the additional correction. Upstream historical grids, older
  labels and prior depth estimates use revised records. The archive has
  a narrow coverage gap from magnitude 4.75 to below 4.8. Real-time
  performance remains unknown.
- **Other horizons.** Seven-day gains over Soon were +0.001189 revised
  and +0.003342 delayed in 2014–25. Both were negative in 2026.
  Thirty-day gains were −0.000068 and −0.002145 in the main replay.
  The clustered conversion worsened all three monthly measures there.
  Development also showed daily log and band-error losses on delayed
  inputs. The daily result does not establish a general calibration fix.
- **Fixed area.** Keeping the highest-ranked 5% of cells each day
  reduced misses from 1,504 for Soon to 1,496 revised or 1,499 delayed
  in 2014–25. In 2026 the mix missed 131 events versus 129 for Soon.
  See [capture and misses](capture/README.md) and the [local examples](SCENES.md).
- **Verification.** [Independent arithmetic](VERIFY.md) checked 432
  forecast gains and both components, maximum difference 1.77 × 10⁻¹²
  total nats. A [second scoring check](results/audit.json) reconciled
  probabilities and counts on all 36 first issues per scenario. The
  [future deletion test](probes/README.md) left 338,830 sampled
  forecasts unchanged, conditional on the upstream forecasts. See
  [full results](results/summary.md), [methods](settings.md),
  [viewer guide](VIEW.md) and [reproduction commands](RUN.md).
- **What could change the conclusion.** The [prospective draft](PROSPECTIVE.md)
  calls for fresh unreserved years, actual issue-time inputs for every
  model, and positive simultaneous lower bounds against all three
  references. No new test was registered. Existing frozen experiments
  and the production forecast were left in place.
