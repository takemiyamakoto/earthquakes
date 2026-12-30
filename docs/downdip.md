# Do the seven-earthquake results recur on other slabs?

**The concentration near minimum M2 stress did not recur.** At the
original eleven locations all [seven cases](seven.md) had negative M2
phase cosines, averaging **−0.811**. In other slab systems, 13 of 27
were negative, averaging **+0.075**. Their mean modeled M2 stress excess
was +123 Pa compared with −1,469 Pa in the seven.

These cases were quiet deep earthquakes in 2014–25 during opposing tides,
each preceded by a nearby M4.0–4.7 earthquake. The geographic comparison
uses previously available data. The original locations, years and
magnitude band had been inspected. We cannot establish tidal triggering
or a change in the physical state of a fault.

![Original and matched earthquakes' M2 phase cosines, with resampling ranges on the geographic comparison.](downdip.svg)

## A common orientation with different timing

The down-dip direction points along the local slab tangent toward
greater depth. We compared it with the extensional T and compressional
P axes from the [Global CMT](https://www.globalcmt.org/CMTfiles.html)
mechanism. Each angle is between 0° and 90° because reversing an axis
leaves it unchanged. We used the same [USGS Slab2 geometry](https://www.usgs.gov/data/slab2-a-comprehensive-subduction-zone-geometry-model)
as in the seven cases. Classifying in-slab mechanisms by down-dip
orientation has a [geophysical precedent](https://doi.org/10.1029/2022GC010498).
Our comparison of the two angles describes relative orientation. It
does not directly measure fault stress or establish that slip occurred
inside a particular layer.

Six of the seven had the T axis closer to down-dip. This was common
elsewhere too. Among the 310 late opposing earthquakes on other slabs,
**22 of 27** with a small neighbor and **211 of 283** without one had
T closer. The mean T angles were 37.9° and 40.2° respectively.

In the tables, +1 denotes maximum modeled lunar M2 Coulomb stress and
−1 denotes minimum. Opposing means the modeled M2 and solar S2 stress
phases are more than 90° apart on the shorter arc. The phase cosine
is dimensionless. Stress excess in Pa subtracts the mean of 127 times
in the same UTC year.

| Opposing events with a small neighbor | Original count | Mean cosine | Other slabs count | Mean cosine |
| --- | ---: | ---: | ---: | ---: |
| 2014–25 | 7 | −0.811 | 27 | +0.075 |
| T closer | 6 | −0.793 | 22 | +0.144 |
| 2016 alone | 3 | −0.883 | 3 | −0.081 |
| Excluding 2016 | 4 | −0.756 | 24 | +0.094 |

The three events outside the original regions in 2016 included just one
negative cosine. Among those with small neighbors in that year there
was only one reinforcing event. Its cosine was +0.664, enough to give
a large apparent difference between halves on its own. The four
original cases outside 2016 remain near the trough, even though the
three in 2016 contributed most of the change in the earlier weighted
contrast. Those two statements refer to the mean in a subset and its
influence on a larger sample, respectively.

## Matching seven against seven

We assigned each original case a different external case during
opposition with the same ordering of T and P angles. Minimizing total
squared distance used the two angles, depth, slab offset, magnitude
and modeled prior stress. Phase was excluded from the assignment.
The chosen seven came from three slab grids. Their mean cosine was
**+0.001** and three were negative. Omitting stress from the matching
criteria gave +0.228.

| Original case | Original cosine | Matched cosine | T angle difference | Depth difference | Slab offset difference |
| --- | ---: | ---: | ---: | ---: | ---: |
| A | −0.913 | −0.561 | 30.1° | 5.9 km | 35.1 km |
| B | −0.991 | +0.318 | 22.0° | 13.6 km | 11.0 km |
| C | −0.744 | +0.204 | 3.7° | 29.3 km | 5.9 km |
| D | −0.532 | +0.619 | 20.0° | 15.4 km | 13.5 km |
| E | −0.894 | +0.785 | 22.9° | 12.7 km | 21.9 km |
| F | −0.599 | −0.402 | 3.9° | 16.9 km | 26.5 km |
| G | −1.000 | −0.957 | 6.1° | 11.1 km | 5.3 km |

These are imperfect matches. For example, C matches closely on T angle
and differs considerably in depth. G is close on phase as well as
several physical attributes, but changing the matching criteria selected
a different counterpart with cosine +0.951. Distance scales were 30°
per axis, 25 km per depth or offset, 0.5 Mw and one unit of asinh of the
decade stress divided by 10 kPa. Only axis ordering was a hard constraint
within this external pool.

As a scale check, even the seven most negative external cases averaged
**−0.769**. Requiring six T-closer cases gave a minimum of −0.755.
Also requiring three in 2016 and four distinct other years gave −0.442.
These are extrema of 888,030, 373,065 and 2,040 overlapping subsets of
the same 27 events. They give no independent trial count or significance
level. There was no external case in 2021, so we could not reproduce
the exact set of years.

## Does opposition amplify the neighbor effect?

Within each tidal half we subtracted the mean cosine without a small
neighbor from the mean with one. For this question the **gap** is
that difference in opposition minus the difference in reinforcement.
A negative gap would reproduce a stronger shift toward the trough
during opposition. Each earthquake has equal weight in this comparison.

| Other slabs, 2014–25 | Opposing difference | Reinforcing difference | Gap | Central 95% by year |
| --- | ---: | ---: | ---: | ---: |
| All orientations | +0.120 | +0.021 | +0.099 | −0.330 to +0.426 |
| T closer | +0.188 | +0.117 | +0.070 | −0.422 to +0.438 |
| P closer | −0.180 | −0.467 | +0.286 | −0.328 to +0.912 |

The T-closer gap at the original locations was −0.777. There was no
P-closer reinforcing earthquake with a neighbor there, so the difference
between the T and P gaps was unidentifiable. On other slabs that
difference was −0.216 (−1.063 to +0.530). Both component gaps were
positive, with only five P-closer cases with neighbors in each half.
In Pa the T-closer gap was −9 (−383 to +323).

* **Timing controls.** We shifted all events in each UTC year together
  on their 127-time grids, independently between years. Every shift
  recomputed both tidal halves and phases, keeping the catalog neighbor
  links fixed. In 1,999 draws, 75.9% of absolute T-closer gaps and
  67.1% of absolute T-minus-P differences reached the observed sizes,
  including a one-draw correction. Using the twelve preceding comparison
  weeks in place of the final week gave T-closer gaps of −0.453 to +0.613.
* **Local controls.** We paired as many events with and without a small
  neighbor as possible in the same slab and tidal half within 100 km,
  25 km of depth and three calendar years. We then minimized squared
  gaps scaled by these limits and 0.5 Mw, without reuse. The 25 opposing
  and 22 reinforcing pairs gave a gap of −0.0004. Requiring the same
  fault class and T/P ordering and favoring similar prior stress left 20
  and 19 pairs and a gap of −0.021. Rematching after omitting each year
  gave −0.267 to +0.246 under the stricter rule.
* **Continuous alignment.** Using cos²(T angle) − cos²(P angle) in place
  of the two classes gave a change in the gap of −0.211 per unit after
  adjustment. Leaving out one slab at a time gave −0.415 to +0.013.
  We used ordinary least squares with all lower-order terms and added
  grid, year, fault class, depth, dip, signed offset, Mw, log amplitude
  using log(1 + Pa), free-depth status, modeled stress histories and
  source coverage. The fitted interaction is sensitive to geography.

### Stress histories and sensitivity to selection

We repeated the [trailing stress calculation](seven.md#local-stress-histories)
using prior Mw ≥5.5 sources within 500 km in three dimensions. The
ten-year histories retained 84,184 source–receiver links and omitted
396 near-source links. All comparison receivers had a ten-year history
and 109 lacked a retained source in the one-year window. Static steps
are modeled changes under homogeneous elasticity. Neither the current
stress nor the small neighbors' slip directions are known.

Among the 27 opposing events with a small neighbor, prior decade
transfer had the same sign on both nodal planes in 23 cases. The
eleven positive cases had a mean cosine of +0.014 and the twelve negative
ones averaged +0.167. In the four remaining cases the signs differed.

The following checks each change one condition for the 27 cases.

| Condition | Remaining | Mean cosine |
| --- | ---: | ---: |
| Exactly one neighbor | 25 | +0.075 |
| No prior Mw ≥5 within 200 km and seven days | 26 | +0.042 |
| M2 amplitude ≥100 Pa | 26 | +0.101 |
| Dip ≥10° | 26 | +0.103 |
| In the assumed 50 km slab layer | 25 | +0.043 |
| T within 30° of down-dip | 14 | +0.207 |
| Omit the South America grid, which supplied 13 | 14 | +0.067 |

Only seven of the 13 grids represented in 2014–25 supplied any of
the 27 cases. Leaving out each grid in turn gave +0.041 to +0.101.
Another six cases beyond the 700 km buffer on the original slab grids
averaged +0.161. They stayed outside the main comparison.

## Did the reversal itself recur?

The earlier **time contrast** compares late minus early in reinforcement
with late minus early in opposition, subtracting the latter. Positive
means a larger decline during opposition. This is a different question
from the neighbor gap within 2014–25. For the original locations, the
time contrast was +0.198 with the original cell weights.

| Other slabs | Reinforcing count and mean cosine | Opposing count and mean cosine |
| --- | ---: | ---: |
| 1990–99 | 155 · −0.025 | 171 · −0.029 |
| 2000–13 | 322 · +0.031 | 324 · −0.005 |
| 2014–25 | 348 · −0.024 | 310 · −0.035 |

| Weighting | Phase contrast | Central 95% by year | Stress contrast | Phase after excluding late opposing cases |
| --- | ---: | ---: | ---: | ---: |
| Equal events | +0.007 | −0.134 to +0.163 | −3 Pa | +0.017 |
| Equal slab grids | +0.121 | −0.196 to +0.433 | +16 Pa | +0.138 |
| Equal one-degree cells | −0.318 | −1.068 to +0.387 | −245 Pa | −0.352 |

For each spatial comparison we kept the same places in both halves
of both endpoint periods, before and after each exclusion. Nine of
14 grids and only 25 of 408 one-degree cells qualified for the main
comparison. The median year resample retained eleven qualifying cells.
The middle period is descriptive. Omitting 2016 gave +0.008 pooled
and +0.127 with equal grids. Among T-closer events the pooled estimate
was −0.064 (−0.234 to +0.142).

The geographic test weakens the case for a general down-dip mechanism
behind the stronger reversal. It leaves local differences, changing
catalog coverage and chance as possible contributors at the original
locations. Sparse support limits more specific conclusions.

## Data and checks

We used the pinned Global CMT and ComCat archives through 2025. From
January 8, 1990 we retained 3,758 Mw ≥5.0 centroids with depths over
70 through 150 km and no preceding Mw ≥5.5 event within 200 km in
seven days. A small neighbor is a ComCat origin more than ten minutes
and at most seven days earlier within 50 km horizontally and 25 km in
depth, using the [previous magnitude band](m4.md). Applying a literal
4.7 ceiling left the 27 unchanged. The [reporting limitations](m4.md)
still apply.

* We reproduced all 272 targets and 127 tidal times per target at the
  original sites. The angle comparison retained 109 of their 110 late
  targets, including all seven. One reinforcing control lacked a usable
  frame.
* We excluded 137 centroids lacking a slab grid, 42 with overlap and
  another 68 lacking a defined tidal phase. Of 3,511 remaining, 1,427
  were within 700 km of an original cell center. A further 454 lay on
  grids represented in the original panel (hal, ker, phi, sco, sol,
  sum, van). The remaining **1,630 targets across 14 grids** provide
  geographic separation. They share catalog and model assumptions with
  the original sample.
* The intervals are central 95% ranges from 1,999 whole-year draws,
  keeping each year's earthquakes together and sampling within period
  for time contrasts. The [results](../research/loading/downdip-results.json)
  also give whole-grid draws for the neighbor comparisons. We omit
  unsupported draws. For the difference between T and P gaps, 1,990
  year draws and 1,924 grid draws retained all groups.
* The [comparison plan](../research/loading/downdip-plan.md) preceded
  inspection of external phase results. [Additional checks](../research/loading/downdip-checks.md)
  include the seven-to-seven assignment and sensitivity to the most
  represented grid. The calculations are exploratory.

## Reproduction

Start with the [seven-case inputs](seven.md#reproduction) and the same
NumPy environment. No additional downloads are needed. The [Rust
export](../research/loading/src/downdip.rs) writes individual data only
to the ignored cache. The [scorer](../scripts/loading_downdip.py) combines
[static transfer](../scripts/loading_downdip_history.py),
[block comparisons](../scripts/loading_downdip_stats.py),
[local matching](../scripts/loading_downdip_pairs.py) and
[seven-case checks](../scripts/loading_downdip_seven.py).
The [chart](../scripts/loading_downdip_plot.py) reads only published
results. Roundoff may vary by platform.

```sh
cargo run --release --locked --manifest-path research/loading/Cargo.toml -- downdip > .cache/loading/downdip.json
.cache/loading/py/bin/python scripts/loading_downdip.py > .cache/loading/downdip-replay.json
diff -u research/loading/downdip-results.json .cache/loading/downdip-replay.json
python3 scripts/loading_downdip_plot.py > .cache/loading/downdip-replay.svg
diff -u docs/downdip.svg .cache/loading/downdip-replay.svg
.cache/loading/py/bin/python -m unittest scripts.test_loading_downdip scripts.test_loading_downdip_pairs scripts.test_loading_downdip_history
cargo test --release --locked --manifest-path research/loading/Cargo.toml
```
