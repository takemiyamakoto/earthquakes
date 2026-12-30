# Did the earthquakes move between fault populations?

**Giving each era the same mix of locations, depths and mechanisms
preserved all six local reversals.** In the [same eleven cells](petrology.md),
the gap fell by 993 Pa with the catalog pairings and 1,099 Pa with the
receiver mix fixed. Changing the mix therefore slightly reduced the
decline in this calculation. The strongest remaining contribution came
from the principal lunar semidiurnal tide, M2. Whole-year resampling
still allows zero change.

The study uses 212 quiet Global CMT earthquakes of Mw 5.5 or larger.
For each, take modeled ocean-induced Coulomb stress at its centroid time
minus the average at 127 times in its UTC year, including that time.
The gap is the deep average (over 70 through 150 km) minus the shallow
average (over 0 through 40 km) within a cell. All comparisons below
use the original [cell weights and ocean calculation](state.md).
The catalog provides the earthquake times and mechanisms. The stress
values come from a model. This is an exploratory analysis of previously
inspected years.

## Keep the receivers fixed and change the dates

A receiver is the location, depth and mechanism used to resolve a tide
into stress. For every earthquake date, evaluate every receiver from
the same one-degree cell and depth band on that date's 127 times. The
tide varies with the date. Each receiver retains its own bathymetry,
layering, hydraulic response and slab correction.

| Receiver choice | 1986–99 | 2000–13 | 2014–25 | Last minus first |
| --- | ---: | ---: | ---: | ---: |
| Actual event and time | +642 | −438 | −352 | −993 Pa |
| Fixed mix, one third from each era | +693 | −423 | −406 | −1,099 Pa |
| Only first-era receivers throughout | +631 | −429 | −428 | −1,058 Pa |
| Only middle-era receivers throughout | +797 | −362 | −452 | −1,249 Pa |
| Only last-era receivers throughout | +652 | −477 | −337 | −990 Pa |

For each date take the mean over receivers from its own era, then
subtract the equal-era mean. This difference measures how the changing
receiver mix affects the score at those dates. The remaining difference
between the actual event and the own-era mean captures how individual
receivers pair with particular times. The three contributions sum to
the original change, up to rounding.

| Contribution | Change | Central 95% range resampling years |
| --- | ---: | ---: |
| Dates evaluated on the fixed mix | −1,099 Pa | −2,270 to +251 Pa |
| Replacing that mix with the date's own era | +131 Pa | −61 to +366 Pa |
| Pairing each date with its own receiver | −25 Pa | −266 to +198 Pa |
| Total | −993 Pa | −2,332 to +411 Pa |

These are accounting identities for modeled stresses. Migration could
still change which dates had earthquakes. The fixed mix uses receivers
from all three eras, including later years, so it cannot be used for a
forecast. Averaging did little to suppress the overall modeled tides.
Mean root mean square stress across the six groups was 1.09–1.26 kPa
originally and 1.10–1.15 kPa with fixed receivers.

## Compare similar earthquakes directly

We applied the [earlier recurrence screen](loading-cycle.md) within
each cell and depth band. Every pair in a trio, one event from each
era, must lie within 50 km horizontally and 25 km vertically and
have signed double-couple similarity of at least 0.7. We parallel
transport to the same tangent frame and compare tensors so swapping
the two nodal planes has no effect. We count each qualifying earthquake
once even when it appears in several trios. Similarity alone cannot
establish repeat rupture. [The USGS Parkfield study](https://earthquake.usgs.gov/learn/parkfield/repeat.php)
illustrates the extra evidence in seismic waveforms.

Only **five cells** in four geographic groups qualify in both depth
bands. They carry 60.5% of the previous weight. The comparison retains
their relative weights and uses the same five cells on both rows.

| Sample | Events | 1986–99 | 2000–13 | 2014–25 | Last minus first |
| --- | ---: | ---: | ---: | ---: | ---: |
| All events in those cells | 126 | +798 | −913 | −236 | −1,034 Pa |
| Matched across all three eras | 75 | +667 | −1,323 | −353 | −1,021 Pa |

The change due to matching is +14 Pa, with a paired spatial range from
−335 to +936 Pa. Giving each trio equal weight within each group yields
a decline of 1,089 Pa. With so few events the aggregate hides local
differences. Three of these five cells switched from positive to negative
originally, and only one of those three still switches after matching.
The cell at 6°N, 127°E switches only after matching. At 6°S, 150°E and 12°S, 166°E the matched
deep group contains only one event per era. Under shared annual phase
shifts, 22.5% of draws give a matched change at least this large in
absolute value.

## Which part of the tide?

After seeing the fixed-mix result, we split the change across the four
[tidal constituents](https://tidesandcurrents.noaa.gov/publications/Understanding_Tides_by_Steacy_finalFINAL11_30.pdf#page=53)
already present in the loading model. The entries are additive.

| Constituent | Catalog pairings | Fixed mix |
| --- | ---: | ---: |
| M2, lunar semidiurnal | −860 Pa | −914 Pa |
| S2, solar semidiurnal | −208 Pa | −246 Pa |
| K1, lunisolar diurnal | +26 Pa | +13 Pa |
| O1, lunar diurnal | +49 Pa | +48 Pa |

For M2 at the catalog pairings the deep mean falls 914 Pa and the
shallow mean falls 54 Pa. The M2 gap therefore accounts for **87%**
of the net decline. Omitting one cell at a time leaves a decline of
720–1,071 Pa. Resampling years gives a much wider M2 range of
**−1,566 to +420 Pa**. The fixed-mix M2 range is −1,559 to +264 Pa.

We used 9,999 phase draws, shifting all earthquakes in the same
calendar year by the same fraction of that year. We reuse those shifts
for both receiver choices and all constituents. For each draw we take
the largest absolute change divided by its own shift standard deviation
across the eight scores. That maximum equals or exceeds the catalog M2
score in 6.97% of draws and the fixed M2 score in 3.88%. These fractions
account only for the eight scores here. Earlier selection of the years,
cells, depth groups and physical models remains unaccounted for.

The phase draws keep every receiver, year and count. The 1,999 year
resamples instead draw years with replacement within eras and rebuild
the receiver means and harmonic weights. The median draw retains five
of eleven cells. Spatial ranges use 1,999 resamples of the earlier
700 km geographic groups. These checks answer different questions.
The historical pattern alone cannot show that tides triggered events.

The [M2 phase study](m2.md) follows up on these same events,
including origin times and same-clock comparisons.

**Next test.** Evaluate M2 alone on independent waveforms and relocated
events, with origin times, depth groups, time windows, site selection
and a single signed comparison fixed before scoring. Test whether the
deep change persists when conditioning on time of day and season.
Keep the other three constituents as reported controls. No fresh
confirmation sample was opened here.

## Reproduction

Follow the [state input preparation](state.md#reproduction) through
creation of the local state input. Use the same transfer environment.
The [plan](../research/loading/receivers-plan.md) and
[additional checks](../research/loading/receivers-checks.md) record
which comparisons followed inspection. The [Rust exporter](../research/loading/src/receivers.rs)
writes four complex responses and the astronomical arguments into the
ignored cache. The [scorer](../scripts/loading_receivers.py) replays
all 26,924 centered values within 2 × 10⁻¹² Pa. Its
[aggregate output](../research/loading/receivers-results.json)
includes every cell, era-pair screen, component and sensitivity check.

```sh
export PYTHONPATH="$PWD/.cache/loading/transfer/lib" CUTDE_USE_BACKEND=cpp
cargo run --release --locked --manifest-path research/loading/Cargo.toml -- receivers > .cache/loading/receivers.json
.cache/loading/py/bin/python scripts/loading_receivers.py > .cache/loading/receivers-replay.json
diff -u research/loading/receivers-results.json .cache/loading/receivers-replay.json
.cache/loading/py/bin/python -m unittest scripts.test_loading_receivers
(cd research/loading && cargo fmt --check)
cargo test --release --locked --manifest-path research/loading/Cargo.toml
cargo clippy --release --locked --manifest-path research/loading/Cargo.toml --all-targets -- -D warnings
```
