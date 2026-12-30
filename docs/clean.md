# Forecasting first events without reports at 10 km

**The new forecasts beat the earlier models on both scores. The strict
win over every control did not hold.** On the 2,348 qualifying events,
the first new model caught 2,261 and missed 87. Refitting the weights
with geometry fixed caught one more. A separate calibrated model
had the best log score and caught six fewer than the first new model.

These are exploratory replays of 2024–25. The years have been examined
in earlier studies. The [first lock](../public/data/clean-lock.json)
records the target, code, fitted parameters and comparison before
scoring the new rule. The [follow-up lock](../public/data/calibrated-lock.json)
records a calibration tried after inspecting that result. We kept
both results. Confirmation requires new observations.

## What went wrong before

The [original joint model](novel.md) spent more probability on cells
already active that month. Its total log mass on cells still eligible
fell in 23 of 24 months. On 4,175 first events the change cost 0.000810
nats per event. Reports at exactly 10 km accounted for 98.9% of this
net loss and all four net first-event hits gained. Two of those gains
came from the cutoff moving elsewhere.

Among the other 2,348 first events, the old movement gained Fiji and
Mexico, lost Peru and Saipan, and tied at 2,194 hits. It improved log
score within eligible cells by 0.001151 nats per event and lost 0.001166
from assigning less total mass to them. The [paired audit](clean-audit.md)
decomposes both effects and every switch.

## Common test

At UTC midnight each method selects 3,667 of 73,336 equal-area cells,
about 5% of Earth. Every method first removes cells with M4.8+ reports
on **earlier days** of the current UTC month and renormalizes the
remaining probabilities. All cells without earthquakes still compete.
We count hits by rank with ties broken by lower cell index. Mean log is
the mean natural logarithm of the assigned cell probability. Higher
values are better.

Of 6,382 M4.8+ reports we kept the first per cell per UTC month by
origin time and ID. We then removed 1,827 reports at exactly 10 km.
An excluded first report never promotes a later event. No outcome from
the issue day affects that map. Earlier M4.0+ reports, including repeats,
can drive later activity updates. No test depths enter a map. The
observed depths are used only for scoring and display filtering.

This is a forecast conditional on the recorded event meeting those
criteria. The 10 km filter is about a catalog value. Some sequences
span cells or months and remain in the sample. Neither the filter nor
the fit identifies independent mainshocks or physical fault motion.

## Results on identical events

| Method | Hits | Mean log |
|---|---:|---:|
| First · moving 3D | 2,261 | −7.408617 |
| Movement off, same weights | 2,260 | −7.410249 |
| Retrained with fixed shapes | **2,262** | −7.410253 |
| Historical shift only | 2,261 | −7.409071 |
| Reporting adjustment, no new geometry terms | 2,258 | −7.413557 |
| First · calibrated follow-up | 2,255 | **−7.405340** |
| Calibrated, movement off | 2,256 | −7.405909 |
| Calibrated, retrained with fixed shapes | 2,256 | −7.405899 |
| Calibrated, historical shift only | 2,256 | −7.405745 |
| Previous joint training | 2,198 | −7.684363 |
| Previous two stages | 2,198 | −7.684241 |
| Learned response | 2,199 | −7.733617 |
| Directional history, strongest archived map | 2,210 | −7.736658 |
| Incremental depth | 2,201 | −7.804118 |
| Depth statistics | 2,173 | −7.809094 |
| History | 2,173 | −7.887715 |

The [first replay](../public/data/clean-score.json) includes 16 earlier
daily forecasts and controls, six reference maps and a supplement of
67 archived forecast names covering 62 distinct maps. Some labels
overlap. The supplement includes both conditional ranks and unchanged
original rankings. Another 48 historical diagnostics lack the necessary
per-event data. Their aggregate scores cannot recover this intersection.

Relative to the previous joint forecast the new model gained 72 hits
and lost nine. Mean log rose by 0.275746 nats per event. The range from
2,000 paired calendar-month resamples was +0.259009 to +0.290843.
Most of this improvement survives holding the geometry fixed. The
reporting adjustment alone caught 2,258 with the same underlying
activity forecast. It still inherits earlier geometry features.

### What the 3D step contributed

Turning on movement changed 27,650 selected cell-days, gained one hit
and lost none. Mean log improved by 0.001632 nats per event, with a 95%
resampling range of +0.000019 to +0.003360. The hit-rate range was
0 to +0.131 percentage points. Relative to the **retrained** fixed
control, movement lost one hit and improved mean log by 0.001637
(+0.000109 to +0.003253).

Removing just the rolling shape update kept every hit. Its log gain
was 0.000454 (−0.000861 to +0.001920). The comparison gives little
evidence that the day-to-day information used for shape changes helped
beyond the historical adjustment. Month ranges cannot account for
testing several ideas on the same years.

| Sample | Moving hits / events | Fixed refit hits | Moving log | Fixed refit log |
|---|---:|---:|---:|---:|
| 2024 | 1,143 / 1,195 | 1,144 | −7.473008 | −7.474558 |
| 2025 | 1,118 / 1,153 | 1,118 | −7.341880 | −7.343607 |
| Remove all pinned depths | 2,113 / 2,198 | 2,114 | −7.443152 | −7.445415 |
| Include the 10 km first events | 3,480 / 4,175 | 3,473 | −8.409437 | −8.405545 |

The last row is a deliberate check outside the training target.
Including the 10 km reports strongly favored the earlier joint model,
which caught 3,748 at −8.075155. This specialized map should not
replace the general forecast.

### Inspect the two decisive events

Open **Forecast lab → Daily learning → First events without 10 km**.
Use **Compare with** to choose the identical rule with movement disabled
or the fixed refit. The ring on the globe marks a change in hit status.
The [switch table](../public/data/clean-switches.json) also changes the
event cell and its competitors independently.

- **Mexico, 5 May 2025.** M5.8 near Nuevo León, 16.5292° N, 92.5534° W.
  The forecast moved from rank 3,673 to 3,553. Changing the local
  intensity alone or only its competitors would each have sufficed.
  The fixed refit and historical shift had already caught it.
- **Azerbaijan, 19 January 2024.** M4.8 near Qaraçala, 39.8359° N,
  48.8025° E. The fixed refit ranked it 3,633. Using the moving model's
  other weights with movement off already pushed it outside to 3,679.
  The historical shift took it to 3,714 and the rolling shift to 3,776.
  Relearning the other weights explains the cutoff crossing.

![The 5 May 2025 gain in Mexico on the moving 3D map](clean.png)

## How Makoto Learn fitted the update

We used ten two-year windows starting in 2004. Each window has its
own earlier fitted geometry and background map. Training the update
on 2004–15 used 19,650 first events away from 10 km. We compared the
rules on 9,857 events from 2016–23 and refitted the selected rule on
all 29,507. The base is the [joint model](novel.md) with its shape
step disabled, fitted through 2015 for development and through 2023
for the final fit. The 2024 volume has 4,048 patches fitted to
269,389 earlier M4+ reports with non-pinned depths.

The first block of 12 coefficients adjusts the log of the daily base
probability. Eight [reporting features](../scripts/clean-prior.mjs)
use the previous 12 years. In each magnitude band, M4.0 to below M4.8
and M4.8+, estimate the fraction of first reports at depths other than
10 km. Shrink estimates from the individual cell toward the local,
regional and global rates, with 82 km and 260 km Gaussian smoothing.
Use three log ratios and a trend comparing 12- and 72-month half-lives.
The other four features describe depth-weighted support, total fitted
support, log probability and its departure from background.

The [geometry](../src/clean-geometry.ts) integrates each WGS84
quadratic by Gaussian quadrature, using the fitted depth z in km.
A smooth feature gives a node weight

    h(z) = 0.12 + 0.88 / (1 + exp((28 − z) / 8)).

This feature allows a vertical displacement to matter even on a flat
patch. The derivative includes changes to the horizontal kernel, its
normalizer and h itself. A uniform floor of 0.5 / 73,336 stabilizes
the derivative of log weighted mass. This is an approximate local
response. A large movement can cross a kernel or depth cutoff.

Two historical directions project residuals of non-pinned active
month counts through this derivative, one per magnitude band. Each
residual is observed minus expected under the earlier background,
divided by the square root of expected plus two, then clipped to ±3.
Two rolling directions use the earlier [365-day occupancy updates](novel.md#how-the-field-changes)
from epicenters without incoming depths. Every 14 days we project
the four directions through the depth-weighted field. The second block
of 12 coefficients sets separate offset, slope and curvature responses
for each direction. The browser applies the same displacements to the
actual quadratics. Their RMS is bounded by 1.5 times the smallest of
25 km, patch thickness and the two spreads.

The [learner](../scripts/train-clean.mjs) fits the daily conditional
likelihood. It retains every target. For each day with targets, 448
systematic samples from a mixture of the base map and cells near its
cutoff estimate the normalizer with inverse probability weighting.
The fitting code centers each block's covariance within each day,
adds ridge penalties, and uses the pinned Makoto affine search on
paired rows preserving the quadratic moments. The final adjustment
is clipped to ±5 log units. Evaluation uses the full grid.

| 2016–23 validation | Moving hits | Mean log | Off hits | Fixed refit hits |
|---|---:|---:|---:|---:|
| Equal weights | 9,389 | −7.599106 | 9,385 | 9,386 |
| Five-year half-life | 9,381 | −7.602318 | 9,377 | 9,378 |
| Half-life and extra weight near cutoff | 9,383 | −7.603839 | 9,380 | 9,383 |

Among rules improving both scores against the base, movement off and
fixed refit, we maximized mean log plus five times hit fraction. Equal
weights won both individual measures. The [training record](../public/data/clean-model.json)
includes all window scores, coefficients and source digests.

## Follow-up after the first replay

The [calibration](../src/clean-lift.ts) adds 12 products, squares
and positive parts of earlier reporting, depth and activity features.
Makoto fitted the extra coefficients on the earlier conditional
likelihood with up to threefold weight near the starting cutoff.
The original shape rule stays fixed. This asks whether its effects
work better with a nonlinear calibration of the background.

We required both validation scores to beat the first design and the
new controls before replay. This passed with 9,393 hits at −7.596377.
In the [2024–25 replay](../public/data/calibrated-score.json), one
gain and seven losses against the first design cost six hits. Mean
log improved by 0.003276 (−0.000887 to +0.006873). Compared with its
own movement disabled it gained two hits and lost three. Its log
improvement of 0.000568 had a range of −0.001050 to +0.002293.
The [model](../public/data/calibrated-model.json) records the
validation gate and both sets of coefficients.

## Reproduce

Use Node 24 from the project root. The published forecasts and scores
are offline. These checks regenerate the comparison rows and verify
both replay outputs byte for byte.

```sh
npm run clean:score
node --test tests/clean-*.test.mjs
```

For training, first prepare the historical inputs as described in
[the adaptive field study](novel.md#reproduce). With the historical
prefix files, Rust toolchain and pinned Makoto source available, run
`npm run clean:fit`. This builds the earlier daily maps and needs about
9 GB for intermediate files under `.cache/footprint/clean/`.
The ordinary website build uses none of the training caches.
