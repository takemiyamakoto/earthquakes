# How Stable measures persistence and 3D support

A cell can have many earthquakes because of one busy month or because
events recur over decades. Two nearby clusters can also overlap on a map
while lying at different depths. Stable gives Makoto Learn both kinds of
evidence when it learns corrections to [Depth stats](density.md) and
[Incremental depth](network.md) from earlier forecast errors.

For each January issue from 2004 to 2024 in two-year steps, the
[feature builder](../research/footprint/src/bin/stable/features.rs)
uses only observations through the preceding December. It builds four
blocks of 16 numbers for each of the 73,336 equal-area cells, including
empty ones. The two blocks described below sit alongside the
[Omori decay and activity features](../research/footprint/src/bin/residual/time.rs)
and [Frontier's Direct geometry block](../research/footprint/src/bin/frontier/inputs.rs).
The 2024 fitting packet has no target events.

## Magnitude and persistence

[marks.rs](../research/footprint/src/bin/stable/marks.rs) streams the
[archived USGS ComCat records](../data/footprint-history.meta.json)
once, using date, epicenter and magnitude. It counts M4+ events since
1973. Only the 60-year M6.5+ history reaches further back, to 1944 for
the first issue and 1964 for the last.

Each event contributes unit mass at each applicable scale. Evaluate
Gaussian weights at cell centers by great-circle distance from the
reported epicenter, cut off at 3.5 standard deviations and normalize.
The local and regional widths are 40 and 90 km. The 175 km width is
reserved for M5.5+ and the longer M6.5+ history.

| Columns | What they measure |
| --- | --- |
| 1–4 | Local versus regional M4.8+ counts, exact versus smoothed counts, and occupied 60-day bins relative to local counts for M4.8+ and M4+. |
| 5–7 | Effective years for both thresholds and local versus regional annual persistence of M4.8+ activity. |
| 8–13 | Local and regional magnitude fractions, M5.5+ concentration at 90 versus 175 km, long-run M6.5+ support relative to M5.5+, and excess magnitude above 4.8 capped at 1.7. |
| 14–16 | The most recent ten years' share of all preceding activity, compared across scales and magnitude thresholds. |

The 60-day bins start on 1 January 1973 UTC. Count each occupied bin
once per exact cell and threshold. For annual smoothed counts `xᵧ`,
effective years equal `(Σ xᵧ)² / Σ xᵧ²`. Ten events in one year give one
effective year. Two each year for five years give five. Compare that
value with `N / (1 + N/Y)` for total mass `N` over `Y` years. The annual
persistence measure sums `1 − exp(−xᵧ)`, limiting any one year's
contribution to one. Log ratios use pseudocounts to reduce sensitivity
to sparse histories. These summaries can still reflect changes in
catalog coverage and magnitude reporting.

## Projecting the fitted volume

[shape.rs](../research/footprint/src/bin/stable/shape.rs) reads the
initial [Direct components](direct.md) and their activity descriptors
from `.cache/footprint/direct/{issue}.json`. The measured branch uses
eligible depths from 0 to 700 km since 1973, excluding catalog defaults.
No external geology enters the fit.

For each curved patch, match a 3D Gaussian to its mean and covariance
in Earth-centered coordinates. Let `u` and `v` be independent centered
Gaussian coordinates of widths `a` and `b`. The quadratic part of the
fitted height is `d u² + e uv + f v²`. It shifts the mean along the
normal by `d a² + f b²` and adds
`2(d a²)² + (e ab)² + 2(f b²)²` to the normal variance. The linear
slopes contribute covariance with the tangent axes. Rotate the result
into east, north and positive-down coordinates at the fitted mean.

Add independent horizontal smoothing of 30 km and 100 km in separate
projections. For each, let `H` be the smoothed horizontal covariance,
`c` the horizontal covariance with depth, and `r` the horizontal offset
to a cell center in km. The conditional depth shift is `cᵀ H⁻¹ r` and
the remaining variance is `Var(depth) − cᵀ H⁻¹ c`. Clip the resulting
mean depth to 0–700 km. Limit each ellipse to 3.5 standard deviations
and normalize its mass back to the component weight.

The [earlier angular comparison](residual.md) rotated sampled points at
fixed radius. Stable compares fine and broad projections of the same
covariance. This removes sampling variation but loses higher-order
shape, including the precise path of a bend.

| Columns | What they measure |
| --- | --- |
| 1–3 | Fine versus broad mass, fine mass versus Depth stats, and effective number of overlapping components. |
| 4–7 | Conditional mean depth, within-component spread, disagreement between component means, and depth change under smoothing. |
| 8–13 | Thickness, bend contribution to variance, projected elongation, active years, concentration by year and M4.8+ fraction. |
| 14–16 | Spatial concentration combined with persistence or depth agreement, then Direct's learned reshaping weighted by both. |

Mass comparisons add one uniform cell of probability. The remaining
terms shrink by `m / (m + 1/73336)` for fine mass `m`. Depth agreement
is `20 / √(20² + within² + between²)` with spreads in km. This is a
measure of model consistency. For the last column, multiply Direct's
locally centered log change by depth agreement and
`(1 + tanh(active − burst)) / 2`, using the component-weighted descriptors
for active years and concentration by year. These quantities cannot
verify a fault surface, a physical cause, event timing or hazard.

## Scaling and controls

Standardize each new column separately at each issue, weighting by
local annual M4.8+ persistence for magnitude features and Depth stats
for projected geometry. Multiply by 0.8 after dividing by the standard
deviation, floored at 0.04 and 0.05 respectively. Clip to ±3.
Interpolate local means on an overlapping 5° grid, weighting cells
by their Depth stats probabilities.
Subtract half the local mean from the two activity blocks and the full
mean from both geometry blocks, then clip again.

The [controls](../research/footprint/src/bin/stable/study.rs) distinguish
replacing eligible depths with 30 km throughout the fit, retraining
without either geometry block, and muting those blocks only at
prediction time. The latter two retain the measured starting maps and
depth summaries. They test the added geometry features together.
Earlier work already examined 2024–25, so comparisons are exploratory.

Use the [historical input preparation steps](residual.md#reproduce-the-fit)
from the repository root. With those inputs cached, run the feature tests
and earlier-year validation.

```sh
cargo test --release --locked --manifest-path research/footprint/Cargo.toml --bin stable
cargo run --release --locked --manifest-path research/footprint/Cargo.toml --bin stable -- dev
```
