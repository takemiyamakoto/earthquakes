# How the forecast learns from new earthquakes

Open **Forecast lab** on the globe or `#backtest?compare=learning`.
Select a UTC date or move the slider to see the forecast issued from
earlier days. The orange region covers the top 5% of Earth. Green circles
are hits and pink diamonds are misses. The latest map has no outcomes
until that day is complete. **Fixed replay** returns to the original
[Stable 3D comparison](stable.md).

![Daily forecast, learned weights and the geometry on one globe](learning.png)

Daily learning improved average log probability over daily activity
with frozen weights. It lost one hit in 2024–25 and one in the 2026
extension. The log improvement depended on repeated events.

## What updates automatically

The [browser worker](../src/learning.worker.ts) starts with Makoto's
pre-2024 maps and fitted volume. It reconstructs each day's weights in
chronological order. On each completed day it evaluates the observed
epicenters against that day's map, updates four coefficients, then adds
those earthquakes to the activity history. Every event in the same UTC
day sees the same forecast, including simultaneous events. A quiet day
advances the decay of previous activity and leaves the coefficients alone.

The [catalog updater](../src/learning-data.ts) uses archived USGS data
through 21 December 2026. While the experiment is open and visible, it
checks for completed UTC days at midnight, on returning to the page and
hourly. It retries failures after five minutes. It requests M4.8+
earthquakes from 20 December onward with an inclusive upper bound one
millisecond before the next unobserved day. It verifies row count against
the USGS count service, validates the records and replaces the overlap,
including corrections and deletions. Only IDs, times, coordinates,
magnitudes and refresh metadata enter the browser cache. The last good
data remain visible during an outage.

Opening the page reconstructs the model from the catalog, including
any days missed while the page was closed. A repeated fetch has no
additional training effect. A revision can change the historical replay
from the revised observation onward. This is a static site. There is no
continuous server process or permanent ledger of past issued forecasts.
The bundled study stays fixed so the results below remain reproducible.

The updater stops before using observations from 2027. The registered
experiments and the default Live forecast are unchanged. Daily learning keeps
the 4,048 curved components fixed. The optional [Evolving 3D](deform.md)
model also updates their shapes from completed weeks of forecast errors.
New reported depths never enter either update.

## What the replay measured

Score all M4.8+ events. A hit requires the event's cell to be among that
day's 3,667 highest ranked of 73,336 equal-area cells. Log score is mean
natural log probability assigned to observed cells. Higher values are
better. The extension uses the 2026 archive through 21 December, with
weights carried forward from the earlier replay.

| Model | 2024–25 hits / 6,382 | Mean log | 2026 hits / 3,367 | Mean log |
|---|---:|---:|---:|---:|
| Daily learning | 5,845 | −7.407542 | 3,053 | −7.475688 |
| Daily activity, fixed weights | 5,846 | −7.439987 | 3,054 | −7.508213 |
| Daily learning with radial spread | 5,845 | −7.408984 | 3,053 | −7.478096 |
| Daily learning without added 3D | 5,845 | −7.408944 | 3,054 | −7.478057 |
| Frozen Stable 3D | 5,700 | −8.194198 | 2,988 | −8.212184 |
| Frozen Combined | 5,713 | −8.196494 | 2,989 | −8.211691 |

**Does updating the weights help?** All four daily models receive the
same new activity. Fixed weights keeps the initial coefficients forever.
Relative to this control the learner gained two hits and lost three in
2024–25. Its log gain was +0.032445 nats/event. Paired resampling of
calendar months 2,000 times gave descriptive 95% ranges of −0.107 to
+0.082 percentage points in hit rate and +0.0119 to +0.0530 nats/event.
The 2026 log gain was +0.032525, with a range of +0.0158 to +0.0475.

Counting only the first event per cell and UTC month gave −0.026667
nats/event on 4,175 events in 2024–25 and −0.043220 on 2,198 events in
2026. The apparent improvement concentrates in repeats. Omitting reports
at exactly 10 km from evaluation gave +0.028853 on 3,406 events in
2024–25 and +0.017812 on 1,579 events in 2026. These sensitivity checks
leave training and the daily area unchanged.

**Does geometry help?** Radial spread learns the other weights while
spreading recent activity isotropically. Using geometry gained one hit,
lost one and improved log probability by 0.001442 nats/event in 2024–25.
The monthly resampling range was +0.000694 to +0.002347. The additional
control also disables the Stable correction's extra 3D features in the
background. All controls inherit the older geometry in Combined.

**How much is simply recent activity?** Even the daily map with fixed
weights caught 146 more events than frozen Stable 3D. The daily models
have a shorter horizon and access to more recent earthquakes. They
belong in a separate experiment from the static two-year leaderboard.

Previously inspected years and catalog revisions make these comparisons
exploratory. Replay uses origin times. Reporting delay and revisions
can change what would have been available in real time. These are
spatial probabilities conditional on an event. They cannot establish
a cause, a unique fault surface, future event times or hazard.

## How the learner works

1. **Background.** Blend [Stable 3D](stable.md) with its matched
   geometry-muted map using a learned logistic weight. Both are fixed
   through 2023. Use 27,507 M4.8+ events in 2015–23 to estimate the
   long-run productivity per day and warm up recent activity.
2. **Local activity.** For each event in the previous 180 days use
   productivity `10^(0.65 × (min(M, 8) − 4.8))`. Discount by age in days
   with half-lives of 2 and 30 days. Each spatial distribution has unit
   mass. At the historical average productivity the starting mixture
   assigns 82% to background, 12% to fast decay and 6% to slow decay.
3. **3D support.** The [spatial kernel](../src/learning-geometry.ts)
   projects moments of each quadratic patch onto conditional depth
   profiles in 25 km bins down to 700 km. Compare the previous event's
   local mixture of profiles with each destination via the sum of
   square roots of corresponding probability products. This affinity
   is 1 for identical profiles and 0 for disjoint ones. Tilt radial
   Gaussian weights by `1 + 0.6 × source support × destination support
   × (2 × affinity − 1)` and renormalize. Support shrinks toward zero
   in sparse locations. A learned logistic weight mixes the tilted
   distribution with the radial one. Both use the same support and an
   initial width of 36 to 105 km depending on magnitude.
4. **Forecast errors.** The [learner](../src/learning.ts) starts with
   both logistic gates at 50% and both activity multipliers at 1.
   It normalizes the entire globe before scoring. For each time scale
   the gradient is its share of probability at the event minus its
   share worldwide. For either gate, differentiate the two-way mixture
   with respect to its log odds. Sum log gradients over the day and
   scale them by `min(1, 12 / event count)`. This bounds the influence
   of dense sequences in fitting. Every event still counts in evaluation.
5. **Update.** For each coefficient, accumulate the squared daily
   gradient starting from 4. On days with events, shrink the previous
   coefficient by a factor of 364/365, add 0.25 times the gradient
   divided by the square root of that accumulator and clip to ±3.
   Exponentiate the two activity coefficients and apply the logistic
   function to the two geometry coefficients for the next forecast.

## Reproduce offline

With Node 24, run these commands from the repository root.

```sh
node --test tests/learning*.test.mjs
npm run learning:score
npm run build
```

The [replay script](../scripts/score-learning.mjs) checks the bundled
[results](../public/data/learning-score.json), including source digests,
monthly coefficients and matched controls. Running it directly without
`--check` regenerates that file. The tests check analytic gradients,
same-day ordering, repeated refreshes, revised catalogs, future-data
guards, the browser worker, geometry and equal-area ranking.
