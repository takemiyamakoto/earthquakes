# Can reported depths improve on a stronger history map?

**The richer history features made the clearest difference.** Connected 3D
caught 115 more events than the original history map. Activity alone
caught 114 more. Holding depth at 30 km during fitting gave 10 more hits
than Connected 3D, although Connected 3D assigned more probability to
the recorded locations on average.

A secondary model learned what varying depths could add to the 30 km
forecast. It edged out both comparisons on both scores in the 2024–2025
replay. **Its three-hit edge over 30 km came from repeated events in
one cell.** It also missed the consistency requirement on earlier data.
This exploratory result does not establish a reliable advantage for depth.

## The 2024–2025 replay

Each map remained fixed for both years, including all 6,382 M4.8+ events
in the [catalog](../data/catalog.csv). Reported depths in these years
play no role in scoring locations. They enter only the sensitivity check
that excludes reports at exactly 10 km. The original history map and
the previous [Adaptive 3D](trust.md) comparison are unchanged.

| Map | Hits | Misses | Hit rate | Log gain over history in nats/event |
| --- | ---: | ---: | ---: | ---: |
| Original history | 5,585 | 797 | 87.51% | 0 |
| Adaptive 3D | 5,573 | 809 | 87.32% | +0.01993 |
| Activity only | 5,699 | 683 | 89.30% | +0.08565 |
| Local 3D | 5,700 | 682 | 89.31% | +0.09696 |
| **Connected 3D** | **5,700** | **682** | **89.31%** | **+0.09638** |
| Connected 30 km | 5,710 | 672 | 89.47% | +0.08624 |
| Incremental depth, secondary | 5,713 | 669 | 89.52% | +0.09034 |

The primary model, Connected 3D, exchanged 403 of the original history
map's 3,667 selected cells. It gained 170 events and lost 55. Against
activity alone it exchanged just 20 cells, gaining four events and losing
three. Removing the five link features and retraining changed five selected
cells in each direction. All ten went empty. The observed hit total was
identical, and keeping links slightly lowered the log score.

The following differences subtract the second map from the first. Paired
95% intervals resample 5° × 5° regions by UTC calendar quarter 2,000
times, including empty blocks. They describe variation within this replay.
They omit uncertainty from model selection and catalog revisions.

| Comparison | Gained / lost | Hit rate difference in percentage points [interval] | Log gain in nats/event [interval] |
| --- | ---: | ---: | ---: |
| Connected 3D vs history | 170 / 55 | +1.802 [+0.937, +2.996] | +0.09638 [+0.05587, +0.14160] |
| Connected 3D vs 30 km | 13 / 23 | −0.157 [−0.387, +0.087] | +0.01014 [−0.00347, +0.02537] |
| Connected 3D vs activity | 4 / 3 | +0.016 [−0.064, +0.101] | +0.01073 [−0.00099, +0.02368] |
| Connected 3D vs local 3D | 0 / 0 | 0 [0, 0] | −0.00058 [−0.00360, +0.00267] |
| Incremental depth vs history | 179 / 51 | +2.006 [+1.126, +3.233] | +0.09034 [+0.04971, +0.13389] |
| Incremental depth vs 30 km | 6 / 3 | +0.047 [−0.066, +0.199] | +0.00410 [+0.00003, +0.00817] |

### How much did repeats matter?

| Sample | Events | History | Activity | Connected 3D | 30 km | Incremental depth | Incremental log gain vs 30 km |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2024 | 2,678 | 2,394 | 2,425 | 2,426 | 2,431 | 2,430 | +0.00073 |
| 2025 | 3,704 | 3,191 | 3,274 | 3,274 | 3,279 | 3,283 | +0.00654 |
| First per cell and UTC month | 4,175 | 3,585 | 3,663 | 3,664 | 3,674 | 3,674 | −0.00229 |
| Omit exactly 10 km | 3,406 | 3,201 | 3,230 | 3,230 | 3,225 | 3,224 | +0.00032 |

The two maps in the secondary comparison each selected 17 cells that the
other did not. On each side just three of those cells recorded events.
One of the incremental map's cells, index 14,804 on the southern East
Pacific Rise, contained four events on 14 June 2025, from 03:10 to 19:16
UTC. They were M5.0–5.7 near 36.5° S, 110.7° W, all reported at 10 km
(`us6000qk7h`, `us6000qk90`, `us6000qk9a`, `us6000qkc5`). Counting that
group once removes the entire net hit advantage. This diagnosis was made
after scoring. No locations were singled out in training.

Connected 3D still gained 79 hits and +0.10915 nats/event over history
when retaining one event per cell per month. Its log gain over 30 km fell
to +0.00068. Omitting exactly 10 km gave Connected 3D five more hits than
30 km and +0.03108 nats/event. The ordering depends on the sample.

## What happened before 2024

The four main fits improved on original history in all four validation
pairs. The incremental model improved on 30 km in both measures in only
two pairs. It remained a separate research comparison.

| Map | 2016–17 | 2018–19 | 2020–21 | 2022–23 | Total validation hits | Log gain vs reference | Steps | Strength | Fraction at cutoff |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Activity vs history | +57 | +92 | +86 | +73 | 21,901 | +0.08850 | 16 | 1 | 1 |
| Local 3D vs history | +63 | +81 | +86 | +75 | 21,898 | +0.09706 | 32 | 1 | 0.25 |
| Connected 3D vs history | +64 | +92 | +86 | +75 | 21,910 | +0.09604 | 16 | 1 | 0.25 |
| 30 km vs history | +64 | +103 | +83 | +74 | 21,917 | +0.09845 | 32 | 1 | 1 |
| Incremental vs 30 km | −3 | +7 | +5 | −6 | 21,920 | +0.00206 | 8 | 0.5 | 1 |

The four period columns show changes in hits. History caught 21,593 of
24,665 events. The log gains are means in nats/event.

## What Makoto learned

We retained the [history map](footprint.md) byte for byte. It already uses
Makoto and several spatial and temporal scales. A score is conditional on
a cataloged M4.8+ earthquake occurring somewhere on Earth. All maps allocate
probability to all 73,336 equal-area cells, including cells with no events.
A hit means the epicenter fell in one of the highest-ranked 3,667 cells.
The log score measures how much probability the map put at each recorded
epicenter, including those outside the top 5%.

- **Activity only** adds 16 inputs. These include counts in the exact cell,
  26 km Gaussian smoothing, active years, concentration in one year, magnitude
  mix and activity over several recent time spans. It sees no depth, depth
  eligibility, geometry, geometry errors or learned geometry weight.
- **Connected 3D** starts with the [Direct](direct.md) deformation and a
  [local trust weight](trust.md) learned in 12 steps. In addition to the
  activity inputs, it uses 8 descriptors of geometry, coverage and prior
  performance, 3 measures of change on each fitted component and 5 measures
  of links to nearby components.
- **Connected 30 km** uses the same eligible reports and replaces their
  depths with 30 km before grouping. It independently fits groups, shapes,
  weights and the correction. The selection rules for both arms are identical.
  This controls for varying depths. Both arms still know which epicenters
  had usable depth reports.
- **Local 3D** drops the 5 link features during fitting and scoring. It keeps
  the changes within components. Its settings are selected independently.
- **Incremental depth** is a separate test of the value of reported depths
  after fitting the 30 km model. Makoto starts from that model's probabilities
  and learns another correction using differences between the 16 geometry
  features. The eligibility difference is always zero, so that column instead
  multiplies the difference in direct adjustments by the deep share in 3D.
  Its validation reference is the 30 km model. All other models use history.

### Activity on fitted structures

For each issue we reconstruct component membership and check counts and
centers against the archived fit. In the last 10 years, compare the most
recent 2 years with the preceding 8. In the last 24 years, compare the most
recent 8 with the preceding 16. Log odds are relative to the global fraction
of eligible reports in the recent interval, with eight pseudo-observations
at that fraction. A third feature follows the change in the centroid of
activity along each tangent axis in the shorter interval. It shrinks toward
zero for small samples and vanishes when either period is empty.

Two components can contribute to each other when their Earth-centered
origins are within 200 km. Their overlap at the midpoint discounts separation
on a 125 km scale, finite tangent extent and normal distance, with 10 km
of extra normal scatter added in quadrature. Squared cosine and squared
sine of the angle between normals split the overlap into aligned and crossing
terms. The five inputs are the two overlap sums, recent activity from each
kind of neighbor and longer-term activity weighted by neighboring curvature.
The projection uses 512 quadrature nodes per original component and a
uniform background to shrink estimates with little support. These are
geometric proxies. They do not establish connected faults, earthquake
propagation, cause, timing or hazard.

### Training and model selection

1. Reuse the [archived inputs](footprint.md#inputs-and-time-separation).
   Each two-year window starts with a history map, component fits and Direct
   coefficients based on earlier events. Only completed windows contribute
   to estimates of past skill. Both arms must have identical history maps
   and target counts. For the 2024 issue, all target counts must be zero.
2. Train on 45,165 events from seven pairs in 2002–2015. The pinned
   `makoto-learn` affine search fits the gradient of log probability plus
   smooth top-5% coverage. Only the coverage term caps counts at three per
   cell per pair. The log term retains every event. Each block of up to 16
   features uses 4,000 weighted draws with ridge regularization. Average
   updates equally over pairs and limit their size under the history map.
   Clip the combined log adjustment to ±1.6 before scaling and normalize.
3. Evaluate on 24,665 events from four pairs in 2016–2023. We first tried
   3, 8 and 16 updates with half or full strength. All four first fits
   chose the longest run. Connected 3D gained 257 hits versus 317 for
   30 km, with 51 of that 60-hit gap in 2020–2021. We extended the grid to
   32 and 64 updates, added strength 1.25, and tried shrinking the geometry
   adjustment toward the selected activity map near its top-5% cutoff.
   The retained fraction is either 1 everywhere or
   `1 − 0.75 exp(−0.5 (log(q / cutoff) / 0.75)²)`, where `q` is the
   activity probability. For incremental depth the anchor is the selected
   30 km map. The activity model itself has no such adjustment.
4. Require gains in **both** hits and log probability in at least three of
   four pairs and in aggregate after dropping any one pair or any one of
   six 60° longitude sectors starting at −180°. This is a sensitivity check
   on scores, without refitting. Prefer eligible models, then positive log
   gain, then the largest mean log gain plus four times the change in hit
   fraction. An ineligible challenger is retained for measurement only.
   The controls are selected independently. A pass against history alone
   gives no evidence of an advantage over the 30 km control.
5. Refit from scratch on 69,830 events through 2023. The stages of a fit
   share the training rows. Earlier work selected the Direct training lengths
   on these same validation years. The catalogs include later revisions.
   The 2024–2025 replay had already been inspected in previous experiments.
   This is an exploratory comparison and would need a new period to confirm.

## Reproduction

The [training code](../research/footprint/src/network.rs) and
[component calculations](../research/footprint/src/connections.rs) live in
the footprint workspace. The [model](../research/footprint/network/network-model.json)
includes all validation trials, the selected indices, feature lists and
coefficients. The [binary](../research/footprint/network/network.bin) holds
six little-endian Float32 arrays in the order recorded in the model.
The [lock](../research/footprint/network/network-lock.json) records SHA-256
digests of the model, maps and seven footprint source files. The
[scorer](../scripts/score-network.mjs) checks these, the original history
map, Adaptive maps and catalog against the reference results before writing
the [scores](../research/footprint/network/network-score.json).

With Node 24, run `npm run network:score` to replay the frozen maps.
For a full rebuild use Python 3, Rust 1.94 or later and the pinned Makoto
source in a clean checkout. The first run may need the archived inputs.

```sh
sh scripts/setup-makoto.sh
npm run network
cargo test --release --locked --manifest-path research/footprint/Cargo.toml
```

After preparing the Direct and Trust caches, the Rust `network-dev` command
runs only through the 2016–2023 validation windows. The `network` command
also refits and checks exact equality with the saved artifacts when the
lock exists. The original freeze used `node scripts/score-network.mjs --freeze`
before running the scorer. It refuses to overwrite an existing lock.
Nothing here replaces the website maps, live forecast or registered tests.
