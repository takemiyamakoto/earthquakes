# When should Makoto Learn move a 3D patch?

**2,265 hits, 83 misses, mean log probability −7.394261.** The
new model beat every earlier matched baseline on both scores in
2024–25. It tied all five new controls on hits. **The extra hits came
from recalibrating reporting and activity.** Allowing the geometry to
move improved mean log by only 0.000137 nats per event over the same
model with movement disabled. The paired 95% range includes zero.
This is an exploratory replay of previously inspected years.

Open **Forecast lab → Daily learning → First events · gated 3D**.
Select **Scores and patch changes** to see the comparisons, inspect an
event and toggle the geometry on the same globe. Use the earlier fixed
refit for the nine changed outcomes or movement off to isolate the new
geometry. The registered forecasts remain separate.

![Gated 3D and an M4.8 hit off the Dominican Republic compared with the earlier fixed refit](gate.png)

## Scoring the same 2,348 events

At midnight UTC the map masks cells with an earlier M4.8+ event that
calendar month. The target is the first M4.8+ event in each cell-month,
with origin time ties broken by event ID. From 6,382 reports, 4,175
were firsts and 1,827 of those had depth exactly 10 km. We exclude
those firsts without promoting a later report. The resulting sample
can still include events from the same sequence in neighboring cells
or different months. Earlier epicenters and magnitudes, including
repeats, remain available to activity features. No replay-period depths
enter the maps. These are conditional location scores, with no
prediction of when an earthquake will occur.

| 2024–25 forecast | Hits out of 2,348 | Mean log probability |
|---|---:|---:|
| **Gated 3D** | **2,265** | **−7.394261** |
| Movement off | 2,265 | −7.394398 |
| Historical shift only | 2,265 | −7.394383 |
| Learned patch weights everywhere | 2,265 | −7.395387 |
| Cutoff rule only, full patch weights | 2,265 | −7.394273 |
| Full shifts everywhere | 2,265 | −7.395667 |
| Earlier fixed refit, previous hit leader | 2,262 | −7.410253 |
| Local support with movement off, previous log leader | 2,261 | −7.397030 |
| Local support | 2,261 | −7.398724 |
| Earlier adaptive 3D | 2,261 | −7.408617 |
| Earlier calibrated 3D | 2,255 | −7.405340 |

Higher is better. The [complete scores](../public/data/gate-score.json)
include every named model in the earlier matched tables and 67
archived static comparisons, some overlapping. Aggregate-only scores
from different populations cannot support a matched claim. The
[scorer](../scripts/score-gate.mjs) checks the event IDs, the 731
daily masks, normalization, excluded cells and exact agreement with
the published results for the older forecasts. A tie on either metric
fails the strict criterion.

Movement replaced 16,842 of 2,680,577 selected cell-days. **No scored
event crossed the cutoff** against any of the five new controls. Compared
with applying full shifts everywhere, concentrating them near the
boundary with unit patch weights gained 0.001394 nats per event.
Learning the patch weights as well added 0.000012. Most of the
improvement over indiscriminate movement came from restricting its
reach. Compared with the previous log leader, recalibration alone
gained 0.002632 of the total 0.002769 nats per event.

| Gated 3D minus comparison | Hits gained / lost | Mean log change | Paired 95% range, nats/event |
|---|---:|---:|---:|
| Movement off | 0 / 0 | +0.000137 | −0.000221 to +0.000525 |
| Historical shift only | 0 / 0 | +0.000122 | −0.000097 to +0.000376 |
| Cutoff rule only | 0 / 0 | +0.000012 | −0.000057 to +0.000074 |
| Earlier fixed refit | 6 / 3 | +0.015992 | +0.006988 to +0.024893 |
| Earlier local support with movement off | 5 / 1 | +0.002769 | −0.001704 to +0.007234 |

The intervals resample 24 whole UTC months in pairs 2,000 times.
The hit-rate difference against the earlier fixed refit ranges from
−0.043 to +0.307 percentage points. The zero interval against movement
off arises because the two maps caught the exact same events. Neither
result establishes what would happen in another two years.

### Inspect the gains and misses

- **26 August 2024, southeast of Boca de Yuma, Dominican Republic.**
  The earlier fixed refit ranked this M4.8 event 4,890. Gated 3D
  ranked it 3,284, a hit. The movement-off control also caught it.
  Open `#backtest?compare=learning&arm=novel&fit=gate&ref=earlier&day=2024-08-26&cell=47683`.
- **22 August 2024, south of Kokopo.** This remains a miss. The
  recalibrated map ranked it 3,761. Movement lowered it to 3,824.
  The earlier fixed refit caught it at 3,335. Open
  `#backtest?compare=learning&arm=novel&fit=gate&ref=off&day=2024-08-22&cell=32321`.
- **22 November 2025, near Alotau.** Historical shift alone ranked
  this M4.8 event exactly 3,667. The weekly change raised it to
  3,651. Without any movement it already ranked 3,649.

### Sensitivity

| Sample | Events | Gated hits | Fixed hits | Gated log | Fixed log |
|---|---:|---:|---:|---:|---:|
| 2024 | 1,195 | 1,145 | 1,145 | −7.470403 | −7.470923 |
| 2025 | 1,153 | 1,120 | 1,120 | −7.315345 | −7.315086 |
| All common default depths excluded | 2,198 | 2,116 | 2,116 | −7.422647 | −7.422764 |
| Include the 10 km first reports | 4,175 | 3,353 | 3,357 | −8.642730 | −8.641894 |

Here fixed means the new movement-off control. The gain changed sign
between years. Including 10 km reports also reversed the result, and
the earlier fixed refit caught 3,473 on that broader target. The
filtered model should be evaluated for the population it was trained
to describe.

## What went wrong last time

The [previous update](support.md) moved probabilities too freely where
the model already gave events high ranks. The [audit](motion-audit.md)
reconstructs the two maps cell by cell. Despite 22,672 substitutions
among the daily top 5%, **the exact same 2,261 events were hits**.
Only four hits and one miss started within 100 ranks of the boundary.
The 928 probability reductions cost more than the 1,420 increases
earned. Already captured events accounted for 98.9% of the log loss.

The closest miss was an M4.9 south of Kokopo, Papua New Guinea, on
22 August 2024. Its rank started at 3,706. Changes to the other cells
alone would have brought it to 3,659, inside the 3,667-cell cutoff.
Its own local intensity fell by more than the cutoff, leaving it at
3,771. That case diagnoses a failure. No coordinate, event ID or
region-specific exception enters the new learner.

## How the geometry moves

1. Begin with the previous **movement off** map. It still knows about
   depth structure, weekly activity and the fitted volume. Calibrate
   this distribution for [historical reporting quality](gate-quality.md)
   and activity before fitting any new movement. Recent activity uses
   only prior days. For each magnitude band, keep the largest
   magnitude-weighted contribution per receiving cell per day with
   a 55 km Gaussian kernel out to 190 km. Sum separately over days
   1–2 and 3–28. The [24 inputs](../src/gate-features.ts) include
   interactions with historical depth, reporting and the starting rate.
2. Use the [earlier volume derivative](../src/clean-geometry.ts)
   to map residuals back into each patch's six quadratic coefficients.
   For each patch and time scale, compare the directions from M4.0 to
   below M4.8 and M4.8+ events. A positive inner product within a
   coefficient group means agreement. Use the signed steps learned
   previously, with **separate learned multipliers between zero and one**
   for offset, two slopes together and three curvature terms together,
   agreement or otherwise, historical or weekly. That makes 12
   multipliers shared across all patches. The weekly proposal uses
   the preceding 91 days and counts at most one occupied cell per
   magnitude band per seven-day bin. The model recomputes shifts from
   the frozen geometry so navigating dates cannot accumulate drift.
3. Apply the multipliers in [coefficient space](../src/gate-field.ts).
   The blue patches use this displacement. The forecast uses the
   first-order projection of the same displacement through the
   fitted volume, with less weight where historical support is weak.
   For the first three candidates, 12 more bounded weights discount that projected log-rate
   change at the receiving cell. Separate increases and decreases,
   agreement of weekly and historical contributions or otherwise,
   and three cases. The first is within a factor of 1/0.45 of the
   starting selection cutoff. Outside that band, distinguish active
   and quiet cells using a sum of log-transformed activity of 0.1.
   Two later candidates use a continuous weight based only on
   distance to the cutoff here. None of these discounts deform the
   displayed patches a second time.
4. [Clip and normalize](../src/gate-maps.ts) the calibration and
   movement terms. Each is clipped separately to ±3 log units.
   All eligible cells participate in normalization, including empty
   cells. Every model ranks 3,667 of 73,336 equal-area cells. The
   controls keep the same calibration. “Historical shift only”
   zeroes the weekly projection and reevaluates the receiver with
   that zero. “Patch weights only” bypasses the receiver. “All shifts
   at full weight” sets both sets of multipliers to one. “Movement
   off” zeroes the displacement. A fifth replay control, “Receiver
   only”, keeps the chosen receiver rule and sets the patch weights
   to one. Since the calibration is fitted first,
   a separate refit with movement disabled gives that same calibration.

These are fitted statistical changes. A projection gives no evidence
of physical fault motion, a unique geological structure or future event
times. A change in how a network reports depths can change the
conditional target even if the underlying seismic process is stable.

## Training and selection

The [base study](support.md) uses two-year prefixes beginning in 2004.
Its earlier weights through 2015 and reporting adjustment through
2021 supply the development forecasts. We reuse its published choice
of weighting and reporting adjustment, which had already been assessed
on these earlier years. Validation is for design selection.

[Sample construction](../scripts/gate-data.mjs) retains every qualifying
event. For each day with a target, 640 systematic importance samples
estimate the normalizer. The proposal uses 60% starting probability and
40% proximity to the cutoff, proportional to the smaller of the
probability-to-cutoff ratio and its reciprocal. Let this proximity be
e. The [fitter](../scripts/train-gate.mjs) compares ordinary conditional
log likelihood with a weighted version using 1 + 16e² on both the
observed counts and the reference mass in the normalizer. The latter
emphasizes relative odds around the boundary. Neither uses future
ranks or depths to decide where a gate opens.

We pass the first and second moments of each local penalized likelihood
step as paired observations to the pinned Makoto Learn affine solver.
Calibration uses two 12-variable blocks. Then freeze it, learn the
patch weights, freeze those and fit the receiver. The constrained
steps project to [0, 1] and refit free coordinates. Ridge penalties
are 0.004 for calibration and 0.00015 for the gates, multiplied by
1.6 for the weighted fit. The gate penalty also includes a linear
0.00001 cost per unit of movement. A third candidate uses the weighted
fit for the gates and locally for calibration. Its calibration tapers
linearly to the ordinary fit from 0.6 to 2 absolute log units away
from the cutoff.

On 2022–23 the blended rule caught 2,379 and gave −7.505368
nats per event. Disabling movement kept the same count at −7.505111.
Passing through the entire signed proposal gave 2,382 but −7.507763.
That motivated **two additional candidates** on the same development
years. Both re-estimate the 12 patch weights, with the
previously fitted signed update as the center of the ridge penalty. They apply
movement fully within 0.45 absolute log units of the starting cutoff,
tapering linearly to zero by one log unit. The first keeps the blended
calibration. The second multiplies that calibration by one minus the
movement window, protecting the original relative rates at the cutoff
before applying movement. These windows refer to the earlier fixed
map and have no access to outcomes.

[Validation](../scripts/gate-validate.mjs) trains the new layers on
7,375 qualifying events in 2016–21 and scores 2,482 in 2022–23 on
the full daily grid. Prefer a strict win on both metrics over every
local support variant and the four new controls. Break ties by mean
log probability plus five times hit fraction. Refit the chosen design
on all 9,857 qualifying events in 2016–23 using the base refitted
through 2023. The [lock](../public/data/gate-lock.json) covers code,
data, coefficients and the earlier experiment's lock before replay.
The 2024–25 data have been examined many times. Only a future,
previously unseen sample could confirm this design.

## What the earlier years selected

| 2022–23 development candidate | Hits | Mean log | Hits with movement off | Mean log with movement off |
|---|---:|---:|---:|---:|
| Likelihood | 2,378 | −7.507157 | 2,378 | −7.506430 |
| Cutoff weighted | 2,379 | −7.517510 | 2,379 | −7.517256 |
| Blend | 2,379 | −7.505368 | 2,379 | −7.505111 |
| **Blend with movement near the cutoff** | **2,382** | **−7.505061** | 2,379 | −7.505111 |
| Also reduce calibration near the cutoff | 2,381 | −7.506605 | 2,380 | −7.506638 |

The selected rule gained three hits and 0.000050 nats per event over
movement off in development. Other controls also reached 2,382 hits.
No candidate won strictly on both metrics. The secondary criterion
therefore selected the blend with movement near the cutoff. It keeps
the activity and reporting correction across the map. It applies
the full projected change to cells with starting probabilities between
0.638 and 1.568 times the starting cutoff and none beyond a factor of
2.718. Normalization can still change probabilities everywhere.

The final [fit through 2023](../public/data/gate-model.json) retained
the following percentages of the signed proposals. “Agree” means
both magnitude bands point in a similar direction before their learned
signed step sizes are applied. “Other” includes zero proposals.

| Component | Historical, agree | Historical, other | Weekly, agree | Weekly, other |
|---|---:|---:|---:|---:|
| Offset | 89.5% | 59.7% | 100% | 60.2% |
| Tilt | 74.9% | 97.3% | 99.0% | 94.0% |
| Curvature | 100% | 78.6% | 98.2% | 85.0% |

The strongest weekly distinction is in offset. For tilt and curvature
the learner retained most of the previously learned signed step even
when the bands did not agree. The receiver rule can still suppress
the entire projected change. This distinction matters when checking
what the geometry added beyond a better reporting model.

## Reproduction

Use Node 24 and the pinned Rust dependency as in [the previous
experiment](support.md). Refitting needs the archived ComCat slices
listed in [the reporting notes](gate-quality.md). The website and
scorer use the published weights, the 2024 quality map and the earlier
models. They need no raw downloads.

```sh
npm run gate:fit
npm run gate:score
node --test tests/gate-*.test.mjs tests/motion-audit.test.mjs
```

The fit command regenerates training samples and checks the published
bytes without scoring the replay. The score command verifies the
previous diagnostic and the new replay. The browser and scorer share
[one implementation](../src/gate-replay.ts). No registered experiment
is changed.
