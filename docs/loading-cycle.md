# Does recent tectonic history explain the changing ocean signal?

**We found no reliable explanation in the available stress and recurrence
records.** The estimated change in the ocean timing signal was +131 Pa.
The model with both histories estimated −41 Pa in areas excluded from
fitting. Adding these histories reduced the error across locations by
less than 1 Pa. The effect changed sign in a chronological check.

This is an exploratory extension of the [slab and location study](slab-loading.md).
The data describe earthquakes after rupture. We can compare the histories
of nearby earthquakes with similar mechanisms. We cannot identify which
fault patch last slipped, its current stress, or its position in a
physical loading cycle. [USGS work on repeating earthquakes](https://earthquake.usgs.gov/learn/parkfield/repeat.php)
illustrates the extra waveform evidence used to infer repeat rupture.

## How the signal changed

For each Global CMT earthquake we calculate ocean-induced Coulomb stress
at its centroid time and subtract the average over 127 equally spaced
times in the same UTC year, including the observed time. Positive excess
favors slip along the catalog mechanism. The model includes tides,
bathymetry, layered elasticity, fluid diffusion and the local inclined
slab. The primary calculation uses both catalog nodal planes. Keeping
these shear directions fixed lets us test the local stress estimate
without building it into the outcome.

We compare the deep group (over 70 to 150 km) with the shallow group
(over 0 to 40 km). The **gap** is the deep mean minus the shallow mean.
The **change** is the gap in 2000–2013 minus the gap in the years on
either side of it. The same one-degree cells get the same weights in
both periods. This comparison does not estimate a chronological trend.

| Comparison | Shared cells | Gap in surrounding years | Gap in 2000–13 | Change |
| --- | ---: | ---: | ---: | ---: |
| Replay, surrounding years start in 1977 | 61 | −286.2 Pa | −0.3 Pa | +285.9 Pa |
| Same calculation, require ten years of history | 51 | −114.5 Pa | +41.9 Pa | +156.3 Pa |
| **Catalog slip, main comparison** | **51** | **−107.2 Pa** | **+24.1 Pa** | **+131.3 Pa** |
| Shear direction from the preceding decade | 51 | −127.7 Pa | +11.5 Pa | +139.1 Pa |

Requiring complete history removes 1977–1985 and changes the map and
its weights. This accounts for a large change in the estimate before
any new predictors are used. Across the 51 cells in 33 larger areas,
the main estimate has a 95% spatial interval of **−361 to +556 Pa**.
Resampling whole years gives **−362 to +483 Pa**. Both allow zero or
a change in the opposite direction. Reassigning ocean phases by year
gave a change at least as large in absolute value in about 47% of draws.

## Did the new variables help?

For each test area we learn relationships elsewhere and use changes
in the mix of mechanisms and histories to estimate the change in each
cell's gap. Error is the weighted root mean square of the differences
between estimated and observed cell changes. It measures agreement
across places. A single average can hide large local errors.

| Model | Estimated change | Observed minus estimated | Cell error |
| --- | ---: | ---: | ---: |
| Assume no change | 0.0 Pa | +131.3 Pa | 1,720.6 Pa |
| Basic controls | −15.3 Pa | +146.7 Pa | 1,727.6 Pa |
| Controls and stress regime | −52.0 Pa | +183.4 Pa | 1,719.8 Pa |
| Controls and recurrence | −9.7 Pa | +141.0 Pa | 1,733.5 Pa |
| **Controls and both histories** | **−40.9 Pa** | **+172.3 Pa** | **1,727.1 Pa** |
| Also let the two histories interact | −46.5 Pa | +177.8 Pa | 1,730.9 Pa |

The change in error from adding both histories was −0.6 Pa, with a
paired spatial interval of −35.7 to +31.2 Pa. Averaging the two orders
of adding the histories, the stress variables contributed −34.0 Pa
to the estimated change and recurrence contributed +8.4 Pa. Together
they moved the estimate 25.6 Pa further from the observed change.

- **Chronological check.** Fit only on 1986–1999 in other areas.
  Compare 2000–2013 with 2014–2025 in 26 shared cells. The gap
  changed by −349.7 Pa (spatial interval −819.8 to +144.5).
  Adding both histories moved the estimate from −50.7 to −52.5 Pa.
  Cell error rose by 21.4 Pa (−57.6 to +111.5).
- **Alternative controls.** Adding both histories changed cell error by
  +7.2 Pa when we excluded neighboring training areas, +0.9 Pa when we
  updated recurrence to seven days before each event, and +32.6 Pa
  when limiting the sample to freely estimated depths. Each interval
  includes zero. None of the eligible GCMT centroids were at exactly
  10 km. Dividing the timing excess by each receiver's own tidal RMS
  also gave no improvement. Flat tracks received zero.
- **Availability check added after inspection.** Comparing both histories
  with basic controls plus indicators for which histories exist gives
  an error change of −11.2 Pa (−46.4 to +18.9). Sparse coverage remains
  an important source of uncertainty.

## How much of the earthquake cycle can we observe?

Of the original 11,229 quiet Mw ≥5.5 targets, 9,370 have ten full
calendar years of preceding catalog history. Only 785 of those are
in places with both depth groups in both comparison periods. A quiet
target has no earlier Mw ≥5.5 earthquake within seven days and 200 km.
All eligible prior earthquakes can inform history, including clusters.

| Available history | All 9,370 | Matched 785 |
| --- | ---: | ---: |
| Local regime estimate | 4,082 | 562 |
| Similar previous event in ten years | 4,435 | 487 |
| At least two complete intervals | 1,583 | 239 |
| Regime and interval ratio | 1,363 | 227 |

In the matched sample the regime proxy identified 457 compressional,
17 extensional, 16 strike-slip and 72 mixed cases. Among the 239 with
an interval ratio, 95 were below half of the recent median interval,
46 were between half and one, and 98 were at or beyond one. **A ratio
above one is not evidence a fault is overdue.** Short local intervals
can describe different faults, clustered activity or repeated slip.

We also tried direct matching. Within each cell and depth group, keep
only states present in both periods and give them the same weights in
each. Matching on whether there was a similar previous event retained
41 cells. Among those same events, balancing this indicator moved the
change from +218 to +241 Pa. Matching known regime classes retained
nine cells. Matching elapsed-time bands retained three, joint regime
and elapsed-time matching retained one, and **no cell** had matching
interval-ratio bands across both periods at both depths. This prevents
a direct comparison of like phases over time on the full map.

## A smaller map with observations in all three eras

Separating the surrounding years leaves 17 cells in 14 areas, with
334 events. All six depth-by-era groups are present in every cell.
The same weights apply to every column.

| Era | Shallow / deep count | Shallow excess | Deep excess | Gap |
| --- | ---: | ---: | ---: | ---: |
| 1986–1999 | 78 / 44 | −57.6 Pa | +231.4 Pa | +289.0 Pa |
| 2000–2013 | 61 / 55 | +199.2 Pa | −105.5 Pa | −304.7 Pa |
| 2014–2025 | 41 / 55 | −8.1 Pa | −431.3 Pa | −423.3 Pa |

**The gap fell by 712.3 Pa** from the first to the last era. Its spatial
interval was −1,146 to −217 Pa, but the year interval was −1,808 to
+278 Pa. Year resampling retained a median of just seven cells.

We added further checks after seeing this difference. Removing any one
area left changes between −836 and −613 Pa. Removing any one year gave
−899 to −497 Pa. The two-sided fraction from shifting phases by year
was 0.0225 before any allowance for the many comparisons. The combined
model estimated **+157.6 Pa**, again in the opposite direction. The
pattern merits a separate test on new data. It cannot establish that
faults changed their response to the ocean.

The [geodetic follow-up](geodesy.md) keeps all 17 cells and their weights.
It checks which parts of the change we can compare with GPS shortening,
plate coupling and observed slow slip.

## Method and limits

### Regime and recurrence

Freeze the history at 1 January of the event year and use the ten
preceding calendar years. Prior events may cross the comparison
boundaries. Only events in the target depth band qualify. The target's
coordinates, mechanism and depth come from [Global CMT](https://www.globalcmt.org/CMTfiles.html)
after the earthquake. This analysis issues no forecast.

1. **Regime.** Parallel transport nearby Mw ≥5.5 double couples within
   200 km to the receiver, average within year and then across occupied
   years. Require at least eight events in five years and a Frobenius
   norm of the average of at least 0.35. Normalize the tensor and find
   its principal axes. A near-vertical P, B or T axis gives extensional,
   strike-slip or compressional respectively. Require plunge ≥50° and
   separation from the nearest eigenvalue of at least 10% of the full
   span. Otherwise label a supported stack mixed. The thresholds are
   modeling choices. Grouped mechanisms can reflect which faults are
   active as well as the local stress field. See the [World Stress Map
   guidance](https://www.world-stress-map.org/fileadmin/wsm/pdfs/WSM_TR_16-01.pdf#page=29).
2. **Local history.** Require an earlier Mw ≥5.5 centroid within 50 km
   horizontally and 25 km vertically. Its transported unit double
   couple must have signed Frobenius cosine ≥0.7 with the target's.
   Group consecutive matches separated by at most 30 days into one
   episode and use its last time. Measure age from the most recent
   match to the cutoff. No match means the record is censored.
   With at least three episodes, divide age by the median gap between
   consecutive episode ends. Also measure time since the last Mw ≥6.5
   within 100 km in the same band regardless of mechanism. The separate
   seven-day sensitivity updates recurrence alone, using the preceding
   3,652.5 days for non-calendar cutoffs. Three targets lack a full
   rolling history. None were in the main 51 cells.
3. **Controls.** Include magnitude, depth, free-depth flag, three fault
   class indicators with mixed as the reference, tidal RMS and its
   square. The regime variables are four class indicators, vertical
   tensor component, alignment with the target double couple, coherence
   and RMS variation of yearly tensors about their mean. The recurrence
   variables are log ages for local and larger events in 30-day units,
   log episode count and log interval ratio, with one added before each
   logarithm. Local age is capped at 3,652.5 days. Use separate availability
   indicators and zero for unavailable values. The interaction check adds
   vertical component times log local age and alignment times log ratio.
   Both alignment and local matching use the target mechanism. Within-class
   orientation changes may affect their contributions.

### Comparisons

The [study plan](../research/loading/cycle-plan.md) records the main
comparisons. Use the [previous geographic weights](slab-loading.md#hold-the-map-fixed-across-both-periods)
with the reciprocal sum over all required groups. Within a depth group
and cell, direct state matching weights each shared state by the product
of its two period counts divided by their sum. The unbalanced comparison
uses exactly the same retained events and spatial weights.

Fit separate ridge regressions by depth. Remove means within each
1° cell and calendar era before estimating slopes, so differences
between the eras themselves cannot train the slopes. Exclude the
entire enclosing 5° area being tested. The buffer sensitivity also
drops the eight adjacent blocks. Divide each centered predictor by
its training RMS and penalize the sum of squared coefficients by
0.1 times the training count. Constant columns contribute zero.

For each test cell, multiply the change in average features at each
depth by that depth's slopes and subtract the shallow estimate from
the deep one. The same slopes apply to both periods. The primary fit
uses other areas in all three eras. The chronological fit uses other
areas only in the first era. The error comparisons use identical
weights and events within a test. Scores from different maps describe
different populations.

All intervals are descriptive central 95% ranges from 1,999 draws.
Resample 5° areas together across groups, keeping out-of-area estimates
fixed. Separately resample years within each era for the observed change,
recomputing cell membership and weights. The timing check draws one
of the 127 phase shifts per year and refits both linear models using
the same centered design. It holds the histories and selection fixed.
This is a conditional check of timing variability. None of the ranges
include uncertainty in fault identity, catalog measurements, assumptions
about material properties or the choice of proxies.

## Reproduction

Prepare the [slab study inputs](slab-loading.md#reproduce). The analysis
uses NumPy 2.2.6 from the existing ocean input environment. The Rust
command verifies the source digests. Its local intermediate contains
event-level histories and should remain in the ignored cache. The Python
script checks the input checksum, the plan digest, the old 61-cell
contrast and both bands' means in each sample before scoring.

```sh
cargo test --release --locked --manifest-path research/loading/Cargo.toml
cargo run --release --locked --manifest-path research/loading/Cargo.toml -- cycle-input > .cache/loading/cycle.jsonl
.cache/loading/py/bin/python scripts/loading_cycle.py > .cache/loading/cycle-results.json
diff -u research/loading/cycle-results.json .cache/loading/cycle-results.json
.cache/loading/py/bin/python -m unittest scripts.test_loading_cycle
```

The [saved results](../research/loading/cycle-results.json) contain only
aggregates. Small floating-point differences are possible across platforms.
In the output, a negative `delta_rmse` indicates lower error than the
comparison model. The `normalized` sensitivity is dimensionless.
