# Choosing a 3D fit by its forecast performance

The [Direct 3D experiment](direct.md) learns from forecast errors. Its
[Adaptive 3D follow-up](trust.md) learns a weight for each cell.
Open `#backtest?compare=history` on the globe for this earlier search.
**Trained 3D** is the forecast selected here.
The question above the map buttons lets you compare it with earthquake
history, the [first fit](footprint.md) or a control that discards depth
variation. **Show only disagreements** filters the timeline and globe to
events where one map had a hit and the other missed.

This is an **exploratory replay**. We had already inspected 2024–25,
including the first model's errors. The code selects the new fit using
only earlier years. The selection metric follows the original 5% test.
We kept both years together and held each map constant. The experiment
estimates locations conditional on an M4.8+ earthquake occurring. It
establishes neither timing nor physical causes. The live model is unchanged.

![The learned volume and the recorded events beneath Tonga and Kermadec](discovery.png)

## What changed in the replay

A hit means the observed epicenter fell in one of the forecast's 3,667
highest-ranked cells, 5% of 73,336 equal-area cells rounded up. A cell
spans about 83 km. Even the best-ranked cells can have zero events.

| Map | Hits | Misses | Share inside | Log score vs history, nats/event |
| --- | ---: | ---: | ---: | ---: |
| History only | 5,585 | 797 | 87.5% | 0 |
| First 3D fit | 5,533 | 849 | 86.7% | +0.0112 |
| Trained 3D | 5,570 | 812 | 87.3% | +0.0153 |
| Fixed depth | 5,562 | 820 | 87.2% | +0.0199 |

The trained forecast recovered 76 hits and lost 39 compared with the
first fit. It gained 30 and lost 45 against history. Its shaded area
contained 86.4% of its probability. Of the 3,667 cells, 2,022 went empty.
Its hit rate difference from history was −0.24 percentage points, with a
95% block interval of −0.77 to +0.24.

The full probability score rewards assigning more probability to observed
locations, even when their ranks stay on the same side of the cutoff.
The new fit improved this score against history by **+0.0153 nats/event**
(95% block interval +0.0066 to +0.0230). The improvement shrank with
less weight on repeated activity. Using the same eligible locations with
every depth set to 30 km also improved on history. Trained 3D beat that
control by eight hits, with a hit rate interval of −0.46 to +0.63 points.
Its log score difference from that control was −0.0046 nats/event
(−0.0130 to +0.0041). The comparison gives **no clear advantage to
measured depth**. The control shares the sample, the selected configuration
and the fitting procedure. It still reflects which locations had usable depths.

| Subset | Events | Trained 3D | History | Log gain vs history |
| --- | ---: | ---: | ---: | ---: |
| 2024 | 2,678 | 2,380 | 2,394 | +0.0114 |
| 2025 | 3,704 | 3,190 | 3,191 | +0.0182 |
| First per cell per month | 4,175 | 3,572 | 3,585 | +0.0062 |
| Excluding exact 10 km | 3,406 | 3,182 | 3,201 | +0.0284 |

[Scores](../public/data/discovery-score.json) include paired resampling
intervals for each comparison, over 5° × 5° regions by calendar quarter.
We draw 2,000 samples including empty blocks and keep the paired
predictions together. These intervals exclude uncertainty in fitting,
selecting the model and catalog revisions.

## Why the first fit lost 52 hits

The first forecast optimized the likelihood of observed locations over
the whole map. The page counted events above a rank cutoff. These
measures can move in opposite directions. At 5%, the first fit replaced
197 cells. Only 27 of the added cells held events (43), compared with 51
of the removed cells (95). The median distance from a lost epicenter to
the first model's shaded area was 19.6 km. The difference was −24 hits at
4% area and +15 at 6%. These are sensitivity checks made after scoring.
The primary cutoff stays at 5%.

For example, the M6.2 near Macquarie Island at 57.7718°S, 157.7252°E
on July 26, 2025 was in the last cell accepted by history, rank 3,667.
The first fit raised its probability by about 3%, but other cells rose
more. It fell to rank 3,679. That one cell held eight events.
Two regional blocks near Kamchatka in July–September 2025 contributed
68.19 of the first fit's total 71.21 net nats. Removing them after the
fact leaves +0.00051 nats/event. See the [diagnostics](../public/data/footprint-diagnosis.json).

The original model also relearned its history coefficients when geometry
was added. Holding all four geometry inputs at their training means left
5,569 hits, 16 below the history baseline. We kept those coefficients fixed,
restored the four inputs in every possible order and reranked Earth at each
step. The average marginal changes sum to the remaining −36 hits.

| Restored original input | Change in hits | Change in log score |
| --- | ---: | ---: |
| Projected density | +2.25 | +0.01877 |
| Share below 70 km | −33.92 | +0.00438 |
| Dip | +3.75 | +0.00582 |
| Curvature | −8.08 | −0.00792 |

The largest negative contribution to hits came from the deep fraction.
Restoring it last changed 5,572 hits to 5,533. This [calculation](../public/data/footprint-attribution.json)
describes the model's response to replacing inputs. Correlated features
can yield unrealistic combinations at their means. We cannot infer what
would happen if a physical structure changed. These post hoc calculations
are independent of the new model search.

## How Makoto learned the new volume

1. **Fit a family of 3D structures.** For each two-year period starting
   in 1996, 1998, …, 2024, use only observations strictly before January 1
   of its first year. Keep M4+ USGS events from 1973 onward with depth
   between 0 and 700 km, excluding the atlas's default depths. Divide
   WGS84 Earth-centered points at the median along the longest principal
   direction until each group has at most 96, 288 or 864 events.
2. **Learn local shape.** In each group's own frame makoto-learn fits
   height on two coordinates, their squares and product using the
   [weighted affine search](../research/patches/src/regress.rs). Keep
   a bend only if it reduces residual spread or leaves it unchanged.
   Each component has a Gaussian thickness and two along-surface spreads.
   We test the fitted long-axis spread and 1.5 times that spread. Omit
   groups with original spread over 600 km to limit bridging large gaps.
   Weight each retained group by its share of all eligible records.
3. **Project the volume.** Integrate each component with deterministic
   low-discrepancy quadrature over its three Gaussian coordinates, using
   256 + round(1,048,576 × weight) points. Keep depths 0–700 km. Per cell
   compute log(1 + cell count × projected mass), its difference from the
   same transformation of a 45 km smoothed map of the eligible epicenters,
   the share deeper than 70 km, dip and log curvature. The last three
   are mass-weighted sums divided by mass plus one uniform cell's share.
   The globe shows the same mixture. The chosen display contour never
   enters the forecast.
4. **Learn a correction to history.** Keep the [history forecast](footprint.md)
   fixed. Makoto proposes nonlinear terms combining the five inputs.
   Fit their weights using event counts and the expected mass of every
   cell, including empty cells. Multiply each history probability by
   exp(strength × fitted log correction), then normalize across Earth.
   Test strengths of 25%, 50%, 75% and 100%.
5. **Select before replay.** Fit coefficients on periods from 1996–2015.
   Use the last four of those years to choose how many nonlinear terms to
   retain. Freeze the coefficients for four validation periods in 2016–23,
   rebuilding the geometry and history inputs from earlier events for
   each. Choose the most validation hits, breaking ties by log score.
   The winning configuration used up to 96 events, fitted spread and full
   strength. Its 21,645 hits beat history by 39 of 24,665 events. The
   changes by two-year period were +41, −1, +3 and −4. The apparent gain
   came mostly from the first period and is subject to selection bias.
6. **Refit through 2023.** Use 1996–2017 for proposals and 2018–23 to
   determine the number retained before estimating final coefficients
   on both periods. The final history probabilities match the original
   history map byte for byte. Three nonlinear terms survived for geometry.
   Of 269,389 eligible depths, 266,237 contributed to 4,048 retained
   components. 3,939 retained bending. The original 355 components used
   53,096 eligible M4.8+ records from 1990–2023. The support, sample,
   projection and calibration all changed, so the comparison to the
   original cannot isolate a single design choice.

The [training program](../research/footprint/src/discovery.rs) sees only
the pre-2024 files. The [scoring program](../scripts/score-discovery.mjs)
checks the exact history map, catalog digest and reconstructed probabilities.
The [model export](../public/data/discovery-model.json) records all 24
validation results and final coefficients.

## Inspect a decision on the globe

- Open `#backtest?compare=original&cut=tonga` to zoom in on Tonga. Select
  **Trained 3D vs first fit** and alternate the map buttons to compare
  volumes at the same location.
- Open `#backtest/us6000pxvx?compare=original` for the March 2025 M6.5 near
  Jan Mayen. Its cell rose from rank 3,783 to 3,419.
- Open `#backtest/us6000qvbw?compare=first` for the Macquarie Island example.
- Open **How Makoto changed this cell** on a trained forecast event.
  The [browser](../src/discovery.ts) averages contributions over the 32
  subsets of the five features using Shapley weights. The feature bars
  plus the globally normalized offset add up to the log probability ratio
  of the trained map to history. The comparison to history stays fixed
  even when the two rank labels compare a different pair.

## Reproduce

The [input notes](footprint.md#inputs-and-time-separation) give the archive
coverage and limitations. With Node 24, Python 3 and the pinned Rust setup,
run the following from the repository root.

```sh
sh scripts/setup-makoto.sh
npm run discover
cargo test --release --locked --manifest-path research/footprint/Cargo.toml
npm test
npm run build
```

The original audit reproduces both original maps exactly before calculating
the 16 subsets. Discovery exports three contiguous little-endian Float32 maps
in order of trained 3D, history, fixed depth. The feature file stores five
Float32 inputs per cell. The explanation step checks the geometry against
the exported volume before writing these inputs. Run
`node scripts/score-discovery.mjs` to repeat just the evaluation offline.
