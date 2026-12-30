# Does sensitivity to normal stress change with earthquake magnitude?

**Adding magnitude dependence did little to explain the stronger M2
reversal during opposing tides.** After controlling for position, depth
and fault orientation, a timing model trained on other regions gave
**34.2 Pa** of extra M2 decline during opposition. Allowing sensitivity
to effective normal stress to vary with magnitude changed that to
**34.3 Pa**. At the recorded earthquake times the estimate was **432 Pa**.

The phase comparison depends on which nearby sequences we include.
A stricter screen for recent earthquakes left a 341 Pa difference, but
the difference in phase alone nearly disappeared. These are exploratory
results from previously examined locations and years. Even the original
432 Pa estimate has a [whole-year range of −110 to +1,019 Pa](stress-rate.md).

![Extra M2 stress and phase decline after controlling earthquake distributions, and paired tests of magnitude sensitivity on other regions.](magnitude.svg)

## What prompted the test?

In the [previous study](stress-rate.md#which-stresses-enter-the-432-pa),
the effective normal term contributed more to the stress difference in
smaller earthquakes. The same eleven one-degree cells contain 290 Global CMT
earthquakes deeper than 70 km through 150 km, including 178 with
5.0 ≤ Mw < 5.5 and 112 with Mw ≥ 5.5. We kept the original exclusion of
events preceded within seven days and 200 km by an earthquake of Mw ≥ 5.5.

For each event we calculate the ocean-induced stress on its catalog
mechanism. Positive effective normal stress here means **unclamping**.
It is the sum of tensile normal traction and modeled pore pressure
perturbation. The M2 outcome retains the same friction coefficient of
0.6 on this sum. We kept both candidate fault planes and used their mean
normal traction. The active plane and in situ stresses are unknown.

| Deep earthquakes | Shear | Effective normal × 0.6 | Total M2 | Mean cos(phase) |
| --- | ---: | ---: | ---: | ---: |
| Smaller | +283 Pa | +229 Pa | +512 Pa | +0.169 |
| Larger | +270 Pa | +10 Pa | +280 Pa | +0.145 |
| Combined | +260 Pa | +171 Pa | +432 Pa | +0.156 |

Each entry is the **extra decline during opposition** from 1986–99 to
2014–25. We subtract the change during opposition from the change during
reinforcement. Local lunar M2 and solar S2 stress phases more than a quarter
cycle apart on the shorter arc count as opposing. The M2 excess is relative
to the receiver's mean over 127 times in its year. The last column gives
every M2 phase unit amplitude, with +1 at the peak and −1 at the trough.
The original cell weights are redistributed within each sample and era,
then normalized within each tidal half. Values are rounded independently.

The smaller minus larger difference in the normal contribution is
**+219 Pa**, with a whole-year 95% range of **−325 to +1,098 Pa**.
The corresponding difference in phase projection is just **+0.024**
with a range of **−0.661 to +1.002**. A larger stress contribution can
arise simply because some locations and mechanisms experience larger
modeled tides. It does not measure how sensitive those faults are.

## Holding the earthquake distribution fixed

Only [seven cells](opposition.md#can-we-compare-the-same-places-in-both-halves)
have both tidal halves represented in both endpoint eras. We first gave
each of these cells the same weight across all four groups, preserving
the original relative weights between cells. Then we adjusted for
differences in the types of events recorded within each cell.

| Comparison | Extra decline | Mean cos(phase) | 95% year range for stress |
| --- | ---: | ---: | ---: |
| Same seven cells | +601 Pa | +0.226 | −877 to +1,772 Pa |
| Also position within cell and depth | +646 Pa | +0.260 | −864 to +1,793 Pa |
| Also full fault orientation | +631 Pa | +0.239 | −986 to +1,812 Pa |
| Also magnitude | +636 Pa | +0.245 | −987 to +1,816 Pa |

Once we accounted for position, depth and mechanism, adjusting for
magnitude changed the estimate by **+5 Pa**. The paired year range
for this adjustment was −102 to +138 Pa. Omitting one geographic region
at a time left adjusted estimates from +308 to +911 Pa.

**Matching individual earthquakes.** We also paired smaller and larger
events in the same cell, era and observed tidal half. We required at most
50 km horizontal separation, 25 km depth difference and a signed
mechanism similarity of at least 0.7. Of 473 candidate combinations,
53 pairs in eight cells could be retained without reusing any event.
Mean separation fell from 36.7 to 21.0 km, the mean depth gap from
18.9 to 8.4 km, and mean mechanism similarity rose from 0.497 to 0.874.

| Matched pairs | 1986–99 | 2000–13 | 2014–25 |
| --- | ---: | ---: | ---: |
| Reinforcing | 2 | 10 | 17 |
| Opposing | 6 | 9 | 9 |

Giving each pair equal weight, the smaller events show a larger normal
contribution to the extra decline (+450 Pa difference) and a smaller
phase contrast (−0.343 difference). Only **one** cell supplies matched
pairs in all four endpoint groups. With just two early reinforcing
pairs, this comparison cannot resolve a consistent magnitude effect.

## Can the model reproduce the phase reversal?

We held each earthquake's location, depth, magnitude, mechanism and year
fixed, then asked which of the 127 times the model favored. We withheld
one of six geographic regions at a time. The baseline lets sensitivity
to shear vary with magnitude. Both models also allow shear and normal
sensitivity to depend on geography and orientation. The extra term lets
normal sensitivity change per half unit of Mw.

| Model | Extra M2 decline | Mean cos(phase) | Turn in opposition | Turn in reinforcement |
| --- | ---: | ---: | ---: | ---: |
| At catalog times | +431.8 Pa | +0.156 | 6.14 h | 1.38 h |
| Steady baseline | +34.2 Pa | +0.0196 | 0.07 h | 0.18 h |
| Add magnitude dependence | +34.3 Pa | +0.0199 | 0.05 h | 0.19 h |
| Baseline by era | −157.1 Pa | −0.1003 | 6.18 h | 6.01 h |
| Add magnitude dependence by era | −153.4 Pa | −0.0983 | 6.11 h | 5.97 h |

Turns are the absolute shortest changes in mean M2 phase between the
endpoint eras. Half a cycle is 6.21 hours. The steady model produces
little rotation. Separate fits by era produce a large rotation in **both**
tidal halves. Giving each half its own response in each era comes closer
to the stress difference, but the baseline already gives +248.0 Pa.
Adding the magnitude term gives +247.8 Pa and costs 0.0057 nats per event.

**Estimated sensitivity.** In the full sample a 0.5 increase in Mw
increased the fitted log timing weight per kPa of unclamping by 0.026.
The whole-year range was −0.073 to +0.121. Separate estimates for
1986–99, 2000–13 and 2014–25 were +0.103, +0.024 and −0.079.
The change of −0.182 had a year range of −0.357 to +0.018. This slope
is a statistical association with event timing, conditional on the
earthquakes in the catalog. It is neither a friction coefficient nor
a measurement of the absolute effective stress.

### Timing in other regions and years

A positive gain means the added term assigned more log probability to the
catalog times. Five regional gains were small and positive. A larger loss
near 16° S, 167° E and 12° S, 166° E outweighed them.

| Withheld centers (latitude, longitude) | Events | Gain in nats per event |
| --- | ---: | ---: |
| (−56, −27) | 73 | +0.0012 |
| (−30, −178), (−24, −176) | 20 | +0.0028 |
| (−16, 167), (−12, 166) | 30 | −0.0176 |
| (−7, 129), (−6, 130) | 40 | +0.0025 |
| (−6, 150) | 19 | +0.0016 |
| (2, 127), (3, 128), (6, 127) | 108 | +0.0004 |

* **Overall** the gain was −0.0013 nats per event using the original
  cell weights and −0.0015 giving each region equal weight. The steady
  baseline itself scored 0.0284 nats below uniform timing. The two
  steady fits got the sign of the stress contrast right in five of the
  seven comparable cells. Adding the term changed the weighted root
  mean square error from 1,299 to 1,296 Pa.
* **Calendar checks** gave a gain of −0.0028 nats when leaving one
  year out at a time and −0.0087 when fitting through 2013 and scoring
  2014–25. That earlier fit estimated late M2 stress during opposition
  at +76 Pa, compared with −411 Pa at event times. In 1,999 calendar
  shifts with refitting, the middle 95% of gains ran from −0.0119 to
  +0.0065. The corrected fraction at least as high as the actual gain
  was 48.45%.
* **Variants** also lost timing accuracy. Using the Mw 5.5 split gave
  −0.0006 nats, capping the magnitude predictor at Mw 6 gave −0.0017,
  and including the earlier stress rate and direction terms gave
  −0.0013. The result remained negative when separating normal traction
  from pressure, dropping M2 from the drivers, varying the penalty,
  omitting the extra orientation or geographic terms, and testing the
  263 shallow events separately. The [results](../research/loading/magnitude-results.json)
  give the baseline and added model for every comparison.

## What changes when we exclude more nearby earthquakes?

Lowering the cutoff for a recent nearby event from Mw 5.5 to 5.0
removed 32 events, leaving 258. The extra M2 decline changed from
+432 to +341 Pa. The extra decline in mean cos(phase) changed from
**+0.156 to −0.009**. The opposing mean still turned 5.93 hours,
while the reinforcing mean turned 4.57 hours instead of 1.38 hours.
The late reinforcing mean is weak under either screen, with lengths
of 0.063 and 0.039 on the unit circle. Its direction is unstable.

Six cells have all four endpoint groups under both screens. Holding
their relative weights fixed reduced the phase difference from +0.175
to +0.051 under the stricter screen. Adjusting for the full set of
controls on these six cells gave +0.184 and −0.084, with a paired
year range of −0.603 to +0.255 for the change. The sample of events
within locations matters as well as which locations are represented.
This check cannot establish that aftershocks caused the pattern.

## Methods and limits

The [analysis plan](../research/loading/magnitude-plan.md) preceded the
fits. [Follow-up checks](../research/loading/magnitude-checks.md) record
the analyses prompted by those results. We reused the previous
[ocean loading calculation](stress-rate.md#calculation) with M2, S2,
K1 and O1. Neither the alignment labels nor the M2 outcome change
when we vary the timing model.

* **Mechanisms.** In local up, south and east coordinates, let a and b
  be the two possible plane normals. The normalized signed double couple
  is (abᵀ + baᵀ)/√2. The second tensor is aaᵀ + bbᵀ with the isotropic
  part 2I/3 removed. Both are unchanged when the planes are exchanged.
  The first distinguishes opposite slip directions. We use six entries
  per tensor with off-diagonals multiplied by √2. Pair matching parallel
  transports the mechanisms, maximizes the pair count and then minimizes
  squared horizontal and vertical gaps scaled by their cutoffs plus
  (1 − similarity)/0.3.
* **Distribution adjustment.** Fit common linear slopes to variation
  around each cell, era and half mean, weighting by the original cell
  shares divided among the cell's events in each era. For each supported
  cell subtract the fitted contribution of differences in predictor means
  from the four-group contrast. The chosen common predictor mean cancels.
  All eleven cells inform the main slopes. The stricter screen comparison
  fits slopes only in the common cells. Position uses offsets from the
  cell center in half degrees with a cosine correction for longitude.
  Depth uses (depth in km − 110)/40.
* **Timing.** Write T for along-slip shear and U for effective tension,
  both in kPa. Let z contain an intercept, eleven cell indicators,
  position, depth and both tensors, and m = (Mw − 5.5)/0.5. Baseline
  features are Tz, Uz and mT. Add mU. Center within each event's 127
  times, take one regularized Newton step from uniform timing with
  penalty 0.25, and normalize exponential weights over those times.
  Held-out cells have no learned cell-specific coefficients. For the
  separate-half fits we give each half its own feature columns in
  both models. Integrate the stress and phase numerators and the
  probability of each half across all candidate times using their
  own alignment labels. Regions link centers within 700 km transitively.
  Training and scoring weight the three eras equally.
* **Resampling.** Central 95% ranges resample whole UTC years within
  eras 1,999 times, keeping locations and halves together, rebuilding
  weights and refitting the relevant slopes. One draw lacked a complete
  endpoint cell. The median number of comparable cells was five. The
  separate timing check shifts all events of a given year by a common
  number of slots on the 127-time grid. These checks leave the earlier
  selection of locations and hypotheses unaccounted for.

The model uses the actual mechanisms and magnitudes of earthquakes that
already happened. These results cannot establish tidal triggering or
forecast an earthquake.

The [sequence study](clusters.md) follows up the change under the
stricter screen. It estimates the contribution from aftershocks,
links nearby earthquakes into sequences and checks smaller events in
a second catalog.

## Reproduction

Follow the [previous study](stress-rate.md#reproduction) through creation
of the two cached panels `opposition.json` and `stress-rate.json`. The
[orientation export](../research/loading/src/magnitude.rs) uses the same
pinned Global CMT archives through December 2025. The [analysis](../scripts/loading_magnitude.py)
checks the joins and the earlier results, then runs the
[distribution adjustment](../scripts/loading_magnitude_mix.py),
[pair matching](../scripts/loading_magnitude_pairs.py) and
[timing comparisons](../scripts/loading_magnitude_fit.py). The
[figure](../scripts/loading_magnitude_plot.py) uses published aggregates.
Small numerical differences can arise across platforms.

```sh
cargo run --release --locked --manifest-path research/loading/Cargo.toml -- magnitude > .cache/loading/magnitude.json
.cache/loading/py/bin/python scripts/loading_magnitude.py > .cache/loading/magnitude-replay.json
diff -u research/loading/magnitude-results.json .cache/loading/magnitude-replay.json
python3 scripts/loading_magnitude_plot.py > .cache/loading/magnitude-replay.svg
diff -u docs/magnitude.svg .cache/loading/magnitude-replay.svg
.cache/loading/py/bin/python -m unittest scripts.test_loading_magnitude scripts.test_loading_magnitude_pairs
(cd research/loading && cargo fmt --check)
cargo test --release --locked --manifest-path research/loading/Cargo.toml
cargo clippy --release --locked --manifest-path research/loading/Cargo.toml --all-targets -- -D warnings
```
