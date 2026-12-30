# When should Makoto trust the 3D fit?

**Makoto learned different weights for activity, depth statistics and fitted
geometry around the world. It did not beat every baseline.** The mixture
caught 5,655 of 6,382 earthquakes in 2024–25. Removing the geometry map and
relearning the weights gave six more hits and a marginally higher log score.
Neither difference clearly separates the two models.

The [Frontier follow-up](frontier.md) separates recurrence from repeats.
Open `#backtest?compare=mix&weight=on` on the globe. Gold marks cells where
Density 3D got the largest weight, purple shows Activity and blue shows
Depth stats. The layer covers the union of the four maps' top 5% regions,
including the mixture. The three maps led in 1,427, 810 and 1,597 cells
respectively. Select a dot to compare weights with each map's share of that
cell's probability. A high weight alone says little about absolute probability
or which map actually performed best. Open `#backtest?compare=mix&cut=tonga`
to inspect the fitted volume used by Density 3D.

![Largest model weights and the replay events on a single globe](mixture.png)

## What went wrong near Amorgós?

Open `#backtest/us7000patf?compare=mix-fixed` for the M4.8 at 36.6529° N,
25.6674° E on 2 February 2025. Its cell, 58,440, illustrates two different
errors. We chose the example after seeing the earlier replay.

1. **The depth maps discounted the cell.** From 1973 through 2023 it had
   55 M4+ events in 49 months across 31 years. Just two reached M4.8.
   Of 38 usable depths, 18 exceeded 70 km. The range was 0.1–176.1 km.
   The fitted concentrations were thicker than in the 30 km control.
   Comparing the two Density fits, the log thickness term cost 0.200 nats
   here, 0.183 from the difference in inputs and 0.017 from the coefficients.
   Other terms offset some of that, leaving a net cost of 0.140 nats.
   Density 3D ranked the cell 3,894th and depth statistics alone 3,888th.
   Activity ranked it 3,609th, inside the 3,667-cell cutoff.
2. **The mixture gave Activity only 26.0%.** The local share of M4.8+
   earthquakes was low relative to the surrounding region. That feature
   raised the log weight ratio to Activity by 0.157 for Density 3D and
   0.194 for Depth stats. Thickness and depth spread also increased the 3D
   weight. The resulting 38.1% for 3D and 35.9% for depth statistics pulled
   the cell below the cutoff, to rank 3,839. Dropping geometry still left
   it outside at 3,787. The matched 30 km mixture ranked it 3,665th.

One ranking decision produced 27 misses. Of those events, 26 occurred
within 16 days in February, spanning only 30.4 km, and one occurred in May.
The two-year map could not react to the first earthquake in the sequence.
Of the 27, 23 had reported depths of exactly 10 km. No replay depths entered
the forecasts. The [cell analysis](../public/data/amorgos.json) and
[weight contributions](../public/data/mixture-evidence.json) explain the
model's behavior. They cannot establish what caused the earthquakes.

## Training before 2024

The [historical inputs](footprint.md#inputs-and-time-separation) include
505,197 USGS M4+ events from 1900–2023 and 2,546 earlier NOAA reports.
The extra activity features use records since 1973. [Direct 3D](direct.md)
learned to reshape 4,048 curved components using forecast errors and 269,389
eligible depths in the final fit. External geological models never enter.

For each two-year window starting in 2004, [refit](../research/footprint/src/bin/mixture/rolling.rs)
the three [Density study](density.md) maps on completed pairs starting in
2002. Activity uses recurrence, time and magnitude information. Depth stats
adds local depth summaries. Density 3D also uses the fitted volume. We
retained the earlier studies' training schedules. Those studies used some
of the same validation years to select settings.

Following the [mixture of experts](https://doi.org/10.1162/neco.1991.3.1.79)
approach, Makoto fits three linear scores from 16 [inputs](../research/footprint/src/bin/mixture/context.rs).
These include recurrence, local and regional magnitude mix, depth coverage
and spread, geometry, disagreement among the maps and earlier forecast errors.
There are no region-specific exceptions. For a completed window with N events,
the local advantage of probability q over r at a cell with y events is
`y log(q/r) − N(q − r)`. This charges for excess probability in empty cells.
Pool the record with a 110 km Gaussian out to 330 km plus one extra copy of
the cell itself. Divide by the square root of the expected Activity count
plus 16 to damp noise in sparse areas.

A softmax turns the scores into weights w. For each cell, sum the weighted
probabilities `m = Σ wⱼ qⱼ`, then normalize m across Earth. The [training
code](../research/footprint/src/bin/mixture/gate.rs) differentiates the
forecast through that sum. The derivative of log m with respect to score j
is `wⱼ(qⱼ/m − 1)`. Makoto's affine search fits each gradient using 4,000
weighted draws per window with ridge regularization. Average updates across
windows. Training combines the log score on all events with a smooth top-5%
hit count. The moving logistic threshold preserves selected area. Only that
second term caps each cell at three events. Reported hits use the exact
ranking and count every event.

Fit on 40,586 events in 2004–15. Use 24,665 events in 2016–23 to choose
one shared stopping point from 1, 4, 10 and 20 updates. [Selection](../research/footprint/src/bin/mixture/study.rs)
averaged log gain plus twice the change in hit fraction versus Activity
across the measured, fixed and geometry-free mixtures. Give equal weight to
the pooled result and the weakest score after omitting one validation pair.
One update won. The mixture caught 22,063 events, 80 more than the fixed
mixture and one fewer than the geometry-free mixture. Their respective log
gains were +0.00431 and +0.00231 nats/event.

Refit on all 65,251 targets through 2023 with a blank 2024–25 target field.
Freeze the code, maps, weights and scorer before replay. The interval had
already been examined in earlier research, so this is an **exploratory
replay**. It cannot confirm a new design on unseen data.

## Worldwide replay

One map covers both years. A hit places an M4.8+ epicenter in the top
3,667 of 73,336 equal-area cells. The [log score](https://doi.org/10.1198/016214506000001437)
averages the natural log probability of each observed cell conditional on
an event somewhere on Earth. Higher is better. This study estimates where
events concentrate. It gives no event times or hazard estimates.

| Forecast | Hits | Mean log score | Mixture minus forecast, hits | Difference in nats/event |
| --- | ---: | ---: | ---: | ---: |
| **Local mixture** | **5,655** | **−8.201149** | 0 | 0 |
| Original history | 5,585 | −8.299185 | +70 | +0.098036 |
| Activity | 5,684 | −8.214368 | −29 | +0.013219 |
| Depth stats | 5,653 | **−8.198082** | +2 | −0.003067 |
| Density 3D | 5,652 | −8.203969 | +3 | +0.002820 |
| Density 30 km | 5,681 | −8.206470 | −26 | +0.005321 |
| Mixture 30 km | 5,681 | −8.208603 | −26 | +0.007454 |
| Mixture without geometry | 5,661 | −8.201010 | −6 | −0.000139 |
| Equal weights | 5,655 | −8.201700 | 0 | +0.000551 |
| One set of learned weights worldwide | 5,655 | −8.201530 | 0 | +0.000381 |
| [Incremental depth](network.md) | **5,713** | −8.208841 | −58 | +0.007692 |

The matched control sets all eligible depths to 30 km in both depth maps
and refits the weights. The two-map control removes all geometry inputs,
including earlier geometry performance. The mixture beat 10 of 25 regular
comparisons on both point estimates and none of nine shuffled-depth controls.
The [full scores](../public/data/mixture-score.json) include every comparison.

Paired 95% intervals use 2,000 resamples of 5° × 5° blocks by UTC quarter.
Against the matched control, the hit rate changed by −0.407 percentage
points [−1.406, +0.114] and log score by +0.007454 [+0.000246, +0.015476].
Against the two-map control the intervals were [−0.257, +0.033] points and
[−0.002418, +0.002728] nats/event. They omit repeated model selection.

| Sample | Events | Mixture hits | Matched 30 km hits | Log gain |
| --- | ---: | ---: | ---: | ---: |
| 2024 | 2,678 | 2,411 | 2,413 | +0.003215 |
| 2025 | 3,704 | 3,244 | 3,268 | +0.010519 |
| First per cell per UTC month | 4,175 | 3,649 | 3,651 | −0.000521 |
| No prior replay event within 100 km and 30 days | 2,873 | 2,419 | 2,422 | −0.002358 |
| One per occupied cell | 2,158 | 1,707 | 1,709 | −0.006060 |
| Exclude exact 10 km reports | 3,406 | 3,205 | 3,218 | +0.009996 |
| Exclude the Amorgós cell | 6,355 | 5,655 | 5,654 | +0.007851 |

Reducing the influence of repeats reverses the log gain over fixed depth.
The Amorgós exclusion is descriptive only. The full comparison retains the
cell, all repeats and all reported depths. The live forecast is unchanged.

## Reproduce

Run `npm run mixture:score` with Node 24 to check the [lock](../public/data/mixture-lock.json)
and score the bundled maps. For a full rebuild in a clean checkout, follow
the [Density setup](density.md), including the pinned Makoto dependency,
then run `npm run mixture`. The rolling fit checks the published Density maps
before fitting weights. The [evidence script](../scripts/mixture-evidence.mjs)
reconstructs every cell's weights from the earlier forecasts and compares
them with the frozen values before writing the explanation.
