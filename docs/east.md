# Ocean loading and earthquake reporting at 127° E

**Only the northern cell shows a larger decline during opposing tides.**
At 6° N, the early opposing mean rests on two earthquakes with very
different phases. At 2° N, the mean was already negative and fell more
during reinforcement. Neither the modeled local ocean response nor
three-dimensional elasticity explains that difference. Regional stations
helped locate the small earthquakes that drew attention to these cells.
The data offer much less leverage on whether earlier monitoring would
have found comparable sequences.

![Opposing and reinforcing phase means by period and the three contrasts with their year resampling ranges](east.svg)

## Two different histories

We followed up [five of the seven cases](seven.md) in one-degree cells
centered on 2° N and 6° N, 127° E. The 80 targets are Global CMT centroids
with Mw ≥5, depth over 70 through 150 km and no preceding Mw ≥5.5 within
200 km in seven days. We kept the [original selection and weights](m4.md)
from January 8, 1990 through December 2025. The five are larger events
that each followed one nearby M4.0–4.7 earthquake. The other 75 include
three more targets with such a neighbor.

The cosine runs from +1 at maximum modeled M2 Coulomb stress to −1 at
minimum. M2 is the main lunar semidiurnal tide and S2 the solar one.
We call the tides opposing when their modeled **stress phases** on the
receiver differ by more than 90° on the shorter arc. The contrast is
the change from 1990–99 to 2014–25 during reinforcement minus the
change during opposition. Positive values mean a larger decline in
opposition. The middle period shows how the means evolved between
those endpoints.

| Center | Opposing, early → late | Reinforcing, early → late | Contrast | M2 stress contrast |
| --- | ---: | ---: | ---: | ---: |
| 2° N | −0.284 → −0.463 | +0.267 → −0.191 | −0.278 | −422 Pa |
| 6° N | +0.161 → −0.442 | +0.188 → +0.299 | +0.714 | +1,886 Pa |
| Both | −0.181 → −0.456 | +0.226 → +0.018 | +0.068 | +315 Pa |

The two early opposing events at 6° N were **October 8, 1993** (−0.565)
and **April 20, 1995** (+0.887). Dropping the first raises the contrast
to +1.440. Dropping the second gives −0.012. At 2° N dropping any single
endpoint event leaves a negative contrast (−0.532 to −0.086). Both
cells together have a negative opposing mean in **all three periods**.
A difference of changes can be positive without a sign reversal.

Each cell retains its original weight, shared among remaining targets in
each period before normalization by tidal half. M2 excess is relative to
the same receiver's mean over 127 times in its year. Resampling whole UTC
years within periods gives central 95% ranges of −1.174 to +0.980 south,
−0.703 to +2.062 north and −0.732 to +1.078 pooled. Of 1,999 draws,
1,923, 1,783 and 1,999 respectively had all necessary endpoint groups.
A second check shifts both tidal clocks using a common candidate index
within each year and reassigns the halves. Absolute contrasts at least
as large occurred in 61%, 35% and 87% of supported comparisons. These
locations and years have been inspected repeatedly. All ranges and
comparisons are exploratory.

## Is there a local ocean resonance?

**Nearby pressure matters, but the two frequencies see nearly the same
local response.** In [GOT5.5](https://earth.gsfc.nasa.gov/geo/data/ocean-tide-models)
the wet-area mean M2 pressure amplitude within 100 km of each center
was 4.49 kPa south and 5.60 kPa north. At 250–500 km it was 4.47 and
5.45 kPa. Projecting the inner 100 km contribution onto the full complex
M2 stress at each receiver gives median ratios of 0.37 and 0.70.
These are signed projections, so contributions can cancel.

We solved the [linear shallow-water equations](../scripts/loading_east_resonance.py)
on the ⅛° ocean grid with ETOPO depth, constant local Coriolis parameter,
harmonic mean depths at cell faces and closed coasts. We prescribed
the complex M2 or S2 height along wet open edges and held that pattern
fixed while sweeping 24 frequencies from 1.5 to 2.5 cycles/day, including
M2 (1.9323) and S2 (2.0000). The two sites, two boundary patterns, two
square half-widths (3° and 5°) and two drag times (18 and 72 hours)
give 16 curves. Gain is the RMS height in the central 100 km of wet
ocean divided by the RMS open-edge height.

* All 16 curves rose smoothly to the upper end of the sweep. With M2
  forcing, gain at M2 was 0.850–0.940 south and 1.031–1.086 north.
  With the same boundary pattern at both frequencies, M2/S2 gain
  ratios across all runs were 0.9933–0.9987. The phase of mean height
  differed by at most 0.031°.
* Gain differed from the mean of its two shoulders, 0.2 cycles/day on
  either side, by at most 0.15%. The relative RMS error in complex
  elevation against interior GOT values withheld from the solve was
  1.4–4.0%. This checks regional consistency with the same atlas.
  It cannot resolve a small resonance from independent observations.
* Replacing the response at each frequency with the complex mean of
  its shoulders changed the pooled contrast by less than 0.00001.
  We multiplied each receiver's inner 100 km contribution by the ratio
  of smoothed to modeled disk-mean height at its cell center. Applying
  the modeled-to-GOT ratio instead gave +0.0683 to +0.0701.

As a separate test we [partitioned the original load](../research/loading/src/east.rs)
into 0–100, 100–250 and 250–500 km around **each centroid**. The three
complex stresses add back to the original. On the same wet mask we
replaced amplitude, phase or both inside 250 km by the outer ocean's
area-weighted mean amplitude and circular phase around the fixed center.
These substitutions isolate sensitivity and need not describe a
physically attainable ocean.

| Load test | 2° N | 6° N | Both | Events switching half |
| --- | ---: | ---: | ---: | ---: |
| Original | −0.278 | +0.714 | +0.0684 | 0 |
| Finer integration | −0.278 | +0.714 | +0.0683 | 0 |
| Replace local amplitude | −0.277 | +0.714 | +0.0690 | 0 |
| Replace local phase | −0.269 | +0.766 | +0.0817 | 3 |
| Replace both | −0.272 | +0.766 | +0.0798 | 3 |
| Halve pressure within 100 km | −0.289 | +0.714 | +0.0628 | 0 |
| Remove all pressure within 100 km | −0.309 | −0.029 | −0.1904 | 2 |

Keeping the original labels when replacing both gives +0.0754.
Changing inner pressure by ±10% gives +0.0675 to +0.0692. Only the
extreme removal in this table erases the northern difference. This
model omits internal tides, local astronomical forcing, self-attraction,
feedback from deformation and frequency-dependent radiation at the edges.
The boundary already includes remote ocean dynamics. A fixed modern
tide atlas cannot show how the ocean changed between decades.

## Does stress travel differently through a 3D slab?

We applied the same harmonic pressures to a [three-dimensional finite
element model](../scripts/loading_east_fem.py) and changed the material
properties one step at a time. On the same mesh, adding lateral variation
and a stiff slab changed the complex M2 stress by 4.88% RMS relative to
the layered model. The median phase change was 0.028°. All five cases
kept negative M2 cosines during opposition.

| Material or numerical check | 2° N | 6° N | Both | Mean cosine of five |
| --- | ---: | ---: | ---: | ---: |
| Original receiver calculation | −0.278 | +0.714 | +0.0684 | −0.828 |
| Depth variation only | −0.274 | +0.709 | +0.0686 | −0.829 |
| Laterally varying crust | −0.273 | +0.706 | +0.0681 | −0.829 |
| Add dipping slab | −0.274 | +0.707 | +0.0680 | −0.829 |
| Add semidiurnal inertia | −0.274 | +0.707 | +0.0680 | −0.829 |
| Finer mesh with slab | −0.274 | +0.706 | +0.0679 | −0.829 |
| Wider domain with slab | −0.280 | +0.714 | +0.0668 | −0.829 |

The main solve has 22,425 free degrees of freedom, 30 km inner horizontal
spacing, vertical steps of 10–20 km near the surface and receivers,
roller sides at ±850 km and a fixed bottom at 850 km. The fine mesh has
43,326 free degrees of freedom and 22.5 km inner spacing. The wide
domain extends to 1,450 km horizontally from the center and in depth.
Trilinear hexahedra use integrated elastic stiffness and lumped mass.
We solve the two quadratures of each harmonic with stiffness minus
angular frequency squared times mass, requiring relative residuals
below 2 × 10⁻⁸. Inertia alone moves M2 phase by at most 0.011°.
This tests periodic elastic transmission at 12-hour periods. It omits
attenuation, evolving pore pressure and transient earthquake waves.

* Pressure is water density (1,025 kg/m³) times gravity (9.81 m/s²)
  times complex elevation. We integrate at 4 km spacing on a flat
  surface within 500 km of each cell center, with bilinear tide
  interpolation and dry nodes set to zero. ETOPO adjusts the depth
  below rock of the centroid and the top of the slab.
* CRUST1.0 supplies thickness-weighted Lamé parameters and density for
  each element from the local column, extending the mantle downward.
  The depth-only control averages columns within 100 km. Where Slab2
  gives one unambiguous tangent, we increase both moduli by 10% in the
  first 50 km normal to the slab, weighted by the intersected thickness.
  That contrast is an assumption. We interpolate element-center stress,
  resolve shear in the slip direction and add 0.6 times effective
  unclamping. This uses mean tensile normal stress on the two nodal
  planes minus half the mean tensile stress in the volume.
* The earlier calculation centers the load on each receiver. The 3D
  calculation also changes the footprint, boundaries and discretization.
  The homogeneous check against the earlier uniform half-space gives
  5.77% relative RMS M2 discrepancy. Mesh refinement changes the slab
  solution by 0.85% and moving the boundaries by 3.54%. In the uniform
  finite element control one changed tidal label moves the pooled
  contrast to −0.041, versus +0.065 with the labels fixed.
* Weak complex responses can have unstable phases. Comparing the slab
  solve with the original, two southern events in 2008 and 2010 move
  by 120° and 153°. Neither enters the endpoint contrast. Both early
  northern opposing events move by less than 0.10°. Requiring at least
  100 Pa of M2 amplitude and 50 Pa of S2 in **both** solutions retains
  78 events including all five cases. On that same subset the pooled
  contrasts are +0.144 and +0.146. A positive-cosine northern event on
  January 5, 2025 drops out along with the 2008 event. This illustrates
  the sensitivity to which earthquakes enter the comparison.

## What changed in the regional seismic network?

### Arrival times for the five preceding earthquakes

We retrieved [eight USGS phase products](../research/loading/east-picks.json)
for the small neighbors and joined picks to preferred origins. The
table uses the **larger target's** centroid date and the preceding
event's body-wave magnitude. The phase shift compares the 3D slab
model with the original M2 response at the target.

| Case and UTC date | Center | M2 cosine | 3D shift | Prior mb | Stations locating prior event | Nearest |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| A · 2016-04-15 | 2° N | −0.913 | −0.007° | 4.0 | 27 | Ternate, 108 km |
| B · 2016-09-10 | 6° N | −0.991 | −0.032° | 4.1 | 23 | Davao, 171 km |
| C · 2016-10-09 | 2° N | −0.744 | +0.164° | 4.1 | 14 | Ternate, 121 km |
| E · 2020-07-26 | 6° N | −0.894 | −0.112° | 4.7 | 34 | Davao, 146 km |
| F · 2021-07-20 | 6° N | −0.599 | −0.024° | 4.3 | 46 | Davao, 186 km |

[GE.TNTI at Ternate](https://ds.iris.edu/mda/GE/TNTI/) supplied
positively weighted arrival times for all five small origins.
[IU.DAV at Davao](https://earthquake.usgs.gov/monitoring/operations/stations/IU/DAV/)
supplied arrivals for the three northern ones. Counting distinct
network and station pairs avoids counting two phases twice. Omitting
both stations from the recorded geometry widens B's azimuthal gap
from 187° to 240° and moves E's nearest remaining station from 146 to
2,210 km. This holds the origins fixed. Relocation or detection without
the stations would require a separate experiment.

Neither station occurs among the five preferred mb contribution lists.
[ComCat magnitude station counts](https://earthquake.usgs.gov/data/comcat/data-eventterms.php)
were 20, 13, 9, 89 and 24. Distinct stations with explicitly positive
magnitude weights numbered 10, 7, 5, 45 and 12. A station inventory or
a count of arrivals cannot substitute for these magnitude records.

### Availability in 2016

For 2014–18 we checked vertical broadband channel coverage in the
[GEOFON archive](https://geofon.gfz.de/fdsnws/availability/1/) and
[EarthScope MUSTANG](https://service.earthscope.org/mustang/metrics/docs/1/desc/percent_availability/).
From 2015 to 2016 Davao location 00 rose from 89.84% to 99.99% mean
daily availability. Ternate fell from 99.93% to 97.52%. Its longest
2016 interruption was in August. Requiring both stations to have at
least 99% coverage on every UTC date touched by the preceding week,
including the target day, retains A, B and C. Only one other opposing
target occurs across both cells in those five years. Its cosine was
−0.720 and it had no small neighbor.

On the 1,694 days with both channels at least 99% available, 159 small
earthquakes were reported within the two cells and depth band, compared
with 14 on 132 other days. The corresponding annual rates were 34 and
39. The latter estimate uses very few events. Archived coverage can
include later backfills and gives no direct measure of real-time
detection or processing changes.

### How the catalog affects the comparison

The 1990–99 and 2014–25 catalogs differ substantially. Counts below use
the two original cells and depths over 70 through 150 km. Neighbor
searches can cross those boundaries, as happened for C, E and F.

| Early → late | 2° N | 6° N |
| --- | ---: | ---: |
| M4.0–4.7 origins per year | 4.2 → 21.2 | 2.9 → 15.3 |
| Median reported depth error where available | 20.8 → 7.7 km | 14.6 → 7.7 km |
| Median magnitude station count at mb 4.5 | 7 → 28.5 | 10 → 23 |
| Median Global CMT body-wave station count for targets | 23 → 93.5 | 29 → 88 |

The larger targets also have little comparable station coverage. Within
each cell we kept just the overlap between early and late ranges of
body-wave station counts. The south has no late opposing targets left.
The north has only two early and three late targets. Restricting
targets to Mw ≥5.2 retains contrasts of −0.370 south and +1.046 north,
with only two early and two late northern opposing events. At Mw ≥5.5
there are no late northern opposing events. A clean separation of
monitoring changes from seismicity changes is beyond these samples.

## What actually moves the estimate?

In the original [neighbor search](m4.md) a small event had to occur
within 50 km horizontally, within 25 km in depth and in the preceding
week, ending ten minutes before the centroid. All 80 targets matched
unique USGS origins of M ≥4.8 within 90 seconds and 150 km, without a
depth screen. Repeating the search around those origins while retaining
the original centroid mechanisms and tides kept **all five** late
opposing cases. Their horizontal distances were 23.7–42.5 km and
depth separations 4.9–21.6 km. One of the three other links dropped out.

To test the influence of reporting thresholds, we omit **only** late
opposing targets among the five whose small neighbor meets each rule.
This diagnoses the influence of the labels. It cannot recover missing
small earthquakes or change the timing of a recorded larger one.

| Which of the five to omit | Omitted | Remaining two-cell contrast |
| --- | ---: | ---: |
| None | 0 | +0.068 |
| All with mb ≥4.0 | 5 | −0.112 |
| mb ≥4.1 | 4 | −0.025 |
| mb ≥4.2 | 2 | +0.053 |
| mb ≥4.6 | 1 | +0.055 |
| At least 10 reported magnitude stations, gap ≤180°, horizontal and depth errors ≤10 km | 3 | −0.013 |

The rough late-period [completeness estimate](m4.md) is 4.6 in each
cell. Only E reaches it. The paired change after omitting all five is
−0.181 with a 95% year range of −0.519 to +0.003. Even then the northern
contrast remains +0.424 and the southern one −0.424. Omitting all of
2016 instead gives +0.623 and −0.425 respectively, or −0.073 pooled.
Across all eleven cells the contrast falls from +0.198 to +0.126 after
removing the five. The other nine cells alone give +0.235.

Finally, a time-of-day bias could couple reporting to the solar tide.
We held each target's solar hour, receiver and tidal half fixed and
tried each day in its UTC month, independently for each pair. The
five-case mean was −0.828 versus an expected −0.354. Of 918,000 day
combinations, 13,726 (1.50%) were at least as negative. This conditions
on cases selected after inspection and keeps their neighbor labels
fixed. It is a descriptive comparison, with no correction for the
search that led here. For all 80 targets the same clock control gives
a contrast of −0.018 versus the observed +0.068.

**The main limitation is the number and composition of the early
earthquakes.** A stronger test would use independent early waveform
records reprocessed with a common station set and detection threshold,
alongside historical coastal water levels to test whether the local
tidal response actually changed. The present models cannot establish
tidal triggering, a specific active fault or future event times.

## Reproduction

See the [plan](../research/loading/east-plan.md), [follow-up checks](../research/loading/east-checks.md)
and [numerical results](../research/loading/east-results.json). Prepare
the [seven-case inputs](seven.md#reproduction), including the archived
[ComCat quarters](m4.md#reproduction) and cached `seven.json`, then the
[Rust down-dip export](downdip.md#reproduction) for the plane vectors.
Use the same Python 3.12 environment with NumPy 2.2.6 and SciPy 1.15.3.
The two fetch commands retrieve missing files only and check sizes and
SHA-256 digests. Omit `--fetch` for offline verification.

```sh
export PYTHONPATH="$PWD/.cache/loading/transfer/lib" CUTDE_USE_BACKEND=cpp
.cache/loading/py/bin/python -m pip install --no-deps scipy==1.15.3
python3 scripts/loading_east_picks.py --fetch > .cache/loading/east-arrivals.json
python3 scripts/loading_east_uptime.py --fetch --verify
cargo run --release --locked --manifest-path research/loading/Cargo.toml -- east > .cache/loading/east.json
.cache/loading/py/bin/python scripts/loading_east_fem.py
.cache/loading/py/bin/python scripts/loading_east.py > .cache/loading/east-replay.json
diff -u research/loading/east-results.json .cache/loading/east-replay.json
python3 scripts/loading_east_plot.py > .cache/loading/east-replay.svg
diff -u docs/east.svg .cache/loading/east-replay.svg
.cache/loading/py/bin/python -m unittest discover -s scripts -p 'test_loading_east*.py'
cargo test --release --locked --manifest-path research/loading/Cargo.toml
```

The [scorer](../scripts/loading_east.py) combines [catalog checks](../scripts/loading_east_network.py),
[station picks](../scripts/loading_east_picks.py), [availability](../scripts/loading_east_uptime.py),
and [sensitivity tests](../scripts/loading_east_checks.py) with the
two physical models. Numerical roundoff may vary by platform. The
[figure](../scripts/loading_east_plot.py) uses only the published summaries.
