# How Makoto Learn updates 3D geometry after an earthquake

The [adaptive field study](novel.md) explains why switching off the
shape change kept every hit and tests updates in quiet cells.

The Learned response daily map caught **5,852 of 6,382** M4.8+ events in the top 5% of
Earth during 2024–25. That is 91.70%, with 530 misses. It improved on
fixed weights by six hits and 0.159017 nats per event. It beat both
separately retrained controls and the earlier daily models on both measures.

The [declared test](../public/data/response-lock.json) required a strict
win over **every** control on both measures. **It fell short.** Turning
off just the shape change after training kept every hit and miss.
The log improvement from that step alone was small enough to be
consistent with no gain. Earlier experiments have examined these years,
so this is an exploratory replay.

## Try it on the globe

Open **Forecast lab → Learned response** and choose **Compare with**.
Green circles and pink diamonds show recorded hits and misses. White rings
mark changes across the selected pair. Select an epicenter to show the
strongest recent contributor to its cell. Without a selection the blue
volume shows the response to the strongest contributor worldwide. The
orange selection always uses all earlier contributors. The current day's
outcomes affect only the explanation.

- `#backtest?compare=learning&arm=response&day=2025-06-14&cell=14804`
  shows the entire four-hit advantage over **Shape held fixed**.
- `#backtest?compare=learning&arm=response&control=frozen&day=2025-09-13&cell=31544`
  shows the largest individual gain due to the shape step. The M4.9 event
  at 8.0643° S, 75.7757° W moved from rank 429 to 414, gaining 0.02817 nats.
- `#backtest?compare=learning&arm=response&control=frozen&day=2024-05-02&cell=27781`
  shows the largest loss. The M5.1 event at 13.5527° S, 72.4815° W moved
  from 1,807 to 1,883, losing 0.05299 nats. Both examples stayed inside.

![The Peru example comparing the learned 3D response with the same rule with its shape step disabled](response.png)

For the Peru example the strongest recent contribution came from an
M4.9 event on 10 September. It supplied 89.2% of the cell probability.
The largest root mean square shift of a fitted patch for that source
was 7.10 km. This is a change in the fitted model.

The blue volume represents one fitted hypothesis about the distribution
of earlier earthquakes at depth. A signed update can shift, tilt and bend
a patch. Many different subsurface shapes give similar epicenter maps.
The display cannot establish fault motion, a physical cause, hazard or
when an earthquake will happen.

## Where the two hits went

We replayed the old models on identical dates, including every empty
cell. Starting from fixed weights, enabling the four daily updates
gained two hits and lost three, taking 5,846 to 5,845. Updating the local
activity rates on the fitted patches lost one more. Changing their
shapes alone left all 5,844 hits unchanged.

| UTC day and region | Fixed weights | Daily weights | + patch rates | Evolving 3D | New response |
|---|---:|---:|---:|---:|---:|
| 4 Apr 2024 · China, M5.1 | 3,653 | 3,675 | 3,674 | 3,674 | 3,936 |
| 13 Mar 2025 · South Shetland Islands, M4.8 | 3,666 | 3,719 | 3,717 | 3,716 | 3,733 |
| 22 Mar 2025 · South of Fiji, M5.5 | 3,644 | 3,693 | 3,692 | 3,692 | 3,747 |
| 31 Jul 2025 · Toba, Japan, M4.8 | 3,614 | 3,666 | 3,676 | 3,676 | 3,822 |
| 23 Nov 2025 · Near Edd, Eritrea, M5.5 and M5.4 | 4,140 | 2,786 | 2,788 | 2,785 | 5,814 |

A hit needs rank **3,667 or better**. The four lost cells got at least
98.96% of their original probability from the background. Their scores
changed by about 0.00%, −0.06%, +0.72% and −0.39%, respectively, after
dividing both the cell and the cutoff by that day's background share.
The corresponding cutoffs rose by **0.76%, 2.74%, 2.84% and 3.18%**.
The 30-day memory term caused the largest loss of margin every time.
For Toba the daily update left one place to spare. The patch rate update
pushed it outside.

The only two gains shared coordinates, 13.588° N, 40.672° E, just
32 minutes 36 seconds apart. Here the 30-day term had real local support.
Its share rose from 69.4% to about 85%. The score in background units
more than doubled. The new method missed all six of these events. It
improved the overall count by changing other cells.

The [decomposition](../public/data/fixed-losses.json) measures the change
in log(cell probability / cutoff probability). It splits that change into
local and cutoff terms, averages over all 24 orders of introducing the
four daily weights, then applies patch rates and shape in sequence.
[The six-event audit](../public/data/response-audit.json) records the
ranks under the new rules as well. The audit describes these particular
forecasts and played no part in fitting the coefficients.

## Training and validation

Each two-year window from 2004–05 to 2022–23 has its own map and 3D
volume fitted through the preceding December. Ten windows provide
65,251 targets from the archived 97,910 M4.8+ epicenters of 1990–2023.
The activity calculation reads up to 180 days of earlier reports to
initialize recent sources and their histories. For every issue, the
[Combined](frontier.md) background preserves the top cells from
Incremental depth and reconciles the Depth statistics probabilities to
that selection. The starting volume comes from the initial local
quadratic fits described in [Direct 3D](direct.md), using M4+ records
since 1973 with default depths excluded. Each pre-issue archive supplies
only its prefix fits and background. Counts in the same file are used
to check the labels. The browser's cell index is used throughout. It
assigns one training event on an edge, usp000jch0, to 11770 where the
Rust preparation assigned 11771.

We first learned the rule on **40,586 events in 2004–15**. Validation
used four later two-year windows, pooling 24,665 events in 2016–23.
The response coefficients stayed fixed throughout validation. The
baseline daily learner updated after each day and restarted at each
two-year issue with the same Combined background and initial volume.

| Validation model | Hits | Mean log probability |
|---|---:|---:|
| Learned response | 22,513 | −7.516836 |
| Shape held fixed, retrained | 22,512 | −7.517447 |
| Activity only, retrained | 22,514 | −7.519562 |
| Fixed weights on Combined | 22,492 | −7.634230 |
| Daily learning on Combined | 22,483 | −7.613127 |
| Radial spread on Combined | 22,481 | −7.614342 |

The shape model gained one hit over its retrained fixed-shape control,
lost one against activity only, and had the best log score. The final
fits used all ten windows through 2023. The [coefficient record](../public/data/response-model.json)
includes the early coefficients, each validation result, the final
coefficients, the Makoto revision and training file digests. The
[validation controls](../public/data/response-reference.json) have
their own input and code digests. We locked the final model, background,
volume and scoring code before scoring the new response in 2024–25.

## Daily replay

Each map covers 73,336 equal-area cells, including unoccupied cells.
At 00:00 UTC it ranks the highest 3,667, breaking ties by lower cell
index. Every M4.8+ event contributes one hit or miss and the natural log
of its cell probability. Higher mean log scores are better. This scores
locations conditional on occurrence. A quiet day still advances the
map. No event can change its own day's forecast. The archive uses
revised origin times and cannot tell us when a report first became
available.

| 2024–25 daily model | Hits | Mean log probability | Response gained / lost |
|---|---:|---:|---:|
| **Learned response** | **5,852** | **−7.280970** | — |
| Step disabled after training | 5,852 | −7.281045 | 0 / 0 |
| Shape held fixed, retrained | 5,848 | −7.281719 | 4 / 0 |
| Activity only, retrained | 5,847 | −7.286129 | 5 / 0 |
| Combined daily | 5,847 | −7.444043 | 14 / 9 |
| Fixed weights | 5,846 | −7.439987 | 20 / 14 |
| Daily learning | 5,845 | −7.407542 | 20 / 13 |
| Radial spread | 5,845 | −7.408984 | 21 / 14 |
| No added 3D in Daily learning | 5,845 | −7.408944 | 21 / 14 |
| Patch rates only | 5,844 | −7.406952 | 20 / 12 |
| Evolving 3D | 5,844 | −7.406895 | 20 / 12 |

The old Fixed weights model still receives new epicenters. Combined
daily uses that same rate rule on the Combined background. Activity
only drops the new 3D inputs and retains Combined, which already uses
historical depth statistics. Shape held fixed keeps the 3D features and
relearns all the remaining parameters. Step disabled keeps the response
parameters identical and sets the signed change to zero at issue time.
Only this last comparison isolates the direct effect of moving the fit.

The [full scores](../public/data/response-score.json) include 86
previously archived two-year model labels and 4,104 shuffled controls.
Some labels have identical maps. Response beat them all on both
measures, but the daily model can see much more recent information.
For example, static History caught 5,585, Depth statistics caught 5,653,
Stable 3D caught 5,700 and Combined caught 5,713. Those comparisons
cannot isolate the benefit of geometry.

### What the gains amount to

- **Four hits on one day.** On 14 June 2025 four events of M5.0–5.7
  fell in cell 14804 on the southern East Pacific Rise. The retrained
  fixed-shape map ranked it 3,675. The learned map ranked it 3,661.
  Local probability increased 0.156% and the cutoff fell 0.260%.
  Removing global scaling left zero change locally and a 0.415% drop
  at the cutoff. Turning off shape after training left rank 3,661.
  The [event-level audit](../public/data/response-gains.json) records
  every switch against the three new controls and fixed weights.
- **Earlier and later years.** In 2024 the response caught 2,452 of
  2,678, five more than fixed weights. It tied the retrained fixed
  shape and scored 0.000171 nats/event worse. In 2025 it caught 3,400
  of 3,704, one more than fixed weights and four more than the retrained
  fixed shape, scoring 0.001413 nats/event above that control.
- **Repeated events.** Keeping the first event per cell per calendar
  month leaves 4,175. Response caught 3,704 against 3,699 with fixed
  weights, but its mean log score was −8.346065 versus −8.279349.
  The overall log gain over fixed weights depended on repeats.
- **Exactly 10 km.** Removing these reports from scoring alone leaves
  3,406 events. Response, the retrained fixed shape and Step disabled
  each caught 3,235. Their mean logs were −7.008617, −7.008743 and
  −7.008531. All four extra hits over the retrained control were
  reported at exactly 10 km. No new depth was used to forecast them.

We resampled 24 whole calendar months in pairs across models 2,000
times, preserving all events within each sampled month. These are
descriptive 95% ranges. They cannot remove the effects of previous
inspection or a sequence spanning multiple months.

| Response minus control | Hit rate difference in percentage points | Log gain in nats/event |
|---|---:|---:|
| Fixed weights | −0.078 to +0.298 | +0.094851 to +0.223875 |
| Evolving 3D | −0.062 to +0.320 | +0.075113 to +0.179532 |
| Activity only | 0 to +0.229 | +0.002931 to +0.007391 |
| Shape held fixed | 0 to +0.208 | +0.000273 to +0.001207 |
| Step disabled | 0 to 0 | −0.000015 to +0.000179 |

The clearest gain came from relearning the activity forecast. Most of
the difference from the older forecasts remains with all new 3D inputs
removed. These results leave the hit benefit of deformation unconfirmed.

## How the learned update works

A single global 30-day weight can push many quiet places out of the
selection at once. The new rule gives each earlier event its own
short-lived and persistent activity rates, spatial distribution and
signed shape change. Training rewards probability at later epicenters
and penalizes excess intensity around the selection cutoff, including
empty cells. It uses no region exceptions.

### A shape proposal per source

The [projection](../src/response-geometry.ts) evaluates 27 Gaussian
quadrature nodes on each curved 3D component. It converts Earth-centered
positions to WGS84 coordinates, retains depths from 0 to 700 km,
and smooths the horizontal projection with a Gaussian of width
max(40 km, 0.48 cell widths), truncated at 3.5 widths. The normal
motion scale for a patch is the minimum of 25 km, its thickness and
its two spatial spreads. For standardized tangent coordinates u and v,
the six normal displacements use the basis

    1, u, v, (u² − 1)/√2, uv, (v² − 1)/√2.

These terms control offset, tilt and curvature, including the mixed
term. Let pᵢⱼ be the projected probability mass of component j at cell i.
The code differentiates the log of this mass with respect to the six
coefficients, including the projection normalizer, to obtain Jᵢⱼ. It
treats the retained nodes and their support as fixed in this derivative.

    aᵢⱼ = pᵢⱼ / (sum over j of pᵢⱼ + 1 / number of cells)
    θᵢⱼ = 0.6 √aᵢⱼ Jᵢⱼ / √(0.04 + ‖Jᵢⱼ‖²)
    Bᵢₖ = sum over j of √(aᵢⱼ aₖⱼ) (Jₖⱼ · θᵢⱼ)

For a recent source in i, Makoto learns a signed multiplier
tanh(affine(x)) from earlier forecast gradients. The displayed fit
applies this multiplier to θ. The map uses the corresponding first-order
change in the spatial log weight at k, the multiplier times Bᵢₖ.
The step can reverse the displacement or shrink it to zero. Its
direction in six dimensions is set by the historical projection.
It is a bounded local approximation. Each source has its own proposal
and expires after 90 issues. The blue fit is one such proposal, so it
does not depict a single permanent displacement of the whole Earth.

### Daily location probabilities

The [forecast](../src/response.ts) uses the Combined distribution with
total background intensity 7. For magnitude excess m = min(M, 8.5) − 4.8
and positive age d in days the two starting intensities are

    0.012 × 10^(0.65m) / (d + 0.12)^1.5
    0.003 × 10^(0.65m) / (d + 0.50)^0.7.

A separate learned log multiplier for each term is clipped to ±5.
Inputs include magnitude, counts within 100 km during the previous day
and week, the largest earlier magnitude in that neighborhood, the
local background rate and the historical support, depth and spread.
No observed depth of an incoming event enters this calculation.

For r km from the source and L = 20 + 8 max(m − 0.8, 0)² km, the initial
spatial log weight is −1.8 log(1 + 0.5 (r/L)²). A learned correction
clipped to ±8 accounts for distance, same-cell membership, prior
contrast, clustering, magnitude, depth and overlap of historical
components. The shape contribution is added separately. Normalize the
weights over cells within max(150 km, 4L, 1.7 cell widths) of the source.
Add each source's intensity times these weights to the background,
then divide by total intensity across all cells.

### What Makoto fits

The [training loop](../scripts/train-response.mjs) starts at zero and
uses 12 rounds, rotating through three subsets of UTC days so that
each day contributes four times. For cell intensity r, observed count
y, global count n, global intensity Z and the background intensity c
at rank 3,667, the derivative used for training is

    s = r / (r + c)
    w = 0.15 + 2.5 [4s(1 − s)]²
    g = (y/r − n/Z) + w (y/r − 1).

The first part is the conditional log score derivative. The second
weights a local count derivative most strongly near c. This is a
smooth training objective. Actual hits are always scored with the
exact daily ranking. The derivatives pass through spatial normalization
and the signed shape step. The [Rust fitter](../research/response/src/main.rs)
calls the pinned Makoto affine search on 4,000 systematically sampled
weighted rows per update with ridge penalties, clipped targets and
shrinking steps. The two retrained controls repeat the same procedure
with the relevant terms disabled.

The browser updates the active sources and their influence as
completed days arrive, including catalog corrections. It keeps the
coefficients fixed at their through-2023 fit. The [earlier adaptive
learner](learning.md) remains available for daily coefficient updates.
All these experiments stop before the reserved 2027 observations.
They leave the registered forecasts unchanged.

## Reproduce the experiment

Node 24 can check the published model and replay without the historical
training cache or downloads.

```sh
npm run response:score
node --test tests/response*.test.mjs
```

For a full refit, first follow the [historical input preparation](residual.md#reproduce-the-fit)
through `node scripts/frontier-prepare.mjs`. Use Rust 1.94 or newer and
the pinned Makoto checkout. From the repository root run

```sh
npm run response:fit
node scripts/response-reference.mjs --check
(cd research/response && cargo fmt --check)
cargo clippy --release --locked --manifest-path research/response/Cargo.toml --all-targets -- -D warnings
cargo test --release --locked --manifest-path research/response/Cargo.toml
```

The refit reconstructs the pre-2024 windows and checks the model bytes.
The scoring command checks the lock, the old loss decomposition, the
11 daily forecasts, the six original switches and the individual
gains and losses. The normal website build needs only the published
assets. Future confirmation requires a separate, uninspected period.
