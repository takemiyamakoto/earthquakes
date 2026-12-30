# Does 3D geometry help decide which locations to include?

**Neither task passed.** The two forecasts assigned more probability to the recorded locations on average than in [Transport](transport.md). Most of that improvement came from restoring the earlier shared model. On the static map, the selected model used the local depth summaries and gave the fitted 3D arrangement zero weight. On active sequences, the fitted arrangement changed the distance distribution and added one hit over the summary. History still caught two more follow-ups.

This experiment trained Makoto Learn through 2023 and froze the forecasts before the replay. The project has examined 2024–2025 repeatedly, so this comparison is exploratory. It tests location given occurrence. It leaves the public forecast and registered tests unchanged.

## 2024–2025 scores

Higher is better in each column. A hit falls inside the highest-probability 5% of area. The static map covers 6,382 recorded M4.8+ events. Of 2,765 eligible active starts, 854 had a matched follow-up whose location could be scored. Mean natural log probabilities are comparable within a task. The two tasks use different spatial units.

| Forecast | Static hits / 6,382 | Static mean log | Active hits / 854 | Active mean log |
| --- | ---: | ---: | ---: | ---: |
| Real 3D geometry | 5,698 | -8.196628 | 282 | -3.853669 |
| Improved history | 5,696 | -8.212305 | 284 | -3.862637 |
| Fixed 30 km | 5,694 | -8.210964 | 280 | -3.865679 |
| Median of 999 shuffles | 5,698 | -8.196628 | 281 | -3.854148 |
| Depth summary | 5,698 | -8.196628 | 281 | -3.854148 |
| Transfer history | 5,696 | -8.212499 | 284 | -3.862637 |
| Transfer fixed | 5,696 | -8.211187 | 280 | -3.865679 |
| Directional history | 5,698 | -8.212026 | 279 | -3.867916 |
| Directional fixed | 5,694 | -8.213426 | 284 | -3.870985 |
| Conditional history | 5,703 | -8.212269 | 278 | -3.872960 |
| Conditional fixed | 5,702 | -8.215042 | 278 | -3.875377 |

“Real 3D geometry” names the procedure allowed to use the actual arrangement of earlier depths, including its option to leave a correction at zero. The depth summary keeps the local depth distribution shared with the shuffles. Each median is computed separately by metric. The six archived controls after the summary show how the comparison changes with a different baseline. Conditional history, for example, still had five more static hits than the new model.

### What changed from the last two experiments?

The difference between full forecasts equals the change in the shared depth summary plus the change in the geometry correction above that summary. Values below are changes in mean log probability on exactly the same events. Positive values favor the current experiment.

| Task and earlier experiment | Shared summary | Extra geometry effect | Total change | Hit change |
| --- | ---: | ---: | ---: | ---: |
| Static vs Transport | +0.012437 | −0.001985 | +0.010452 | +3 |
| Active vs Transport | +0.006777 | −0.000254 | +0.006522 | −5 |
| Static vs Transfer | +0.002967 | +0.000388 | +0.003355 | +2 |
| Active vs Transfer | 0.000000 | +0.000026 | +0.000026 | 0 |

The previous fall in absolute log probability from [Transfer](transfer.md) to Transport was already present in the **shared forecast**. Transport’s static summary lost 0.009470 and four hits. The stronger geometry correction recovered 0.002373 and three net hits relative to Transfer's correction. Transport’s active summary lost 0.006777 and gained five hits. Transport changed several training choices together. These comparisons locate the regression in the pipeline without identifying a single cause.

The new active history, fixed and summary stages exactly reproduce Transfer's. This recovered the active log score and gave back the five hits. The distance correction kept every hit from the summary and caught one additional follow-up. Against history it gained 15 and lost 17. These small changes in membership matter at a hard cutoff. A log score also rewards probability changes that leave the selected set unchanged.

## Why the static correction was zero

Across 2016–2023 **all 24 nonzero pairs** of regional and within-region steps improved aggregate validation log probability. Twenty-two lost hits at the primary area cutoff. The two that gained hits used a half-strength regional step alone or alongside a quarter-strength local step. They gained one and two hits respectively. The regional step alone improved log probability in two windows, short of the three required. All four local-only steps improved log probability in all four windows but lost 4, 4, 49 and 49 hits.

The following table compares a full step on both components to the earlier summary. It describes an unselected training option. The regional-only column shows why even the two hit-improving pairs were ineligible.

| Earlier window | Outcomes | Full pair total log gain | Full pair hit change | Half regional step alone, total log gain |
| --- | ---: | ---: | ---: | ---: |
| 2016–2017 | 5,726 | −3.377 | +5 | −1.736 |
| 2018–2019 | 6,162 | +7.749 | −1 | +4.217 |
| 2020–2021 | 6,532 | +17.917 | −47 | +6.892 |
| 2022–2023 | 6,245 | −1.251 | −1 | −2.155 |
| Total | 24,665 | +21.038 | −44 | +7.218 |

**One occupied cell accounted for 46 lost hits.** Cell 22,183, centered at 23.624°S, 171.409°E, held 46 events in the 2020–2021 window, 41 in February 2021. With both steps at full strength its probability fell 0.664%. Its rank slipped from 3,659 to 3,688, crossing the 3,667-cell cutoff. All other occupied crossings across the four windows together gained two hits. Fourteen of the 24 nonzero trials dropped this cell. We included this cell in every validation trial. This diagnosis explains the steep change in coverage without justifying an exception for the cell.

A separate training-only rerun logged the [individual windows](../research/partition/diagnostics/windows.csv) and [occupied crossings](../research/partition/diagnostics/crossings.csv) after the model freeze. It reproduced every stored real-model parameter. The diagnostic script matches all 200 window records to the 50 original trial summaries, checks the 225 crossing records against the catalog and reconstructs the 5% hit changes. The model selection used the original totals.

The optional mixture of quiet and clustered sources also stayed at zero. Each positive fraction lowered validation log probability at all three shared stages. For example, the 5% fraction gained nine summary hits but lost 17.54 cumulative log units. The selected static forecast was byte-identical to the summary map. Of 999 shuffled fits, 473 also switched off both static corrections. The other shuffles could change probabilities without moving any occupied cell across the cutoff.

## Why only distance changed on active sequences

Of 25 combinations, nine were eligible, including the unchanged model. The half-strength distance correction with zero direction had the highest coverage score, 0.706. It gained 2.104 cumulative log units in earlier validation, with positive changes in three of four windows, and hit changes of +4, +6, +1, −1 and +3 at the five area budgets. Adding a quarter direction step raised log gain to 2.224 but reduced the 5% gain to zero and coverage to 0.288. Makoto fitted directional effects. The selection rule favored another combination.

The selected correction gained **0.000479 mean log probability** over the active summary, all from distance. It gained 0.001175 in 2024 and lost 0.000227 in 2025. The block resampling range for the pooled difference was −0.000396 to +0.001330. The bearing distribution conditional on distance stayed unchanged. Sixty-nine shuffled active models switched off both components.

## Consistency across controls

Real, History, Fixed and Median show hits. The last four count individual shuffles. “On both” counts a strict win in both hits and mean log probability against the same assignment. The decision requires at least 950 wins on each metric separately, together with the comparisons described below.

| Task | Outcomes | Real | History | Fixed | Median | Beaten on hits | On log | On both | Hit ties |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Static 2024 | 2,678 | 2,431 | 2,430 | 2,429 | 2,431 | 1 | 275 | 1 | 944 |
| Static 2025 | 3,704 | 3,267 | 3,266 | 3,265 | 3,267 | 59 | 297 | 44 | 917 |
| Static pooled | 6,382 | 5,698 | 5,696 | 5,694 | 5,698 | 48 | 294 | 33 | 897 |
| Active 2024 | 430 | 141 | 145 | 145 | 140 | 601 | 996 | 601 | 303 |
| Active 2025 | 424 | 141 | 139 | 135 | 141 | 160 | 153 | 31 | 550 |
| Active pooled | 854 | 282 | 284 | 280 | 281 | 517 | 974 | 512 | 274 |

On static hits, 54 shuffles beat real depth and 897 tied. On static log probability, 232 beat it and 473 tied. On active hits, 208 beat it and 274 tied. **Only active log probability cleared 950 pooled wins**, and the number of wins fell from 996 in 2024 to 153 in 2025.

Real geometry beat the same shuffle on both measures and both tasks in 19 of 999 cases pooled, one case in 2024 and two cases in 2025. No shuffle lost to it across all three comparisons. The change from 245 pooled joint wins in Transport also reflects a change in the shuffle procedure. The two experiments use the same seeds with different assignments.

- **Static maps.** Excluding locations reported at exactly 10 km depth, the model scored 3,222 hits out of 3,406, against 3,227 for history and 3,225 for fixed depth. Its mean log probability also fell behind both. Among 2,873 quiet events, it tied fixed depth at 2,432 hits and trailed history by three. Using only the first event per cell per month, it scored 3,663 of 4,175, two above history and four above fixed. It tied the median shuffle on every one of these checks.
- **Active sequences.** In 2024 history and fixed depth each caught four more follow-ups than real geometry. In 2025 the model beat both on hits and log probability, tied the shuffle median on hits and lost to it on log probability. When follow-ups reported at exactly 10 km were excluded, the model caught 129 of 483, ahead of history at 126 and fixed depth at 125. It tied the median shuffle on hits.
- **Geography.** Omitting the 0°–60°E sector blocked strict static wins over history and fixed depth. Omitting 120°E–180° blocked strict active wins over all three controls. These checks were part of the design. All six sectors remain in the pooled results.

### Hit changes across area budgets

| Real minus control | 2% | 4% | 5% | 6% | 10% |
| --- | ---: | ---: | ---: | ---: | ---: |
| Static vs history | +18 | +8 | +2 | +0 | -7 |
| Static vs fixed | +4 | +3 | +4 | -1 | +0 |
| Static vs median shuffle | +0 | +0 | +0 | +0 | +0 |
| Active vs history | +0 | +2 | -2 | -4 | -3 |
| Active vs fixed | +2 | +4 | +2 | +0 | +3 |
| Active vs median shuffle | +1 | +0 | +1 | -2 | +0 |

### Paired differences and 95% block resampling ranges

Resample 5° × 5° squares by UTC quarter 2,000 times, including empty blocks. Hit differences are in percentage points. Every hit-rate interval includes zero. The resampling comparison averages scores across shuffles for each outcome. It can show a small positive difference when the median whole model ties the real one, as on the static map.

| Real minus control | Hit-rate difference, pp | Mean log difference |
| --- | ---: | ---: |
| Static vs history | +0.031 [-0.149, +0.222] | +0.015677 [+0.005451, +0.027189] |
| Static vs fixed | +0.063 [-0.110, +0.247] | +0.014336 [+0.005266, +0.024918] |
| Static vs mean shuffle | -0.001 [-0.004, +0.002] | +0.000031 [+0.000005, +0.000056] |
| Active vs history | -0.234 [-1.537, +0.993] | +0.008967 [-0.000250, +0.017875] |
| Active vs fixed | +0.234 [-0.832, +1.314] | +0.012010 [+0.004721, +0.019272] |
| Active vs mean shuffle | +0.038 [-0.132, +0.249] | +0.000497 [-0.000376, +0.001345] |

### Sensitivity to clusters and reported depths

The weight column counts the units when each occupied region-month or connected sequence block gets one vote. Other rows count events. The last two columns count shuffles beaten on the corresponding weighted measure. Regions with fewer than eight historical reports are omitted only from the high and low default-depth comparisons.

| Subset | Events | Weight | Real | History | Fixed | Median | Beaten on hits | On log |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Static equal region-months | 6382 | 2542 | 83.19% | 83.17% | 83.11% | 83.19% | 52 | 238 |
| Static high default share | 2746 | 2746 | 83.47% | 83.36% | 83.32% | 83.47% | 10 | 240 |
| Static low default share | 3599 | 3599 | 94.64% | 94.67% | 94.64% | 94.64% | 50 | 330 |
| Active equal blocks | 854 | 720 | 33.41% | 34.10% | 33.41% | 33.34% | 632 | 956 |
| Active isolated starts | 624 | 624 | 33.33% | 34.62% | 33.65% | 33.17% | 565 | 906 |
| Active high default share | 369 | 369 | 38.75% | 37.94% | 38.21% | 38.75% | 13 | 937 |
| Active low default share | 483 | 483 | 28.78% | 29.81% | 28.78% | 28.57% | 521 | 967 |

Equalizing the 720 sequence blocks left the hit rate below history. Among 624 isolated matches the active model also fell below fixed depth. The active log advantage over the median shuffle narrowed from 0.000479 pooled to 0.000241 in isolated matches. Local historical prevalence of default depths and dropping outcomes at exactly 10 km are different checks.

## What Makoto learned

The pre-issue fit used 269,389 eligible depth reports and supported oriented fits at 8,753 grid cells. Across 6,867 withheld report comparisons in 800 earlier patches, the mean absolute depth reconstruction error was 30.95 km with real assignments and 34.33 km for the median shuffle. Patches may overlap. This is a training diagnostic. Better depth reconstruction does not establish that later epicenters concentrate in the cells the model promotes.

The table gives the final multipliers and the difference between the selected model and the same forecast with one expert switched off, without refitting. A positive value means the expert helped on that measure. The effects need not add. For maps, parent and local mean region and within-region location. For sequences, they mean distance and direction conditional on distance.

| Task and expert | Parent multiplier | Local multiplier | Hit change | Mean log change |
| --- | ---: | ---: | ---: | ---: |
| Static curvature | 0.0000 | 0.0000 | 0 | +0.0000000 |
| Static connectivity | 0.0000 | 0.0000 | 0 | +0.0000000 |
| Static scales | 0.0000 | 0.0000 | 0 | +0.0000000 |
| Static uncertainty | 0.0000 | 0.0000 | 0 | +0.0000000 |
| Static displacement | 0.0000 | 0.0000 | 0 | +0.0000000 |
| Static reliability | 0.0000 | 0.0000 | 0 | +0.0000000 |
| Static contrast | 0.0000 | 0.0000 | 0 | +0.0000000 |
| Active curvature | 0.0085 | 0.0000 | 0 | +0.0000166 |
| Active connectivity | 0.0221 | 0.0000 | 0 | +0.0000513 |
| Active scales | 0.0000 | 0.0000 | 0 | +0.0000000 |
| Active uncertainty | 0.0000 | 0.0000 | 0 | +0.0000000 |
| Active displacement | 0.3422 | 0.0000 | 1 | +0.0003116 |
| Active reliability | 0.0036 | 0.0000 | 0 | +0.0000002 |
| Active contrast | 0.1235 | 0.0000 | 0 | +0.0000874 |

The displacement term accounts for the one additional active hit. Removing the matched contrast also lowers the log score slightly. Zero static changes follow directly from the choice to keep both static components at zero.

### What to test next

1. **Measure sensitivity to clusters before choosing a step.** For each earlier validation window, tabulate hit changes by cell-month and by connected group, then leave each group out in turn. Compare raw hits to a bounded contribution per group as a calibration signal. Keep the original unweighted 5% endpoint for evaluation. A model that wins only after excluding a particular group has failed the stability check.
2. **Train specifically on uncertainty near the cutoff.** The shared baselines already use ranking pairs. Add a separate objective for the geometry increment that compares similarly ranked cells just inside and outside the earlier summary cutoff. Fit on earlier years and validate the assembled global map, retaining a log-score safeguard. Check how many independent crossings support the decision before increasing the weight.
3. **Separate the distance question from the direction question.** Hold the distance forecast fixed across real and shuffled depth assignments. Train the conditional bearing distribution on earlier matched sequences and measure its incremental log probability and actual tile changes. Compare it to a horizontal-history bearing model with the same capacity. The present distance-only gain gives little evidence about direction.
4. **Keep one comparison stable.** Change one component at a time against fixed shared forecasts and the same persistent shuffle assignments. Use additional rolling pre-2024 issues to evaluate selection stability. Keep all inspected years exploratory and reserve genuinely unexamined data for a separate confirmation protocol.

## What was fixed before the replay

The [design](../research/partition/design.json) retains the [Transport](transport.md) endpoints and decision. The input catalog for training ended in 2023. The ten two-year training windows from 2004–2023 contain 65,251 M4.8+ epicenters and 8,416 first available follow-ups from 27,742 eligible starts. The last four windows, beginning in 2016, 2018, 2020 and 2022, supplied calibration. Each forecast used earlier observations and coefficients before the next update. The last issue had zero target rows and no active starts. The score replay supplies known active starts only after freezing.

A **static map** gives one fixed probability distribution over 73,336 equal-area cells for the entire pair of years. All cells count in normalization, including empty ones. A primary hit is one of the 3,667 highest-probability cells.

An **active start** is an M4.8+ event with no M4.8+ neighbor within 100 km in the preceding 30 days. Require a complete 30-day horizon. Match each available M4.8+ follow-up within 100 km and 30 days to the latest eligible unmatched start, at most once each. Score the location only if a match exists. Take five of 100 equal-area tiles. The known start supplies the epicenter and magnitude. The forecast uses neither event's reported depth nor the subsequent elapsed time. Each start determines the year and resampling block, even for a follow-up the next year.

For each task require **strictly more hits and higher mean natural log probability** than history, fixed depth and the shuffle median pooled, in each year, omitting each of six longitude sectors in turn, and excluding outcomes at exactly 10 km. Static maps must also win on quiet events and first events per cell per UTC month. Require more hits at four of the five pooled area budgets against each comparator. Each metric must separately beat at least 950 of the 999 shuffles. Ties count against the real model. We also count wins on both measures against the same competitor and a literal sweep. Both tasks must pass. The summary stage, archived controls, alternative projections, expert removals and extra sensitivity checks cannot replace a failed primary comparison.

### Twelve changes from Transport

1. **Restore the earlier baselines.** Use [Transfer](transfer.md) for all three shared stages with smaller-event initialization only on active sequences. Its active sample contains 1,251 screened pairs below M4.8. The stored static smaller-event counts document what was available to the sampler. None initialize the static model. The fixed-depth control uses the original support mask and sets eligible historical depths to 30 km. The summary stage adds local depth distributions without assigning those depths to specific locations within a cell. Each real or shuffled correction starts from the same summary.
2. **Separate the probability components.** Each task has two [Makoto models](../research/partition/src/ensemble.rs). One tilts the probability of a group using the prior-weighted mean of its candidate features. The other renormalizes within each group. Multiply the two probability ratios by the shared distribution. Every representation receives its own slope fit for each component.
3. **Keep cutoff training on the shared stages.** Restore the [hierarchical baseline](../research/transfer/src/hierarchy.rs) with 1,536 ordinary pairs and up to 512 extra ranking comparisons per fit. Fit the geometry corrections separately with normalized likelihood. For each window and geographic half, take a regularized Fisher scoring step using the exact multinomial gradient. Estimate covariance from 1,024 stratified prior draws. Use a 0.025 RMS floor, standardized limit of eight, ridge 0.5 and a Cholesky factor encoded in 64 mirrored rows for Makoto's affine search. Limit expert logit changes to ±0.7.
4. **Validate complete distributions.** Predict each of two alternating sets of 60° sectors with earlier correction slopes trained on the other set. Keep all candidates of an active start together. Reassemble the entire map before ranking with a single global area quota. Static geometry validation ranks use the exported 32-bit map precision. The optional shared source mixture is selected with double-precision ranks. The geographic split tests the incremental slopes. Earlier pretraining, the shared priors and displacement law use both halves of the globe. The contrast features themselves use earlier cross-fitted slopes.
5. **Protect regional probability.** On the map, a 5° square keeps its baseline mass unless a regional correction has positive log gain in at least three of the four validation windows and passes the other safeguards. A local correction can redistribute probability inside a square independently.
6. **Separate distance and direction.** On active sequences, the parent mass selects one of five distance rings. The local term changes the bearing distribution within each ring. Either correction can be zero without discarding the other.
7. **Model quiet and clustered occurrence separately.** Estimate quiet intensity from historical quiet starts with full horizons. Estimate a separate cluster distribution by weighting successors with expected productivity and regional rates relative to the global rate. Borrow 64 starts at the pooled rate and bound the rate multiplier to 0.5–2. Combine these intensities using historical counts and one diffuse pseudo-count. [Validate](../research/partition/src/balance.rs) common static mixture fractions of 0%, 1%, 2.5%, 5% and 10%. Use only completed validation windows and accept a fraction only if all three shared stages retain both log score and primary hits. Maximize depth-summary log gain among eligible fractions. This is additional to Transfer's shared radial prior.
8. **Integrate more possible starts.** Expand the [static deposition](../research/partition/src/displacement.rs) from 1,280 to 6,144 historical quiet starts. Sample systematic temporal midpoints within 30 longitude and magnitude strata. Give each occupied stratum one start and allocate the rest proportionally to remaining counts. Weight each source by population divided by sample count. Split the 100 tiles in both spherical area and angle, integrate each of the 400 subtiles by the radial cumulative distribution and angular harmonics, and route it by its midpoint before aggregation. This is a numerical approximation at cell boundaries.
9. **Learn conditional directional reliability.** Retain the [oriented fits](../research/partition/src/quadrics.rs), depth reconstruction, radial branches and displacement estimates from Transport. Add interactions between directional terms and support, reconstruction skill, branch ambiguity, split-sample stability, depth mix, magnitude, background activity and rapid-arrival propensity. Those quantities are derived from pre-issue reports and the known start. Fitted surfaces and association weights are model estimates. They do not establish fault identity, causation, hazard or future event times.
10. **Allow zero correction.** For each component estimate a nonnegative combination of seven experts using validation gradients and cross-information. Increase regularization for excess geographic or temporal variation. Evaluate 25 pairs of steps drawn from 0, ¼, ½, ¾ and 1. Each nonzero component must improve log probability on its own, avoid losing weighted log probability and improve in at least two windows, or three for static regional mass. The pair must meet the two-window log rule, avoid a net loss of 5% hits and have nonnegative bounded coverage. For coverage, divide each hit change by the larger of one and 0.1 times the square root of the window's count, apply tanh, average across areas and sum across windows. Choose the highest coverage, then the highest log gain and finally the first pair in row-major order. Leaving both components zero is always eligible.
11. **Train against matched shuffles.** Use 12 reference assignments (700001–700012) for centering. Reserve four other assignments (710001–710004) for [paired contrasts](../research/partition/src/contrast.rs). In each earlier window and geographic half compare 256 systematic outcome draws with prior draws from the same map half or active cap. Subtract the feature difference at the same two locations under one of the four alternative assignments. Fit Makoto on mirrored signs of these differences. Only earlier coefficients feed the next issue. Apply this procedure symmetrically to the real model and all 999 independently fitted competitors. The contrast model supplies features to both probability components.
12. **Check stability.** Within each cell, decade and magnitude class split at M4.8, use [chronological Fisher–Yates insertion](../research/partition/src/geometry.rs) seeded by assignment and stratum. An arriving report can displace at most one existing assignment. Closed strata stay fixed. The 999 test seeds are 800001–800999. For static geometry training and the extra validation log check, average ordinary counts with equal total weight per occupied 5° square-month rescaled to the original count. Keep the main evaluation unweighted. The [secondary checks](../research/partition/src/sensitivity.rs) use equal-weight square-months, connected blocks of overlapping matched starts, isolated matches and local historical default-depth prevalence. Blocks join starts up to 30 days and 200 km apart transitively. Isolation is relative to other scored matches. The default-depth split requires eight or more 1973–2023 M4+ depth reports in the 5° square of the recorded epicenter or active start. High means at least half matched the project’s default-depth rule.

### Interpretation and reproduction

Locations in 2024–2025 have been inspected repeatedly. These results are exploratory even with the forecast freeze. Changes in the shared baseline, shuffle procedure and scoring of candidate corrections make absolute scores essential for comparisons across studies. A shuffle rank compares assignments under this particular procedure. The closest control for isolating actual depth arrangement is a model with equal capacity and shuffled depths. The fixed-depth and history controls have fewer fitted stages.

Use Node 24, Python 3, Rust 1.94 or later and the project pin installed by `sh scripts/setup-makoto.sh` in a clean checkout.

- `npm run partition` prepares and verifies the historical inputs, fits every assignment, compares model and map bytes against the freeze and then scores. The [research workspace](../research/partition) runs separately from the website.
- `npm run partition:score` verifies the [freeze manifest](../research/partition/results/freeze.json), [model](../research/partition/results/model.json), inputs and source hashes. It checks all 1,003 geometry fingerprints and map hashes, including while active starts are present, before writing the [score report](../research/partition/results/score.json).
- `cargo test --release --locked --manifest-path research/partition/Cargo.toml` checks fitting, temporal boundaries, controls, subsurface geometry and scoring. `node --test tests/partition.test.mjs` independently checks the calibration choices, control replays, static maps, shuffle ranks and consistency verdict.
- `node scripts/partition-diagnostics.mjs` compares the absolute scores with both earlier models, counts joint wins against the same shuffles, locates occupied cells that crossed the 5% cutoff and checks the earlier calibration records against the original trials and catalog.

The training workspace used the verified earlier archives and contained no evaluation catalog. Replaying the frozen forecasts with 24 and 17 worker threads produced byte-identical scores. In a separate historical shuffle check from the 2022 issue to the 2024 issue, 97.38% of the 251,442 older reports kept the same donor on average over 999 assignments. The previous procedure retained 14.23%. There were 17,947 new eligible reports. This checks persistence of the assignment, independently of how the two location forecasts scored.
