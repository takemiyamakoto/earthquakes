# First location forecast with 3D geometry

See [Stable 3D](stable.md) for the current test and the [24-way search](discovery.md)
for the intermediate experiment. To replay this original comparison, open `#backtest?compare=first`.

The **Fixed replay** in Forecast lab compares two maps fixed at the start of
2024. Conditional on an M4.8+ earthquake occurring somewhere on Earth in those
two years, each map gives the probability of its epicenter falling in each
cell. A hit means the epicenter fell within the highest-ranked 5% of Earth.
This area was chosen before scoring these maps. The forecast estimates neither
event times nor the magnitude of a particular event.

This is a **retrospective, exploratory comparison**. Earlier studies have already
examined these years. The catalogs reflect later revisions. Neither model saw
2024–25 during fitting or selection, and the maps stayed fixed through the
entire test, including the Kamchatka sequence. The live forecast and its
separate 2027 tests are unchanged.

## Results

All 6,382 qualifying events in the [fixed catalog](../data/catalog.csv) count,
including repeated events and depths reported as exactly 10 km. Positive score
differences favor the model with geometry.

| Sample | Events | Geometry + history hits | History hits | Log gain in nats/event |
| --- | ---: | ---: | ---: | ---: |
| 2024 | 2,678 | 2,381 | 2,394 | −0.0060 |
| 2025 | 3,704 | 3,152 | 3,191 | +0.0236 |
| Both years | 6,382 | 5,533 | 5,585 | +0.0112 |
| First event per cell per month | 4,175 | 3,555 | 3,585 | −0.0015 |
| Omit exact 10 km reports | 3,406 | 3,180 | 3,201 | +0.0222 |

Geometry caught 43 events missed by history, and missed 95 that history
caught. Its shaded cells contained **86.7%** of epicenters, compared with
**87.5%** for history alone. The geometry map put 86.1% of its probability
there. Of 3,667 shaded cells, 2,035 went empty over two years. History alone
left 2,011 empty. An empty cell was assigned a probability, never a guarantee.

The full probability comparison gives a small gain with a 95% block interval
of **−0.0049 to +0.0300 nats/event**. Moving probability within the shaded
area can improve that score even while the boundary excludes more events.
The interval includes zero and the gain disappears when we limit the influence
of clustered activity. These results give no clear advantage to geometry.

## Inspect the differences

![2024–25 location test on the atlas globe, with green hits, pink misses and the monthly counts below](footprint.png)

Open `#backtest?compare=first`. Green circles are hits, pink diamonds are misses and orange
cells form the forecast area. The full globe plots epicenters. Zoom in with
**Learned geometry** on to see events at their reported depths. Only the
epicenter determines a hit or miss. The timeline and legend count events
worldwide unless you apply filters. Zooming leaves the counts unchanged.
The global score stays fixed. **Show only disagreements** isolates 138 events.
Changing models reverses which of those count as hits.

The following examples were chosen after scoring. Ranks run from 1 to
73,336, with a cutoff of 3,667. Append the hash to the atlas URL.

| UTC date | Event | Geometry rank | History rank | Globe link |
| --- | --- | ---: | ---: | --- |
| 2025-07-29 | M8.8 Kamchatka | 169 | 168 | `#backtest/us6000qw60?compare=first` |
| 2025-03-28 | M7.7 Mandalay, Myanmar | 5,396 | 6,411 | `#backtest/us7000pn9s?compare=first` |
| 2025-11-21 | M5.6 southeast of Severo-Kurilsk | 3,075 | 4,077 | `#backtest/us6000rpql?compare=first` |
| 2025-03-10 | M6.5 near Jan Mayen | 3,783 | 3,640 | `#backtest/us6000pxvx?compare=first` |

## Inputs and time separation

- [USGS ANSS ComCat](https://doi.org/10.5066/F7MS3QZH), worldwide M4.0+
  through 2023. We checked 173 [FDSN queries](https://earthquake.usgs.gov/fdsnws/event/1/)
  against [recorded digests](../data/footprint-history.meta.json). Of 505,580
  distinct events we use 505,197 from 1900 onward. The 383 earlier reports
  overlap the historical source. A missing depth does not remove a historical
  epicenter from the location features.
- National Geophysical Data Center / World Data Service (NGDC/WDS),
  [NCEI/WDS Global Significant Earthquake Database](https://doi.org/10.7289/V5TD9V7K),
  NOAA National Centers for Environmental Information, accessed 2026-12-26.
  Of 2,603 reports through 1899, 2,546 have coordinates, reaching back to
  2150 BCE. These reports depend heavily on damage, size, population and
  documentation. They enter as a separate, broad feature. See the
  [source record](../data/footprint-ancient.meta.json).
- Geometry uses the [atlas fit](methods.md#learned-volume-on-the-globe).
  The 1990–2023 M4.8+ snapshot has 97,910 events, of which 53,096 remain
  after excluding common default depths. This sample overlaps the extended
  archive. The two catalogs are never added together as counts. Training
  targets come from the atlas snapshot, including defaults. The forecast
  and the fitted volume on the globe use the same geometry sample.

Coverage varies over time and by location, particularly for smaller events.
These maps describe the distribution of cataloged earthquakes. They provide
no measure of damage or physical causation.

## From a 3D volume to a probability map

1. Divide Earth into 73,336 equal-area cells (about 83 km across) with the
   [existing grid](../research/atlas/src/grid.rs). For every two-year window
   starting in 1996, 1998, …, 2024, use only events before January 1 of its
   first year to compute the inputs. Refit the local 3D mixture at each
   boundary. The last fit has 355 curved components. Slab2, fault maps,
   plate boundaries and the display contour level never enter the forecast.
2. For each [component](../research/footprint/src/layers.rs), integrate its
   fitted Gaussian coordinates and normal residual using a deterministic
   low-discrepancy sample (bases 2, 3, 5, 7). Each point has weight equal to
   the original component weight divided by the sample count. Transform its
   3D position back to geodetic coordinates, retain 0–700 km depths, and sum
   mass per cell. Accumulate deep mass below 70 km, dip in radians and
   log(1 + 100 km × maximum absolute principal curvature), all weighted by
   mass. Smooth these sums over cell centers with a 45 km Gaussian. The four
   features are log(1 + cell count × mass) and the remaining three sums
   divided by mass plus one uniform cell's share.
3. Both models use seven history features. The [export](../public/data/footprint-model.json)
   lists their magnitude ranges and Gaussian smoothing widths. Each layer
   is transformed to log(1 + density relative to uniform). The common
   reference distribution mixes 80% narrow and 18% broad M4.8+ history
   since 1973 with 2% uniform mass. It gives every location positive support.
4. [makoto-learn](https://github.com/soramitsu/makoto/tree/master/crates/makoto-learn)
   fits the local bends and proposes nonlinear corrections to this reference
   using the [folded model](../research/outlook/src/fold.rs). Every cell
   contributes exposure, including zero-event cells. We use 1996–2017
   targets for proposals and 2018–2023 to choose the number of folds.
   Refit coefficients on both periods together. The geometry model uses
   11 inputs and retains seven folds. The matched history model uses seven
   inputs and retains six. Each final cell weight is reference probability
   times exp(log correction), normalized over Earth.
5. Store both maps as contiguous little-endian Float32 arrays, geometry
   first. [Scoring](../scripts/score-footprint.mjs) uses those same values.
   Rank by decreasing probability then increasing cell index. Take the
   ceiling of 5% of cells. Compute the mean log ratio of the two maps at
   observed epicenters. Resample paired counts and sums in 5° × 5° cells
   by calendar quarter, 2,000 times, including empty blocks. The interval
   excludes uncertainty from fitting the models. The two sensitivity
   checks reuse the identical maps.

## Reproduce

Use the repository's Node 24, Python 3 and Rust setup. A clean checkout needs
the pinned Makoto dependency. The first research run needs network access
for archived ComCat inputs. Ordinary website builds use only local exports.

```sh
sh scripts/setup-makoto.sh
npm run footprint
cargo test --release --locked --manifest-path research/footprint/Cargo.toml
```

The command verifies the ComCat digests, verifies the committed NOAA table,
isolates the pre-2024 geometry rows, fits both maps and finally scores them.
It stops if ComCat has revised a pinned response. Cached inputs live under
`.cache/footprint` and `.cache/sources`. The existing geometry cache under
`.cache/worlds` is keyed by training values and configuration. To repeat just
the score with no network or Rust, run `node scripts/score-footprint.mjs`.
[Scores](../public/data/footprint-score.json) include checksums of the input
catalog and [maps](../public/data/footprint.bin).
