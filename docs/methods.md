# Methods

This page defines the revised model and every score used in the
[findings](findings.md). The [first occurrence study](occurrence.md) and its
model stay frozen in [baselines/v1](../baselines/v1).

## Three separate models

An empty patch of the map can mean quiet rock or a missing seismometer. We keep
three questions apart and never let one stand in for another.

| Question | Model | Code |
| --- | --- | --- |
| Where do hypocenters concentrate? | Mixture of curved patches | [research/patches](../research/patches) |
| Where and when do events follow others? | Cell choice model and ETAS | [places.rs](../research/atlas/src/places.rs), [etas.rs](../research/atlas/src/etas.rs) |
| What would the catalog have recorded? | Completeness, depth quality and station distance | [observability.py](../scripts/observability.py), [antarctica.rs](../research/atlas/src/antarctica.rs) |

## Curved patches

### Coordinates

Convert latitude, longitude and depth to Earth-centered coordinates in km on the
WGS84 ellipsoid. Each patch has its own origin and three perpendicular axes:
`u` and `v` along the sheet, `w` across it. A patch is a height field over its
own tilted plane, so it can stand vertically. The first model wrote depth as a
function of map position and could not.

### Density

A patch assigns density to a point with local coordinates `u, v, w`:

```text
p(u,v,w) = N(u; 0, a²) · N(v; 0, b²) · N(w − f(u,v); 0, s²)
f(u,v)   = c₀ + c₁u + c₂v + c₃u² + c₄uv + c₅v²
```

Shifting `w` by `f(u,v)` leaves volume unchanged, so this integrates to one.
Three nested versions isolate what each step adds:

- **Blob**: equal spread in all directions.
- **Flat**: `f = 0`. This is exactly a Gaussian with full covariance.
- **Curved**: all six coefficients.

*Curved minus flat* therefore measures bending and nothing else.

A mixture sums patches with weights and adds a broad background component per
group. Every event has a probability of belonging to each patch. No event is
assigned outright.

### Fitting

1. **Groups.** Reuse the first model's nested spherical k-means on epicenters
   (18, 5 and 4 children per level, at least 40 events). Depth plays no part.
2. **Number of patches.** Within each group, order events by time. Fit one to
   six patches to the first 75% and score the last 25%. Add a patch only when
   it raises the mean log density by more than 0.01.
3. **Expectation maximization.** Alternate membership probabilities and patch
   updates over the whole planet, so neighboring groups can trade events. Stop
   when the mean log density improves by less than 0.0001, or after 60 rounds.
   Drop patches with fewer than 14 effective events.
4. **Bending.** Regress `w` on `u, v, u², uv, v²` in units of the spreads with
   [makoto-learn](https://github.com/soramitsu/makoto/tree/master/crates/makoto-learn)'s
   affine search. Makoto takes unweighted rows, so systematic resampling turns
   membership probabilities into row counts. Ten pseudo-observations per
   quadratic term pull bending toward zero.
5. **Location error.** Where a catalog gives errors for each event, add their
   covariance to the patch covariance. Global fits omit this because older
   records often lack a depth error. The share reporting one was 32% in 1990,
   14% in 2000 and 71% in 2013.

Floors of 3 km on `s` and 6 km on `a` and `b` stop patches from collapsing onto
repeated coordinates. Fits use only depths that look measured. We exclude
exactly 5, 10, 33 and 35 km, and multiples of 50 km from 100 km down, because
catalogs assign those by convention. Some real depths are lost this way.

### Parents and children

Regional patches fitted to larger groups can guide local bending: the parent's
surface, expressed over the child's plane, replaces zero as the target of
shrinkage. The *guided* row in the results tests this.

### Curvature, crossings and uncertainty

With slopes `p, q` and `g = 1 + p² + q²`, mean and Gaussian curvature of a patch
are

```text
H = ((1+q²)c₃ − pq·c₄ + (1+p²)c₅) / g^1.5
K = (4c₃c₅ − c₄²) / g²
```

Principal curvatures are `H ± √(H²−K)`. We read a patch as a **sheet** when it
has at least 30 effective events and its thickness is under 0.4 of its smaller
spread. A **crossing** is the line where two sheets meet within two spreads of
both centers at an angle of 15° or more. We triangulate one sheet, find sign
changes of the distance to the other and refine them by bisection.

We approximate the standard error of the fitted height as follows.

```text
σ_f = s/√n · √(1 + x² + y² + (x²−1)²/2 + x²y² + (y²−1)²/2),   x = u/a, y = v/b
```

This assumes normal scatter and a known membership. It omits doubt about which
events belong together, so it is a lower bound.

### Learned volume on the globe

The blue volume shows the joint density of the 355 curved components in
[structures.json](../public/data/structures.json). The fit used 53,096
earthquakes from 1990–2023 after excluding 44,814 likely default depths.
All components contribute, including those that fail the descriptive sheet
criterion above. For each position `P`, transform into each component’s
own WGS84 frame and evaluate

```text
D(P) = 10⁶ · 53,096 · Σᵢ weightᵢ · pᵢ(uᵢ, vᵢ, wᵢ).
```

Units are fitted events per million cubic kilometres over the training period.
The exported weights retain their original scale. The broad background terms
are absent from the export. Neither the Slab2 comparison nor the forecast
supplies any part of this field.

From a distance, a deterministic sample of the mixture gives a faint glow.
As you zoom in, the globe tilts to reveal shells of equal density, one inside
another, at 1, 10 and 100 fitted events per million cubic kilometres. **Density**
shows all three or one alone. Color gives depth, as on the ruler, and lines on
the shells mark every 100 km. **Cut** removes the side nearest the reader along
a vertical plane. The face of the cut is colored by density.

We evaluate [the density](../src/density.ts) on a 10 km grid to 700 km depth.
Horizontal coordinates use an azimuthal equidistant projection about the
map center. We skip contributions beyond eight standard deviations in
normalized distance. The shells and the face of the cut are
[drawn on the graphics card](../src/shells.ts) by following a ray through that
grid for each pixel. Between grid points we interpolate the logarithm of the
density and [correct for its curvature](../src/voxels.ts), which keeps sheets
a few kilometres thick from breaking up. The volume fades toward the edge of the
950 km sampling radius. Vertical scale matches horizontal scale. Earthquakes
behind a shell look dimmer, and those in the part cut away are hidden.
Without WebGL 2, [surface nets](../src/isosurface.ts) trace one level at a time
and there is no cut.

The globe has the [shape of the WGS84 ellipsoid](../src/ellipsoid.ts), the one
that the fits use: 6,378.1 km to the equator and 6,356.8 km to the poles. We draw
that 0.34% difference at true scale, so it amounts to a pixel or two for the
whole Earth and to some 20 pixels close up. Latitudes are geodetic, and depth
runs along the local vertical, which misses Earth's center by up to 21 km. Relief
and the geoid only shade the surface. Mountains would raise it by at most
8.8 km and the geoid by about 0.1 km. The forecast's cells and distances still
use a sphere of 6,371 km, as they did when it was fitted and tested.

A lower level can connect concentrations and a higher level can split them.
The grid can miss thin structures. A contour cannot by itself identify a
fault or establish a physical cause.

For a selected historical event, we evaluate the same sum at 1 km depth
intervals beneath its epicenter, retaining every peak. The reported depth
only positions a marker on this profile. The map's 2015–2025 catalog overlaps
the training years, so visual agreement is descriptive. The tests below use
separate time windows.

## Scores

All scores use later events than the fit, except where a table says otherwise.

- **Location in 3D.** Mean natural log of the density at each hypocenter, with
  1% uniform density mixed in so one stray event cannot dominate.
- **Depth given epicenter.** Condition the same density on the map position and
  score the observed depth: log score over 1 km bins, continuous ranked
  probability score (CRPS, in km) and absolute error of the median. Nobody
  chooses a sheet by comparing it with the held-out depth.
- **Intervals.** Resample whole blocks 2,000 times: 5° cells by quarter for
  depth and location, coarse cells by quarter for the cell study. Intervals
  omit fitting uncertainty.
- **Reference.** Local history: a kernel density over past hypocenters, and the
  depths of the nearest past events. Its settings came from the training years.
- **Declustering.** Nearest-neighbor proximity in space, time and magnitude
  (Zaliapin and Ben-Zion 2013) with fractal dimension 1.6 and b = 1. A two-part
  normal mixture sets the threshold. The mixture uses the whole catalog,
  including scored years. It chooses which events the declustered scores
  count, and which past events form the ETAS background map. Every ETAS variant
  shares that map.

## Where: cells and windows

Divide the globe into equal-area cells about 63 km across. For each two-year
window from 1996 through 2025, refit the geometry and the history features on
earlier events only. A conditional choice model gives the probability that an
event falls in each cell. Coefficients come from strictly earlier windows.

| Rung | Adds |
| --- | --- |
| Boundary | Distance to the nearest PB2002 plate boundary |
| History | Smoothed seismicity at two scales, recent activity, moment-weighted activity |
| Support | Number of sheets over the cell |
| Curvature | Sharpest principal curvature |
| Crossing | Proximity to a crossing, decaying over 50 km |
| All | Gaussian curvature, curvature gradient, crossing angle, membership entropy, agreement with the parent |

Checks: leave one broad region out, one event per cell and month, declustered
events, higher magnitude cutoffs, and geometry scrambled by swapping curvature
between sheets and spinning each crossing about its sheet.

Windows before 2014 use years this project had not examined. Later windows
overlap data inspected during development. We report them separately.

## When: triggered sequences

The epidemic-type aftershock model (Ogata 1998) sets the rate of M5+ events to

```text
λ(t,x) = μ·h(x)·exp(β·z(x)) + Σ K·exp(α(mᵢ−5) + γ·z(xᵢ)) · g(t−tᵢ) · k(|x−xᵢ|; mᵢ)
```

`h` is smoothed declustered history, `z` holds sheet support, curvature and
crossing proximity, `g` is a normalized Omori law and `k` a normalized power law
whose width grows with magnitude. We fit four years, then score the next two.
Setting `β = 0` or `γ = 0` tests whether geometry changes the background or the
number of aftershocks. The score is the point-process log likelihood per event.

## How deep: a forecast for the next event

Given the epicenter of an earthquake, [forecast.rs](../research/atlas/src/forecast.rs)
gives a probability for each kilometer of depth. It mixes up to four profiles:

| Part | Depth profile |
| --- | --- |
| History | Nearest earlier events, up to the moment of this one |
| Sequence | Events within 300 km and two years, weighted by distance, age and size as in ETAS |
| Sheets | The fitted sheets, conditioned on the epicenter |
| Joint | Sheets multiplied by a broadened sequence profile |

History and sequence form the reference, so it already sees the aftershocks in
progress. The question is what sheets add.

Each two-year window from 2002 is forecast from earlier events only:

1. Fit sheets on events before the previous two years.
2. On those two years, choose the history setting (4 to 60 neighbors, 4 to 20 km
   of smoothing) that suits history alone. Then find the mixture weights by
   expectation maximization. Isolated and clustered events get their own.
3. Refit the sheets on everything before the window and score it.

An event is *isolated* when its nearest-neighbor proximity, which looks only
backward, lies above a threshold set before the window opened. Default depths
are neither used nor scored. The sequence weights are rounded from the published
ETAS fits. The forecast needs an epicenter, so it says nothing about where or
when an earthquake will happen.

## Live forecast

The [Forecast](outlook.md) page has its own model: ETAS issued ahead of time, corrected
by a folded surface in eleven dimensions. [Its page](outlook.md#method) gives the
equations, tests and limits.

## Independent evidence

None of these enter a fit.

- **Separate decades.** Fit 1990–2014 and 2015–2023 alone and match sheets.
- **[Slab2](https://doi.org/10.5066/F7PV6JNV).** Distance and angle from each
  sheet to the nearest slab surface. The null gives each sheet another sheet's
  orientation. Slab2 used some of the same earthquakes, so agreement shows that
  the method works more than it confirms new structure.
- **[Global CMT](https://www.globalcmt.org).** Angle from the nearer nodal plane
  to the sheet, and from the nearer pressure or tension axis to the plane of the
  sheet. The null turns each sheet to a random azimuth at the same dip.

## Synthetic recovery

[synthetic.rs](../research/atlas/src/synthetic.rs) draws events from a known
bending slab, a slab cut by a vertical fault, or a structureless cloud. It adds
7 km horizontal and 6 km vertical error and, in half the runs, assigns default
depths to 65% of shallow events. We count how often each model finds the true
crossing and how often it reports one that is not there.

## Antarctica

The [2000–2020 catalog](https://doi.org/10.5281/zenodo.10710522) covers events of
mixed origin without labels. Its depth search stopped at about 100 km.

- **Exposure.** Count the months in which the fourth-nearest station on record
  lay within 50, 100, 200 and 400 km of each cell. A choice model on these counts
  predicts where events would appear if only instruments mattered.
- **Mantle structure.** Add temperature at 150 km depth and its gradient from
  [Li et al. (2025)](https://doi.org/10.5281/zenodo.11516434). Test on 45°
  sectors left out of the fit, and against the same field turned about the pole.
- **Swarms.** Count one event per cell and month, or per cell and quarter.
- **Tides.** Schuster's test on the first event in each six hours, at the M2
  tide, the solar and lunar day, and the fortnight. Then rank each period among
  400 neighbors within 30%, because bursts can raise every period together.

## Confirmation

Everything above used data through 2025. We wrote
[protocol.json](../research/protocol.json) and froze its digest with the code
before downloading any 2026 earthquakes. `scripts/confirm.py` runs it once.

### The 2027 protocol

[protocol-2027.json](../research/protocol-2027.json) tests the depth forecast. It was
frozen in December 2026, and `protocol-2027.lock.json` records when. The rules
differ from 2026 in four ways:

- `python3 scripts/confirm_2027.py freeze` saves the forecast itself, with every
  sheet and weight, and refuses to run after 2026 ends or while the protocol is
  marked as a draft.
- The run waits until the date in the protocol. There are no interim looks.
- One claim is primary. A claim with too few events counts as inconclusive.
- Earthquakes from the last days of 2026 are downloaded with the rest, used as
  history and never scored.

The run needs the frozen code. If the project has moved on, run it from the
commit that added the lock.
