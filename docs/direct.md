# Learning a 3D volume from forecast errors

**Direct 3D** asks whether changing the geometry of earlier earthquakes
helps locate later ones. The [Stable 3D forecast](stable.md) now opens by default.
It uses this fit, as do [Density 3D](density.md) and the [mixture](mixture.md). For the original comparison, open
`#backtest?compare=direct` and switch between
**Direct 3D** and **History only**, then choose **Do measured depths help?**
to compare the matched 30 km control. **Show only disagreements** keeps the
epicenters that one map caught and the other missed.

The outcome was mixed. Direct 3D placed more probability at observed
locations on average than history alone or the matched control. Both gains
were uncertain. History caught six more events in the highest-ranked 5% of
Earth. Changing only the shapes cost four hits and reduced log score.

This is an **exploratory replay**. The team had already studied 2024–25.
All training, choice of stopping point and refitting used earlier years.
Both years used one fixed map. We score locations conditional on an M4.8+
event somewhere on Earth. These comparisons cannot establish a fault's
shape, a geological cause, event timing or hazard. The live forecast and
the registered studies are unchanged.

![The fitted volume in the Tonga cutaway with the initial shape available at the same camera position](direct.png)

## Two ways to score the same 6,382 epicenters

A hit means an event occurred in one of 3,667 selected cells out of
73,336 equal-area cells. Each cell spans roughly 83 km. The log score
averages the natural logarithm of the probability assigned to the actual
cell. It rewards improvements anywhere on the map. Higher is better.

| Map | Hits | Misses | Hit rate | Log gain vs history, nats/event |
| --- | ---: | ---: | ---: | ---: |
| History only | 5,585 | 797 | 87.51% | 0 |
| Direct 3D | 5,579 | 803 | 87.42% | +0.01243 |
| Matched 30 km control | 5,557 | 825 | 87.07% | +0.00886 |
| Initial shapes with the learned weights | 5,583 | 799 | 87.48% | +0.01641 |
| [Earlier 24-way search](discovery.md) | 5,570 | 812 | 87.28% | +0.01530 |
| Earlier fixed-depth control | 5,562 | 820 | 87.15% | +0.01993 |

Direct 3D gave its selected cells 86.69% of its probability. Of those
cells, 2,023 saw no qualifying event. In 2024 it caught 2,390 of 2,678,
against 2,394 for history and 2,398 for the matched control. In 2025
it caught 3,189 of 3,704, against 3,191 and 3,159 respectively.

The following differences all take Direct 3D minus the named map. We
resampled paired 5° × 5° calendar-quarter blocks 2,000 times across the
entire globe including empty blocks. The intervals describe variability
within this replay. They omit model selection and catalog uncertainty.

| Comparison | Gained / lost | Hit rate difference in percentage points, 95% interval | Nats/event, 95% interval |
| --- | ---: | ---: | ---: |
| History | 50 / 56 | −0.09 [−0.61, +0.40] | +0.01243 [−0.00757, +0.03547] |
| Matched 30 km | 46 / 24 | +0.34 [−0.13, +0.86] | +0.00357 [−0.01063, +0.01634] |
| Initial shapes | 8 / 12 | −0.06 [−0.23, +0.12] | −0.00398 [−0.00738, −0.00040] |
| Earlier search | 47 / 38 | +0.14 [−0.35, +0.69] | −0.00287 [−0.02644, +0.02109] |
| Earlier fixed depth | 54 / 37 | +0.27 [−0.16, +0.69] | −0.00750 [−0.02785, +0.01411] |

## What changed when the shapes moved

The [Kamchatka diagnosis](kamchatka-diagnosis.md) separates the effects of
length, width, thickness, tilt and curvature across the affected cells.

In `#backtest?compare=shape&cut=tonga`, toggle **Direct 3D** and **Initial
shape**. Both maps use identical learned component weights. Initial shape
sets all nine geometry adjustments to zero. This isolates the contribution
of the final shape adjustments conditional on those weights. The weights
were learned jointly with shape, so this comparison does not estimate the
best possible forecast with fixed shapes.

Of the 25.40 nats lost by reshaping, 24.64 came from redistributing
probability **within** the original selected area and within its complement.
Only 0.75 came from moving total probability between the two sets. The
original top 5% went from 86.83% to 86.65% of total probability. The score
fell in 2024 and 2025. Losses were concentrated at depths of 0–70 km
(5,210 events, −0.00520 nats/event). Deeper events gained +0.00146.

The three blocks with the largest log losses were adjacent to Kamchatka
in July–September 2025, at 50–55°N, 155–165°E and 45–50°N, 155–160°E.
Their 707 events contributed −18.39 nats, 72% of the net loss, with no
change in any hit or miss. We identified these blocks after scoring.
Five of the eight gained hits were in one cell near Paciran. Repeated
activity in a few cells can strongly affect both scores.

| Sensitivity | Events | Log gain vs history | vs matched 30 km | vs initial shapes |
| --- | ---: | ---: | ---: | ---: |
| First event per cell per UTC month | 4,175 | +0.01726 | −0.00095 | −0.00096 |
| Omit exact 10 km reports | 3,406 | +0.07547 | +0.00283 | −0.00495 |

The reported depth label only enters these retrospective subsets. The
forecast for a test event uses its epicenter alone. For two examples, open
**What changed in 3D?** on the event card. The nearest center illustrates
a local change. The cell probability uses the entire mixture.

- `#backtest/us6000mkfz?compare=shape` shows an M6.4 north of Paciran,
  Indonesia. Its rank improved from 3,997 to 3,344.
- `#backtest/us6000rl31?compare=shape` shows an M6.2 near Mazār-e Sharīf,
  Afghanistan. It fell from 3,663 to 4,048, outside the cutoff of 3,667.

## How the learning loop works

1. **Recreate earlier forecasts.** The [history inputs](footprint.md#inputs-and-time-separation)
   contain 505,197 M4+ ComCat epicenters from 1900–2023 and a separate
   feature from 2,546 earlier NOAA reports. Coverage is uneven. The
   history learner starts with 1996–99. For each two-year issue from
   2000 to 2024, fit the history map using only prior records and earlier
   forecast outcomes. The 2024 probability bytes match the original
   history map exactly. The 2024 training packet has zero targets.
2. **Initialize in three dimensions.** Use earlier M4+ events from 1973
   onward with a reported depth in 0–700 km, excluding the atlas
   [default depths](../research/atlas/src/data.rs). The control takes
   the same events and sets depths to 30 km before grouping, fitting and
   training. Eligibility can still reflect depth-reporting practices.
   Initialize from the earlier grouping rule, splitting at the median on
   the principal axis in Earth-centered coordinates until groups have at
   most 96 events. Fit local quadratic height by Makoto's affine search
   and omit groups with long-axis spread over 600 km. The 2024 fit had
   269,389 eligible records, with 266,237 in 4,048 retained components.
   The control formed its own groups. No external geology enters either fit.
3. **Change the actual density.** One shared rule maps 15 pre-issue
   descriptors to ten continuous adjustments per component. The inputs
   describe shape, depth, activity in earlier years, magnitude mix and
   local history. Each output is a bounded tanh of an affine function.
   Three log scales multiply length, width and thickness. Six values
   change the height polynomial and one changes log mass. With u and v
   in units of the initial surface spreads, the height basis is
   `[1, u, v, u²−1, uv, v²−1]` in initial thickness units. This changes
   offset, slopes and curvature. Group membership, origins and axes
   stay fixed. The model has 160 shared coefficients including offsets.
4. **Integrate into a forecast.** Each group has 512 fixed low-discrepancy
   samples around its seed surface. Proposal scales are 1.2 times both
   surface spreads and 1.5 times thickness. Reweight samples by the
   changing Gaussian density divided by proposal density. Normalize each
   component over samples in 0–700 km, then combine by normalized learned
   mass. The blue volume displays the underlying continuous mixture before
   depth normalization, scaled to the training count. The contour setting
   never enters a forecast. For projected probability G, 45 km smoothed
   eligible epicenter map S, history H and cell count N, normalize
   `Hᵢ × ((1 + N Gᵢ) / (1 + N Sᵢ))^0.6` over every cell to obtain p.
5. **Differentiate the forecast score.** Each event in cell i contributes
   `log pᵢ + sᵢ`, with `sᵢ = sigmoid((log pᵢ − c) / 0.35)`. Solve for c
   so the sum of s over cells is 3,667. The gradient includes the changing
   threshold, normalization of the map, component masses and physical-depth
   truncation. Empty cells matter through normalization and coverage.
   [Rust tests](../research/footprint/src/direct.rs) compare every output
   derivative with finite differences and change synthetic targets to check
   that the fitted bends, spreads and thickness respond.
6. **Learn the update.** At each iteration and for each output and
   period, [makoto-learn](../research/patches/src/regress.rs) regresses
   score derivatives divided by initial component weight and event count
   on the descriptors, using those same products as weights. This fits
   a regularized direction shared across groups. Combine directions
   by event count and take a bounded, decaying step. This approximate
   gradient method has no guarantee of finding an optimal geometry.

## Earlier validation

Use 49,827 targets in 2000–15 for updates. Evaluate the starting rule and
16 updates on 24,665 events from 2016–23. Stop at the highest combined
validation score, independently for each branch. Direct 3D selected five
updates and the 30 km control six. Refit from zero with that many updates
on all 74,492 targets through 2023. Keep the 2024 maps fixed through 2025.
The [model export](../public/data/direct-model.json) includes the full
trace, output bounds and final rules.

As a [numerical check](../public/data/direct-validation.json), we repeated
the selected 2000–15 rule on validation periods using eight times as many
integration points. This check used no replay data and changed no forecast.

| Points per group | Starting hits | Learned weights only | Direct 3D | Log gain from reshaping alone |
| --- | ---: | ---: | ---: | ---: |
| 512 | 21,635 | 21,550 | 21,636 | +0.00141 |
| 4,096 | 21,624 | 21,548 | 21,619 | +0.00147 |

History caught 21,593 events. Reshaping improved on the learned weights
alone at both resolutions, but the hard cutoff moved enough to change the
comparison with the unweighted starting fit. Most validation log gain over
the starting fit came from changing component weights. Shape's smaller
gain reversed in the replay. New unexamined dates would be needed to
confirm any advantage.

## Reproduce

Use Node 24, Python 3 and Rust 1.94 or later. The site builds offline with
the published files. To regenerate the experiment with the pinned Makoto
source, run the following at the repository root.

```sh
sh scripts/setup-makoto.sh
npm run direct
cargo test --release --locked --manifest-path research/footprint/Cargo.toml
node scripts/direct-diagnosis.mjs
npm test
npm run build
```

The first run may download the archived inputs and checks recorded digests.
The command rebuilds all rolling packets under `.cache/footprint/direct/`
before training. Use `prepare-direct` again after changing inputs or seed
code. The standalone `direct-dev` command uses only earlier training and
validation targets. The [scorer](../scripts/score-direct.mjs) runs after
the Rust exports and checks the published reference maps and catalog.
It can run independently with `node scripts/score-direct.mjs`.
[direct.bin](../public/data/direct.bin) stores three contiguous little-endian
Float32 arrays in order of Direct 3D, matched control, and initial shapes
at learned weights. [Scores](../public/data/direct-score.json) include
input hashes and both sensitivity checks. The post hoc
[diagnosis](../scripts/direct-diagnosis.mjs) reads the published maps and
prints JSON without fitting anything.
