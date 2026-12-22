# The first model

This is the depth model behind the Explorer's **Surface curvature** and
**Intersections** layers. Its outputs are frozen in
[baselines/v1](../baselines/v1) with checksums. The
[first occurrence study](occurrence.md) used the same method on earlier years.
The [revised model](methods.md) replaces it for new results.

**What we learned since.** In 30 of the 42 groups with a crossing, most of the
crossing lies within 8 km of 10 km depth, the usual default. Crossings in the
revised model seldom repeat between decades. See [Findings](findings.md).

## Depth scores

We fit through 2023 using 27,507 events.
Given each test epicenter, we estimated depth. Mean absolute errors are in
kilometers, weighted equally by event. A global median gives 43.22 km.

| Scale | Groups | Groups with two sheets | Groups with a crossing | Group median | Plane | Pooled curve |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Broad | 17 | 7 | 7 | 41.52 | 41.13 | 40.27 |
| Regional | 62 | 28 | 23 | 40.37 | 31.93 | 29.32 |
| Local | 102 | 51 | 42 | 39.92 | 30.08 | 26.69 |

The pooled curve beat the plane in 59 of 102 local groups and the group
median in 41. Near Tonga (18.76° S, 175.39° W), the curve reduced error
from 81.9 to 65.7 km across 346 events. Here the **two descriptive sheets**
intersect at just 12.1–14.7 km depth. In 24 of 42 local groups with a crossing,
all sampled crossings lie shallower than 20 km.

**Depth conventions matter.** Exactly 15,348 depths are 10 km. USGS
[sometimes assigns fixed depths](https://earthquake.usgs.gov/data/comcat/data-eventterms.php#depth)
when observations poorly constrain them. We held the geographic groups fixed
and excluded exact 10 km depths from fitting and scoring, retaining groups
with at least 40 other training events. On the same 3,335 eligible events,
the refitted curve scored 30.39 km and the refitted plane 34.64 km. The
original fits scored 34.97 and 40.53 km on this subset. Exclusion can remove
genuine measurements too.

## How the geometry works

1. **Nested groups.** Run spherical k-means on training epicenters with
   distant seeds. The three levels have at most 18, 5 and 4 children per
   parent. Prune groups below 40 training events and reassign their members.
   A parent can continue as one child. Route each event to the nearest center
   among siblings at each level using location alone. Every location gets
   assigned, even far outside the sampled area.
2. **Curved sheets.** Center an azimuthal equidistant projection on each
   group with Earth radius 6,371 km. Model depth in km using east and north
   coordinates `x,y` and the basis `1, x, y, x², xy, y²`. In
   [surface.rs](../model/src/surface.rs), center the coordinates and divide by
   the RMS radius with a 40 km floor. Quantize the five features and depth
   at 1,000 units per normalized feature or km. Run Makoto's affine search
   on up to 4,086 evenly spaced chronological samples plus ten paired rows
   that penalize slopes and quadratic terms. Recenter the intercept using
   the upper median residual across the full group.
3. **Latent membership.** Also fit two sheets from four starting partitions
   based on depth, pooled residual sign and sign changes across either axis.
   Alternate assignment to the smaller absolute depth error and refitting
   for up to eight rounds. Keep a pair only if training reconstruction error
   drops by over 45% and over 5 km. Each sheet needs at least 24 events,
   5% of the group and a minor RMS spread of at least 5 km. The hierarchy
   nests geographic groups. Sheets at different levels are fit independently.
4. **Bends and crossings.** Restrict each sheet to two RMS spreads along its
   principal axes and raw depths of 0–700 km. Take the largest absolute
   principal curvature at each location. For two sheets in one group, trace
   zero depth difference on a triangulated 96 × 96 grid and refine the roots
   by bisection. Keep segments supported by both sheets with normals at
   least 5° apart. Tiny crossings can be missed. The globe and occurrence
   tests share [the geometry code](../src/manifolds.ts). The globe uses a fixed
   color scale. The 3D plot scales color to the group's sampled maximum.
5. **Scoring depth.** Estimate depth using one pooled quadratic at the routed
   location, clipped to 0–700 km. Picking the closer of two sheets from an
   observed depth would leak the answer. The [plane baseline](../model/src/plane.rs)
   uses Makoto's integer affine fit in rounded km with a median adjustment
   and depth in tenths of a km. The section shows a slice transverse to a
   crossing where available. Dots project the whole group onto that line.

An intersection of fitted sheets can reflect overlapping sequences, the
survey footprint or depth conventions. Broad charts also distort distant
locations. These surfaces cannot uniquely identify a fault, establish
causality or assess hazard. To investigate a physical mechanism, compare
with independent seismic imaging, geodetic motion and focal mechanisms,
account for related sequences, and preselect a new evaluation period.
