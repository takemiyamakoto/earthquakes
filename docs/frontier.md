# Why the hit and log scores disagree

**The new Makoto Learn forecast, Frontier, beat 32 of 33 earlier maps on
both measures.** It missed tying the hit leader by one event. It earned
the highest mean log score against those earlier maps, with an uncertain
lead over depth statistics. A simpler new control tied the highest hit
count and scored slightly better than Frontier on log probability.

Open `#backtest?compare=frontier` to see these scores. The default replay now compares [Stable 3D](stable.md) with Combined. Switch between Frontier
and either earlier leader, show only disagreements, or select an event
to inspect its rank, estimated activity and fitted geometry contributions.
Open `#backtest?compare=frontier&cut=tonga` for the volume supplying the
3D inputs. The [live forecast](outlook.md) is unchanged.

![The 2024–25 forecast, observed epicenters and model comparisons](frontier.png)

## Why the earlier models won

Open `#backtest?compare=leaders` for the head-to-head replay. The
[diagnosis](../public/data/leader-diagnosis.json) uses the same 6,382
M4.8+ events, including repeats, and the same 3,667 of 73,336 equal-area
cells for each forecast. Both forecasts were fixed for two years.

**Hits depend on which cells cross the cutoff.** [Incremental depth](network.md)
and [Depth stats](density.md) each selected 181 cells the other excluded.
Incremental's set contained 86 events in 45 cells, against 26 events
in 21 cells. Of the 60 extra hits, 24 came from reaching more occupied
cells and 36 from repeat events. One cell near Amorgós accounted for 27.

- Network activity already had 5,699 hits, 15 more than Density activity.
  The Network 30 km fit added 11. Incremental depth added three more,
  all explained by four events in one East Pacific Rise cell counting
  separately. Depth stats lost 31 relative to its own activity map.
- Depth stats caught more events at 4% coverage (5,451 vs 5,441) and
  at 6% (5,859 vs 5,828). We kept the original 5% rule for scoring.
  The paired 95% range at 5% for Incremental's hit advantage was
  +0.277 to +1.969 percentage points.

**Log score uses the probability assigned to every observed epicenter.**
The 69,488 cells outside both selections contained 643 events. Depth
stats allocated 11.84% of global probability there and Incremental 10.80%.
That larger allocation contributed 59.21 nats and its distribution within
those cells another 15.74. The rest of the catalog cost Depth stats 6.29
nats, leaving a worldwide lead of 0.010759 nats/event. The 95% range
[−0.005566, +0.027825] includes zero. Counting only the first event per
cell and UTC month reversed that advantage to −0.000590 nats/event.
The extra events in active months therefore matter for both scores.

## One forecast from three learned quantities

The starting ideas are [two-part count models](https://doi.org/10.1016/0304-4076(86)90002-3),
[combined ranking and regression](https://doi.org/10.1145/1835804.1835928)
and the [area versus miss rate](https://doi.org/10.1111/j.1365-246X.2007.03676.x)
in earthquake forecast evaluation. Our implementation and the choice to
start with these two earlier leaders are exploratory. Previous experiments
had already inspected 2024–25, so no replay here is independent confirmation.

For every issue year from 2004 to 2024 in two-year steps, refit the
earlier [Network](../scripts/frontier-prepare.mjs) and [Density](../research/footprint/src/bin/mixture/rolling.rs)
maps on completed windows. Keep their established training schedules.
Their final outputs must match the published maps byte for byte. Historical
inputs include 505,197 USGS M4+ records from 1900–2023 and 2,546 earlier
NOAA reports. Extra activity features start in 1973. Use the atlas's
M4.8+ training catalog for outcomes to preserve its exact cell counts.
The two archival snapshots differ by four training records across three
windows. Never use outcome depth for routing.

The [inputs](../research/footprint/src/bin/frontier/inputs.rs) group 48
variables into three blocks of 16. The first describes the earlier maps,
activity and depth statistics. The second describes recurrence, magnitude
and regional activity with a 140 km Gaussian out to 420 km. The last
uses the [Direct volume](direct.md) fitted to 269,389 eligible depths in
4,048 curved components in the final window. It includes projected density,
changes from reshaping, width, thickness, dip, bend and interactions with
depth and recurrence. No external geology enters training.

1. **Active months.** Let y be the number of events and m the number of
   occupied months in a cell over two years. Start from the normalized
   geometric mean of the two earlier maps. Learn a multiplicative correction
   to its global share of occupied cell-months, using the residual
   `m − p Σm`. Include empty cells. Call the resulting distribution A.
2. **Events per active month.** Fit the fraction r of events beyond the
   first in a cell-month using a logistic model with residual `y − m − yr`.
   Then `1 / (1 − r)` estimates the multiplicity. Normalize `A / (1 − r)`
   across Earth for the event intensity distribution. This separates
   repeated activity from how often each cell becomes active.
3. **Ranking.** Start from Incremental depth. Learn a log adjustment near
   the 5% boundary. At each step, emphasize cells with predicted probability
   q near the current cutoff c using `exp(−0.5 (log(q/c)/0.60)²)`.
   Only this training component caps a cell at three events per pair.
4. **Reconciliation.** Choose the top cells from the ranking. Find the
   distribution closest to the event intensity in expected log loss
   subject to preserving those cells. Raise any selected probabilities
   below a common floor and lower unselected probabilities above the
   boundary until the moved mass balances. A relative gap of 0.000001
   preserves membership after Float32 rounding. Both metrics are then
   evaluated from the same normalized map.

[Makoto's affine search](../research/footprint/src/bin/frontier/learn.rs)
fits each residual with 4,000 systematic weighted draws per window.
Alternate the feature blocks and average the corrections across training
windows. In the measured fit, deep components increased the active-month
score but decreased expected repeats, holding other features fixed.
The [cell explanation](../research/footprint/examples/frontier_effects.rs)
zeros just the last block to show its contribution before global
normalization. It verifies all four intermediate arrays against the locked
forecast. The starting maps still contain their original geometry.

## Training and selection

Train on 40,586 events in 2004–15 and select on 24,665 in 2016–23.
The earlier maps update between completed pairs. The new correction stays
fixed during validation. This differs from the original studies' validation
with training stopped in 2015, which gave 21,920 Incremental and 22,062
Depth stats hits. Earlier results informed the design of the features and
the choice to let probability and ranking training stop separately.

[Selection](../research/footprint/src/bin/frontier/study.rs) tries 3, 6,
12 and 24 updates. Pick the probability fit by mean validation log score.
Pick the ranking fit and its strength (0, ⅛, ¼, ½ or 1) by log gain plus
the changes in event hit fraction and active-month hit fraction relative
to the starting map. Average pooled utility with the weakest three-pair
mean after dropping one validation pair. Three probability updates and
24 ranking updates at full strength won.

| Rolling validation | Frontier | Incremental | Depth stats |
| --- | ---: | ---: | ---: |
| 2016–17 | 5,095 | 5,048 | 5,107 |
| 2018–19 | 5,508 | 5,454 | 5,507 |
| 2020–21 | 5,848 | 5,809 | 5,827 |
| 2022–23 | 5,628 | 5,599 | 5,616 |
| Total hits | 22,079 | 21,910 | 22,057 |
| Frontier log gain, nats/event | 0 | +0.007004 | +0.006732 |

Refit on 65,251 events through 2023. The issue packet contains zero targets.
Freeze the maps, code and scorer before opening the replay in a separate
process. The controls use the same stopping schedule.

## What happened in 2024–25

Higher is better for hits and mean natural log probability per event.
The last two columns subtract each row from Frontier.

| Map | Hits | Mean log score | Δ hits | Δ log |
| --- | ---: | ---: | ---: | ---: |
| **Frontier** | **5,712** | **−8.197332** | 0 | 0 |
| Incremental depth | 5,713 | −8.208841 | −1 | +0.011509 |
| Depth stats | 5,653 | −8.198082 | +59 | +0.000750 |
| Original history | 5,585 | −8.299185 | +127 | +0.101853 |
| Previous mixture | 5,655 | −8.201149 | +57 | +0.003817 |
| Matched 30 km | 5,712 | −8.207489 | 0 | +0.010156 |
| Without geometry | 5,713 | −8.198458 | −1 | +0.001126 |
| Starting map | 5,713 | −8.196494 | −1 | −0.000838 |

- **Matched 30 km** replaces eligible depths before computing both earlier
  maps and the volume, then relearns all three corrections.
- **Without geometry** starts with Network activity and Depth stats,
  drops the volume block and refits. The one-hit loss and small log gain
  against this control do not establish an advantage for geometry.
- **Starting map** applies reconciliation directly to Depth stats using
  Incremental's original selection. It required no new learning. It tied
  the most hits and had the highest log score across the entire comparison.
  The added training improved validation performance against it on both
  metrics but lost on both in replay. We kept the original candidate.

Paired 95% ranges use 2,000 resamples of 5° × 5° regions by UTC quarter,
including empty blocks. They exclude model selection uncertainty.

| Frontier minus | Hit rate change in percentage points | Log gain in nats/event |
| --- | ---: | ---: |
| Incremental depth | [−0.351, +0.357] | [+0.003354, +0.020153] |
| Depth stats | [+0.251, +2.003] | [−0.009253, +0.010255] |
| Matched 30 km | [−0.128, +0.144] | [+0.001212, +0.018389] |
| Without geometry | [−0.174, +0.145] | [−0.002892, +0.005759] |
| Starting map | [−0.351, +0.357] | [−0.010424, +0.008400] |

The [complete score file](../public/data/frontier-score.json) covers 33
distinct earlier forecasts, three new controls and 108 shuffled-depth
diagnostics. Frontier beat all 108 shuffled maps on both metrics. Both
intervals favored it against 12 of the 33 earlier forecasts. Duplicated
maps are counted once. Active follow-up forecasts have different targets
and cannot be compared with a static two-year map.

### Later comparison

The [directional study](directional.md) finished after the Frontier lock.
A [separate check](../tests/frontier-directional.test.mjs) matches its
published static scores to the same catalog, grid, cutoff and two common
controls. Frontier exceeded all seven additional named results on both
measures. Several have identical scores. Its hit count exceeded all 999
directional shuffles, and its log score exceeded 983. This comparison uses
reported point estimates only and leaves the original comparison list intact.

### Sensitivity and examples

| Sample | Events | Frontier | Incremental | Depth stats | Δ log vs Incremental | Δ log vs Depth stats |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2024 | 2,678 | 2,427 | 2,430 | 2,412 | +0.007557 | +0.010672 |
| 2025 | 3,704 | 3,285 | 3,283 | 3,241 | +0.014366 | −0.006424 |
| First per cell and month | 4,175 | 3,664 | 3,674 | 3,643 | +0.008472 | +0.009061 |
| No earlier event in 100 km and 30 days | 2,873 | 2,433 | 2,445 | 2,413 | +0.001454 | +0.008886 |
| One per cell | 2,158 | 1,718 | 1,727 | 1,703 | −0.004990 | +0.004336 |
| Exclude exact 10 km reports | 3,406 | 3,210 | 3,224 | 3,191 | +0.023724 | +0.014748 |

Frontier gained 31 events in 16 occupied cells against Incremental and
lost 32 in 25 cells. Inspect ten gains on the southern Mid-Atlantic
Ridge at `#backtest/us7000mztq?compare=frontier` or three losses north of Severnaya Zemlya at
`#backtest/us6000q4di?compare=frontier`. At `#backtest/us7000patf?compare=frontier-stats`,
Frontier caught all 27 Amorgós events at rank 3,483. The 16 fitted terms
lowered its ranking score by 8.36%. Even the model without geometry
caught this cell. Excluding it changes the global log gain over Depth
stats to −0.000017. These examples were chosen after scoring.

The replay measures conditional event locations. It gives no event times
or hazard estimates, and the fitted concentrations cannot establish a
physical cause. A new prospective test would need unseen observations.

## Reproduction

Use Node 24 to run `npm run frontier:score` against the
[lock](../public/data/frontier-lock.json). The comparison needs the
committed earlier research maps. The website only needs the bundled assets.

For a complete refit in a clean checkout with Python 3, Rust 1.94 or newer
and Git with SHA-256 support, run the commands below. The temporary Network
driver uses a copy of the pinned sources. Its offline Cargo run reuses the
dependencies resolved by the preceding preparation steps.

```sh
sh scripts/setup-makoto.sh
npm run frontier
cargo test --release --locked --manifest-path research/footprint/Cargo.toml --all-targets
```

With cached inputs, run the `frontier` binary with `dev` to stop at
validation. The [model](../public/data/frontier-model.json) contains all
selection scores and learned coefficients. The four little-endian Float32
maps and four intermediate arrays follow its order and details fields.
The explanation stores three log contributions per cell in active-month,
multiplicity and ranking order. It never supplies features to a forecast.
