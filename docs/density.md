# Learning where earthquakes recur

**Density 3D improved on the original history map. It did not beat fixed
depth on both measures.** Training on earlier years gave 3D a 96-hit lead
over fixed depth. In 2024–25 that became a 29-hit deficit. The 3D map
retained a small, uncertain log-score gain. Depth summaries without a
fitted surface did a little better than the full model on both measures.

The [local mixture](mixture.md) now combines three maps from this study.
Open `#backtest?compare=density` to revisit Density 3D. Switch between forecasts, show
only disagreements, or select an earthquake to inspect its rank and
the terms in its cell's forecast. To see the 3D fit beneath Tonga, open
`#backtest?compare=density&cut=tonga`. The blue volume is the
[Direct 3D fit](direct.md) used by the model. The controls display that
same volume for comparison. A curved concentration of catalog points
cannot establish a geological cause or a unique fault.

![A missed earthquake near Amorgós and the fitted terms in its cell](density.png)

## Fixed worldwide map, January 2024 through December 2025

All 6,382 M4.8+ epicenters count, including repeats and default depths.
The map assigns a conditional probability to every cell given an event
somewhere on Earth. We rank the 73,336 equal-area cells and count events
inside the top 3,667 (5%). Every cell, including those outside that set,
contributes to normalization. Log score averages the natural log of the
probability at each observed epicenter. Higher is better. These forecasts
estimate neither event times nor hazard.

| Forecast | Hits | Misses | Hit rate | Mean log score | Gain over original history |
| --- | ---: | ---: | ---: | ---: | ---: |
| Original history | 5,585 | 797 | 87.51% | −8.29919 | 0 |
| Activity | 5,684 | 698 | 89.06% | −8.21437 | +0.08482 |
| Fixed 30 km | 5,681 | 701 | 89.02% | −8.20647 | +0.09272 |
| Depth statistics without fitted surfaces | 5,653 | 729 | 88.58% | −8.19808 | +0.10110 |
| **Density 3D** | **5,652** | **730** | **88.56%** | **−8.20397** | **+0.09522** |

Scores are in nats per event. The table below subtracts each comparison
from Density 3D. The 95% intervals resample 5° × 5° blocks by UTC calendar
quarter 2,000 times, including empty blocks. They omit uncertainty from
repeated experimentation and revisions to the catalog.

| Comparison | Gained / lost | Hit rate change in percentage points [interval] | Log gain [interval] |
| --- | ---: | ---: | ---: |
| Original history | 141 / 74 | +1.05 [+0.40, +1.74] | +0.09522 [+0.05841, +0.13447] |
| Activity | 27 / 59 | −0.50 [−1.52, +0.15] | +0.01040 [−0.00477, +0.02560] |
| 30 km | 27 / 56 | −0.45 [−1.45, +0.17] | +0.00250 [−0.01086, +0.01753] |
| Depth statistics | 18 / 19 | −0.02 [−0.25, +0.19] | −0.00589 [−0.01511, +0.00381] |

The [network study](network.md) remains a stronger reference on hits.
Density 3D caught 48 fewer events than Connected 3D, 58 fewer than its
30 km control and 61 fewer than its secondary incremental model. Relative
log scores were −0.00116, +0.00897 and +0.00487 respectively. No earlier
map has been replaced in those experiments.

### Which results survived the sensitivity checks?

| Sample | Events | History | Activity | Fixed | Depth stats | 3D | 3D log gain vs fixed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2024 | 2,678 | 2,394 | 2,418 | 2,420 | 2,412 | 2,409 | +0.00445 |
| 2025 | 3,704 | 3,191 | 3,266 | 3,261 | 3,241 | 3,243 | +0.00109 |
| First per cell per UTC month | 4,175 | 3,585 | 3,657 | 3,649 | 3,643 | 3,644 | +0.00027 |
| Exclude exact 10 km reports | 3,406 | 3,201 | 3,220 | 3,219 | 3,191 | 3,199 | +0.00460 |

Counting one event per cell-month cut the deficit against fixed depth
to five hits and reversed the log gain over Activity to −0.01310.
Excluding exact 10 km reports also reversed the hit advantage over
original history. Evaluation depth is used only for that sensitivity cut.

### What moved the cutoff?

At `#backtest/us7000patf?compare=density-fixed`, the M4.8 on 2 February
2025 at 36.6529° N, 25.6674° E fell in cell 58,440 near Amorgós, Greece.
That cell held 27 events, all missed by Density 3D and caught at fixed
depth. The 3D map ranked it 3,894 and the control ranked it 3,619. The
3D model assigned 0.87 times as much probability there. The difference
in log probability decomposes into −0.022 from the projection, −0.161
from component geometry, −0.002 from activity on the components, −0.006
from local depth statistics and +0.051 from clipping and normalization.
The [exporter](../research/footprint/examples/density_effects.rs) reproduces
the three issued maps byte for byte before writing those terms. They
include differences in fitted coefficients and their inputs. The comparison
against depth summaries retrains the model to isolate the additional value
of surface features.

In the [earlier Kamchatka case](kamchatka-diagnosis.md), Density 3D
caught 685 of 707 events against 681 for fixed depth and 675 for Activity.
Its average log score was 0.02225 nats/event below fixed depth. The
13-event cell 64,841 stayed outside all three maps. This time the global
hit deficit against fixed depth came from elsewhere. Both regional examples
are descriptive and were identified after examining results. The training
rule has no regional exceptions.

## Design and research basis

- [Kagan and Jackson (2012)](https://doi.org/10.1111/j.1365-246x.2012.05521.x)
  studied adaptive smoothing for global seismicity.
  [Werner et al.](https://arxiv.org/abs/0910.4981) studied smaller
  earthquakes and nearest-neighbor smoothing in California. Here, with
  cells about 83 km across, the support measure is the number of distinct
  active source months. A source with m active months gets Gaussian width
  90 / √(m + 1) km clipped to 16–65 km. Another kernel uses 24 km.
  Both distribute one unit per source over nearby cell centers.
- [Helmstetter and Werner (2012)](https://doi.org/10.1785/0120120062)
  used temporal medians to reduce sensitivity to bursts.
  [Taroni and Akinci (2021)](https://doi.org/10.3390/app112210899)
  studied information retained in clustered events. We retain raw rates
  alongside channels with one total unit per occupied cell-month, active
  years, recent activity and regional magnitude mix. This is a new
  implementation inspired by these papers. Its bandwidth and weights
  were not established by them.
- The [original historical inputs](footprint.md#inputs-and-time-separation)
  include 505,197 USGS M4+ epicenters from 1900–2023 and 2,546 earlier
  NOAA reports. We reuse the published history map exactly. The additional
  features use 485,534 events from 1973–2023. The [Direct model](direct.md)
  uses 269,389 eligible depths after exclusions and learns how to reshape
  4,048 curved components from forecast errors. No external slab or plate
  data enter the model.
- For each two-year issue from 2002, the two [rolling snapshots](trust.md)
  contain the same activity prior and targets. Inputs stop before issue.
  The new [learner](../research/footprint/src/bin/density/learn.rs)
  estimates a multiplicative correction for activity, then a separate
  correction for geometry on top of that shared activity map. Each stage
  uses two alternating blocks of 16 [features](../research/footprint/src/bin/density/fields.rs).
  The second stage learns interactions between geometry, depth support,
  recurrence and historical density. The matched control assigns the same
  eligible events 30 km before fitting its geometry and computing depth
  statistics. The underlying Direct snapshots retain their original
  independently chosen five and six updates. The new training schedule is
  identical across arms. A separate diagnostic removes every surface term
  and refits on local depth summaries with that same schedule.
- For cell probability p, observed count y and expected count e = Np,
  Makoto's affine search fits 100(y − e)/w with w = (y + e)/2. Regression
  weights multiply w by 1 + f exp(−log²(p/c)/2), with c the cutoff probability.
  Focusing on the boundary increases the weight of both occupied and
  empty cells there. Each two-year period contributes one regression
  with 4,000 systematic weighted draws and ridge 0.035N. Average the
  coefficients across periods, divide by 100 and step by
  0.45 / √(1 + 0.04t) at update t starting at zero. Clip each stage’s log
  adjustment to ±2.5, exponentiate, multiply and normalize worldwide.
- Fit on 45,165 targets from 2002–15. Both stages share these rows. Choose
  stopping points and f (0 or 3) by mean log gain plus twice the exact
  top-5% hit fraction on 24,665 targets in 2016–23. Average the criterion
  equally over measured and constant depth for a common second-stage
  schedule. The depth-statistics diagnostic has no vote. Selection gave
  64 activity updates and 32 geometry updates, both with f = 3. Refit on
  all 69,830 pre-2024 targets. The final snapshot has zero target counts.

| Validation map | Hits | Log gain vs original history |
| --- | ---: | ---: |
| Original history | 21,593 | 0 |
| Activity | 21,953 | +0.09263 |
| 30 km | 21,967 | +0.10157 |
| Depth statistics | 22,062 | +0.09910 |
| Density 3D | 22,063 | +0.10391 |

Of the 96 extra validation hits over fixed depth, 66 came in 2018–19.
The log difference favored 3D in two of four windows. These are selection
results. The years have been studied before, including when choosing
Direct settings. Although the maps were locked before this replay,
2024–25 is an **exploratory** comparison. A genuinely new period would
be needed to establish a reliable improvement.

### Separate check on earlier years only

The [hurdle diagnostic](../scripts/recurrence-check.mjs) separates the
probability of at least one event from the conditional number of
additional events. It fits logistic and Poisson regressions with ridge 100
using the same 2002–15 targets, earlier occupied periods, history and
the Direct snapshots. Validation spans 2016–23. Compared with its own
fixed control, the 3D variant caught 21,750 versus 21,654 events. The
96-hit difference happens to match the main experiment. Only seven
additional occupied cell-periods were covered (6,834 versus 6,827).
It lost on log score in every pair. Its gain over original history was
+0.02361 against +0.03833 for fixed depth and +0.02539 for activity
(21,674 hits). There was no further replay of this alternative. An
occupied cell can include independent events as well as aftershocks.

## Reproduce

Use Node 24 for `npm run density:score`. The [scorer](../scripts/score-density.mjs)
verifies the [lock](../public/data/density-lock.json) and historical
references, then writes the [paired report](../public/data/density-score.json).
The [model](../public/data/density-model.json) gives all trial scores and
final weights. [Five probability arrays](../public/data/density.bin) use
little-endian Float32 in the order listed in the model. The separate
[effects](../public/data/density-effects.bin) file contains the five
log differences per cell in the order described above.

For a full refit use a clean checkout with Python 3, the pinned Makoto
source and Rust 1.94 or later. It verifies exact agreement when a lock
exists. With the rolling snapshots prepared, the development command
reads only issues through 2022. The original one-time freeze used
`node scripts/score-density.mjs --freeze` and refuses to overwrite a lock.

```sh
sh scripts/setup-makoto.sh
npm run density
cargo run --release --locked --manifest-path research/footprint/Cargo.toml --bin density -- dev
node scripts/recurrence-check.mjs
cargo test --release --locked --manifest-path research/footprint/Cargo.toml --all-targets
```

This experiment leaves the live forecast and registered protocols unchanged.
