# Do the actual locations of historical depths matter?

This exploratory replay compares two location problems. The 2024–2025 catalog has already been examined in earlier studies. Freezing the models before this replay prevents fitting to these outcomes here. It cannot make those years an independent confirmation. The study leaves the registered forecasts and their reserved years untouched.

## Results for 2024–2025

**Neither task met the full consistency rule.** Active sequences passed every comparison against matched history and fixed depth. They missed the hit requirement against shuffles. Static maps fell short against all three controls.

Of 2,765 eligible starts, 854 had an assigned follow-up (30.9%). All rows use those same 854 cases, or the same 6,382 epicenters for the static map. The shuffle row uses a separate median for each metric.

| Forecast | Static hits at 5% | Static mean log | Active hits at 5% | Active mean log |
| --- | ---: | ---: | ---: | ---: |
| Real geometry | 5,698 | −8.213218 | 286 | −3.862875 |
| Improved history | 5,703 | −8.212269 | 278 | −3.872960 |
| Fixed 30 km | 5,702 | −8.215042 | 278 | −3.875377 |
| Median of 99 shuffles | 5,698 | −8.213677 | 286 | −3.863244 |
| Local depth summaries and horizontal fabric | 5,699 | −8.213228 | 281 | −3.863954 |
| Horizontal fabric at fixed depth | 5,699 | −8.214811 | 271 | −3.873680 |
| Common history prior | 5,702 | −8.215042 | 274 | −3.879881 |
| Real with spatial terms muted | 5,698 | −8.216354 | 284 | −3.865450 |
| Real with equal expert weights everywhere | 5,700 | −8.209419 | 286 | −3.862764 |

The static fixed-depth correction earned zero weight in all six sectors on earlier validation, so it exactly recovered the common prior. Real static geometry fell back in two sectors. The earlier Robust history and fixed maps scored 5,691 and 5,701 hits. The earlier Network activity and fixed maps scored 5,699 and 5,710. The new static real map also fell short of that stronger fixed benchmark. We did not switch to the ungated model after seeing its log score.

| Task and year | Cases | Real | History | Fixed | Shuffle median | Shuffles beaten on log score |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Static 2024 | 2,678 | 2,424 | 2,433 | 2,427 | 2,424 | 0 of 99 |
| Static 2025 | 3,704 | 3,274 | 3,270 | 3,275 | 3,274 | 99 of 99 |
| Active 2024 | 430 | 149 | 145 | 146 | 150 | 99 of 99 |
| Active 2025 | 424 | 137 | 133 | 132 | 136 | 98 of 99 |

Active coverage rose from 32.55% for history and fixed to 33.49% for real geometry. Paired 95% resampling ranges for that increase were +0.21 to +1.73 percentage points against history and +0.12 to +1.82 against fixed. Mean log gains were +0.01009 and +0.01250, respectively. Their paired ranges were +0.00543 to +0.01439 and +0.00774 to +0.01714. Active geometry still beat both when excluding each sector in turn and excluding exact 10 km follow-ups (131 of 483 hits versus 126 and 123). It beat history at four of five area budgets and fixed at all five. Static coverage was 89.28%, against 89.36% and 89.35%. The paired ranges against both comparators included zero for both static metrics. The direction of the static hit deficits persisted for quiet events, first events per cell-month and after excluding exact 10 km events.

### What the shuffles show

The permutations changed between 226,873 and 227,697 of 269,389 retained depths at the final issue. Their median was 227,316 changes. Since the cell summaries and larger-scale depth pattern survive, the comparison isolates the added value of pairing depths with individual epicenters within those strata. It cannot rule out information in the broader depth distribution.

* **Static** real geometry beat 98 shuffles on pooled log probability and zero on hits. It tied 83 on hits. The pooled log advantage reversed in 2024 and when omitting the 120°E–180° sector.
* **Active** real geometry beat 99 shuffles on pooled log probability and two on hits. It tied the other 97 on hits. It beat the median log score in both years and after every sector omission. At 5% the real model lost one hit to the median in 2024 and gained one in 2025. It won only one of the five pooled area budgets.

The probability score responds to small changes anywhere on the map. A hit changes only when the observation crosses the area cutoff. In a follow-up diagnostic, a shuffled map changed the hit status of an average of 2.02 out of 854 active cases relative to real geometry. Muting only the six arrangement terms lost three active hits and recovered one, leaving a net gain of two for real geometry. The 95% block range for that difference was −0.23 to +0.71 percentage points. This is a within-model comparison. The remaining features and regional weights were estimated alongside the spatial terms.

We also subtracted each event's average log score across the 99 shuffles from its real log score, then applied the same paired block draws. The mean gain was +0.000354 for active sequences (95% range −0.000094 to +0.000813) and +0.000457 for static maps (−0.000123 to +0.001130). These exploratory ranges measure variation across catalog blocks. The shuffle ranks instead vary the depth assignment on a single catalog. The apparent advantage in probability is small and needs independent replication. These comparisons establish no physical cause or event timing.

## Forecasts

* The **static map** assigns probability across 73,336 equal-area cells before 2024. It stays fixed for two years and scores every M4.8+ epicenter, including repeated events. The top 5% selects 3,667 cells.
* The **active sequence** forecast starts at an M4.8+ earthquake with no strictly earlier M4.8+ within 100 km over the previous 30 days. It scores the first available later M4.8+ within 100 km and 30 days, conditional on finding one. A follow-up is assigned once, to the latest eligible unmatched start. An earlier start can still receive a later follow-up. Starts require a complete 30-day horizon inside the two-year window. Year, sector and resampling block refer to the start. The forecast uses its location and magnitude, with historical fields frozen before 2024. Neither its depth nor subsequent observations supply features. The 100 equal-area tiles cover a spherical cap in rings of 4, 12, 20, 28 and 36 tiles. Five tiles make up the primary selection.

For both tasks a hit means the observed location ranks within the chosen area. Ties go to lower cell indices. Mean log probability in natural units rewards allocating probability to the recorded locations across the full map. Higher is better. Compare scores within each task, since the two tasks have different outcomes, candidate areas and denominators. The conditional experiment does not address whether a follow-up occurs or when.

## What changed

1. **Depth regimes.** A cell's observed shares below 70 km, from 70 to below 300 km, and from 300 km down multiply each scale's shape term. Makoto Learn fits distinct coefficients for all six terms. Routing uses historical shares only.
2. **Local distributions.** Each permutation reassigns depths within a fixed geographic cell, decade and magnitude class (M4–4.79 or M4.8+). It preserves the full distribution within each group, including the cell mean, spread and regime shares. A separate summary model uses the latter quantities and horizontal fabric without the within-cell locations of depths.
3. **Overlapping fits.** At occupied centers we fit depth in km as an intercept, two slopes in tangent east and north, and half the radial bend times squared distance. Gaussian widths are 45 and 90 km with support out to twice those distances. Fits require at least eight effective reports. Active tiles and the start are projected into the same local tangent frame, and slopes are translated to the start before scoring displacement.
4. **Sensitivity to uncertain geometry.** Four refits each omit one of four random subsets and perturb retained depths by ±5 km. Coefficient drift, limited sample size and poor spatial spread reduce the weight on geometry. This is a sensitivity assumption. The catalog supplies no such common measurement-error estimate. Reports from 1973 onward with M4+, depths of 0–700 km and no default depth under the atlas rule enter the fits.
5. **Sequence learning.** A magnitude-dependent radial prior is corrected by Makoto using radius, past activity at two scales, magnitude, recency and persistence. Two experts test alignment with the depth gradient and fitted vertical separation. On the static map the experts use slope and signed curvature. Neither outcome depth nor an observed path selects a sheet.
6. **Regional weights.** Every arm learns two corrections to the same history prior. On rolling validation years the utility is log gain plus the change in top-5% coverage. A regional mass adjustment subtracts the expected count imported by moving probability into a sector. For each of six 60° longitude sectors we shrink utility toward global utility with the mean sector sample size. Positive gains get shares proportional to their value, divided by their sum plus 0.0005. The remainder stays with the history prior. If neither correction earns a positive gain the sector falls back fully to history before normalization.
7. **99 retrained controls.** Each treatment receives the same origins and two 16-input affine corrections. Both tasks use the same shuffled history within an origin. Reassignment is fresh at each origin, so the shuffle ranks are descriptive comparisons. They are not independent repetitions of the Earth or an exact exchangeability test across overlapping time windows.

## Chronology and controls

The pre-issue historical files and rolling packets are pinned in the [previous design](../research/robust/design.json). The static prior reuses the previous study's first-stage history coefficients for each issue. The active prior averages five-step Makoto history fits from earlier two-year pairs beginning in 2000. Both learn corrections on ten pairs issued in 2004–2022. Validation at 2016, 2018, 2020 and 2022 uses only earlier pairs for each prediction. The final coefficients average all ten completed pairs. The scoring catalog was absent from the fitting workspace.

Each correction projects a probability residual onto 16 features with the pinned Makoto Learn affine search. Systematic sampling draws 4,000 rows per pair, half by expected mass and half by observed mass. Static correction training gives half weight to events with a prior neighbor in 100 km and 30 days. Validation and scoring use unit weight for every event. The regional blend averages log corrections before normalization.

The matched history arm adds more activity terms and interactions. Fixed assigns 30 km to all eligible reports and otherwise runs the same surface pipeline. We also score a horizontal-only model at fixed depth, the common history prior, equal weights on the two real experts, and the real model with only its six shape coefficients zeroed. The last comparison isolates their direct effect at inference. The old static history and fixed maps from Robust and Network are retained for reference.

The [decision rule](../research/conditional/design.json) requires both metrics to improve against history, fixed and the shuffle median overall, in both years, after dropping each sector, and excluding outcomes reported at exactly 10 km. Static maps must also pass for quiet events alone and the first event per cell per month. Four of five area budgets must win against each comparator. At least 95 of 99 shuffles must lose on each primary metric separately. We report the joint count too. The paired 95% ranges resample 5° by 5° blocks by UTC quarter, including empty blocks, 2,000 times. They describe sensitivity to clustering within these blocks.

## Reproduction

Use Node 24, Python 3 and Rust 1.94+ in a clean checkout with the pinned Makoto source installed by `sh scripts/setup-makoto.sh`. Run `npm run conditional` from the repository root to prepare historical inputs, verify them, rebuild and replay the frozen study. The fit rejects a mismatch with the saved model or maps. With historical inputs already prepared, `npm run conditional:score` checks the manifest and replays the saved forecasts. The active replay reconstructs the earlier geometry and verifies every fingerprint before evaluating any cap probabilities. The website does not load these results.

* [Design and decision rule](../research/conditional/design.json)
* [Forecast and source digests](../research/conditional/results/freeze.json)
* [Training folds, weights and field fingerprints](../research/conditional/results/model.json)
* [All area budgets, years, sensitivity checks, paired ranges and individual shuffle scores](../research/conditional/results/score.json)
* [Additional block comparisons](../research/conditional/results/contrasts.json)

The additional comparisons were computed after scoring in a separate diagnostic copy of the replay. It checked that all original report bytes matched. For each observation, use its original block, compute the real score minus the mean of all 99 shuffled log scores, and separately compute real minus muted on both metrics. Resample and divide by event counts exactly as in `paired` in [report.rs](../research/conditional/src/report.rs). The extra comparisons do not enter the frozen gate or the standard score command.
