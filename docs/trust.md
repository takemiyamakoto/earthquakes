# How much should geometry change a location forecast?

**Adaptive 3D** learns a weight for each forecast cell. The result was a
tradeoff. In the 2024–25 replay, it gave recorded epicenters more probability
on average than history alone and the matched 30 km control. History caught
12 more events in the top 5% of Earth. The matched control caught nine more.

Open `#backtest?weight=on` on the globe. Violet means more reliance on
history, gold means more reliance on geometry. The layer colors the union
of the top 5% of cells under history, Direct 3D and Adaptive 3D. Select an
event and open **Why this weight?** for the individual terms. The weight
is the fraction of a log probability adjustment to use, never the chance
of an event or the probability that a surface is correct.

This is **exploratory**. The earlier 2024–25 results and the Kamchatka
shortfall were already known. We used only earlier years for fitting,
selecting and refitting the new rule. The same two-year map covered both
years, conditional on an M4.8+ event somewhere on Earth. No 2024–25 event
updated it. The replay provides no estimate of event time, physical cause
or hazard. The live forecast and registered tests are unchanged.

![Kamchatka, with the geometry weights on the same globe as the observed hits and misses](trust.png)

## Two scores on the same events

A hit requires an epicenter in one of the highest-ranked 3,667 of 73,336
equal-area cells. The log score averages the natural log of the probability
of each observed cell. A higher score means more probability at the observed
locations in the geometric mean. Both scores include repeated events.

| Map | Hits | Misses | Hit rate | Log gain over history in nats/event |
| --- | ---: | ---: | ---: | ---: |
| History only | 5,585 | 797 | 87.51% | 0 |
| Adaptive 3D | 5,573 | 809 | 87.32% | +0.0199299 |
| Adaptive 30 km | 5,582 | 800 | 87.46% | +0.0137372 |
| [Direct 3D](direct.md) | 5,579 | 803 | 87.42% | +0.0124300 |
| Direct 30 km | 5,557 | 825 | 87.07% | +0.0088598 |
| [Earlier search](discovery.md) | 5,570 | 812 | 87.28% | +0.0153046 |
| Earlier 30 km | 5,562 | 820 | 87.15% | +0.0199306 |

The matched **Adaptive 30 km** model used the same eligible locations,
with depths set to 30 km before grouping and fitting. It learned its own
weights. Eligibility still carries information about which events have
usable depths. The earlier fixed-depth map had a slightly higher log score
than Adaptive 3D, by less than one millionth of a nat per event.

The following differences subtract the comparison map from Adaptive 3D.
Intervals are paired 95% ranges from 2,000 resamples of 5° × 5° regions
by calendar quarter, including empty blocks. They describe variability
in this replay and omit model selection and catalog uncertainty.

| Comparison | Gained / lost | Hit rate difference in percentage points [interval] | Nats/event [interval] |
| --- | ---: | ---: | ---: |
| History | 8 / 20 | −0.188 [−0.378, −0.014] | +0.01993 [+0.00375, +0.03948] |
| Adaptive 30 km | 1 / 10 | −0.141 [−0.268, −0.044] | +0.00619 [−0.00626, +0.01893] |
| Direct 3D | 37 / 43 | −0.094 [−0.542, +0.375] | +0.00750 [+0.00174, +0.01240] |
| Direct 30 km | 39 / 23 | +0.251 [−0.129, +0.724] | +0.01107 [−0.00164, +0.02464] |
| Earlier search | 39 / 36 | +0.047 [−0.346, +0.571] | +0.00463 [−0.01532, +0.02514] |
| Earlier 30 km | 31 / 20 | +0.172 [−0.111, +0.533] | −0.0000007 [−0.01738, +0.01744] |

Adaptive 3D caught 2,390 of 2,678 events in 2024 and 3,183 of 3,704
in 2025. The gains over history were +0.03743 and +0.00728 nats/event
respectively. Its selected cells held 86.58% of total probability.
Of the selected cells, 2,018 saw no qualifying event.

| Sensitivity | Events | Adaptive hits | History hits | Adaptive 30 km hits | Δ log vs history | Δ log vs Adaptive 30 km |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| First per cell and UTC month | 4,175 | 3,575 | 3,585 | 3,583 | +0.02310 | +0.00117 |
| Omit reports at exactly 10 km | 3,406 | 3,195 | 3,201 | 3,199 | +0.06216 | +0.00752 |

The comparison with Direct 3D is sensitive to default depths. Omitting
exactly 10 km reverses the log gain over Direct 3D to −0.01331 nats/event.
An event's reported depth enters this sensitivity check only after scoring.

## What happened around Kamchatka

Open `#backtest?compare=ungated&case=kamchatka&weight=on`. The regional
card uses the same global ranks and probabilities. The three 5° blocks
from July–September 2025 were selected after seeing the Direct 3D replay.
They do not enter the fitting code as a region or a special case.

The [cell-by-cell diagnosis](kamchatka-diagnosis.md) separates two effects.

- At the same component weights, reshaping cost 18.39 nats over 707 events.
  Changing the long-axis spreads accounted for −17.60 nats, averaged
  over all orders of the five changes. Curvature added +0.30 nats.
  The same 693 events were hits before and after. Counting each occupied
  cell just once reduces the loss to 0.20 nats across 32 cells.
- At the worst cell, a component's length scale increased from 42.6 to
  55.3 km. The fraction of its mass landing in that cell fell from 13.8%
  to 10.8%. The cell saw 69 events. Direct 3D assigned it 194 parts per
  million of global probability. Adaptive 3D retained 72.0% of the log
  adjustment and raised that to 233 ppm. History assigned 381 ppm.

The adaptive rule used 65.7% of the geometry adjustment on average across
these 707 events. It recovered 14.30 total nats over Direct 3D and still
trailed history by 41.59 nats. It caught 681 events, the same as history.
It lost 13 hits and gained one relative to Direct 3D.

All 13 losses were in cell 64841. Its local track record and component
properties pushed the weight down to 19.9%. The probability increase
relative to history shrank from 14.7% to 2.3%, moving the cell from rank
3,537 to 3,915. See `#backtest/us6000qwd8?compare=ungated&case=kamchatka`.
Outside the three blocks Adaptive 3D caught six more events than Direct 3D.
The comparison outside this area is descriptive.

## How Makoto learns the weight

1. **Rebuild earlier forecasts.** Use the [historical inputs](footprint.md#inputs-and-time-separation)
   and the [Direct 3D training packets](direct.md#how-the-learning-loop-works).
   Refit both base models before every two-year period from 2002 through
   2024. For example, the 2002 issue uses the 2000–01 forecast errors to
   train the shape rule. The 2024 issue uses 12 earlier two-year periods
   and has zero targets. Keep the existing Direct specifications of five
   geometry updates and six constant-depth updates. These update counts
   were previously selected on 2016–23, so validation is a development
   comparison. The final base maps must reproduce the published bytes.
2. **Measure conditions at issue.** For every cell, compute 26 inputs
   in six groups. They describe history, activity and coverage,
   disagreement between forecasts, previous errors, shape and the support
   for each component. They include recent activity, concentration in a
   single year and distance from the history cutoff. Project component
   properties by the same quadrature as Direct 3D and shrink poorly
   supported estimates with one uniform cell of mass. No geographic
   identifiers enter the rule.
3. **Carry errors forward.** For an earlier period with n events, let
   H and G denote the normalized history and Direct maps and y the count
   in this cell. Accumulate `y log(G/H) − n(G−H)` only **after** that
   period. Empty cells pay for excess probability. Use the accumulated
   value divided by past expected count plus eight, and a regional version
   with 120 km Gaussian weights out to 360 km and 32 added counts. The
   first issue starts with zero previous skill. The rule may change at
   each two-year issue as the local record changes.
4. **Fit a bounded adjustment.** For features x, let
   `t = sigmoid(b + w·x)`. Normalize `H × exp(t log(G/H))` over every cell.
   Zero weight reproduces history and unit weight reproduces Direct 3D.
   Compute the derivative of the [smooth score](direct.md#how-the-learning-loop-works)
   with respect to each logit, including the changing cutoff and global
   normalization. Project those derivatives through the pinned Makoto
   affine learner in two groups of 16 and 10 inputs. Each fit uses the
   mean of observed and expected counts as weights and divides its target
   by those weights. Average the two directions, pool periods by event
   count, and use a bounded, decaying step.
5. **Choose the stopping point.** Train on 45,165 targets in 2002–15.
   Start with 50% everywhere. The initial 16-step run peaked at its last
   step, so we extended validation to 40 updates before the new replay.
   Select the maximum of mean log gain plus the change in the exact
   top-5% hit fraction on 24,665 events in 2016–23. Adaptive 3D chose
   16 updates. Adaptive 30 km chose 13. Refit from zero on all 69,830
   earlier targets for those many updates, then freeze both maps.

On validation, history had 21,593 hits, the rolling Direct 3D maps had
21,653 and Adaptive 3D had 21,620. The respective log gains over history
were 0, +0.02283 and +0.02533. A uniform 50% adjustment had 21,583 hits
and +0.01735. The model chose a compromise between probability and
coverage during development, and the hit advantage over history did not
persist. A genuinely new period would be needed to confirm any advantage.

## Reproduction

Use Node 24, Python 3, Rust 1.94 or later, and the pinned Makoto source.
Normal site builds read the published assets offline. The first full
research run may need the network for the archived inputs.

```sh
sh scripts/setup-makoto.sh
npm run trust
cargo test --release --locked --manifest-path research/footprint/Cargo.toml
node scripts/kamchatka-diagnosis.mjs --check
npm test
npm run build
```

The [training code](../research/footprint/src/trust.rs) reads pre-2024
records. The command rebuilds both caches, then runs the
[paired scorer](../scripts/score-trust.mjs) and the retrospective diagnosis.
Use `trust-dev` after preparing the snapshots to work on earlier years
without reading the issued snapshot. Rerun preparation after changing the
inputs or base model. No training step reads the replay scores.

- [Model](../public/data/trust-model.json) contains coefficients, inputs,
  earlier issue counts, the validation trace and uniform-weight comparisons.
- [Maps](../public/data/trust.bin) has three little-endian Float32 arrays,
  each with 73,336 entries, in order of Adaptive 3D, Adaptive 30 km and
  3D geometry weight.
- [Contributions](../public/data/trust-factors.bin) has six Float32 logit
  terms per cell followed by the 30 km weights. Add the model intercept
  and apply the logistic function to reconstruct the 3D weights.
- [Scores](../public/data/trust-score.json) records hashes, paired scores,
  intervals, weight bands and the three retrospective regions.
