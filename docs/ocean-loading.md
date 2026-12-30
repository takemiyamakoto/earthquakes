# Does the ocean timing signal hold up in other years?

**The direction held, but the result missed the replication criteria.**
For 6,696 earthquakes outside 2000–2013, modeled ocean stress averaged
**16.6 Pa higher** at the earthquake time than at matched times. The
95% interval from resampling whole years ran from **−10.8 to +44.4 Pa**.
The [original result](coupled.md) was +45.3 Pa. Sampling uncertainty
remains large enough to allow both zero and a modest positive effect.

| Years | Earthquakes | Mean excess (Pa) | 95% interval (Pa) | Two-sided shift p |
| --- | ---: | ---: | ---: | ---: |
| 2000–2013, original | 2,964 | +45.3 | +3.1 to +84.3 | 0.0083 |
| 1977–1999 | 4,258 | +16.7 | −20.0 to +54.1 | 0.2488 |
| 2014–2025 | 2,438 | +16.6 | −19.0 to +52.2 | 0.4248 |
| **Other years pooled** | **6,696** | **+16.6** | **−10.8 to +44.4** | **0.1569** |

The [analysis plan](../research/loading/ocean-plan.md) specified one
replication test before scoring the other years. It required a positive
mean in both periods, pooled p below 0.05 and a pooled interval above
zero. Only the first condition held. These historical years are new to
this specific comparison. Other studies have examined the catalog.
This analysis uses the mechanism inferred after rupture. It cannot tell
us whether a tide caused an earthquake or forecast an event.

## What varies across faults and locations?

**Stress amplitude and timing answer different questions.** RMS measures
how much ocean stress varied across all matched times, after subtracting
each site's mean. Excess measures whether earthquakes occurred when that
stress was unusually favorable to slip. Both use pascals on the inferred
fault planes. Each line below uses only the 35 comparison years. The two
right columns split the excess by period. Intervals on individual rows
are descriptive and unadjusted for the number of rows.

| Group | Count | RMS | Excess | 95% interval | 1977–99 | 2014–25 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Depth ≤15 km | 3,742 | 783 | +16.9 | −12.1 to +46.9 | +6.3 | +42.8 |
| >15 to 25 km | 1,598 | 1,051 | −1.7 | −55.5 to +50.5 | +22.3 | −20.5 |
| >25 to 40 km | 1,356 | 1,272 | +37.4 | −26.0 to +100.7 | +42.8 | +26.6 |
| Inland >50 km | 683 | 103 | −2.9 | −10.0 to +4.0 | −2.5 | −3.5 |
| Inland ≤50 km | 457 | 643 | +28.1 | −31.8 to +91.4 | +26.5 | +31.4 |
| Offshore <50 km | 1,417 | 1,266 | +21.0 | −45.8 to +84.5 | +27.5 | +9.4 |
| Offshore 50 to <200 km | 2,336 | 1,149 | +17.0 | −37.4 to +73.4 | +20.1 | +11.5 |
| Offshore ≥200 km | 1,803 | 624 | +17.2 | −14.5 to +51.2 | +8.0 | +31.7 |
| Reverse / thrust | 2,618 | 1,349 | +45.7 | −11.0 to +103.4 | +53.4 | +31.0 |
| Normal | 811 | 444 | −11.8 | −41.5 to +18.8 | −8.6 | −17.2 |
| Strike-slip | 2,345 | 591 | −8.3 | −34.3 to +20.5 | −20.1 | +8.3 |
| Mixed | 922 | 741 | +22.5 | −23.5 to +71.7 | +17.3 | +36.1 |

- **Coast.** The ocean stress varied about 12 times as much just offshore
  as it did more than 50 km inland. The three offshore timing differences
  were close together at +17 to +21 Pa. We kept the 325 sites with no
  modeled variation, including sites beyond the integration radius.
- **Mechanism.** Reverse events stood out in the raw averages. Their
  difference from strike-slip events fell from +53.9 to +10.5 Pa after
  accounting for depth, coast distance, period and RMS amplitude. The
  family-adjusted interval was −97.6 to +110.9 Pa. For reverse versus
  normal it fell from +57.4 to +3.5 Pa (−120.6 to +111.1 Pa).
- **Depth.** The means did not follow a steady trend with depth. The
  shallowest group averaged 20.4 Pa less than the deepest shallow group.
  After adjustment the difference was +15.4 Pa (−101.3 to +134.4 Pa).
  Each group samples different places and mechanisms. Its RMS does not
  describe what would happen by moving one fault deeper.

None of the 19 raw or 19 adjusted pairwise differences excluded zero
after accounting for all 38 comparisons. The [full results](../research/loading/ocean-results.json)
include every contrast, the individual years and the original sample's
groups. The groups overlap across factors, so only add counts within
one factor.

## Depth deserves a closer look

The catalog sometimes fixes centroid depths or places a solution at a
boundary. [Global CMT procedures changed over time](https://doi.org/10.1785/0220240272).
Restricting the sample to depths the inversion estimated freely changes
both the earthquakes selected and the years represented.

| Depth, FREE solutions only | Count | Years represented | Excess (Pa) | 95% interval (Pa) | Shift p |
| --- | ---: | ---: | ---: | ---: | ---: |
| ≤15 km | 424 | 21 | +117.3 | +49.2 to +194.2 | 0.0023 |
| >15 to 25 km | 1,359 | 35 | +6.4 | −47.3 to +63.6 | 0.8181 |
| >25 to 40 km | 1,145 | 35 | +53.0 | −17.1 to +123.4 | 0.1592 |

The shallow FREE subset is the clearest lead. It covers just 11% of
the ≤15 km group. In 1977–1999 only 82 events across nine years
qualified (+277 Pa). In 2014–2025 there were 342 (+79 Pa). In the
original 2000–2013 sample the same restriction gave +35 Pa in 275
events (−54 to +126 Pa). The subset was a planned sensitivity check.
Its p value is unadjusted for other diagnostics, and the 38 comparisons
above concern the full shallow sample.

We also extended the calculation **outside the model's original depth
range**, keeping those events out of the replication test. At >40 to
70 km the mean was +35.3 Pa in 1,256 events (−37.6 to +111.0 Pa).
At >70 to 150 km the sign reversed to −60.7 Pa in 1,126 events
(−110.5 to −12.4 Pa, unadjusted p = 0.0148). The homogeneous half-space
and finite loading radius are particularly questionable at these depths.

**Checks added after inspecting those two results.** Among the 3,318
shallowest events with constrained depths the mean was +4.1 Pa
(−24.9 to +34.1 Pa). For the 424 FREE events, leaving out one year at a
time gave +100 to +135 Pa. Comparing only with other days at the same
UTC time gave +124 Pa. The observed stress exceeded 53.6% of alternative
times on average. For >70 to 150 km the corresponding results were
−71 to −52 Pa, −49 Pa and 47.4%. These repeat checks use the same events.
Neither subset is a fresh confirmation.

A [subsequent test of the depth reversal](reversal.md) examined the
443 deep events in 2000–2013 left out here. Their mean was +18.5 Pa
under the original model. The negative result did not repeat.

## Checks on the main result

Nineteen of 35 annual differences were positive. Dropping one year at a
time gave +10.3 to +20.8 Pa. The typical matched variation was 966 Pa
RMS. Giving each site a rank instead of counting pascals put the event
time above 49.95% of alternatives on average (50% under uniform timing,
half credit for ties). This reduces the influence of high-amplitude sites.

| Alternative | Count | Mean excess (Pa) | 95% interval (Pa) |
| --- | ---: | ---: | ---: |
| Include nearby sequences | 8,638 | +13.0 | −9.3 to +35.1 |
| Remove exact 10 km | 6,390 | +16.4 | −11.9 to +45.0 |
| Freely estimated depths | 2,928 | +40.7 | +1.9 to +83.8 |
| Match same UTC time every day | 6,696 | +18.4 | −7.0 to +44.2 |
| Shallower dipping plane | 6,696 | +21.5 | −10.0 to +53.0 |
| Steeper dipping plane | 6,696 | +11.8 | −11.9 to +35.7 |
| No pore pressure response | 6,696 | +25.9 | −23.5 to +75.6 |
| Maximum modeled response | 6,696 | +7.4 | −2.5 to +17.4 |

The shift test and year bootstrap answer different questions. The former
moves times under a uniform timing hypothesis. The latter measures
variation across year samples under observed timing. In the FREE sample
the interval just excludes zero while the shift p is 0.0523.

## Measurement and inference

- Use [Global CMT](https://www.globalcmt.org/CMTfiles.html) standard
  solutions (Dziewonski et al., [1981](https://doi.org/10.1029/JB086iB04p02825)
  and Ekström et al., [2012](https://doi.org/10.1016/j.pepi.2012.04.002)).
  Merge the archives before sorting on [centroid time](https://www.ldeo.columbia.edu/~gcmt/projects/CMT/catalog/allorder.ndk_explained).
  Use 1976 for history. Keep Mw ≥ 5.5 down to 40 km and exclude a prior
  Mw ≥ 5.5 at any depth within 200 km and seven days. The centroid is
  an estimate of the center of moment release. Its depth approximates
  depth below the load surface, ignoring seafloor relief.
- Use [the same ocean stress calculation](coupled.md#from-surface-loads-to-fault-stress)
  with M2, S2, K1 and O1 from [NASA GOT5.5](https://earth.gsfc.nasa.gov/geo/data/ocean-tide-models)
  (Ray, 2024), a 500 km loading radius, friction 0.6 and an instantaneous
  pore pressure response B = 0.5. Average the two possible nodal planes.
  Only ocean loading and its own induced pore pressure enter. We assume
  the same tidal atlas and elastic response across decades. A result
  here cannot separate ocean loading from other forces sharing its phase.
- Use the shortest spherical distance from the centroid to the ocean
  coast on a 6,371 km sphere. [Natural Earth land](https://www.naturalearthdata.com/downloads/10m-physical-vectors/10m-land/)
  and [minor islands](https://www.naturalearthdata.com/downloads/10m-physical-vectors/10m-minor-islands/)
  at 1:10 million supply a static coastline independent of the tidal grid.
  Fill lakes and remove artificial map edges. Small islands, complex
  shorelines and centroid uncertainty can shift sites between bins.
- Classify focal mechanisms by [principal-axis plunge](https://infoterre.brgm.fr/rapports/RP-54603-FR.pdf#page=34).
  A tension axis steeper than 50° gives reverse, compression steeper
  than 60° gives normal and intermediate steeper than 60° gives
  strike-slip. The remainder are mixed. No physical fault plane is identified.
- Use 127 times including the recorded one, equally spaced around its
  UTC year. Subtract their site mean from the recorded stress. Shift
  each year's events together worldwide, independently across years.
  The two-sided p counts equal or larger absolute means in 9,999 shifts
  with one added to numerator and denominator. Separately resample
  whole years 9,999 times for pointwise 95% percentile intervals.
  Correlations between years and changes in catalog coverage can persist.
- Compare every pair within each factor on the pooled comparison years.
  Adjusted differences come from an additive linear model of each
  event's excess on depth bin, coast bin, mechanism, period and matched
  RMS. This compares groups at equal modeled stress amplitude. It can
  remove some physical differences along with compositional ones.
  Refit in 99,999 shared year resamples. All fits succeeded. Bonferroni
  intervals use tail probability 0.025/38 for each of 38 estimates.
  The adjustment does not cover additional sensitivity checks.

## Reproduce

The ocean run needs the pinned [1976–2020 catalog](../data/sources.json),
[2021–2025 continuation](../research/loading/gcmt.json),
[ocean atlas](../research/loading/ocean.json) and [coast polygons](../research/loading/coast.json).
It does not download weather or read the live feed. Use the repository's
Rust toolchain and these commands from the repository root.

```sh
sh scripts/setup-makoto.sh
python3 scripts/sources.py gcmt
python3.12 -m venv .cache/loading/py
.cache/loading/py/bin/python -m pip install numpy==2.2.6 netCDF4==1.7.2 cftime==1.6.4.post1 shapely==2.1.2 pyshp==2.3.1
python3 scripts/loading_gcmt.py
.cache/loading/py/bin/python scripts/loading_ocean.py
.cache/loading/py/bin/python scripts/loading_coast.py
python3 scripts/loading_gcmt.py --verify
python3 scripts/loading_ocean.py --verify
python3 scripts/loading_coast.py --verify
cargo test --release --locked --manifest-path research/loading/Cargo.toml
cargo run --release --locked --manifest-path research/loading/Cargo.toml -- ocean > .cache/loading/ocean-results.json
diff -u research/loading/ocean-results.json .cache/loading/ocean-results.json
.cache/loading/py/bin/python -m unittest discover -s scripts
```

Only aggregate results are redistributed. The runner checks the original
count, mean and RMS against the earlier study. Floating-point differences
are possible across platforms.
