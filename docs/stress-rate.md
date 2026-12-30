# Can loading rate and shear direction explain the M2 reversal?

**Neither explains why the reversal appears stronger during opposing tides.**
In the same eleven locations, the lunar M2 stress at deep earthquake times
fell by **599 Pa during opposition** and **167 Pa during reinforcement**
from 1986–99 to 2014–25. A model fitted on other regions with stress
level, rate and direction produced only **4 Pa** of that **432 Pa**
difference. Adding rate and direction also reduced the probability the
model assigned to the recorded times.

The difference itself is uncertain. Resampling whole years gave a central
95% range of **−110 to +1,019 Pa**. We have already examined these places
and years. The comparison is exploratory.

![Deep earthquake counts, shares during rising stress and favorable shear, and modeled differences in M2 stress across eras.](stress-rate.svg)

## What changes during opposition?

We kept the [larger sample](opposition.md) of 553 Global CMT earthquakes
of Mw 5.0 or greater, including 290 deeper than 70 km through 150 km.
The other 263 lie over 0 through 40 km. We excluded events preceded by
an Mw ≥5.5 earthquake within 200 km and seven days. Each earthquake
retains its own centroid, mechanism, depth and UTC year. All stresses
below are modeled.

Opposition means that the local lunar M2 and solar S2 **stress phases**
differ by more than a quarter cycle along the shorter arc. Reinforcement
covers the remaining times. This distinction is separate from whether
tidal shear points along the slip in the earthquake mechanism and
whether the total tidal Coulomb stress is rising.

| Deep events during opposition | 1986–99 | 2000–13 | 2014–25 |
| --- | ---: | ---: | ---: |
| Earthquakes | 43 | 45 | 54 |
| M2 excess at centroid time | +189 Pa | +13 Pa | −411 Pa |
| Mean signed stress rate | +4 Pa/h | +31 Pa/h | −2 Pa/h |
| Mean absolute stress rate | 341 Pa/h | 283 Pa/h | 343 Pa/h |
| Stress rising | 53.8% | 52.2% | 46.9% |
| Shear favors slip | 53.0% | 49.7% | 35.1% |
| Mean speed of shear rotation | 0.268 rad/h | 0.186 rad/h | 0.248 rad/h |

**The loading rate shows cancellation.** During late opposition, the
mean M2 rate was −51 Pa/h and the S2 rate was +41 Pa/h. Adding K1 and O1
brought the total to −2 Pa/h. Individual loads were still changing.
Their mean absolute rate was nearly the same in early and late opposition.
During reinforcement the corresponding speeds were 499 and 568 Pa/h.

**Shear direction changed more visibly.** The share favoring slip fell
by 17.9 percentage points in opposition and 6.7 points in reinforcement.
The year range for the change in opposition alone spans −45.4 to +6.5
points. Shear and M2 share a stress component, so a correlation between
them is partly built into the calculation.

### Does the changing mix account for the difference?

Within each tidal half we held the proportions of rising and falling
stress, favorable and unfavorable shear, or their four combinations
fixed at the average across all three eras. We kept the mean M2 excess
within each category. If changing proportions accounted for the result,
the extra decline should shrink toward zero.

| Shares held fixed | Extra M2 decline | Year range | Extra decline in mean cos(phase) |
| --- | ---: | ---: | ---: |
| None | +432 Pa | −110 to +1,019 | +0.156 |
| Rising or falling stress | +480 Pa | −82 to +1,070 | +0.179 |
| Shear for or against slip | +411 Pa | −83 to +881 | +0.145 |
| Both together | +464 Pa | −65 to +913 | +0.180 |

The last column gives every M2 cycle unit amplitude. A value of +1 for
an event means peak stress, −1 means the trough. The extra decline
has a year range of −0.224 to +0.561 before adjustment and −0.175 to
+0.513 after adjusting for both. These tests leave substantial uncertainty
about how large the difference is, even about its sign.

### Which stresses enter the 432 Pa?

We split the original M2 excess into shear along slip, normal traction
and the assumed pore response. The last two columns before the total
already include the friction coefficient of 0.6. Positive entries
contribute to a larger decline in opposition. All values are in Pa.

| Deep sample | Along slip | Normal traction | Pore pressure | Total |
| --- | ---: | ---: | ---: | ---: |
| Original 112, Mw ≥5.5 | +270.3 | +53.4 | −43.4 | +280.3 |
| Added 178, 5.0 ≤ Mw <5.5 | +283.4 | +442.8 | −214.3 | +511.9 |
| All 290 | +260.4 | +352.4 | −181.1 | +431.8 |

The shear contribution is similar in both magnitude groups. The net
normal contribution is about **10 Pa** in the original group and
**229 Pa** in the added group. This accounts arithmetically for much
of the difference between those two samples. The groups have different
mechanisms and coverage. Each uses the original cell weights redistributed
over its own events. This split cannot establish a change in fluid pressure
or a response to tidal forcing. In the [earlier calculation](opposition.md#why-is-the-decline-larger-during-opposition),
S2 also offset most of the M2 contrast, leaving **+39 Pa** for M2 and S2
combined.

## Does a timing model recover the phases?

We trained on five geographic regions and evaluated the sixth, rotating
through all six. For each test earthquake the model assigned relative
probabilities to 127 times in its year. Each candidate kept its own tidal
alignment. We used those probabilities to calculate the expected stress
and circular mean phase within each half.

| Fit on other regions | Turn in opposition | Turn in reinforcement | Extra M2 decline | Timing gain |
| --- | ---: | ---: | ---: | ---: |
| At catalog times | 6.14 h | 1.38 h | +431.8 Pa | — |
| Steady stress level | 0.13 h | 0.03 h | +3.7 Pa | 0 |
| Add stress rate | 0.07 h | 0.08 h | +3.7 Pa | −0.0041 |
| Add shear direction to level | 0.14 h | 0.01 h | +3.7 Pa | −0.0011 |
| Add rate and all directional terms | 0.13 h | 0.08 h | +4.0 Pa | −0.0056 |
| Stress level by era | 6.13 h | 6.08 h | −105.8 Pa | +0.0035 |
| All terms by era | 6.11 h | 5.50 h | −84.7 Pa | −0.0166 |

Turns are the absolute shortest rotations of the mean M2 phase from
the first to the last era. Half a cycle is 6.21 hours. Timing gain is
the change in log probability per event in nats relative to the steady
stress level fit. Higher is better. Giving all 127 times equal probability
produced +6.6 Pa and scored 0.0024 nats above steady stress level.

**An apparent phase match breaks down on closer inspection.** The fit
that allows all terms to vary by era puts the opposing mean at 0.77 h
before the local peak initially and 5.34 h after it late, close to the
catalog values of 0.82 h before and 5.45 h after. It also puts late
reinforcement 4.64 h after the peak, far from the catalog value of
1.09 h. Its late opposing mean has length 0.041 on the unit circle,
compared with 0.217 at the earthquake times. The catalog's late reinforcing
mean is itself weak at 0.039. A short mean can turn substantially even
when the phase distribution changes little. These angles cannot establish
a physical time delay.

In a comparison with equal flexibility across eras, adding rate and
direction cost **0.0200 nats** relative to stress level by era.
With a steady response, the extra terms improved timing in just
one of six regions. Even scoring only among times in the recorded
alignment half gave −0.0082 nats in opposition and −0.0043 in
reinforcement. The full steady model's gain of −0.0056 fell inside
the range from refitting shifted calendars (−0.0190 to +0.0101).
In 63.9% of those comparisons the gain was at least as large, with
a one-draw correction.

### The same eleven locations

All eleven enter the pooled result. Seven have [events in each half
at both endpoints](opposition.md#can-we-compare-the-same-places-in-both-halves).
The steady model with all terms gets the sign right in three of the
seven. The weighted root mean square error changes from 1,319 Pa
with stress level alone to 1,318 Pa with the added terms.

| Cell center, latitude and longitude | At catalog times | Steady level | Steady full model |
| --- | ---: | ---: | ---: |
| −30, −178 | +147 | −19 | −17 |
| −12, 166 | +1,710 | −5 | −6 |
| −7, 129 | +3,368 | +17 | +19 |
| −6, 130 | +99 | +4 | +8 |
| −6, 150 | −2 | −4 | −1 |
| 2, 127 | −507 | +7 | +3 |
| 6, 127 | +1,422 | −3 | −1 |

Values are extra M2 declines in Pa. The largest estimate, at 7° S,
129° E, rests on only two opposing events in each endpoint era.

## Other ways to test the explanation

* **Later years.** Training only through 2013 gave a late M2 mean
  of +89 Pa during reinforcement and +53 Pa in opposition. At the
  recorded times those means were +149 and −411 Pa. The extra terms
  cost 0.0049 nats per event. Leaving out one UTC year at a time gave
  +7 Pa for the extra decline and cost 0.0081 nats.
* **Different samples.** The steady full model gave −6 Pa for the
  original 112 deep events and +9 Pa for the 178 added ones. It lost
  0.0132 and 0.0190 nats, respectively. Lowering the nearby-event
  screen to Mw 5.0 gave +2 Pa, dropping it gave +3 Pa, and using only
  shallow earthquakes gave −2 Pa. All three lost timing accuracy.
* **Different responses during opposition.** Fitting separate
  coefficients for each half in each era produced +334 Pa. Stress
  level alone with those same splits already gave +279 Pa. Adding
  rate and direction cost 0.0315 nats against that comparison.
  Allowing a continuous interaction with the cosine of the M2–S2
  phase difference gave +175 Pa by era and cost 0.0416 nats against
  the unsplit level fit by era.
* **Phase and direction.** A sinusoid's derivative is a phase shift
  with a change of scale. Giving each constituent free sine and cosine
  coefficients lets the level model absorb such shifts. Adding the
  three directional terms still cost 0.0017 nats in the steady fit.
  Using absolute loading speed, either plane for the direction,
  changing the directional regularization or changing the penalty
  kept the steady estimates between +3 and +5 Pa.
* **Shared M2 terms.** Removing M2 from the drivers while retaining
  the original labels and response improved the steady score by
  0.0047 nats against the four-tide level fit, but yielded only +8 Pa.
  Using M2 and S2 alone with separate fits by era gained 0.0062 nats
  against the corresponding four-tide level fit and gave −36 Pa.
  Both comparisons also change which tides enter the model.

## Calculation

The [plan](../research/loading/stress-rate-plan.md) precedes these
fits. The [additional checks](../research/loading/stress-rate-checks.md)
record follow-ups after inspecting them.

**Stress and directions.** We used the previous [ocean and slab
calculation](slab-loading.md) for M2, S2, K1 and O1. For a possible
plane with normal **n** and slip **s**, resolve the stress tensor σ
into shear T along slip and Q across it. These are the projections
of σ**n** onto **s** and the unit vector along **n** × **s**. The
two possible planes exchange normal and slip. Their along-slip shear
is identical. We keep the original Coulomb stress
C = T + 0.6 (N + P), with N the mean tensile normal traction over
the planes and P the modeled pressure contribution.

For each time we recomputed the astronomical phases one minute
before and after, dividing the stress difference by 1/30 hour.
Using five minutes on either side changed the total rate by at most
0.653 Pa/h across all 36,830 deep event and candidate-time pairs.
Favorable shear means T > 0 and rising stress means C′ > 0.

On each plane the direction measure is T / √(T² + Q² + ε²), with ε
equal to one tenth of the root mean square vector length at the
127 times. We use the same rule for the direction of (T′, Q′).
Unsigned rotation speed is |T Q′ − Q T′| / (T² + Q² + ε²) in rad/h.
This limits the influence of almost vanishing shear. We average the
measures over both planes. The true rupture plane is unknown.

**Stress contrast.** M2 excess is the M2 part of C at the centroid
minus its mean at 127 times spanning the same UTC year, including
the centroid. We subtract the early-to-late change in opposition
from the change in reinforcement. The earlier cell weights are shared
among the events in each cell, era and depth band, then normalized
within each half. All 11 cells contribute to the main sample. The
year ranges use 1,999 draws of whole UTC years with replacement
within each era. We redistribute cell weights on each draw and omit
empty cells. Six draws lack a required joint category. The earlier
study drew endpoint years only and used a different random sequence.

**Timing fits.** We center the features over the 127 times for each
mechanism. The full fit uses C in kPa, C′ divided by 500 Pa/h, both
direction measures and log(1 + rotation speed / 0.5 rad/h). Starting
from uniform timing, take one regularized Newton step. Solve for the
coefficients using the weighted mean feature vector at the catalog
times and the weighted mean within-event covariance plus 0.25 times
the identity. Exponentiate the linear score and normalize across each
event's possible times. For expected means, sum probabilities times
the outcome over candidate times in the relevant half, then divide
by the total probability in that half, using the same event weights
in both sums.

Centers linked within 700 km, including transitive links, form six
regions. Training excludes the whole test region and reweights the
remaining cells. Steady fits weight eras equally. Fits by era use other
regions in that same era. Timing scores average over the three eras
unless testing only the last. We repeated the fits on 1,999 calendars,
applying a common circular shift on the 127-time grid within each UTC
year. This check leaves the earlier selection of locations and analyses
unaccounted for. The mechanisms come from the earthquakes themselves.
These are retrospective tests of timing conditional on those events.
They establish neither a physical trigger nor a forecast.

The [magnitude study](magnitude.md) follows up the difference in the
normal contribution between smaller and larger earthquakes. It controls
for the full focal mechanism, depth and position within each location.

## Reproduction

Follow the [opposition instructions](opposition.md#reproduction) through
creation of `.cache/loading/opposition.json` from the pinned Global CMT
archives through December 2025. The [Rust exporter](../research/loading/src/stress_rate.rs)
and [receiver projections](../research/loading/src/receiver.rs) write
only to the ignored cache with the commands below. The
[scorer](../scripts/loading_stress_rate.py) verifies alignment with the
previous results, runs the [timing fits](../scripts/loading_stress_rate_models.py)
and emits [aggregates](../research/loading/stress-rate-results.json).
The [figure](../scripts/loading_stress_rate_plot.py) uses only those
aggregates. Numerical roundoff may vary across platforms.

```sh
cargo run --release --locked --manifest-path research/loading/Cargo.toml -- stress-rate > .cache/loading/stress-rate.json
.cache/loading/py/bin/python scripts/loading_stress_rate.py > .cache/loading/stress-rate-replay.json
diff -u research/loading/stress-rate-results.json .cache/loading/stress-rate-replay.json
python3 scripts/loading_stress_rate_plot.py > .cache/loading/stress-rate-replay.svg
diff -u docs/stress-rate.svg .cache/loading/stress-rate-replay.svg
.cache/loading/py/bin/python -m unittest scripts.test_loading_stress_rate
(cd research/loading && cargo fmt --check)
cargo test --release --locked --manifest-path research/loading/Cargo.toml
cargo clippy --release --locked --manifest-path research/loading/Cargo.toml --all-targets -- -D warnings
```
