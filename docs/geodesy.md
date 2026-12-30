# Can strain accumulation explain the reversal in ocean timing?

**The available measurements leave the reversal unexplained.** Most of the
change occurred in places without comparable GPS records. Where we could
test a change in regional shortening, it gave the wrong direction on
average. None of the 17 locations had the repeated plate coupling and
slow-slip observations needed to reconstruct strain accumulation on the
same fault patch.

## Where the reversal happened

We replayed the [original comparison](loading-cycle.md#a-smaller-map-with-observations-in-all-three-eras)
with the same 334 earthquakes, 17 one-degree cells, 14 larger areas and
weights. The **gap** is the deep minus shallow difference in modeled
ocean loading at earthquake times, relative to other times in the same
year. A positive gap means timing favored slip more in the deep group.
It measures a timing association in pascals, not accumulated stress.

The first row below exactly recovers the earlier result. We split it
after inspection according to whether a fixed pair of GPS stations
within 500 km could be compared between the **last two eras**.
The first three numerical columns are weighted gaps for each set of
cells. The last column multiplies the first-to-last change by the
original weight, so the two contributions add up to the overall change.

| Locations | 1986–99 | 2000–13 | 2014–25 | Weight | Contribution |
| --- | ---: | ---: | ---: | ---: | ---: |
| All 17 | +289 Pa | −305 Pa | −423 Pa | 100% | **−712 Pa** |
| Six with later GPS pairs | −526 Pa | +3 Pa | −589 Pa | 30.2% | −19 Pa |
| Eleven without later pairs | +642 Pa | −438 Pa | −352 Pa | 69.8% | −693 Pa |

The two sets changed in opposite directions between the first and
second eras. **The six cells we can test with later GPS data already
had a negative gap in the earliest era.** Their later decline alone
cannot explain why the full sample crossed zero.

Only six cells went from positive to negative between the first and
last eras. Four went from negative to positive and seven kept the
same sign. Some means depend on one event. For the overall change,
the earlier 95% spatial resampling interval was −1,146 to −217 Pa.
Resampling years gave −1,808 to +278 Pa, which includes zero.
The original reversal and this follow-up are exploratory.

## What the GPS records can test

We examined 75 stations and accepted 243,782 daily positions through
2025. A pair measures shortening along one line. It can include block
motion, elastic loading, postseismic deformation and local station
motion. It cannot identify strain at a deep earthquake or the amount
of stored elastic energy.

* **Within 300 km**, zero cells had the same qualifying pair across all
  eras or even the last two. Allowing a single supported year per era
  did not change this.
* **Within 500 km**, one cell (20° S, 169° E) had a pair across all
  eras. KOUC–LPIL in New Caledonia recorded −0.83, −2.21 and −3.61
  nanostrain per year, respectively. Negative values mean extension.
  The gap in this cell rose 705 Pa. It carries 5.0% of the original
  weight and cannot support a regional model on its own.
* **Within 500 km for just the last two eras**, six cells with 71 events
  shared four pairs. Requiring a rate from the year before each retained
  earthquake left only one cell with both depth groups in both eras.
  No cell passed this stricter check for all three eras.

| Pair for the later comparison | Cells | 2000–13 shortening, nanostrain/yr | 2014–25 |
| --- | ---: | ---: | ---: |
| LPIL–YATE | 2 | −9.29 | −2.75 |
| ASPA–FALE | 2 | +2.44 | +0.27 |
| LAE1–PNGM | 1 | +72.05 | +67.34 |
| CNMR–GUUG | 1 | −10.84 | −13.93 |

We estimated the change in the gap from the change in shortening rate
with a weighted slope through zero. We left out one region at a time,
keeping any cells linked by a shared station or 5° area together.
We required at least three regions. Each comparison used the same cells
and the original weights normalized over that subset.

The gap fell **591 Pa** for the six cells between the last two eras.
The corresponding decline for all 17 was **119 Pa**. The following
scores apply only to the six cells.

| Estimate from the other regions | Mean estimated change | Root mean square error across cells |
| --- | ---: | ---: |
| No change | 0 Pa | 1,043 Pa |
| Common change | −536 Pa | 1,004 Pa |
| Change in regional shortening | +342 Pa | 1,320 Pa |

The shortening model increased error by 316 Pa relative to the common
change (95% interval −176 to +741 Pa) and by 277 Pa relative to zero
(+64 to +682 Pa). We resampled the four held-out groups together with
their paired errors 1,999 times, keeping fitted slopes fixed. Four groups
give very little information about uncertainty. Dropping the offset
screen gave 1,147 Pa error and the same wrong direction. These results
only test a linear relation with regional surface motion.

### Can we measure how much strain accumulated between eras?

Two rates can be available on either side of a break in the record.
As an additional check we measured displacement directly across each
boundary for the five distinct pairs selected above. For each boundary,
we compared daily positions in calendar years equally far from that
boundary at lags of 365, 1,095, 1,825 days and so on. We required 90
matched differences, at least 270 joint fixes per 365 days on average
and no flagged break between endpoints. These are overlapping estimates
of net surface deformation. They cannot be added together.

| Pair | Matched years | Median shortening | Total nanostrain |
| --- | --- | ---: | ---: |
| KOUC–LPIL | 1999 to 2000 | +0.20 mm | +0.65 |
| KOUC–LPIL | 1998 to 2001 | −1.36 mm | −4.34 |
| KOUC–LPIL | 1997 to 2002 | +1.49 mm | +4.76 |
| KOUC–LPIL | 1996 to 2003 | +1.85 mm | +5.92 |
| CNMR–GUUG | 2013 to 2014 | −2.96 mm | −13.21 |

KOUC–LPIL had rates in all three eras but lacked a usable displacement
across 2014. Its sign across 2000 depends on the window. **No selected
pair supported a direct displacement across both boundaries.** Extending
each median rate over all the unobserved years would supply most of the
accumulation by assumption.

## Where fault loading and slow slip are constrained

For a particular patch and slip direction, the proposed loading budget
adds coupled plate advance (coupling fraction times convergence times
elapsed time) and subtracts signed slip released on that patch. A
calculation needs rates that exclude the releases, dated slip amounts
and compatible patch geometry. A net geodetic rate or GPS displacement
may already include the transient. Subtracting it again would double
count it. The [calculation](../scripts/loading_geodesy.py) returns
unknown for missing histories. Converting slip deficit to stress at a
receiver would also require a model of elastic stress transfer.

We found three overlapping local models in the
[coupling review](../research/loading/coupling.json). Each gives one
spatial estimate over a campaign. Their different statistics cannot be
combined into a time series or assigned to all earthquakes in the cell.

| Region and source | GPS span | Inferred slip deficit |
| --- | --- | --- |
| Raoul, [Power et al., figure 5](https://www.naturalhazards.govt.nz/assets/Publications-Resources/1603-tsunami-hazard-kermadec-new-hebrides.pdf#page=49) | 1996–2009 | Roughly 15–75 mm/yr across shaded map pixels, 10th–90th percentiles. This describes spatial variation. |
| Western Malekula, [Bergeot et al.](https://doi.org/10.1029/2007JB005249) | 1992–2006 | 54 mm/yr on a 50 km wide patch assumed fully locked |
| Huon Peninsula, [Wallace et al.](https://doi.org/10.1029/2003JB002481) | 1993–2002 | Local peak of 57 mm/yr under part of the cell |

We screened 295 potentially overlapping reports from ten geolocated
tables in [Dascher-Cousineau and Bürgmann](https://doi.org/10.5281/zenodo.11095805)
(1998–2022). We also checked 800 slab points, 92 with detections, from
[Arroyo-Solórzano et al.](https://doi.org/10.5281/zenodo.19592080)
(1994–2023). Those points summarize detections without event dates.
Thirteen cells had a slab point within 300 km. No positive point or
geolocated report was within even 500 km of any center. The nearest
distances were 979 and 904 km, respectively. These are distances to
reported points, without rupture extents or uniform detection coverage.
**Unreported slip remains unknown.**

Two regional observations illustrate the matching problem.

* Near Santa Cruz, [Hayes et al.](https://doi.org/10.1016/j.epsl.2013.11.010)
  inferred possible aseismic slip in 2013 from seismic observations.
  It supplies no independent geodetic slip budget here.
* At TONG, [Mitsui et al.](https://doi.org/10.1038/s41598-020-80728-w)
  reported a transient with more than one possible explanation.
  In a follow-up check, the station moved east at 88.6 mm/yr before
  (March 2002–April 2006), 94.1 during (October 2009–December 2012)
  and 85.7 after (2014–17). That includes plate motion. The nearest
  cell, 328 km away at 24° S, 176° W, had only one deep event and no
  shallow events in 2010–12. Omitting that cell leaves a first-to-last
  change of −734 Pa.

## Results at all 17 locations

Coordinates are cell centers in degrees north and east. Gaps and changes
are in Pa, rounded independently. The last column shows the pair selected
for the **later** comparison at 500 km. A dash means no qualifying pair.
[Machine-readable results](../research/loading/geodesy-results.json)
include all six counts, the weights, supported GPS years and nearby
observations for each cell.

| Latitude, longitude | Events | 1986–99 | 2000–13 | 2014–25 | Last − first | Later pair |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| −56, −27 | 39 | +696 | +75 | +496 | −201 | — |
| −30, −178 | 12 | +674 | +949 | −2601 | −3275 | — |
| −24, −176 | 12 | +602 | +2286 | +447 | −156 | — |
| −22, 170 | 26 | −627 | −693 | −587 | +40 | LPIL-YATE |
| −20, 169 | 18 | −608 | +995 | +97 | +705 | LPIL-YATE |
| −16, 167 | 15 | −851 | +172 | +581 | +1432 | — |
| −16, −173 | 34 | −1215 | +100 | −1772 | −557 | ASPA-FALE |
| −15, −174 | 14 | −78 | −655 | −722 | −645 | ASPA-FALE |
| −12, 166 | 15 | +625 | −3356 | −1267 | −1892 | — |
| −7, 129 | 11 | −349 | −731 | +1277 | +1625 | — |
| −6, 130 | 12 | +1083 | −835 | −3206 | −4288 | — |
| −6, 147 | 18 | −41 | −200 | +350 | +391 | LAE1-PNGM |
| −6, 150 | 16 | +48 | +336 | −622 | −670 | — |
| 2, 127 | 36 | +480 | −933 | −753 | −1233 | — |
| 3, 128 | 24 | +841 | +150 | −83 | −924 | — |
| 6, 127 | 20 | +1990 | −1298 | +593 | −1397 | — |
| 12, 143 | 12 | −249 | +671 | −418 | −169 | CNMR-GUUG |

## Measurement and selection

The [analysis plan](../research/loading/geodesy-plan.md) followed a
geographic availability check and the earlier inspection of the outcome.
The coverage split and TONG comparison are additional descriptive checks.

**Ocean timing.** The [previous analysis](loading-cycle.md) retained
Global CMT Mw ≥5.5 events without another such event in the preceding
seven days within 200 km. It used both catalog nodal planes and the
same tide, bathymetry, layered elasticity, diffusion and slab model
throughout. At each receiver we subtract mean modeled Coulomb stress
over 127 equally spaced times in its UTC year, including the actual
centroid time, from the value at that time. We subtract the shallow
mean (over 0 to 40 km) from the deep mean (over 70 to 150 km).
Each cell has all six depth-by-era groups. Its fixed weight is
proportional to the reciprocal of the sum of the six reciprocal
counts. Events in one cell need not rupture the same fault.

**GPS displacement.** The [station manifest](../research/loading/gps.json)
lists station operators, hashes and the December 2026 inventory of
[Nevada Geodetic Laboratory](https://geodesy.unr.edu/) IGS20 solutions
([Blewitt, Hammond and Kreemer](https://doi.org/10.1029/2018EO104623)).
We selected stations starting before 2025 with at least 90 solutions
and within 500 km of a cell center. We joined integer and fractional
east and north positions in the [daily files](https://geodesy.unr.edu/gps_timeseries/readmes/README_tenv3.txt).
We discarded positions over 1 km from the listed location or with
either horizontal standard error outside (0, 5] mm.

**Shortening.** Project each station's displacement onto the local
great-circle direction toward the other and sum. This gives first-order
horizontal shortening, positive when the endpoints converge. We use
365-day differences scaled by 365.25/365 to reduce annual seasonality,
inspired by [Blewitt et al.](https://geodesy.unr.edu/publications/Blewitt_et_al_2016_MIDAS.pdf).
We use our own offset screening and median estimator. Require at least
270 joint daily fixes in the 366-day interval. Reject intervals crossing
equipment or processing flags, gaps over 30 days, or a horizontal jump
over 15 mm between adjacent seven-day medians with at least four fixes
each. This can remove real deformation. The alternative keeps these
intervals. Overlapping differences are dependent.

**Matching.** Take the median of at least 90 differences per end year,
then the median across at least two supported years per era, with both
dates in that era. The [annual table](../research/loading/gps-baselines.json)
contains 2,267 baseline-years for 305 pairs before the offset screen.
Among 30–600 km pairs with both endpoints in range, choose the smallest
maximum station distance, breaking ties by summed distance then names.
Hold both IDs fixed across the eras being compared. Divide shortening
in mm/yr by length in km and multiply by 1,000 for nanostrain/yr.
A separate check matches each event to the prior calendar year's rate,
ending differences at least six days before year end for the jump screen.
It recomputes both means on matched events and averages the two depth
groups' mean rates equally. Station selection remains retrospective.

## Reproduction

Prepare the [earlier inputs](loading-cycle.md#reproduction) through
`.cache/loading/cycle.jsonl` with the same NumPy 2.2.6 environment.
The first command downloads missing [slow-slip tables](../scripts/loading_slow.py)
and checks their digests. The remaining commands here run offline.

```sh
python3 scripts/loading_slow.py
python3 scripts/loading_slow.py --verify
.cache/loading/py/bin/python scripts/loading_geodesy.py > .cache/loading/geodesy-results.json
diff -u research/loading/geodesy-results.json .cache/loading/geodesy-results.json
.cache/loading/py/bin/python -m unittest scripts.test_loading_slow scripts.test_loading_geodesy
```

To regenerate the annual rates from daily records, run the following.
The [GPS script](../scripts/loading_gps.py) checks the header and all
records through 2025. Later appends are ignored. Upstream reprocessing
can change old solutions. If verification fails, retain the saved annual
rates or use the original archived daily files.

```sh
.cache/loading/py/bin/python scripts/loading_gps.py > .cache/loading/gps-baselines.json
diff -u research/loading/gps-baselines.json .cache/loading/gps-baselines.json
.cache/loading/py/bin/python scripts/loading_gps.py --verify
```

This analysis does not change the fitted earthquake geometry or any
forecast. The [follow-up at the eleven poorly covered cells](transfer.md)
examines historical GPS campaigns, offshore vertical motion and static
stress transfer from earlier earthquakes.
