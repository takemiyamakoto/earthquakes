# Is the ocean timing contrast a depth effect?

**Moving the receivers through the modeled rock explains little of the
original reversal. Giving shallow and deep earthquakes the same geographic
weights leaves the contrast in place.** The signal varies across years,
and the data cannot establish a physical cause.

This extends the [previous depth experiment](reversal.md). The outcome
is modeled Coulomb stress at the earthquake time minus its average over
127 evenly spaced times in that UTC year, in pascals. Positive values
favor the chosen shear direction. The times, locations and mechanisms
come from [Global CMT](https://www.globalcmt.org/CMTfiles.html). We
have no direct stress or fluid pressure observations on these faults.

We used 11,229 earthquakes of Mw ≥5.5, with centroid depths in (0, 40]
or (70, 150] km below sea level. We excluded events preceded within
seven days and 200 km by another Mw ≥5.5 event. We kept the two
[previously inspected samples](../research/loading/slab-plan.md)
separate. The first combines 1977–1999 and 2014–2025, where we first
observed opposite signs. The second covers 2000–2013. Every comparison
here is exploratory.

## Put the same earthquake at two depths

Use the estimated slab geometry and local background orientation described
below. Put each deep receiver at its actual depth in rock and at 15 km
in rock, retaining its horizontal coordinates, mechanism, ocean load,
background orientation and all 127 times. At the new depth, update the
host material and whether the receiver falls inside the slab.

| Deep earthquakes | Count | Actual | At 15 km | Actual minus 15 km | 95% year interval for change |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1977–99 and 2014–25 | 1,126 | −55.1 | −51.9 | −3.2 | −25.4 to +19.4 |
| 2000–13 | 443 | +30.3 | +24.7 | +5.6 | −55.6 to +62.9 |

The negative deep mean in the first sample has a 95% year interval of
−107.5 to −4.7 Pa. In the second it is −69.7 to +134.6 Pa. Over **all**
comparison times, pooled correlations between deep and 15 km stress
were +0.890 and +0.901. Of sites with varying stress, 220/1,100 and
81/432 had negative correlations. Local inversions are possible, but a
general phase inversion would give a very different pattern.

## Compare shallow and deep earthquakes in the same places

The gap below is **deep minus shallow**, in Pa. First restrict to 1° cells
containing both groups. Then give each cell the same weight on both
sides. Finally repeat at a common 15 km depth for *both* groups, keeping
the original group labels and weights. The final row isolates what
changing receiver depth contributes to the matched gap.

| Calculation | 1977–99 and 2014–25 | 2000–13 |
| --- | ---: | ---: |
| All events, shallow / deep | 6,696 / 1,126 | 2,964 / 443 |
| Shared cells, shallow / deep | 1,015 / 665 in 242 cells | 252 / 188 in 91 cells |
| All events at actual depths | −71.9 | −17.4 |
| Only shared cells, equal weight per event | −115.8 | −14.8 |
| Same cell weights for both groups | **−121.5** | **+49.5** |
| Same weights, both groups at 15 km | −124.4 | −17.1 |
| **Contribution from depth** | **+2.9** | **+66.6** |

The first sample changes most when we drop places lacking a comparison
group. The gap becomes 43.8 Pa more negative. Reweighting the shared
places moves it another −5.7 Pa (95% year interval −92.8 to +64.0).
The original negative gap persists even at fixed depth. In 2000–2013
the matched estimate is unstable. Reweighting moves it +64.3 Pa
(−83.7 to +175.4), and a half-cell shift in the grid changes its sign.

| Matched estimate | 95% by year | 95% by 5° area |
| --- | ---: | ---: |
| First sample, actual | −247.5 to −5.9 | −243.5 to +8.4 |
| First sample, depth contribution | −35.5 to +34.5 | −39.2 to +41.1 |
| 2000–13, actual | −232.0 to +198.4 | −219.1 to +379.2 |
| 2000–13, depth contribution | −19.3 to +124.2 | +0.6 to +150.5 |

The spatial interval for the first matched gap crosses zero. The
2000–2013 depth contribution is positive in the spatial resampling
but uncertain by year. On all events without geographic filtering,
the depth contribution is −3.6 and +2.5 Pa respectively. Sparse
overlap limits the conclusions, especially in 2000–2013.

### What changes with the definition of a place?

Each row uses the combined model and the indicated geographic restriction.
Counts are shallow / deep. Intervals are 95% by year. Same fault class,
same slab and same five-year bin each add a separate restriction to 1°.

| Match | First sample | Gap (Pa) | 2000–13 | Gap (Pa) |
| --- | ---: | ---: | ---: | ---: |
| 0.5° | 371 / 305 | −66 (−216 to +143) | 47 / 49 | −266 (−782 to +274) |
| 1° | 1,015 / 665 | −121 (−247 to −6) | 252 / 188 | +49 (−232 to +198) |
| 2° | 2,116 / 938 | −108 (−184 to −28) | 654 / 332 | −32 (−218 to +154) |
| Shift 1° grid by half a cell | 1,044 / 684 | −136 (−247 to −9) | 250 / 168 | −50 (−306 to +237) |
| Same fault class | 492 / 349 | −224 (−409 to −45) | 106 / 91 | −205 (−720 to +89) |
| Same unique slab ID | 863 / 610 | −112 (−254 to +26) | 218 / 178 | +32 (−245 to +233) |
| Same five-year bin | 313 / 256 | −160 (−323 to +64) | 120 / 111 | −84 (−487 to +171) |
| Only freely estimated depths | 589 / 512 | −126 (−297 to +45) | 153 / 142 | −26 (−300 to +247) |

The same-fault-class gaps are negative in both samples. The second
sample is imprecise, and the modeled depth contributions for this match
are −3.7 and +30.7 Pa. Matching on broad fault class still allows
different plane orientations and different positions relative to a
trench. Timing, geometry within cells, stress orientation, catalog
effects and chance can all contribute to the residual at 15 km.

### Hold the map fixed across both periods

We added this check **after seeing** the difference in coverage above.
Only 61 one-degree cells in 37 larger areas contain both depth groups
in both periods. Give each of those cells a single common weight equal
to the reciprocal of the sum of the four reciprocal counts. Resample
the same 5° areas jointly across periods and depths in 1,999 draws.

| Sample | Shallow / deep | Matched gap (Pa) | At 15 km (Pa) | Depth contribution and spatial 95% interval (Pa) |
| --- | ---: | ---: | ---: | ---: |
| 1977–99 and 2014–25 | 429 / 280 | −286.2 | −287.6 | +1.4 (−51.6 to +54.6) |
| 2000–13 | 180 / 144 | −0.3 | −69.6 | +69.3 (−5.1 to +163.5) |

The matched gap differs by +285.9 Pa between the two samples, with a
spatial interval of −41.5 to +598.8 Pa. The first sample's estimate
depends strongly on which places are included. Its negative sign
survives both geographic balancing and moving the receivers. This
small subset cannot establish that the physical response changed
between periods.

The [tectonic history follow-up](loading-cycle.md) tests whether
preceding local mechanisms and recurrence intervals account for those
differences. It requires ten calendar years of history per target.

## What the added physics changed

The following are **deep group means**, in Pa. The reference replays
the previous layered coastal model with hydraulic diffusivity 1 m²/s.
It includes the four tidal harmonics, the 500 km load footprint,
ETOPO surface elevations and CRUST1.0 elastic properties.

| Calculation | First sample | 2000–13 |
| --- | ---: | ---: |
| Reference, catalog slip | −60.37 | +21.66 |
| Inclined slab, catalog slip | −60.95 | +22.93 |
| Background shear direction alone | −54.06 | +29.24 |
| **Inclined slab and background direction** | **−55.06** | **+30.31** |
| Same members, horizontal mechanical normal | −54.22 | +29.74 |
| Recompute the whole column with slab boundaries | −54.32 | +29.50 |
| Use background to choose a plane, keep catalog slip | −68.15 | +33.29 |

The combined model changes the **shallow** means from +16.11 to +16.89
and +44.83 to +47.71 Pa. For the deep group, the interaction between
the slab and the background direction is −0.42 and −0.19 Pa, after
subtracting the two individual changes from the combined change.
Varying the shear modulus ratio from 0.9 to 1.2 gives −53.06 to −56.05
and +28.17 to +31.37 Pa. Changing the assumed normal thickness from
30 to 90 km gives −55.03 to −56.59 and +28.00 to +30.20 Pa.

| Coverage | Unique Slab2 surface | Inside the 50 km layer | Stress direction available | Both adjustments |
| --- | ---: | ---: | ---: | ---: |
| First sample, shallow | 2,980 | 1,260 | 5,223 | 1,187 |
| First sample, deep | 1,064 | 778 | 770 | 527 |
| 2000–13, shallow | 1,340 | 666 | 1,712 | 530 |
| 2000–13, deep | 426 | 314 | 140 | 92 |

Only 92 of the 443 deep earthquakes in 2000–2013 receive both adjustments.
Among deep sites receiving both, the paired change from the reference
is +12.1 Pa (−10.0 to +36.1) and +25.9 Pa (−11.5 to +66.7). Missing
coverage dilutes the effect of the adjustments on the full samples.

## Mechanical assumptions

### Slab geometry and elasticity

The [USGS Slab2 model](https://www.usgs.gov/data/slab2-a-comprehensive-subduction-zone-geometry-model)
is an inferred surface. It draws on seismic observations and cannot
independently confirm the rupture geometry. We read the pinned
[0.2° grid](../data/reference/slab2.csv), take the median where source
samples share a node and require four corners from the same slab.
Bilinear depths and their slopes give the local tangent. We average
adjacent slopes on grid lines. Where two surfaces overlap or corners
are missing, we keep the host properties. We never use earthquake depth
to select a surface.

Let **n** be the upward unit normal. At sea-level depth d and surface
depth h from Slab2, the local inward distance is (d − h) nᵤ. In the
15 km comparison, d is 15 km minus the local elevation. The illustrative
slab occupies normal distances from 0 up to 50 km and has shear modulus
ratio r = 1.10 relative to the host, with the same Poisson ratio ν.
These are sensitivity settings, with no site-specific calibration of
stiffness or slab thickness.

At the receiver, apply the [welded interface conditions](https://www.nuquake.eu/Publications/Kristek_etall_GJI-S-16-0266.pdf#page=5)
to each tidal stress harmonic. Use tension positive and define P = I − nnᵀ
and q = nᵀσn. Requiring equal traction and equal in-plane strain in two
isotropic materials gives

```
σ′ = σ + (r − 1) [PσP − ν q P / (1 − ν)].
```

This approximates the local stress inside a tilted layer. It preserves
σn, scales purely tangential shear by r and returns exactly σ when r = 1.
The horizontal control changes only the mechanical normal, retaining the
same membership. In both cases the undrained pressure becomes
−0.5 tr(σ′)/3. We retain the original hydraulic boundary correction once.
This omits new diffusive boundaries on the inclined faces.

As a separate check, split each column where the two slab faces
intersect its vertical line, preserving all original rock interfaces.
Their vertical separation is 50 km divided by nᵤ. Increase the shear
modulus throughout that section, solve the full elastic and diffusion
problem again, and omit the local substitution. This represents load
transmission above and below a horizontally layered slab. Both models
omit three-dimensional scattering and deformation along the trench.
A coarse tangent can also misrepresent steep or folded slab geometry.

### Background stress direction

A constant stress added on a fixed plane and slip vector cancels from
the time difference. We test a directional effect instead. Treat
neighboring mechanisms as a proxy for the orientation of background
deviatoric stress, subject to the [assumptions behind focal mechanism
stress estimates](https://www.jstage.jst.go.jp/article/jgeography/128/5/128_128.797/_article/-char/en/).
The proxy measures the consistency of deformation. It supplies neither
absolute stress nor an estimate of how close a fault is to failure.

- Use Mw ≥5.5 mechanisms in the same period and depth band within
  200 km. Include clustered neighbors for this estimate. Exclude the
  target UTC year and a 30-day buffer on either side. Other years may
  include later earthquakes, so this calculation is retrospective.
- Parallel transport each pair of plane normals a, b to the target.
  Average the unit double couples (abᵀ + baᵀ)/√2 within year and then
  across years. Require at least eight mechanisms in five years and
  a Frobenius norm of at least 0.35 before normalizing the stack S.
- For plane a, normalize (I − aaᵀ)Sa to get the background shear direction
  v. The first-order change in shear magnitude is vᵀσ′a. Add 0.6 times
  the sum of normal stress and pore pressure. Average over both candidate
  planes. This changes the shear direction relative to catalog slip.
  If the stack or either direction is unavailable, keep catalog slip.
- The alternative plane-choice check retains observed slip and selects
  the plane with the larger background Coulomb value. Ties and missing
  estimates keep the two-plane average. No choice uses ocean phase.
  The active plane is unknown.

### Geographic comparisons and uncertainty

For a shared cell with s shallow and d deep earthquakes, use weight
sd/(s+d) on each group's mean. This is the depth coefficient in a
regression with a separate intercept for every cell. Cells are centered
on integer degrees and wrap at the antimeridian. Five-year bins begin
in years divisible by five. Fault classes follow the [ocean study](ocean-loading.md).
The slab-ID check requires a unique surface under both epicenters, even
when the centroids lie outside the assumed stiff layer.

Each gap equals the difference of two means. Its change at 15 km is
computed from the same rows with identical weights. Geographic year
intervals use 1,999 whole-year bootstrap draws, redetermining overlap
and weights each time. For 1° cells we also resample enclosing 5° areas,
using the same draw for both groups and depths. The two intervals
describe different sources of variation. Sparse cells may disappear
in a year draw. The output records valid draw counts, effective sample
sizes and the range when dropping one occupied 5° area at a time.
Band means and changes use the earlier 9,999 year draws and shift tests.
All intervals are pointwise and conditional on the estimated stress
directions, material properties and catalog. There is no correction for
the many exploratory comparisons.

## Reproduce

Prepare the [ocean and depth study inputs](reversal.md#reproduction).
The extra Slab2 input is already in the repository. From the repository
root, the following commands verify the model, rerun the comparisons
and check the saved aggregates.

```sh
cargo test --release --locked --manifest-path research/loading/Cargo.toml
cargo run --release --locked --manifest-path research/loading/Cargo.toml -- slab > .cache/loading/slab-results.json
diff -u research/loading/slab-results.json .cache/loading/slab-results.json
python3 -m unittest discover -s scripts -p 'test_slab_results.py'
```

The runner verifies input digests and requires the earlier D1 means
and amplitudes in both samples and both bands to agree within 0.000001 Pa.
The [aggregate results](../research/loading/slab-results.json) distinguish
`reference` from `combined`. In each geographic comparison, `support`
is the full gap minus the gap on shared cells, and `mix` is the latter
minus the gap with common weights. The matched `at15` and
`depth_increment` add to the matched actual gap. These four terms sum
to the full gap. Small numerical differences between platforms are possible.
