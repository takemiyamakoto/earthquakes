# Can learned 3D corrections improve on Combined?

**Residual 3D improved mean log probability over all 41 earlier forecasts
in the frozen comparison. Combined still caught three more events.**
Of 6,382 M4.8+ epicenters in 2024–25, Residual 3D caught 5,710 in the
highest-ranked 5% of Earth and missed 672. It beat 35 of the 41 on both
measures. The differences with Combined are too small to establish a
reliable improvement. These years have informed previous experiments.
This is an exploratory replay.

See the [direction check](direction-diagnosis.md) and the newer [Stable 3D forecast](stable.md).
Open `#backtest?compare=residual` to compare the maps on one globe. **Show only disagreements**
isolates all seven events whose hit status changed. Select any event for
its rank and the adjustments attributable to the new geometry terms.
Open `#backtest?compare=residual&cut=tonga` to inspect the learned volume.
The live forecast and registered tests are unchanged.

![Makoto Learn's fixed forecast and the 2024–25 replay on the same globe](residual.png)

## Why Combined beat Frontier

[Frontier](frontier.md) estimated the number of active months, the number
of repeats in those months and a separate ranking adjustment. Combined
already used Incremental depth's strong ranking and the broader distribution
from Depth stats. Frontier improved on this starting point by 169 hits and
0.007639 nats/event in 2016–23 validation. Two changes erased that advantage.

- **The cutoff moved.** Frontier replaced 123 of 3,667 selected cells. Only
  16 incoming cells contained earthquakes, adding 31 hits. The 25 occupied
  outgoing cells cost 32. The other swaps changed no hits.
- **Concentration mattered.** Frontier gained 30.98 total nats on the
  4,175 first events in each cell and UTC month. It lost 36.33 on 2,207
  later events. In cell 65,744 near Kamchatka, both maps caught all 86
  earthquakes across five active months. Frontier gave that cell about
  79% of Combined's probability. That cost 19.84 nats, more than the
  entire 5.35-nat loss. Removing the cell reverses the log result.
  See `#backtest/us6000qxfp?compare=frontier-initial`.

[Reconstruct both changes](../scripts/combined-diagnosis.mjs) separately
and average the two orders of replacement. Of Frontier's −0.000838
nats/event against Combined, changing the selected cells contributed
−0.000522 and changing intensity contributed −0.000317. The 95% block
range for the total difference was −0.010424 to +0.008400.

Switching on Frontier's explicit geometry terms with its learned weights
fixed gained seven hits and changed mean log probability by −0.000033.
The terms for active months and repeat counts had roughly opposite effects.
With a single event per cell-month, the seven-hit advantage became a one-hit
loss. See the [diagnosis](../public/data/combined-diagnosis.json). Regional
examples and exclusions were chosen after scoring. All regions remain in
the primary experiment.

## Results from one fixed map

Each two-year map assigns positive probability to every cell. Higher mean
natural log probability is better. A hit uses the global 3,667-cell cutoff
even for subsamples. Each repeated epicenter counts again.

| Map | Hits | Mean log probability | Residual 3D minus map, hits | Difference in nats/event |
|---|---:|---:|---:|---:|
| **Residual 3D** | **5,710** | **−8.196029** | 0 | 0 |
| Combined | 5,713 | −8.196494 | −3 | +0.000465 |
| Frontier | 5,712 | −8.197332 | −2 | +0.001303 |
| Incremental depth | 5,713 | −8.208841 | −3 | +0.012812 |
| Depth stats | 5,653 | −8.198082 | +57 | +0.002053 |
| History | 5,585 | −8.299185 | +125 | +0.103156 |
| Refit at 30 km | 5,710 | −8.205759 | 0 | +0.009730 |
| Refit without new 3D terms | 5,707 | −8.196091 | +3 | +0.000062 |
| Mute new 3D terms after training | 5,710 | −8.196163 | 0 | +0.000134 |

[All paired scores](../public/data/residual-score.json) include 41 earlier
forecasts, three new controls and 108 shuffled-depth diagnostics. Residual
3D exceeded every one of those maps on log probability. On hits, Combined,
Incremental depth and Frontier without its geometry inputs tied at 5,713.
Frontier and its fixed-depth control caught 5,712. Network at fixed depth
tied Residual 3D. The [directional study](directional.md) also reported
three extra variants and 999 shuffles with summary scores only. Residual
3D beat the three variants and 993 of those shuffles on both metrics.
Six shuffles had higher log scores.

The [Transfer study](../research/transfer/results/score.json) finished
after we froze the comparison. Its static task used the same catalog,
years, cells, area and log score. Residual 3D beat all four primary
Transfer maps, its three additional named variants and 979 of 999
shuffles on both measures. All 999 had fewer hits. Twenty had a higher
log score. The primary Transfer 3D fit scored 5,696 and −8.199982.
The separate task conditional on an earlier earthquake has different
targets and is excluded. This [supplementary check](../tests/residual-transfer.test.mjs)
leaves the original count of 41 unchanged.

We resampled 5° × 5° blocks by calendar quarter together for each pair
of maps 2,000 times. The central 95% ranges include zero for both measures
against Combined and each new control. Only 11 of the 41 earlier comparisons
favored Residual 3D throughout both ranges. These intervals describe
sampling variability and do not account for trying many methods.

| Residual 3D minus | Hit rate difference in percentage points | Mean log difference in nats/event |
|---|---:|---:|
| Combined | −0.149 to +0.034 | −0.001130 to +0.002066 |
| Frontier | −0.385 to +0.284 | −0.008434 to +0.011472 |
| Refit at 30 km | −0.144 to +0.165 | −0.004210 to +0.022734 |
| Refit without new 3D terms | −0.070 to +0.200 | −0.001199 to +0.001646 |
| Mute new 3D terms | −0.044 to +0.047 | −0.001058 to +0.001589 |

The [post-replay decomposition](../public/data/residual-diagnosis.json)
reconstructs both endpoints from the frozen inputs. Averaging the two
orders of changing intensity and selection gives +0.000724 nats/event
from intensity and −0.000259 from selection. Across 5,708 hits in common,
the net change was +15.99 total nats. The 667 shared misses contributed
−11.58 and the seven disagreements −1.44. This is why a better log score
could coexist with fewer hits. See [the calculation](../scripts/residual-diagnosis.mjs)
or open **Which events changed?** in the replay.

### Which changes came from geometry?

Residual 3D exchanged only 14 cells with Combined. Two incoming cells
added one hit each. Four outgoing cells cost five hits, including two
near Basotu, Tanzania (`#backtest/us7000qbp5?compare=residual`). That cell was also outside
when the new 3D terms were muted. A change of rank can reflect the global
cutoff even when the cell's own correction is zero.

Holding coefficients fixed and enabling the two geometry blocks moved
one occupied cell in and one out. In western China the rank improved from
3,819 to 3,486 (`#backtest/us7000m9rx?compare=residual-muted`). Off New
Zealand it fell from 3,503 to 4,492 (`#backtest/us6000nymi?compare=residual-muted`).
A separate refit without those terms also changed the activity coefficients.
Against that refit geometry added five hits and cost two. Its net three-hit
gain vanished when counting just one event per cell-month.

### What if only one geometry block is muted?

To check which features mattered, I also disabled each block separately
after inspecting the scores. This leaves the fitted coefficients fixed.
Both endpoint maps reproduced exactly. These extra diagnostics were
never candidates for selection and are outside the frozen comparison.

| Inputs in the correction | Hits | Mean log | Hits, first per cell-month | Mean log, first per cell-month |
|---|---:|---:|---:|---:|
| Both 3D blocks | 5,710 | −8.196029 | 3,671 | −8.318480 |
| Direct terms only, transport muted | 5,711 | −8.195622 | 3,672 | −8.318316 |
| Transport only, Direct terms muted | 5,709 | −8.196469 | 3,670 | −8.317780 |
| Both muted | 5,710 | −8.196163 | 3,671 | −8.317617 |

Every row retains the activity and depth block. Turning on the transport
contrasts alongside the Direct terms cost one hit and 0.000407 nats/event.
Turning on the Direct terms alongside transport gained one hit and
0.000440 nats/event. The directions match the validation results below.
With only one event per cell-month the highest mean log score was with
both sets of added geometry features muted. There is little evidence for
a general advantage from the new transport features.

### How much depended on repeats?

| Sample | Events | Residual 3D | Combined | Mean log difference |
|---|---:|---:|---:|---:|
| 2024 | 2,678 | 2,428 | 2,430 | −0.000587 |
| 2025 | 3,704 | 3,282 | 3,283 | +0.001225 |
| First per cell-month | 4,175 | 3,671 | 3,674 | −0.000261 |
| Excluding exactly 10 km | 3,406 | 3,221 | 3,224 | +0.005164 |
| Amorgós cell | 27 | 27 | 27 | −0.016719 |

Residual 3D gained 2.96 total nats against Combined. One Kamchatka cell
with 134 events contributed +5.04 (`#backtest/us6000m579?compare=residual`). Removing
that cell alone takes the mean to −0.000332. In that cell the new geometry
terms actually reduced probability compared with muting them. The full
model's improvement there came from the other adjustments. Keeping only
the first event per occupied cell across both years gives −0.004317
nats/event over 2,158 cells. Excluding events with a predecessor within
100 km in the preceding 30 days gives −0.000542 over 2,873 events.
The pooled gain depends on repeated activity, and evidence of extra
predictive value from the 3D geometry remains weak.

## How Makoto Learn adjusts Combined

At each January issue from 2004 to 2024 in two-year steps, rebuild
[Depth stats](density.md) and [Incremental depth](network.md) from
completed periods. Combined takes its probabilities from Depth stats
and its top 5% of Earth from Incremental depth. The new fit learns a
separate correction to each map before [reconciling](../research/footprint/src/bin/frontier/learn.rs)
them. Reconciliation moves just enough probability across the cutoff
to preserve the ranking model's selection. The resulting distribution
supplies both scores. With both corrections off, the 2024 map must
match the published Combined map byte for byte.

The [archived M4+ ComCat data](../data/footprint-history.meta.json)
include 505,197 USGS M4+ epicenters from 1900–2023. The earlier maps
also inherit 2,546 older NOAA reports. The final 3D fit uses 269,389
eligible depth records since 1973 in 4,048 curved components. Count M4.8+ targets from
the [atlas training snapshot](../scripts/footprint_split.py) by
epicenter alone, including repeats. Keep all 73,336 equal-area cells,
including empty cells. Each issue uses only earlier observations and
stays fixed for two years. The 2024 training packet has zero targets.

### Three blocks of 16 features

1. **Activity and depth statistics.** [Integrate](../research/footprint/src/bin/residual/time.rs)
   two Omori decay curves over the forecast interval for sources in the
   previous decade. The time offset is 0.1 day, with decay exponents
   1.15 and 1.45. Weight a source of magnitude M by
   `10^(0.8 × (min(M, 8) − 4.8))`. Spatial width also increases with
   magnitude to a maximum of 130 km.
   Compare these estimates with Depth stats and add recent counts,
   persistence, magnitude mix, depth coverage, deep share and spread.
2. **Transport through curved geometry.** For each [Direct](direct.md)
   seed, [integrate](../research/footprint/src/bin/residual/volume.rs)
   192 mirrored, unit-variance Gaussian samples along both fitted axes
   and through the thickness of its quadratic surface. Keep samples at
   0–700 km depth and redistribute each component's mass among them.
   Compare each projected sample with eight equally spaced bearings at
   the same great-circle distance from the component center. This holds
   mass, distance and activity constant while testing direction. Contrast
   density, thickness, elongation, depth, bend and activity. Five more
   terms test directions toward nearby components within 200 km using
   midpoint overlap, normal alignment and differences in activity.
3. **Earlier geometric evidence.** Reuse [Frontier's last block](../research/footprint/src/bin/frontier/inputs.rs),
   including the change from Direct's forecast-trained reshaping,
   component dimensions, dip, bend and interactions with recurrence and
   depth statistics. This experiment learns how to weight the geometry.
   It leaves the earlier fitted surfaces fixed.

[Subtract local means](../research/footprint/src/bin/residual/features.rs)
weighted by Depth stats on an overlapping 5° grid. Subtract half the
mean for the first block to retain broader activity trends. Clip inputs
to ±3. Default depths are excluded from geometry fits. No external
geology enters them.

### Training and selection

[Fit each completed pair separately](../research/footprint/src/bin/residual/fit.rs).
For probability, use all observed events. For ranking, cap each cell at
three events and focus on cells near Incremental depth's original
cutoff using a Gaussian of width 0.55 in log probability. For observed
count `y`, current expected count `e` and `w = (y + e) / 2`, regress
`100 × (y − e) / w` with weight `w` times the focus factor.
[Makoto Learn's affine search](../research/patches/src/regress.rs)
uses 4,000 systematic weighted draws and a ridge penalty of 12% of
total weight per coefficient. Cycle twice through the blocks, adding
0.45 times each fitted slope after undoing the factor of 100.

Average the predicted log corrections across training pairs for each
cell. Shrink each average toward zero by one estimated standard error
and clip to ±0.55 before scaling. This limits the influence of a single
period. Multiply each starting probability by the exponential of its
scaled correction and normalize each map before reconciliation.

[Train](../research/footprint/src/bin/residual/study.rs) on 40,586 events
in 2004–15. Hold the correction fits fixed over 24,665 events in 2016–23
while the earlier maps continue updating. Test multipliers of 0, ¼, ½,
1 and 1½ independently for probability and ranking. For each combination,
add the gains over Combined in mean log probability, event hit fraction
and occupied cell-month hit fraction. Average that pooled score with
the lowest score after dropping any one validation pair. Choose the
highest average and refit on all 65,251 events through 2023.

The [validation record](../public/data/residual-model.json) selected 1½
for intensity and ½ for ranking. Makoto learned the 48 coefficients of
each correction per training pair before these scale checks. The selected
map caught 21,924 of 24,665 validation events versus 21,910 for Combined,
with +0.000600 nats/event overall. Hits improved in every pair. The log
gain came from the first two pairs, a sign of limited stability even
before evaluating 2024–25.

| Validation | Events | Cells exchanged | Extra hits | Mean log difference |
|---|---:|---:|---:|---:|
| 2016–17 | 5,726 | 13 | +7 | +0.001564 |
| 2018–19 | 6,162 | 10 | +1 | +0.001183 |
| 2020–21 | 6,532 | 9 | +1 | −0.000030 |
| 2022–23 | 6,245 | 14 | +5 | −0.000199 |

### Where the validation improvement came from

A [separate diagnostic](../research/footprint/examples/residual_validation.rs)
reproduced each validation pair at the recorded scales and then zeroed
one feature block at a time. This breakdown was made after the replay
and did not select the forecast.

| 2016–23 check | Hits | First per cell-month | Log gain over Combined |
|---|---:|---:|---:|
| Combined | 21,910 | 14,785 | 0 |
| Residual 3D | 21,924 | 14,794 | +0.000600 |
| Refit the activity and depth block alone | 21,916 | 14,790 | +0.000400 |
| Both geometry blocks muted | 21,915 | 14,789 | +0.000347 |
| Curved vs radial transport muted | 21,925 | 14,795 | +0.000683 |
| Direct 3D features muted | 21,914 | 14,788 | +0.000374 |

In validation the earlier Direct 3D features carried the geometry gain.
Muting them cost ten hits. Muting only the new directional contrasts
added one hit. Shrinkage and the selection cutoff make the contributions
interact, so single-block differences need not add to the joint effect.

### What the controls isolate

- **Fixed depth** puts the same eligible events at 30 km, rebuilds both
  starting maps and the geometry, and relearns the corrections.
- **Activity and depth statistics only** refits the correction with just
  the first block. **Muted geometry** uses that block's coefficients
  from the full fit and omits both geometry blocks at prediction time.
  Both retain the original starting maps, including their depth
  information. The comparisons isolate added geometry in the correction.

All controls use the selected multipliers. Earlier experiments already
examined 2024–25, so the replay is exploratory. The model estimates
locations conditional on an event. It cannot establish physical causes,
event times or hazard.

## Reproduce the fit

Use Node 24, Python 3, Rust 1.94 or newer and Git with SHA-256 support.
From the repository root, prepare the historical inputs and rolling maps.

```sh
sh scripts/setup-makoto.sh
npm run prepare:direct
cargo run --release --locked --manifest-path research/footprint/Cargo.toml -- prepare-trust
cargo run --release --locked --manifest-path research/footprint/Cargo.toml --bin mixture -- prepare
node scripts/frontier-prepare.mjs
```

With those inputs cached, run the tests and validation, then refit.

```sh
cargo test --release --locked --manifest-path research/footprint/Cargo.toml --bin residual
cargo run --release --locked --manifest-path research/footprint/Cargo.toml --bin residual -- dev
cargo run --release --locked --manifest-path research/footprint/Cargo.toml --bin residual -- fit
```

`dev` stops at validation and writes `.cache/footprint/residual-dev.json`.
`fit` records the trials, coefficients and array order in
`public/data/residual-model.json`. The maps in `residual.bin` and
pre-reconciliation log corrections in `residual-effects.bin` use
little-endian Float32. Once `residual-lock.json` exists, refitting
checks these three files byte for byte without overwriting them.

To reproduce the retrospective block comparisons, run the following
after the fit. The Rust example never reads replay outcomes. It verifies
the full and muted forecasts byte for byte before writing two diagnostic
arrays into the ignored cache. The Node command reports their scores and
leaves all public maps and fitted coefficients unchanged.

```sh
cargo run --release --locked --manifest-path research/footprint/Cargo.toml --example residual_validation
node scripts/residual-diagnosis.mjs --blocks
```

The original run used an isolated copy of the pinned Makoto crates, cached
earlier maps and historical inputs. The evaluation catalog was absent
during fitting. The [scorer](../scripts/score-residual.mjs) wrote the
[lock](../public/data/residual-lock.json) with `--freeze` before it opened
the evaluation catalog. A second fit reproduced the model, all four
maps and cell adjustments exactly. Keep the lock in place for replication.

```sh
npm run residual:score
node --test tests/combined-diagnosis.test.mjs tests/residual-*.test.mjs
```

`npm run residual` runs preparation, fitting and scoring together. To
replay only, the score command above uses the archived forecasts and the
fixed catalog. The changes shown on the globe use four arrays with one
value per cell, in order of intensity correction, ranking correction,
and the difference in each correction from the muted fit. The display
converts log adjustments to percentages before normalization. Hit status
and mean log probability always use the same final normalized map.
