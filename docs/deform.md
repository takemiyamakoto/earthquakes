# Learning the shape of a forecast

Open **Forecast lab → Evolving 3D**. To inspect an event where shape
mattered, open `#backtest?compare=learning&arm=flex&day=2026-10-03` and
select the rank change. Choose **Hold shapes fixed** to keep the date,
camera, daily weights and local activity rates identical. A white ring
marks an event that switches between a green hit and a pink miss.
The orange area always covers the highest ranked 5% of Earth.

![A recorded epicenter and its rank change above the fitted volume](deform.png)

The experiment starts from the 4,048 curved components learned by
[Direct 3D](direct.md) using data through 2023. It updates their shapes
from later **location forecast errors**. No new depths enter the update.
Epicenters constrain only the projection of a surface. Many different
depths can give similar maps, especially when the normal is nearly
vertical. The blue volume shows a fitted hypothesis. Neither a change in
shape nor an improvement in score establishes fault motion, physical
causes, hazard or the time of a future earthquake.

[Why two fewer hits than fixed weights?](response.md#where-the-two-hits-went)
The follow-up traces all six changed outcomes and tests a rule trained
on earlier years to decide how each new epicenter changes the geometry.

## What improved

All four models use the same earlier earthquakes, issue a new map at
00:00 UTC and score each M4.8+ event before it can train a later map.
A hit means a rank of 3,667 or better among 73,336 equal-area cells.
Mean log score is the average natural log of the probability assigned to
the observed cell, conditional on an earthquake. Higher is better.

| Model | 2024–25 hits / 6,382 | Mean log | 2026 hits / 3,367 | Mean log |
|---|---:|---:|---:|---:|
| Evolving 3D | 5,844 | −7.406895 | 3,055 | −7.475048 |
| Patch rates only | 5,844 | −7.406952 | 3,052 | −7.475137 |
| Daily learning | 5,845 | −7.407542 | 3,053 | −7.475688 |
| Fixed weights | 5,846 | −7.439987 | 3,054 | −7.508213 |

In 2024–25, changing shape increased mean log score by **0.000057**
nats/event over updating patch rates alone. Exactly the same events
were hits. Of the 0.000647 improvement over daily learning, about 91%
came from changing local rates. The one lost hit against daily learning
was an M4.8 on 31 July 2025 at 34.5635° N, 136.8457° E. Changing rates
moved its cell from rank 3,666 to 3,676. Shape raised its probability
by 0.026% and left the rank unchanged.

In the 2026 extension through 21 December, changing shape gained three
hits against the matched rates model. Only one gained local probability.

- On 28 June, two M4.8 events shared cell 13,022 near 39.90° S, 16.06° W.
  Their probability stayed exactly the same. Changes to other cells
  moved this cell from rank 3,668 to 3,666.
- On 3 October, the M4.8 at 20.6723° N, 93.4931° E gained 2.472% in
  probability and moved from rank 3,669 to 3,628. Daily learning placed
  it at 3,692.

All periods have been inspected. This is an exploratory replay of revised
catalog origin times. It cannot tell when an event would first have been
reported. The 2026 extension carries over the 2024–25 state. No year
was used to select among variants of this particular update after scoring.
The previously inspected maps and years preclude a fresh confirmation.

### Sensitivity of the shape effect

The two weekly models differ only in whether the six shape coefficients
can move. All rows use their original maps and training streams.
Restricting evaluation to the first event per cell and UTC calendar
month reduces the influence of clusters. The exact 10 km check uses
reported depth only to filter the completed evaluation.

| Period and sample | Events | Extra hits | Gain in nats/event |
|---|---:|---:|---:|
| 2024–25, all | 6,382 | 0 | 0.000057 |
| First in cell and month | 4,175 | 0 | 0.000026 |
| Excluding exactly 10 km | 3,406 | 0 | 0.000091 |
| 2026, all | 3,367 | 3 | 0.000089 |
| First in cell and month | 2,198 | 2 | 0.000068 |
| Excluding exactly 10 km | 1,579 | 1 | 0.000110 |

Paired resampling of calendar months 2,000 times gave descriptive 95%
ranges of +0.000004 to +0.000112 nats/event in 2024–25 and +0.000028 to
+0.000161 in 2026. The hit-rate ranges were zero to zero and zero to
+0.222 percentage points respectively. Repeated events supplied 70%
of the aggregate shape gain in 2024–25. These intervals describe this
replay with fitted states held fixed.

## What the learner changes

1. **Issue a daily map.** The [daily learner](learning.md) starts with
   27,507 events from 2015–23, two historical maps and the pre-2024 volume.
   Recent activity decays on two time scales. Its four learned weights
   and recent activity kernels are identical in both weekly models.
2. **Represent shape.** In each patch's local frame let x and y be its two
   along-sheet coordinates divided by their fitted spreads. The six
   coordinates of the displacement basis are
   `[1, x, y, (x²−1)/√2, xy, (y²−1)/√2]`. A dot product with six learned
   coefficients, multiplied by the smallest of 25 km, normal thickness
   and the two spreads, changes height along the patch normal. This
   changes the offset, both slopes and all three quadratic terms.
   Origins, axes, spreads and membership remain fixed.
3. **Project a small displacement.** Sample the original quadratic and
   its normal scatter with three Gaussian quadrature nodes per axis,
   at zero and ±√3 with weights 2/3 and 1/6 each. Keep nodes at 0–700 km
   and normalize within each patch. Convert Earth-centered coordinates
   to geodetic coordinates. Smooth each epicenter over grid centers
   with a Gaussian of width max(40 km, 0.48 cell widths) out to 3.5
   widths. Differentiate the normalized kernel for displacement along
   its normal, including the latitude and longitude conversion.
   The resulting six log derivatives J per patch and cell stay fixed.
   The forecast uses a local approximation on this support. The globe
   renders the corresponding updated quadratic in three dimensions.
4. **Protect the daily background.** Let K be projected mass including
   original patch weight. Each patch j receives an allocation in cell i
   of `Bᵢⱼ = 0.85 min(stableᵢ, mutedᵢ) Kᵢⱼ / (Σⱼ Kᵢⱼ + 1/N)`, where N
   counts all grid cells. Unsupported cells keep their daily forecast.
   Multiply B by `exp(J · θⱼ)` and normalize within the patch to preserve
   its total allocation. The control sets θ to zero. Multiply each
   patch by its learned relative rate and normalize across all patches
   to preserve total allocated mass. Replace the original allocation in
   the daily background with this new allocation. At initialization all
   changes are zero. The new map remains positive and sums to one.
5. **Learn from completed days.** Differentiate the issued log probability
   with respect to log rates in the control and shape in the evolving
   model. Both use the control's rates. Shape gradients subtract the
   patch's expected J, and rate gradients include the global normalization
   term. Empty cells enter both normalizers. Multiply each day's gradient
   sum by min(1, 12 / event count). At Monday midnight, update using only
   the previous seven completed UTC days, beginning 8 January 2024.
   For rates use a step of 0.12 with initial squared gradient sum 4.
   For shapes use 0.25 with initial sum 0.25 shared across the six
   coefficients of each patch. Divide each step by the square root of
   its cumulative squared gradients. Shrink previous parameters by 1/52
   per week. Clip each log rate to ±1.2 and each shape vector's norm
   to 0.6.

The basis is orthonormal under independent standard normal x and y.
The root mean square (RMS) shift is therefore the coefficient norm
times the patch's displacement scale. Its limit is 15 km. This bounds
the average squared change over the patch, with larger pointwise
changes possible near the edges. For the 22 December 2026 issue,
68 components moved at least 1 km RMS. The largest shift was 3.45 km.
The timeline shows the largest shift each week relative to the original
fit. The maximizing component can change.

## Reproduction

Run from the repository root with Node 24.

```sh
node --test tests/learning*.test.mjs tests/deform*.test.mjs
npm run deform:score
node scripts/deform-changes.mjs
```

The [scorer](../scripts/score-deform.mjs) verifies inputs, code hashes,
the original daily models, all months and the
[published results](../public/data/deform-score.json). The
[diagnostic](../scripts/deform-changes.mjs) reconstructs the rank
changes, probability ratios and fitted displacements. The worker and
scorer share the [update code](../src/deform.ts). The browser replays
corrections from the same initial conditions and catches up on reopen.
It uses the [daily catalog rules](learning.md#what-updates-automatically)
and stops before consuming 2027 events. The ordinary daily model remains
the default in Forecast lab. Registered forecasts are separate.
