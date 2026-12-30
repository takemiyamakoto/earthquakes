# Can historical deformation explain the reversal at the eleven locations?

**The reconstruction leaves almost the entire reversal unexplained.**
The ocean timing gap fell **993 Pa** from the first era to the last.
A model using the earthquake catalog, tectonic regime and recurrence
estimated a fall of 12 Pa. Adding stress transfer from earlier
earthquakes increased that estimate to 16 Pa. Continuing historical GPS
rates through the gaps gave the wrong direction on the smaller map where
that comparison was possible.

The evidence is strongest about the limits of this particular reconstruction.
We recovered partial histories of deformation at the surface and modeled
elastic changes from earthquakes at depth. We still lack the history of
loading and release on each fault. These are retrospective associations.
The reversal itself is sensitive to which years are included.

The [next experiment](state.md) follows fault contact age, fluid pressure
and creep through time to test whether the sensitivity to ocean tides
changes enough to account for this gap.

## The exact same locations

The [GPS comparison](geodesy.md) identified eleven cells out of seventeen
without a comparable station pair in the last two eras. They carried
69.8% of the original weight and contributed −693 Pa to the overall
−712 Pa change. Here we retain every one of their 212 earthquakes and
renormalize the eleven weights to sum to one. That gives the −993 Pa
change within this set. These locations were selected after inspecting
their contribution, so this is an exploratory follow-up.

The **ocean timing gap** compares modeled ocean-induced Coulomb stress at
each earthquake with its average over 127 times that year on the same
receiver. We subtract the shallow group's mean excess from the deep
group's mean excess. Positive means timing favored slip more at depth.
These pascals describe a difference in timing relative to the modeled
ocean tide. The background stress transferred by prior earthquakes is a
separate quantity.

| Era | Shallow events | Deep events | Gap | Change from preceding era |
| --- | ---: | ---: | ---: | ---: |
| 1986–1999 | 42 | 29 | +642 Pa | — |
| 2000–2013 | 32 | 37 | −438 Pa | −1,079 Pa |
| 2014–2025 | 26 | 46 | −352 Pa | +86 Pa |

The sign changed in the **middle era**. The gap then recovered slightly.
Six of the eleven cells went from positive to negative between the first
and last eras, two changed in the opposite direction and three remained
positive. The change in the weighted mean hides these local differences.
Removing one of six geographic groups at a time left changes from −1,128
to −835 Pa. The 95% spatial resampling range was −1,318 to −461 Pa.
Resampling years within eras gave **−2,332 to +411 Pa**. A median of
only five cells retained all six groups in those draws. A separate
diagnostic rotated ocean phases together within each year. The two-sided
fraction as extreme as the original change was 0.0195 before allowing
for earlier selection and multiple comparisons. The diagnostics address
different uncertainties.

## A shared GPS baseline and opposite changes

Two neighboring Banda Sea cells use the same historical baseline.
The [1992 and 1994 BAPI and SAUM occupations](https://doi.org/10.1029/2001JB000324)
give about 8.3 mm/yr of shortening along 419 km, or 19.7 nanostrain/yr.
Over two nominal years that amounts to roughly 17 mm, or 39 nanostrain.

* At 7° S, 129° E the ocean gap rose **1,625 Pa**.
* At 6° S, 130° E it fell **4,288 Pa**.

One regional shortening rate cannot distinguish those histories. The
nearest endpoints are hundreds of kilometers from the cells. The two
cells also have only 11 and 12 earthquakes, respectively. In the second
cell the final gap comes from one shallow and one deep event.

### What the surveys actually measured

The [campaign inventory](../research/loading/campaigns.json) records the
occupations, frames, uncertainties, coordinates and ten selected pairs.
Eight pairs share first and last survey years. These cover five cells
within 300 km and seven within 500 km. All eight are in the first era.
A different pair has staggered occupations and another spans the 2000
boundary with a single fitted rate. We kept these separate. No pair gave
repeated rates across the three eras.

| Regional GPS pair | Observed interval | Shortening rate | Approximate interpretation |
| --- | --- | ---: | --- |
| BAPI–SAUM | 1992–94 | +19.7 nanostrain/yr | Banda Sea, shared by two cells |
| MANA–TERN | 1992–94 | +295.6 nanostrain/yr | [Bock et al.](https://doi.org/10.1029/2001JB000324) |
| MANA–TERN | 1994–96 | +312.8 nanostrain/yr | [Rangin et al.](https://doi.org/10.1046/j.1365-246x.1999.00969.x), different monuments despite reused names |
| MOTA–TORS | 1997–99 | +139.8 nanostrain/yr | [Calmant et al.](https://doi.org/10.1029/2001JB000644), both sites south of the Santa Cruz center |
| JACQ–WITU | 1990–98 | −7.9 nanostrain/yr | [Tregoning et al.](https://doi.org/10.1029/1999GL010840), staggered visits, 2.0 ± 5.4 mm/yr extension at 95% |

### What happens if those rates persist?

To treat training and test areas alike, we selected pairs from the
[observed velocity compilation for GSRM 2.1](https://geodesy.unr.edu/GSRM/README)
by [Kreemer, Blewitt and Klein](https://doi.org/10.1002/2014GC005407).
This broader compilation includes continuous and campaign observations.
Its study labels alone cannot establish simultaneous occupations.
The selected pairs can differ from the dated surveys above.

For each cell we projected the two velocities toward each other on the
great circle and divided by baseline length. We **assumed** the resulting
shortening rate continued from 1976 to each event year. Only changes
matter after centering. This extrapolates in both directions beyond
the measured intervals. The trend control includes elapsed time
alone. The joint calculation adds the shortening scenario and prior
earthquake stress as separate predictors. GPS motion can already include
coseismic and postseismic displacement. Adding it physically to the
modeled earthquake steps could double count that motion.

| Endpoint limit | Cells | Events | Original eleven-cell weight | Actual gap change | Trend control | With stress | With stress and shortening |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 300 km | 6 | 110 | 56.0% | −961 Pa | +527 Pa | +515 Pa | +504 Pa |
| 500 km | 8 | 149 | 74.8% | −1,045 Pa | +357 Pa | +376 Pa | +316 Pa |

Each subset has just four geographic groups. At 300 km adding shortening to
stress lowered cell error by 7 Pa (95% range −29 to +22 Pa). At 500 km
the difference was −49 Pa (−82 to +7 Pa). Both joint models had larger
errors than estimating zero change. Their controls and training areas
differ from the eleven-cell model below. The large positive estimates
already appear with elapsed time and the other controls.

## A direct offshore check in Vanuatu

The [seafloor review](../research/loading/seafloor.json) found one usable
local differential vertical record in the sources checked. Pressure
gauges at [Wusi and Sabine Banks](https://horizon.documentation.ird.fr/exl-doc/pleins_textes/doc34-05/010023806.pdf#page=6)
were about 79 km apart across the trench near 16° S, 167° E.

* [Ballu et al.](https://doi.org/10.1016/j.asr.2012.06.009) estimated
  relative Wusi subsidence of **11 ± 4 mm/yr** from late 1999 to around
  June 2010, separating the earthquake step. This amounts to roughly
  116 ± 42 mm over the interval, or a change in slope of approximately
  −139 nanoradians/yr. The quoted uncertainty has no specified confidence
  level. Instrument drift is an additional concern.
* The [October 2000 Santo step](https://lienss.univ-larochelle.fr/IMG/pdf/2018_manuscript_hdr_ballu.pdf#page=35)
  raised Wusi relative to Sabine by **57 ± 3 mm**. Our two finite source
  planes gave **+9.8 and +26.5 mm**. The Wusi slant distance to the
  centroid was 30.6 km, just beyond the 29.8 km point-source exclusion.
  Other modeled earthquake steps over this interval summed to about
  +9 to +10 mm. Neither plane reproduces the measured uplift magnitude.

The vertical record demonstrates deformation between and during earthquakes.
A single slope change cannot identify the horizontal strain tensor or
fault loading through all three eras. In this cell the ocean gap actually
**rose 1,432 Pa**. We used the gauges to check displacement and kept
the long-term vertical trend separate from the horizontal fit.

We also compared six observed GPS vectors from [Tonga in 2006](https://doi.org/10.1002/2015JB012242)
and [Raoul in 2021](https://doi.org/10.1029/2024JB030926) with both
rupture alternatives. For the Raoul foreshock, observed eastward motion
was 78 mm and the model gave 87–91 mm. For the mainshock, the early
estimate including the first week was 359 mm and the elastic calculation
gave 512–589 mm. The model misses substantial variation in amplitude.
These observations did not tune the model.

## Stress transferred by earlier earthquakes

We used the [same Global CMT sources](https://www.globalcmt.org/CMTfiles.html)
as the [ocean comparison](loading-cycle.md) and resolved the stress history
on each earthquake's reported mechanism. We fitted the timing relationship
on 6,929 earthquakes in 2,522 other cells. Every evaluation cell and
its surrounding area stayed out of the fit. The error is the weighted
root mean square error of the change across cells.

| Model for all 11 cells | Estimated change | Error |
| --- | ---: | ---: |
| Zero change | 0 Pa | 1,684 Pa |
| Catalog, tectonic regime and recurrence | −11.7 Pa | 1,609.6 Pa |
| Add prior static stress transfer | **−15.9 Pa** | **1,605.9 Pa** |
| Hold receiver locations, depths and mechanisms fixed for the stress term | −13.9 Pa | 1,607.8 Pa |
| Extend stress accumulation back to 1976 | −14.7 Pa | 1,614.1 Pa |
| Let each stress step decay over three years | −8.0 Pa | 1,611.9 Pa |
| Use finite ruptures, same distance exclusions | −18.2 Pa | 1,602.2 Pa |
| Use finite ruptures and include nearby sources | −1.4 Pa | 1,616.1 Pa |

Adding static transfer reduced error by **3.7 Pa** (paired 95% range
−6.3 to +1.2 Pa for the error change). This leaves **−977 Pa** of the
observed change unexplained. For the two adjacent transitions the main
model estimated −21 and +5 Pa. The large first transition dominates
the discrepancy.

### Reconstructed histories at every location

The two stress columns show the change in mean **background** Coulomb
stress from earlier earthquakes between the first and last eras, in
**kPa**, holding the sampled receivers fixed. The last two columns
compare the **ocean timing** change in **Pa** with its estimate using
the actual receivers and prior static transfer. Values in these two
pairs of columns have different meanings and scales.

| Center (°N, °E) | Events | Shallow stress Δ, kPa | Deep stress Δ, kPa | Timing Δ, Pa | Estimated timing Δ, Pa |
| --- | ---: | ---: | ---: | ---: | ---: |
| −56, −27 | 39 | +3.4 | +8.8 | −201 | +12 |
| −30, −178 | 12 | +34.9 | −6.1 | −3275 | −160 |
| −24, −176 | 12 | +7.5 | +1.8 | −156 | −216 |
| −16, 167 | 15 | +2.2 | −4.7 | +1432 | +225 |
| −12, 166 | 15 | +21.7 | −21.1 | −1892 | −72 |
| −7, 129 | 11 | −0.6 | −3.6 | +1625 | +24 |
| −6, 130 | 12 | −7.3 | +47.8 | −4288 | −358 |
| −6, 150 | 16 | +8.6 | −11.4 | −670 | +29 |
| 2, 127 | 36 | −14.4 | −8.1 | −1233 | +138 |
| 3, 128 | 24 | +4.3 | +2.9 | −924 | +56 |
| 6, 127 | 20 | −3.9 | −1.2 | −1397 | −197 |

The [saved results](../research/loading/transfer-results.json) include
40 annual values per depth group per cell (1986–2025), each year's
preceding decade of modeled earthquake loading. The series overlap
and are dependent. They are estimates of **changes** over moving
windows, without an absolute stress reference. The file also gives
tensor shear strain in nanostrain at the actual receivers by era,
displacement checks, campaign uncertainties and scenario values.
Depth pairs are always shallow then deep. The three source counts
are included links, excluded close links and the subset of those
excluded links with Mw ≥7.

## How the estimates were constructed

**Targets and sources.** We matched the original centroids uniquely by
year, coordinates, depth and magnitude. The target bands remain (0, 40]
and (70, 150] km with the earlier quiet-event rule. Sources include
18,757 Mw ≥5.5 catalog earthquakes at all depths in 1976–2025, including
clustered events. For each primary history we use only the ten full
calendar years before 1 January of the target year, within 500 km
three-dimensional distance. The [seven-day lag check](../scripts/loading_transfer.py)
ends seven days before the target and drops three training rows with
incomplete history after geographic exclusion. No target loses coverage.

**Elastic transfer.** We use Earth-centered coordinates, the
[Global CMT format](https://www.ldeo.columbia.edu/~gcmt/projects/CMT/catalog/allorder.ndk_explained)
and the catalog scalar moment times the difference of the T and P axis
outer products. The [full-space calculation](../scripts/loading_transfer.py)
differentiates the
[Kelvin elastic solution](https://amsdottorato.unibo.it/id/eprint/7502/1/Silverii_Francesca_tesi.pdf#page=60).
Its displacement falls as inverse distance squared and stress as inverse
distance cubed. Poisson ratio is 0.25 and shear modulus 30 GPa. We
invert isotropic Hooke's law for strain. The receiver shear strain is
the slip direction dotted with the strain tensor times the fault normal,
without doubling it for engineering shear.

To avoid singular near-source estimates we exclude separations below
20 km or twice the [circular crack radius](https://igppweb.ucsd.edu/~shearer/mahi/PDF/2007/allmann_parkstress_jgr07.pdf#page=4),
whichever is larger. The radius is the cube root of 7 times scalar
moment divided by 16 times an assumed [4 MPa stress drop](https://doi.org/10.1029/2008JB005821).
We retain 25,853 source–receiver links. We omit 152 close links at
84 receivers, including 13 links to Mw ≥7 sources. Proximity therefore
matters to interpretation.

We resolve slip-directed shear plus 0.6 times the mean tensile normal
stress on the two nodal planes, following the [Coulomb stress convention](https://pubs.usgs.gov/publication/70186789).
The main calculation assumes drained conditions. Sensitivities subtract
half the mean normal stress over all three axes from the fault normal
term, widen the cutoff to three radii, change the time window or apply
three-year exponential relaxation. The [ocean model](slab-loading.md)
retains its layering, fluid and slab assumptions. The earthquake step
calculation assumes homogeneous elasticity. Neither accounts for all
postseismic relaxation, fluid migration, locking or slow slip.

**Finite-source check.** For each possible source plane we model a
uniform-slip rectangle with the same area as the circular crack,
starting at a 2:1 length-to-width ratio. We narrow it and preserve
area as necessary to keep it underground. Slip equals moment divided
by shear modulus and area. We split it into two triangles and use
[cutde](https://github.com/tbenthompson/cutde) with the
[Nikkhoo and Walter half-space solution](https://doi.org/10.1093/gji/ggv035).
The [implementation](../scripts/loading_rupture.py) projects positions
around each source and transports the receiver directions into that
frame. We average stresses from the two possible ruptures. We removed
two exactly coincident source–receiver links in the wider catalog after
they landed on a singular triangle edge. These rectangles approximate
unknown rupture dimensions and slip distributions.

**Association and controls.** We used the [earlier within-cell and
within-era estimator](loading-cycle.md#method-and-limits) with magnitude,
depth, free-depth indicator, ocean stress amplitude and its square,
mechanism class, regime and recurrence. The added feature is the
inverse hyperbolic sine of signed cumulative Coulomb stress divided by
10 kPa. Separate ridge regressions by depth use training column norms
and penalty 0.1. Slopes convert differences in average features to
estimated timing changes. A fixed stress offset added to every ocean
phase would cancel.

For a fixed-receiver check we evaluate each prior year at all the
catalog locations and mechanisms in the same cell and depth group.
Each era supplies one third of the receivers. This replaces just the
transfer feature at the original target years. Later receiver geometry
enters this retrospective diagnostic. Earlier-source cutoffs still
apply. The annual histories above average stress before transformation,
while the timing check averages the transformed feature.

**Spatial controls.** Training excludes every target's 5° area and
cell centers within 700 km of any of the eleven. This becomes 1,050 km
for the wider GPS comparison. For the GPS scenario we require both
endpoints in range from the same literature source, individual horizontal
errors at most 10 mm/yr and separation 30–600 km. We exclude UNR and
personal communication entries. Select by nearest farther endpoint,
then distance sum, station codes, source and row. The formal uncertainties
propagate east–north covariance assuming independent sites. They omit
rate extrapolation error. The 300 and 500 km scenarios use 3,958 and
4,048 training events, respectively.

All comparisons use the same six-group weights within their respective
maps. We resample six geographic groups formed by connecting cell centers
up to 700 km apart, including transitive connections. Intervals use
1,999 draws conditional on the fitted slopes. The year and phase checks
also use 1,999 draws. All intervals here are descriptive. No live or
frozen forecast uses the results.

## Reproduction

Read the [analysis plan](../research/loading/transfer-plan.md) and
prepare the [cycle inputs](loading-cycle.md#reproduction) through
`.cache/loading/cycle.jsonl`. Use the same Python 3.12 environment with
NumPy 2.2.6. The first two commands install the finite-source library
in an isolated path and download the pinned GSRM velocity file if absent.
The survey and seafloor ledgers are transcribed from the sources linked
within them. All subsequent checks can run offline.

```sh
.cache/loading/py/bin/python -m pip install --no-deps --target .cache/loading/transfer/lib cutde==26.3.6 mako==1.3.10 MarkupSafe==3.0.4
python3 scripts/loading_campaign.py
export PYTHONPATH="$PWD/.cache/loading/transfer/lib" CUTDE_USE_BACKEND=cpp
python3 scripts/loading_campaign.py --verify
.cache/loading/py/bin/python -m unittest scripts.test_loading_campaign scripts.test_loading_transfer
.cache/loading/py/bin/python scripts/loading_reconstruction.py > .cache/loading/transfer/replay.json
diff -u research/loading/transfer-results.json .cache/loading/transfer/replay.json
```

[The analysis script](../scripts/loading_reconstruction.py) checks the
catalog digests, original counts, weights and timing gaps. Small floating
point differences are possible across platforms. Only aggregate results
are exported. The published studies include the
[Global CMT catalog](https://doi.org/10.1016/j.pepi.2012.04.002)
and [its original methodology](https://doi.org/10.1029/JB086iB04p02825).
