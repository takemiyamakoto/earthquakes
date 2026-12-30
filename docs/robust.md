# Do reported depths consistently improve location forecasts?

**No.** In the 2024–2025 replay, the model with reported depths caught
12 more events than the matched history model and two more than the
30 km model in the top 5% of Earth. It trailed both in 2024. Its mean
log probability at observed locations was below both history benchmarks.
Only one of nine shuffled-depth models caught fewer
events. That model chose to leave the first-stage history forecast
unchanged. The shared first stage itself caught 5,702 events, so the
3D correction added one hit to that starting point.

The strongest evidence for some value in the reported depths was in the
full probability score against 30 km. The average gain was +0.00261
nats/event. It fell to +0.00023 when we counted only the first event per
cell per month. Neither primary comparison passed the [consistency
rule](../research/robust/design.json).

## The 6,382 M4.8+ epicenters

Each column counts events in the highest-ranked cells covering the stated
fraction of Earth. The last column gives mean log probability relative to
the new matched history model. Higher is better.

| Model | 2% | 4% | 5% | 6% | 10% | Log gain in nats/event |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Reported depths | 4,429 | 5,415 | **5,703** | 5,832 | 6,149 | −0.00184 |
| Improved history, matched | 4,437 | 5,422 | 5,691 | 5,836 | 6,150 | 0 |
| Fixed 30 km, matched | 4,434 | 5,414 | 5,701 | 5,832 | 6,149 | −0.00446 |
| [Earlier activity only](network.md) | 4,440 | 5,416 | 5,699 | 5,830 | 6,147 | +0.00229 |

At 5% the reported-depth map caught 89.36% of epicenters and missed 679.
It beat the matched history model at one of five areas and the 30 km
model at two, with two ties against 30 km. Four strict wins against each
were required. The 5% advantage over the earlier activity model was four
hits. For context the earlier study's separately trained 30 km model
caught 5,710. Each study has its own matched controls.

### Uncertainty and differences between maps

All differences below are reported depths minus the named control. Paired
95% intervals use 2,000 draws of 5° × 5° regions by calendar quarter
including empty blocks. They describe this replay and exclude uncertainty
from repeated model selection and catalog revisions.

| Control | Gained / lost | Hit rate change in percentage points [interval] | Log gain in nats/event [interval] |
| --- | ---: | ---: | ---: |
| Matched history | 20 / 8 | +0.188 [−0.050, +0.441] | −0.00184 [−0.00526, +0.00133] |
| Matched 30 km | 4 / 2 | +0.031 [−0.048, +0.119] | +0.00261 [+0.00051, +0.00481] |
| Earlier activity | 7 / 3 | +0.063 [−0.032, +0.165] | −0.00414 [−0.00871, +0.00089] |

The reported-depth and 30 km maps exchanged just **nine cells** each.
Of the four events gained, three fell in cell 49,253 in Myanmar near
19.9° N, 96.0° E on 28 March, 29 March and 1 April 2025. This cell ranked
3,659 with reported depths and 3,668 with fixed depth, one place outside
the cutoff. Counting the three events once erases the two-hit advantage.
The cell-month check counts them twice because they cross a month boundary.
The [event-level test](../tests/robust.test.mjs) reproduces this observation
from the saved arrays and catalog. This example was identified after scoring.

### Time, sequences and depth reporting

| Sample | Events | Reported | History | 30 km | Gain vs history | Gain vs 30 km |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2024 | 2,678 | 2,425 | 2,428 | 2,427 | −0.00028 | +0.00098 |
| 2025 | 3,704 | 3,278 | 3,263 | 3,274 | −0.00297 | +0.00380 |
| First per cell and UTC month | 4,175 | 3,667 | 3,660 | 3,666 | −0.00330 | +0.00023 |
| No earlier M4.8+ within 100 km and 30 days | 2,873 | 2,438 | 2,435 | 2,438 | −0.00973 | +0.00024 |
| Omit exactly 10 km | 3,406 | 3,230 | 3,228 | 3,231 | +0.00510 | +0.00185 |

Gains are mean log differences in nats/event. Omitting one longitude
sector at a time, reported depths beat history on both metrics in one
of six omissions and beat 30 km in five of six. Excluding 60°–120° E
left 5,224 hits for reported depths versus 5,226 for 30 km.

### Depth permutations

The nine shuffles caught 5,702–5,705 events at 5%, with a median of 5,704.
Seven beat reported depths on hits and one tied. On log score the ordering
reversed. Reported depths beat all eight shuffles that retained a correction,
and trailed the one that reverted to the shared first stage. This suggests
a small difference in probability allocation even though the top-area
ranking showed little benefit from the placement of actual depths.

For the 2024 issue all geometry arms started with the same 269,389 eligible
events. The reported-depth fit retained 263,996 in 2,007 patches. The
30 km fit retained 264,391 in 2,010. The shuffles changed 262,771 to
262,923 depth values, leaving each region and decade's distribution intact.

### Earlier selection

The final shared model used 74,492 earlier M4.8+ targets in 2000–2023.
The second stage learned on 65,251 out-of-sample targets from 2004–2023,
including 28,997 passing the sequence screen. The first validation fit
used 40,586 targets and 24,665 events contributed to the four validation
pairs. These years served model selection.

| Correction | Updates | Strength | 5% hits vs shared base, 2016–17 | 2018–19 | 2020–21 | 2022–23 | Selection score |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Reported depths | 3 | 0.5 | −4 | +5 | −44 | −4 | +0.000391 |
| Matched history | 16 | 0.5 | −8 | −5 | −44 | +3 | +0.004731 |
| Matched 30 km | 3 | 0.5 | −3 | −2 | −1 | −8 | +0.000163 |

All three chosen corrections lost raw hits at 5% on the earlier pairs
combined. The selection score also rewards other areas, sequence-weighted
results and log probability. Each arm had at least one time or region
omission where that combined score was below the shared base. A positive
selection score alone does not show a consistent advantage.

## How the comparison works

The [design](../research/robust/design.json) records the scoring rule, search
budget, training file hashes and nine permutation seeds. We fixed the rules
before replaying these forecasts. The team had seen these years in earlier
experiments, including the [previous comparison](network.md). The catalogs
also include later revisions. This is a retrospective experiment. It needs
a new, unexamined period for confirmation.

All maps cover 73,336 equal-area cells. The primary area is the top 5%,
or 3,667 cells. The score for each earthquake uses its epicenter. Its depth
enters only the check that omits reports at exactly 10 km. Each map applies
unchanged to both years and gives the conditional distribution of locations
given an M4.8+ event somewhere on Earth. The experiment does not estimate
the time, total number, hazard or cause of earthquakes. The fitted sheets
are statistical descriptions of earlier catalog records.

### 1. Learn from forecasts made before the outcomes

- Use the [fixed archives](footprint.md#inputs-and-time-separation) and the
  13 rolling history priors from the [Direct experiment](direct.md).
  The first prior is issued in 2000. Each prior was fitted exclusively on
  completed pairs. The new code ignores the earlier geometry models.
  It checks each target cell count against the corresponding archived
  packet. The 2024 packet must have zero targets.
- As in the earlier work, the predictor archive is broader than the
  study's 0–700 km acquisition window. For example, the M4.93 event
  `ci9674213` in July 2001 was reported at −0.706 km. Its epicenter can
  inform later activity features. It is absent from the study targets.
  The training target reader uses only times, magnitudes and epicenters
  from the 97,910-event 1990–2023 snapshot.
- Fit the common history model from scratch for each two-year window
  starting in 2004. It learns 16 corrections to the prior, including
  26 km smoothing, exact-cell counts, persistence, magnitude mix and
  recency. It uses 16 updates and optimizes log score plus twice the
  smooth 5% hit fraction. Every event counts equally at this stage.
- Store the forecast before using its outcomes. At the next stage, each
  training example uses its own out-of-sample first-stage forecast.
  Earlier local performance also includes the cost of assigning mass
  to cells that stayed empty. Update this record only when the pair
  has ended.
- Validate the second stage on 2016–17, 2018–19, 2020–21 and 2022–23.
  Each time, refit each candidate on pairs starting in 2004 that ended
  before the validation window. Thus the first fit ends in 2015 and
  the next ends in 2017. Select settings from these four validation
  results. Refit the first stage on all 12 completed pairs and the
  second on all 10 cross-fitted pairs for the 2024 issue.

### 2. Match the supervised learning budget

Each model has the same first stage and a separate 16-input second stage.
Six shared features measure activity in sequences. Two more are the
first-stage change in log probability and earlier local performance.
The last eight differ by model.

| Model | Eight additional inputs |
| --- | --- |
| Improved history | 13 km and 80 km activity compared with 26 km at two magnitude ranges, M6+ and isolated M5.5+ shares, eight-year exact-cell activity and persistence across years |
| Reported depths, fixed 30 km and each shuffle | Projected density, contrast with eligible epicenters, elongation, thinness, dip, bend and two measures of activity along a fitted patch |

The supervised search space and budget match. The preprocessing differs.
Geometry uses spatial fits that the history model never sees. An identical
training schedule need not win in each arm. There is no extra supervised
correction exclusive to the reported-depth model.

### 3. Account for clustered activity

Flag an M4.8+ event when a strictly earlier M4.8+ event occurred within
100 km and the preceding 30 days. Distances are spherical, simultaneous
events do not flag each other, and the screen runs across year boundaries.
The predictor and target archives each use their own past. Evaluation
uses late 2023 to initialize the screen. This is a proxy for clustering,
without an inference about which earthquake triggered another.

The six shared measures compare isolated and clustered activity with all
M4.8+ activity, measure recent changes over six years, two years and
90 days, and compare the number of active years. Flagged events get
one-quarter weight for the second-stage loss. Validation averages raw
and downweighted utility. In the primary replay all events count in full.
The sequence screen and retaining the first event in each cell and UTC
month are distinct sensitivity checks.

### 4. Optimize across areas, time and geography

The second-stage utility is mean log probability plus twice the mean
hit fraction across 2%, 4%, 5%, 6% and 10% of Earth. The optimizer uses
a smooth sigmoid at temperature 0.25 in log probability. Each threshold
moves to preserve its target area, including empty cells. The derivative
accounts for this movement. The pinned Makoto affine search fits each
period's gradient with 4,000 systematically sampled rows and ridge
regularization. The update averages periods equally and limits its size
under the reference distribution.

Selection uses exact ranks at Float32 precision, with lower cell index
breaking ties. Each model tries 3, 8 and 16 updates at half and full
strength. Leaving the shared first stage unchanged is also eligible.
For each candidate, take the difference in utility from the first stage.
Average that gain over four equally weighted pairs. Recompute after
omitting each pair or each 60° sector in turn. Sectors start at 180° W
and use cell-center longitude. Average the full gain and the worst
remaining gain for selection. Omissions remove score contributions
without reranking or refitting. On a tie the first candidate wins.

The separate replay criterion requires strictly more 5% hits and a
positive log gain over **each** of improved history and fixed depth
in the pooled sample, each year, the first-per-cell-month sample, the
sample excluding exactly 10 km and every single-sector omission. It also
requires more pooled hits at four or more of the five areas against
each control. The earlier activity benchmark, sequence screen and
depth shuffles provide additional context.

### 5. Refit after shuffling depths

Use pre-issue M4+ reports since 1973 with depths between 0 and 700 km
after removing the project's common defaults. The 30 km version replaces
depths only after this eligibility check. For each of nine seeds, shuffle
the eligible depths within 5° × 5° regions and calendar decades. Repeat
at each issue using only earlier observations. This preserves each
stratum's depth distribution and the times, magnitudes and epicenters.
Singletons, ties and fixed points can leave some values unchanged.

Each geometry version splits Earth-centered points along the longest
principal axis into groups of at most 256. Makoto fits a curved patch
in each group. Reject overly broad fits with a long-axis spread over
600 km. Project 128 paired Gaussian samples per patch, normalize over
the physical depth range and smooth the projections and epicenter
reference over 45 km. The last two inputs track recent versus earlier
activity and isolated versus clustered activity along each patch.
The initial eligible set is identical, but group membership and the
number of reports in retained patches may differ. The shuffled models
go through the full selection and refit. Nine permutations are a
descriptive check, too few to resolve small tail probabilities.

## Reproduction

Run `npm run robust:score` with Node 24 to score the
[saved maps](../research/robust/results/maps.bin). They contain 12
little-endian Float32 arrays in the order in the
[model](../research/robust/results/model.json). It records every earlier
forecast's training cutoff and the validation trials, fitted coefficients
and patch counts. The [lock](../research/robust/results/lock.json) covers
the model, maps, design, training sources and scoring code. The
[scorer](../scripts/score-robust.mjs) verifies those hashes and the
catalog digest before writing [scores](../research/robust/results/score.json).
The original freeze used `node scripts/score-robust.mjs --freeze` without
reading the evaluation catalog. It refuses to overwrite a lock.

For a full rebuild in a clean checkout use Python 3, Rust 1.94 or later
and the pinned Makoto source. Historical inputs may need downloading.

```sh
sh scripts/setup-makoto.sh
npm run robust
cargo test --release --locked --manifest-path research/robust/Cargo.toml
```

The [Rust workspace](../research/robust/src/main.rs) reads the two
historical tables and the 13 Direct packets. After `npm run prepare:direct`,
`node scripts/verify-robust.mjs` checks all 15 input digests.
The Rust `dev` command stops at validation and writes only to the ignored
cache. The `fit` command additionally refits through 2023 and compares
its output to the frozen bytes if the lock exists. The live forecast,
website and registered tests are independent of this experiment.
