# Learning how far to move a fitted 3D patch

## What the 2024–25 replay showed

**A single learned adjustment gave the highest scores. Adding
weekly changes lost a hit and reduced mean log.** The rule selected
before the replay tied movement off on hits. The ten-direction check
was planned. We tested the six-direction adjustment on its own only
after inspecting those results. These years have guided earlier
investigations too. A fresh period would be needed to confirm any
improvement.

| 2024–25, same 2,348 targets | Hits | Misses | Mean log probability |
|---|---:|---:|---:|
| Six directions, one adjustment, retrospective | **2,267** | **81** | **−7.394126** |
| Ten directions, planned comparison | 2,266 | 82 | −7.394179 |
| Twelve directions, selected on 2022–23 | 2,265 | 83 | −7.394248 |
| Movement off | 2,265 | 83 | −7.394398 |
| Earlier gated 3D | 2,265 | 83 | −7.394261 |
| Twelve-direction model with weekly changes off | 2,265 | 83 | −7.394202 |
| Earlier fixed refit | 2,262 | 86 | −7.410253 |

We issued a map each UTC midnight over 731 days. Every method selected
the same area, 3,667 of 73,336 cells. A hit means the recorded epicenter
was in that day's selected cells. Mean log is the average natural log
of the probability assigned to the recorded cell, in nats per event.
Higher is better. Of 6,382 M4.8+ reports, 4,175 came first in their
cell that UTC calendar month. Excluding 1,827 firsts reported at exactly
10 km left 2,348. A repeat never replaces an excluded first. All
earlier activity remains available as depth-free triggers, including
repeats. No 2024–25 report depth was available to the forecast.

The [locked score](../public/data/warp-score.json) retains all previously
matched comparisons, including the earlier fits, calibrated and local
models, archived baselines and gated controls. The strict verdict for
the selected model is false. Its 28,777 replacements of selected
cell-days gained Port McNeill and lost Fox River. The log difference
against movement off was +0.000150 with a paired 95% range of
−0.000343 to +0.000663.

The [ten-direction check](../public/data/warp-comparison.json) is named
`withoutErrors` in the locked scorer. It retains the coefficients learned
from forecast errors and sets just the first two weights to zero at
inference. Those weights apply to maps of past errors over twelve
and four years. None of the remaining weights were refitted. This
check beat every entry in the locked comparison on both pooled scores.
The same omission, evaluated retrospectively on the **earlier** 2022–23
development window, scored 2,382 hits and −7.505041. Keeping both
directions did better there on both measures.

### Separating the initial adjustment from weekly movement

The [follow-up](../public/data/warp-weekly.json) used the same learned
weights for directions 3 to 8 and set all others to zero. These six
move the fitted volume using pre-2024 records of depth, reporting
and occupancy. Daily activity still changes the starting forecast and
the cutoff. The adjusted patch geometry remains fixed. Movement off
keeps the original fit without that adjustment. The historical control
in the original twelve-direction study also keeps directions 1 and 2,
so it cannot isolate the weekly contribution to the ten-direction check.

The six-direction fit retained all 2,265 hits from movement off.
It added Salcha at exactly rank 3,667 and Port McNeill at 3,583.
The log gain was 0.000273 nats per event. Opening
`#backtest?compare=learning&arm=novel&fit=six&ref=off&day=2024-01-19&cell=69575`
shows the last cell inside. The extra hits were both in 2024, when
mean log declined by 0.000086. In 2025 hit counts tied and mean log
rose by 0.000644. On 2022–23 the six directions scored 2,382 hits
and −7.505084, trailing the selected model on both measures.

Adding the four weekly directions exchanged 7,667 selected cell-days.
Chos Malal came inside, while Crane and Fox River fell outside. Mean
log fell in both years, by 0.000054 pooled (paired 95% range −0.000328
to +0.000243). The six-direction result supports testing a change to
the fitted geometry. The weekly updates still lack evidence of a gain.

### Where the ten-direction check changed hits

Open `#backtest?compare=learning&arm=novel&fit=lean&ref=off&day=2024-01-19&cell=69575`.
The score panel links all five changes to the fitted volume. The last
selected place is rank 3,667. Smaller ranks are better.

| Date and location | Movement off | Twelve directions | Six directions | Ten directions | Ten vs off |
|---|---:|---:|---:|---:|---|
| 19 Jan 2024 · Salcha, Alaska | 3,703 | 3,694 | 3,667 | **3,658** | Gain |
| 17 Apr 2024 · West of Port McNeill, Canada | 3,673 | 3,586 | 3,583 | **3,577** | Gain |
| 30 Apr 2024 · Northeast of Crane, Barbados | 3,614 | 3,645 | 3,643 | 3,679 | Loss |
| 30 Oct 2025 · East of Fox River, Alaska | 3,628 | 3,673 | 3,653 | 3,674 | Loss |
| 10 Nov 2025 · Chos Malal, Argentina | 3,671 | 3,704 | 3,671 | **3,660** | Gain |

The five changed outcomes together **lost** 0.228 nats against
movement off. The other 2,343 events gained 0.742 nats in total.
A rank can improve while a cell's own probability falls if enough
competitors lose more. At both Salcha and Chos Malal the
[selection threshold](../public/data/warp-threshold.json) fell faster
than the event cell's probability. Port McNeill gained probability.

### How robust is the lead?

Resampling 24 UTC months with replacement 2,000 times, keeping
the same blocks in both arms, gave central 95% ranges for the six
directions vs movement off of **0 to +0.211 percentage points** on
hit rate and **−0.000298 to +0.000862 nats per event** on mean log.
The observed differences were +0.085 percentage points and +0.000273
nats per event. Both ranges include zero. The paired comparison
preserves within-month clustering and makes no allowance for repeated
model exploration.

For six directions vs movement off, excluding other common default
depths left 2,118 vs 2,116 hits and mean log −7.422601 vs −7.422764.
Restoring the 10 km first events gave both 3,357 hits and reduced mean
log for six directions to −8.645172 vs −8.641894 for movement off.

Ten directions improved the hit rate by 0.043 percentage points and
mean log by 0.000219 over movement off. The same resampling gave
95% ranges of **−0.086 to +0.174 percentage points** and
**−0.000388 to +0.000788 nats per event**. Both span zero.

* In 2024 the comparison gained a hit (1,146 vs 1,145 of 1,195) and
  lost 0.000113 nats per event. In 2025 it tied on hits (1,120 of
  1,153) and gained 0.000563 nats per event.
* Excluding other common default depths left 2,198 targets. The
  comparison caught 2,117 vs 2,116 with movement off and improved
  mean log by 0.000091. Earlier gated 3D had a slightly higher log
  score than the ten-direction fit under this exclusion.
* Including the 10 km first events changed the target. Ten directions
  caught 3,356 of 4,175 vs 3,357 with movement off and scored
  −8.645219 vs −8.641894. The advantage is specific to the filter.

## Why switching off the earlier motion kept all 2,265 hits

The earlier study's [audit](gate-audit.md) found a difference between
changing the selected area and changing a hit. The two maps exchanged
16,842 selected cell-days. Of the 2,348 qualifying events, 2,241
were outside the old movement window and just 99 received a nonzero
local change. Competitors could still change an event's rank.

Six hits were in the last 100 selected ranks. All six stayed inside.
Four misses were within 100 places of the cutoff. The old rule cut
the local score of every one, even though it put full weight on
movement in those cells. For two, changes elsewhere would have
been enough to bring the miss inside.

| Event | Movement off | Only competitors move | Only the event cell moves | Earlier gated 3D |
|---|---:|---:|---:|---:|
| Salcha, 19 Jan 2024 | 3,703 | 3,694 | 3,705 | 3,695 |
| Port McNeill, 17 Apr 2024 | 3,673 | **3,661** | 3,760 | 3,741 |
| Kokopo, 22 Aug 2024 | 3,761 | 3,745 | 3,834 | 3,824 |
| Chos Malal, 10 Nov 2025 | 3,671 | **3,657** | 3,688 | 3,678 |

Ranks 1 through 3,667 count. The middle columns are separate
counterfactuals for each event. Only the first and last columns
are complete issued maps. This retrospective diagnosis does not
supply any regional exception, event identifier or local label
to training.

## What changed

The starting map is exactly **movement off** from the
[earlier gated study](gate.md). It already includes the original
depth structure, activity, historical reporting adjustments and
information from the fitted volume. The new predictor has no new
free term to recalibrate those odds. Every local log change must
come from a change to the quadratic coefficients of the fitted
patches. The [three implementations](../src/warp-replay.ts) for
learned motion, movement off and earlier gated 3D share one replay
in the browser and offline scorer.

### Build the signed displacement

Each two-year issue starts with a volume fitted before the issue.
For the replay it contains 4,048 patches based on historical
earthquakes through 2023. Write J for the derivative of the log of
the depth-weighted projected density, with a small floor. It uses
the [same geometric quadrature](../src/clean-geometry.ts) as the
previous study. For a cell residual field r, multiply by Jᵀ, then
divide each patch's six coordinates by the square root of their
squared norm plus 0.0025. This produces a proposed change in offset,
two slopes and three quadratic terms. Residuals are clipped at ±3.

The [movement code](../src/warp-field.ts) constructs twelve directions.
The table shows the signed coefficients after refitting through 2023.
A negative coefficient reverses a proposed direction. These are
dimensionless weights in a shared fit. Their signs are not estimates
of motion in the Earth.

| Source of proposed patch changes | Weight |
|---|---:|
| Twelve-year observed versus expected first-event counts | +0.0295 |
| Four-year observed versus expected first-event counts | −0.1134 |
| Earlier unpinned M4.8+ occupancy versus projected density | +0.0024 |
| Earlier unpinned M4.0 to below M4.8 occupancy versus projected density | −0.0093 |
| Events at least 45 km deep locally vs at least 25 km deep regionally | +0.1333 |
| Local versus regional occupancy of smaller earthquakes | +0.1963 |
| Network coverage and reported uncertainty | −0.0898 |
| Local and recent departures in the fraction away from 10 km | +0.1177 |
| Weekly offset, bands disagree or one contributes zero | −0.3613 |
| Weekly offset, both bands agree | +0.3096 |
| Weekly slopes | +0.0854 |
| Weekly curvature | +0.0516 |

The [historical residual archive](../scripts/warp-prior.mjs) uses
the earlier joint fixed forecasts. A day with n targets contributes
n times its normalized cell probabilities to the expected counts.
The residual is log((observed + 1) / (expected + 1)). The 2024
inputs contain 16,210 first events from 2012–23, of which 4,839 fall
in 2020–23. These are retrospective residuals from a model with
weights estimated through 2015. The earliest part overlaps the fit
of those weights. No 2024–25 outcome enters that archive.

For the weekly update, count occupied cell-weeks in the preceding
91 days, separating the two magnitude bands. Seven-day bins decay
with a five-week half-life. Expected shares mix 75% historical
occupancy with 25% projected volume mass. Standardize each difference
by the square root of one plus the expected count. Average the two
resulting patch directions and separate the four weekly components
shown above. Each issue reconstructs displacement from the original
fit, preventing drift when a reader changes dates.

The globe uses the combined six-coordinate changes. For a forecast,
multiply those changes by J again to obtain the first-order change
in log density. This is a local approximation to the effect of moving
a fitted volume. This experiment cannot identify physical causes,
actual fault motion or earthquake times.

### Train for coverage and probability together

For each earlier issue day let q denote the unchanged starting map,
c the last selected probability and zᵢ = log(qᵢ/c). The cutoff is
measured after the fixed reporting and activity adjustments. The chosen
rule gives projection full weight for |zᵢ| ≤ 0.7 and tapers to zero
at 2.2. Call the resulting 12-vector of projections xᵢ. The final map
is proportional to qᵢ exp(clip(xᵢ · b, −0.65, 0.65)). A cell with zero
starting mass stays excluded.

[Training](../scripts/warp-moments.mjs) uses all eligible cells on
every day with targets. Let yᵢ count targets in cell i, n be the
number that day and wᵢ = exp(−0.5(zᵢ / 0.45)²). The derivative of
a smoothed top-area threshold depends on the cells competing for
the last place. Subtract the area-weighted average a = Σ wᵢ xᵢ / Σ wᵢ
from each projection in the coverage term. With eᵢ = yᵢ − n qᵢ,
the two local objectives have the following gradients and positive
quadratic penalties.

| Term | Gradient | Penalty matrix |
|---|---|---|
| Mean log, before division by count | Σ eᵢ xᵢ | n Cov_q(x) |
| Smoothed coverage, centered against q | Σ wᵢ eᵢ (xᵢ − a) | n Σ qᵢ wᵢ (xᵢ − a)(xᵢ − a)ᵀ |

The coverage penalty controls step size. It is a surrogate for the
discrete hit count. Actual validation and test hits always use exact
ranks. A uniform change to every score cannot improve either objective.

The [fitter](../scripts/train-warp.mjs) combines these moments, adds
15% to the diagonal and a ridge of 0.0005 × (1 + 0.04 × coverage
weight), and passes the resulting paired observations to the pinned
Makoto Learn affine solver. The sum of absolute movement weights is
bounded by two. The patch basis unit is the smallest of 25 km, the
normal standard deviation and the two fitted spreads.

### Select and freeze on earlier years

The underlying study starts in 2004. Earlier weights and volumes give
the new learner 7,375 filtered examples in 2016–21. In 2022–23, all
six initial fits reached 2,382 of 2,482. They used coverage weights
0, 8 or 32 and retained either zero or 25% of movement far from the
cutoff. Large movements sometimes pushed an existing hit outside.
We added a transfer check for the three fits with zero far-field
weight after inspecting these development scores.

Leave out each two-year block when learning the movement weights.
For each omitted block, measure the log gradient along the proposed
step and its quadratic penalty. Divide the summed gradient by the
summed penalty, clipped to [0, 1]. This estimates a transferable
step size for the movement layer only. Other blocks may include
later training years. This calibrates the movement layer within training. The underlying
activity and reporting fits can use the same years as the omitted
block, so these are internal diagnostics.

| 2022–23 development comparison | Hits | Mean log |
|---|---:|---:|
| Movement off | 2,379 | −7.505111 |
| Earlier gated 3D | 2,382 | −7.505061 |
| Coverage weight 8, full step | 2,382 | −7.504857 |
| Coverage weight 8, block-calibrated step | 2,383 | −7.504833 |
| Same calibrated step without weekly motion | 2,383 | −7.504878 |

[Selection](../scripts/warp-validate.mjs) preferred a strict win on
both metrics over all development controls, then over the previous
models, then mean log plus five times hit fraction. The chosen rule
tied the historical-only control on hits. It retained 54.6% of its
step in development. Refitting on all 9,857 qualifying events of
2016–23 gave 75.0%. The [lock](../public/data/warp-lock.json) covers
the code, earlier experiments, fitted coefficients and the forecast
error table. The [model](../public/data/warp-model.json) includes all
candidate scores. These validation years informed the method.

## Reproduce

From the repository root with Node 24, the pinned Rust solver
and the same archived inputs as the [gated study](gate.md), run

```sh
npm run warp:fit
node scripts/warp-ablation.mjs
npm run warp:score
npm run warp:compare
node --test tests/warp-*.test.mjs tests/gate-audit.test.mjs
```

The fit command checks published model bytes without running a test
forecast. The score command reproduces the earlier diagnostic and
the [new replay](../scripts/score-warp.mjs). The ablation command
reports development scores for six and ten directions. The
comparison command verifies the paired intervals, changed thresholds
and isolated weekly update. The website needs only
the published files. None of the registered studies are changed.
