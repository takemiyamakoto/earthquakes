# How much evidence supports a 3D update?

**The new model recovered Azerbaijan but missed the two-score goal.**
It caught 2,261 of 2,348 qualifying events (96.29%) and missed 87.
The earlier fixed refit caught one more. The new model with updates
disabled had the best mean log score and caught the very same events as
the new moving model.

## The 2024–25 replay

Every UTC midnight, remove cells with an M4.8+ report on an earlier
day of that month. Renormalize each map over the remaining cells, keeping
empty cells in the competition. A hit falls in one of the top 3,667
of 73,336 equal-area cells. Lower cell ID breaks a tie. Mean log is
the average natural log of the daily probability assigned to the
observed cell. Higher values are better on both measures.

Of 6,382 reports, 4,175 were first in their cell and calendar month
in origin-time and ID order. Exclude 1,827 first reports at exactly
10 km, with no promotion of repeats. This definition limits repeats
within a cell-month. A sequence can cross cells or continue next month.
Earlier M4+ epicenters, including repeats, still inform subsequent
activity. No observed depth in 2024–25 enters the forecast.

| Rule | Hits | Mean log |
|---|---:|---:|
| New weekly 3D | 2,261 | −7.398724 |
| New updates off, same weights | 2,261 | **−7.397030** |
| New fixed refit | 2,260 | −7.399875 |
| New historical adjustment only | 2,260 | −7.397798 |
| New unsigned response only | 2,260 | −7.397212 |
| Earlier adaptive 3D | 2,261 | −7.408617 |
| Earlier fixed refit | **2,262** | −7.410253 |
| Earlier calibrated | 2,255 | −7.405340 |
| Strongest archived static map | 2,210 | −7.736658 |

The [full results](../public/data/support-score.json) include the
earlier daily models, their controls, the calibrated follow-up and
67 archived map names, some overlapping. Another 48 aggregate-only
historical diagnostics lack recoverable scores on this intersection.
The [lock](../public/data/support-lock.json) binds the inputs,
selection rule, fit and scoring code before this replay. Past experiments
already examined these years, so the comparison is exploratory. A
fresh test requires new observations.

### What changed

Compared with the earlier fixed refit, the new model gained four hits
and lost five. Its mean log rose by 0.011530 nats per event. The
95% range across 2,000 paired calendar-month resamples was +0.002924
to +0.019581. The hit-rate range was −0.295 to +0.209 percentage
points. Compared with the earlier calibrated model, the new model
gained ten hits and lost four. Its log change was +0.006617
(−0.000143 to +0.013226). These ranges do not account for repeated
experimentation.

**The evidence favors the new support and reporting features over the
new deformation step.** Disabling all new deformation terms kept every
hit despite 22,672 daily substitutions. Turning them on lowered mean log
by 0.001693 (−0.003141 to −0.000101). Moving geometry did beat its own
separately retrained fixed control by one hit and 0.001151 nats per event
(−0.000325 to +0.002565). The fitted volume still contributes to both
fixed controls. This comparison does not test removing all 3D information.

| Sample | Weekly hits / events | Off hits | Earlier fixed hits | Weekly log | Off log |
|---|---:|---:|---:|---:|---:|
| 2024 | 1,142 / 1,195 | 1,142 | 1,144 | −7.473271 | −7.471410 |
| 2025 | 1,119 / 1,153 | 1,119 | 1,118 | −7.321461 | −7.319941 |
| Exclude all common pinned depths | 2,112 / 2,198 | 2,112 | 2,114 | −7.425784 | −7.424797 |
| Include first reports at 10 km | 3,344 / 4,175 | 3,347 | 3,473 | −8.644186 | −8.638148 |

The last row is outside the training target. The specialized rule
performs poorly when reports at 10 km are included. It does not
replace the general forecast.

### Inspect the changes on one globe

Open **Forecast lab → Daily learning → First events · local support**.
The scores link goes to the comparisons. A white ring indicates changed
hit status, and four ticks locate a selected event when both maps agree.

- **Azerbaijan, 19 January 2024.** The new model ranked the cell
  **3,242**, compared with **3,267** with updates off and **3,289**
  for the new fixed refit. The correction was already enough to
  recover the hit without moving the geometry.
- **Micronesia, 14 February 2024.** M6.0 at 11.0047° N, 138.5725° E.
  The only gain versus the new fixed refit moved from 3,669 to 3,640.
  Updates off already caught it at 3,661.
- **Papua New Guinea, 22 November 2025.** M4.8 near Alotau, 9.3742° S,
  150.067° E. The only gain versus historical adjustment alone moved
  from 3,668 to 3,662. Across all qualifying events the weekly step
  cost 0.000926 nats per event (−0.002184 to +0.000407).
  This event's own intensity rose 0.36% before normalization, while
  the selection threshold fell 0.04% on the same scale. Either change
  sufficed. Its normalized probability fell 0.36% because total
  intensity increased more. With **all** new updates off, it ranked
  3,667, exactly the last selected cell.

The [switch audit](../public/data/support-switches.json) uses cells
outside fitted support to recover the common normalizing factor and
then changes just the event cell or just its competitors. The
[script](../scripts/support-switches.mjs) checks these ranks against
the locked score. These are model comparisons. Fitted changes cannot
identify physical fault motion, hazard or the time of a future event.

![The January 2024 Azerbaijan hit and the weekly fitted geometry on the globe](support.png)

## Why Azerbaijan fell below the cutoff

On 19 January 2024 the M4.8 epicenter near Qaraçala was in cell 60347.
Its earlier [fixed refit](clean.md) ranked it **3,633**. Relearning the other
weights with movement disabled gave **3,679**, already outside the **3,667**
selected cells. The largest penalties came from the regional reporting
pattern for smaller events, the amount of fitted geometry and the contrast
between shallow and deeper fitted mass. The historical update moved the
cell to **3,714** and the rolling update to **3,776**.

The [event trace](az-trace.md) shows how a relatively quiet cell inherited
a penalty. No M4+ report occurred inside it during the preceding year.
Removing only the residuals of a cell centered 95 km away reduced the
rolling penalty from −0.03922 to −0.00560 log units. This sensitivity
check held expectations and all other residuals fixed. It measures how
the model shares information across a fitted patch. It says nothing about
what caused the earthquake.

## Why rolling added no hits

The [rolling audit](rolling-audit.md) found 16,088 substitutions among
2,680,577 selected cell-days. They changed the ranks of 1,949 qualifying
events. Both versions caught the **same** 2,261. Only three misses were
within 100 ranks of the cutoff before the rolling change, and all three
received negative local adjustments. The nearest still fell 24 places
short. Of the 87 misses, 25 had no projected support, 38 received lower
local intensity and 24 gained too little. Log score improved on existing
hits and worsened on misses.

The old geometry refreshed every 14 days with 351 of 365 input days in
common, counting active months once per cell and magnitude band. No miss
had a new M4+ report in its cell waiting for the next refresh. Faster
refresh alone had little evidence to work with. We therefore changed both
how evidence is pooled and how it enters the forecast.

## Learning local support

The [earlier-year audit](support-audit.md) evaluated the old model in
2016–23. Among cells within 0.5 log units of the daily cutoff, those with
weak geometry and a declining reported fraction away from 10 km recorded
32 qualifying events against 113.6 expected. The magnitude of the geometry
adjustment carried information even when its sign did not. Those
development years guided the new model. They are not an independent test.

The forecast starts with the [calibrated fixed refit](clean.md). It includes
the earlier depth and activity statistics. No external fault model enters.
The pre-2024 volume contains 4,048 curved patches fitted from 269,389
non-pinned M4+ reports. Each historical training window has its own
earlier volume and background.

1. **Historical observations.** Thin the previous 12 years of M4+ reports
   to the first valid report per origin cell and UTC month in each of
   two bands, below M4.8 and M4.8+. Smooth actual epicenters to cell
   centers with Gaussian widths of 36 and 100 km and a 300 km cutoff.
   Measure non-pinned support, depth and magnitude composition, contrasts
   between bands and changes in depth reporting with 72- and 18-month
   half-lives. Pinned depths inform reporting rates. They do not supply
   geometric support. The [12 features](../scripts/support-prior.mjs)
   are frozen at the start of each two-year window.
2. **Incoming activity.** Every seven days count occupied weeks in the
   preceding 91 days for each band. Multiple events in the same week
   count once. Weight the most recent week by one and halve the weight
   every five weeks. Only earlier time, location and magnitude are used.
   Daily activity triggers continue to update between geometry changes.
3. **Geometry.** Compare occupied weeks to expected occupancy from the
   background share of each cell. Use the same calculation for the
   historical non-pinned monthly counts. Scale each residual by the
   square root of one plus expectation and clip at ±3. With S equal to
   the weighted non-pinned count at 36 km, multiply by
   sqrt((0.15 + S) / (2 + S)) at both source and destination.
   The [projection](../src/support.ts) uses the derivative of
   depth-weighted mass for both the backward and forward steps. The
   derivative transports historical and recent residuals through the
   actual fitted quadratics. It is a first-order approximation.
4. **Fit.** Makoto Learn fits 20 local and activity coefficients, four
   coefficients for the absolute response of each direction, and 12
   signed responses for displacement, slope and curvature. The unsigned
   terms sum the absolute projected responses before the signed weights
   are applied. The blue geometry displays the signed update. The
   displacement limit is the same as in the previous study. The prior
   support function, time scales and feature definitions are design
   choices. Makoto learns their weights from forecast errors.
5. **Controls.** Updates off removes all 16 new deformation terms with
   identical remaining coefficients. A fixed refit trains the 20 other
   coefficients again. Historical shift only removes both recent
   directions but retains weekly activity statistics. Unsigned only
   drops all 12 signed coefficients while retaining the four absolute
   responses. All these controls still use static geometry summaries.

The [optimizer](../scripts/train-support.mjs) retains every qualifying
event and samples only the daily integral with 384 systematic draws.
The sampling distribution mixes the fixed reference (65%) and proximity
to its selection cutoff (35%). Inverse sampling weights recover exposure.
Makoto solves successive 12-column quadratic subproblems. After each
block, cross-block curvature updates the remaining gradient. Training uses
three passes with the conditional normalizer recomputed in each pass.
Validation and test rank the entire grid, including empty cells.

## Selection before replay

We fit the update on 19,650 qualifying events in 2004–15 and compared
two objectives on 9,857 in 2016–23. The second multiplies target and
exposure weights by 1 + 20 exp(−2 |log(p / cutoff)|) using the fixed
reference probability p. Each model still issues a single probability
map for both metrics.

| 2016–23 | Hits | Mean log | Updates off hits | Fixed refit hits | Historical shift hits |
|---|---:|---:|---:|---:|---:|
| Earlier calibrated forecast | 9,393 | −7.596377 | 9,391 | 9,388 | 9,392 |
| Equal weighting | 9,375 | −7.581644 | 9,373 | 9,376 | 9,375 |
| More weight near cutoff | 9,383 | −7.584736 | 9,378 | 9,381 | 9,380 |

Neither passed the strict two-score comparison. The fallback, mean log
plus five times hit fraction, picked the cutoff-weighted rule. We also
tested a [reporting correction](../scripts/train-shift.mjs) on recent
residuals. For each two-year window, sum each day's probability map times
its qualifying count. Fit 12 reporting, support and interaction terms
to observed versus expected counts with a separate normalizer per window.
We fit this step on 2016–21 and require a gain on **both** measures for
2022–23 before using it. The same years informed the initial choice of
objective. The correction has a separate fixed refit. The main update
is refitted on all 29,507 qualifying events through 2023.

The correction passed. On 2,482 validation events in 2022–23 it
increased hits from 2,369 to 2,381 and mean log from −7.520302 to
−7.518838. The fixed refit also caught 2,381, and the historical
adjustment caught 2,382. We refit this correction on 9,857 events in
2016–23. The final [model](../public/data/support-model.json) includes
the development and final coefficients and the selection scores.

## Reproduction

Use Node 24 at the repository root. The site reads committed maps and
coefficients. The score check recreates the event-level comparison
file, verifies the [lock](../public/data/support-lock.json), and
recomputes both earlier diagnoses and the new replay.

```sh
npm run support:score
node --test tests/support*.test.mjs tests/az-trace.test.mjs tests/rolling-audit.test.mjs
```

To refit, first prepare the historical inputs listed in
[the adaptive field study](novel.md#reproduce). With the pinned
Makoto checkout and Rust toolchain, run `npm run support:fit`.
It rebuilds the earlier studies' training caches and the new samples,
then verifies the published model and lock byte for byte. The
development audit can be verified with
`node scripts/support-audit.mjs --check` after preparing those caches.
