# Can oriented 3D geometry improve both location forecasts?

**Neither task passed the consistency rule.** On the 2024–2025 replay, real geometry beat all 999 depth shuffles on static log probability. Its static hit count tied the median shuffle. Active sequences came closer to passing, with strict wins over 946 shuffles on hits and 985 on log probability. The threshold was 950 on each metric, alongside the year, geography, area and sensitivity checks.

This is exploratory research on previously inspected years. It measures where events landed, conditional on their occurrence. It leaves the public forecast and registered tests unchanged.

## 2024–2025 scores

At the primary 5% area cutoff, the static forecast covered 5,695 of 6,382 epicenters. The active forecast covered 287 of 854 matched follow-ups. Those matches came from 2,765 eligible starts. The remaining starts do not contribute a location score. Higher mean log probability is better.

| Forecast | Static hits / 6,382 | Static mean log | Active hits / 854 | Active mean log |
| --- | ---: | ---: | ---: | ---: |
| Real 3D geometry | 5,695 | -8.207079 | 287 | -3.860192 |
| Improved history | 5,694 | -8.218038 | 277 | -3.873708 |
| Fixed 30 km | 5,695 | -8.217614 | 278 | -3.874047 |
| Median of 999 shuffles | 5,695 | -8.209064 | 285 | -3.860930 |
| Depth summary | 5,695 | -8.209064 | 286 | -3.860925 |
| Transfer history | 5,696 | -8.212499 | 284 | -3.862637 |
| Transfer fixed | 5,696 | -8.211187 | 280 | -3.865679 |
| Directional history | 5,698 | -8.212026 | 279 | -3.867916 |
| Directional fixed | 5,694 | -8.213426 | 284 | -3.870985 |
| Conditional history | 5,703 | -8.212269 | 278 | -3.872960 |
| Conditional fixed | 5,702 | -8.215042 | 278 | -3.875377 |

The active forecast gained ten hits over current history and nine over fixed depth. **Only one net hit came from the arrangement of depths beyond their local summary.** The fixed-to-summary step already raised hits from 278 to 286. The geometry correction then added two and lost one. Most of the gain in mean log probability over fixed depth also came before the final geometry correction.

The new history and fixed controls were weaker than some earlier versions. Real geometry trailed Conditional history by eight static hits and beat Transfer history by three active hits. Relative to [Transfer's real geometry](transfer.md), the new forecast lost one static hit and gained five active hits. Its absolute mean log probability worsened on both tasks, from −8.199982 on the map and −3.853696 on sequences. Better shuffle ranks alone would have missed that regression.

### Wins against the same shuffles

Real, History, Fixed and Median give hit counts. The remaining columns count individual shuffles. The median is computed separately for each measure.

| Task | Outcomes | Real | History | Fixed | Median | Beaten on hits | On log | On both | Hit ties |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Static 2024 | 2,678 | 2,430 | 2,428 | 2,428 | 2,429 | 854 | 876 | 760 | 132 |
| Static 2025 | 3,704 | 3,265 | 3,266 | 3,267 | 3,266 | 5 | 999 | 5 | 44 |
| Static pooled | 6,382 | 5,695 | 5,694 | 5,695 | 5,695 | 264 | 999 | 264 | 551 |
| Active 2024 | 430 | 144 | 143 | 144 | 143 | 504 | 991 | 498 | 452 |
| Active 2025 | 424 | 143 | 134 | 134 | 142 | 918 | 855 | 792 | 81 |
| Active pooled | 854 | 287 | 277 | 278 | 285 | 946 | 985 | 932 | 48 |

Pooled over the two years, **245 of 999** assignments lost to real geometry on both measures in both tasks. This compares with four in Transfer. Only **two** lost on all four measures in each individual year. For static hits, 184 shuffles won and 551 tied the real model. For active hits, five shuffles won and 48 tied.

### What prevented a consistent win?

- **Static maps.** The 2024 result was ahead of all three comparators on hits. In 2025 real geometry lost one hit to history and the median shuffle and two to fixed depth. The real model improved mean log probability relative to all three in both years. With exact-10-km outcomes excluded, it scored 3,224 of 3,406 against 3,230 for both history and fixed depth and fell behind both on mean log probability. Among 2,873 quiet events it tied history and the median at 2,437 hits. Among 4,175 first events per cell-month it tied them at 3,661.
- **Active sequences.** The model beat all three on mean log probability in each year. It tied fixed depth at 144 hits in 2024. Excluding the 120°E–180° sector by starting cell left a tie with the median shuffle at 159. The pooled hit advantage held at three of five budgets against history and the median shuffle. Four were required. Excluding exact-10-km follow-ups, real geometry scored 136 of 483, ahead of history (121), fixed depth (125) and the median shuffle (134).

### Change in hits across area budgets

| Real minus control | 2% | 4% | 5% | 6% | 10% |
| --- | ---: | ---: | ---: | ---: | ---: |
| Static vs history | +21 | +4 | +1 | +2 | +2 |
| Static vs fixed | +15 | +2 | +0 | +1 | +2 |
| Static vs median shuffle | +2 | +0 | +0 | +0 | -1 |
| Active vs history | +1 | +4 | +10 | +0 | -2 |
| Active vs fixed | +2 | +5 | +9 | +1 | +5 |
| Active vs median shuffle | +2 | +0 | +2 | +0 | +2 |

### Paired differences and 95% block resampling ranges

Hit-rate differences are percentage points. The reference for these ranges is the mean across shuffles. Both hit-rate ranges against the mean shuffle include zero. The corresponding log-score ranges are positive. Against the unshuffled depth summary alone, the active log difference is +0.000733 with a range of −0.000010 to +0.001493.

| Real minus control | Hit-rate difference, pp | Mean log difference |
| --- | ---: | ---: |
| Static vs history | +0.016 [-0.106, +0.149] | +0.010959 [+0.005225, +0.016677] |
| Static vs fixed | +0.000 [-0.115, +0.126] | +0.010534 [+0.004132, +0.017217] |
| Static vs mean shuffle | +0.002 [-0.057, +0.059] | +0.002014 [+0.000351, +0.003849] |
| Active vs history | +1.171 [+0.000, +2.494] | +0.013516 [+0.005457, +0.021412] |
| Active vs fixed | +1.054 [+0.120, +1.991] | +0.013855 [+0.006825, +0.020098] |
| Active vs mean shuffle | +0.264 [-0.050, +0.599] | +0.000793 [+0.000031, +0.001551] |

## What the geometry changed

**Static ranking.** Relative to the summary forecast, only four occupied cells crossed the 3,667-cell cutoff. The two gains and two losses canceled. One cell lost its place even though its probability rose slightly, because other cells moved ahead. Locations below are cell centers, in degrees north and east with negative values south and west.

| Latitude | Longitude | Summary rank | Real rank | Relative probability change | Hit change |
| ---: | ---: | ---: | ---: | ---: | ---: |
| −18.373 | 173.289 | 3,687 | 3,641 | +2.393% | +1 |
| −10.126 | 114.926 | 3,671 | 3,648 | +1.657% | +1 |
| 6.375 | 123.019 | 3,659 | 3,689 | −1.339% | −1 |
| 70.877 | −9.172 | 3,660 | 3,671 | +0.014% | −1 |

**Probability changes.** The static mean log gain over the depth summary was +0.001985. Of that, +0.000781 came from regional probability and +0.001204 from placement within a region. The active gain of +0.000733 split into +0.000304 for distance and +0.000429 for direction given distance.

**Removing one correction at a time.** The table gives the full forecast minus the forecast with just that multiplier set to zero. All other weights stay fixed. Changes need not add because ranking and normalization are nonlinear. All other multipliers were zero, so removing them left both scores unchanged. We did not use the replay to select any of these variants.

| Task | Removed correction | Change in hits | Change in mean log |
| --- | --- | ---: | ---: |
| Static | Signed curvature | 0 | +0.00131845 |
| Static | Connectivity | −2 | +0.00061930 |
| Static | Displacement | −1 | +0.00000065 |
| Active | Multiscale shape | 0 | +0.00002680 |
| Active | Displacement | +1 | +0.00070657 |

The active displacement term accounts for almost all the incremental log gain beyond the summary and the one net additional hit. The static gain is concentrated in curvature and connectivity. The static displacement correction contributed less than one millionth of a mean log unit and cost one hit.

## What earlier training retained

The ten rolling two-year windows from 2004 through 2023 contain 65,251 M4.8+ static outcomes and 8,416 matched follow-ups from 27,742 eligible starts. Earlier history supplies the features and initial forecasts. The last four windows supply the forward validation scores. The final fit used 269,389 eligible historical depth reports. It supported oriented surfaces in 8,753 grid cells, including 2,078 cells without their own eligible depth reports. The static displacement calculation sampled 1,280 of 45,713 earlier quiet starts.

**Reconstructing depth.** On 6,867 withheld historical report appearances across 800 overlapping patches, the real assignment had 30.95 km mean absolute error. All 999 shuffled assignments did worse, ranging from 32.90 to 35.62 km with a median of 34.36 km. This measures how well nearby observations reconstruct historical depths. The same observation can appear in several patches. The location forecast has to answer a separate question about later epicenters.

**Weighting the geometry.** Both tasks retained three quarters of the fitted combination. Each multiplier scales a log-probability correction before normalization. The multipliers need not sum to one. A zero drops that particular correction. Reliability still informs the source mixture even if the separate uncertainty expert receives zero weight.

| Expert | Static validation gradient | Static multiplier | Active validation gradient | Active multiplier |
| --- | ---: | ---: | ---: | ---: |
| Signed curvature | +46.22 | 0.3766 | −4.20 | 0 |
| Connectivity | +47.84 | 0.2085 | −1.62 | 0 |
| Oriented and multiscale shape | −26.08 | 0 | +0.26 | 0.0134 |
| Uncertainty | −20.97 | 0 | −2.57 | 0 |
| Displacement | +3.66 | 0.1346 | +6.06 | 0.2287 |

The chosen steps gained 22.03 cumulative log units for static maps and 1.06 for active sequences in blocked validation. **Every positive step scored below zero on aggregate validation coverage** relative to the depth summary on both tasks. The likelihood rule excluded a zero step once a positive log gain existed. Coverage then selected the best eligible step. Consequently, a nonzero weight is evidence of a fitted probability correction and does not by itself imply better top-area rankings.

## What the forecasts measure

This [experiment](../research/transport/design.json) retains the sample definitions and decision rule from [Transfer](transfer.md). We have examined 2024–2025 several times. Freezing the new forecasts before scoring protects this replay from fitting to its outcomes. It cannot turn these years into a new confirmation sample. The results describe locations conditional on events in a retrospective catalog. The sheets, source depths and event associations are model estimates. They establish neither physical causes nor a unique fault surface, hazard or future event times.

- **Static maps** assign one probability distribution to 73,336 equal-area cells for the whole pair of years. The primary selection covers the 3,667 highest-ranked cells. All cells, including empty ones, enter the normalization and ranking.
- **Active sequences** start at an M4.8+ epicenter with no M4.8+ event within 100 km in the preceding 30 days. Require a full 30-day follow-up window. Assign each first available M4.8+ follow-up within 100 km and 30 days to the latest eligible unmatched start. Score locations only for starts with a match. Pick five of 100 equal-area tiles. Neither the start depth nor the follow-up depth, time or location is a forecast feature. The start determines the year, sector and resampling block. The follow-up determines the exact-10-km exclusion.
- **Scores** count outcomes inside the top 5% by area and average natural log probability at the observed location. Higher is better for each. For interpretation, decompose log probability into a 5° square and location within that square for static maps, or a distance ring and direction within that ring for active sequences.

### Controls and decision

The history model uses epicenters, times and magnitudes. The fixed-depth model adds horizontal structure and connectivity from eligible reports with all depths set to 30 km. It has fewer fitted layers than real geometry. The summary stage adds within-cell depth distributions. Each stage fits its own correction to the one before it. The new experiment retains Transfer's shared history kernels and replaces its smaller-event location initialization with historical depth reconstruction. We also replay the frozen history and fixed-depth forecasts from Conditional, Directional and Transfer.

The real model and the 999 independently trained shuffles start from the same summary probabilities. At each issue, shuffle the eligible depths within grid cell, decade and magnitude class (below or at least M4.8) before sampling neighborhoods. This preserves the local depth distribution. The assignment is redrawn each window, so a report can receive different depths over time. This is a comparison with that particular shuffle procedure. Use seeds 800001–800999 and the same fit budget throughout. Subtract the average nonlinear features from 12 separate reference assignments, seeds 700001–700012, each with its own earlier displacement estimates. This comparison isolates the value of the observed spatial arrangement of historical depths more closely than a comparison to an activity-only model.

To pass, beat history, fixed depth and the shuffle median strictly on both metrics pooled, in each year, omitting each of six longitude sectors in turn and excluding outcomes reported at exactly 10 km. The static forecast must also win on quiet events and first events per cell per UTC month. Require more hits at four or more of the five area budgets against each comparator. Require wins over at least 950 of 999 shuffles on each pooled primary metric separately. Count wins on both metrics against the same shuffle and a literal sweep of all 999 separately. Ties never count as wins. Both tasks have to pass. Archived forecasts, removal checks and the depth summary are diagnostics.

The 95% ranges use 2,000 paired draws of 5° × 5° blocks by UTC quarter, including empty blocks. The resampling comparison averages shuffle scores for each outcome. The decision uses the median of whole-model scores separately by metric. Resampling keeps the fitted forecasts fixed. The intervals summarize catalog variability under that block choice and exclude the uncertainty from choosing a design after earlier replays.

## Twelve changes

### Describing 3D structure

1. **Preserve the signed curvature features.** The [input builder](../research/transport/src/inputs.rs) keeps the earlier 16-term lift with signed bend, hinges and interactions. Four additional Makoto fits cover connectivity, multiscale shape, uncertainty and displacement. Each task learns its own combination. The earlier radial branches, four-point subtiles, path and midpoint terms still use the grid. As in Directional, apply the nonlinear lift to the average of the four raw samples. Transfer applied the lift at each sample first.
2. **Fit around actual starts.** [Collect neighborhoods](../research/transport/src/geometry.rs) at each known start coordinate and each sampled historical source. The new oriented and displacement features use these fits. Use unpinned M4+ reports since 1973 with depths in 0–700 km and times strictly before issue. Local Gaussian width is 75 km with at most 48 reports in 150 km. The wider radial fit uses 150 km and at most 64 reports in 300 km.
3. **Allow different curvatures by direction.** In the local strike and dip frame fit quadratic normal height with two independent curvatures and their cross term. The [oriented model](../research/transport/src/quadrics.rs) projects the fitted curvature onto candidate directions. Static sites with no preferred direction use the mean curvature and its directional spread.
4. **Allow steep surfaces.** Fit the plane by minimizing weighted squared orthogonal distances in east, north and positive-down kilometers. Refine the quadratic once by moving tangent coordinates toward the nearest point on the linearized surface and refitting. This approximates the curved orthogonal fit. Near vertical, attenuate the ambiguous dip sign while retaining the strike axis.
5. **Extend supported geometry into empty cells.** Search for local reports around empty centers. Require at least eight effective samples and a nondegenerate plane for the oriented fit. Reduce support when the normal is poorly determined or observations lie far from the center. Leave observed counts and local depth proportions empty.

### Learning where a follow-up lands

6. **Use exact displacement vectors.** Learn the first angular harmonic relative to down-dip and the second relative to strike from historical follow-ups in two depth regimes. Learn a common depth-dependent radial term. Integrate over the original five rings and 100 sectors using the radial cumulative distribution and the exact average of each harmonic within a sector. The [displacement law](../research/transport/src/displacement.rs) updates after each historical forecast. Each coefficient divides its accumulated gradient by its information plus 48 and is bounded by ±0.28.
7. **Allow coincidental matches.** Use a two-component mixture. In five magnitude bands, match the historical first-day fraction to a lag density proportional to 1/(days + 0.1) mixed with a uniform lag. Adjust the odds for local quiet-start density and estimate radial concentration from the inner-ring frequency. Earlier matches get fractional weights based on distance, lag and background. Integrate over lag at forecast time. These weights depend on assumptions about background activity.
8. **Average over latent depth and branch.** Mix supported radial branches with the oriented estimate. Integrate three depths around each fitted depth with weights ¼, ½, ¼ and an uncertainty-dependent spread of 10–40 km. Retain isotropic probability for unsupported mass. The resulting depth distribution is an approximation from history.
9. **Move probability before aggregating the map.** Use up to 1,280 systematically sampled quiet M4.8+ starts from 1990 onward with both 30-day horizons available before issue. Compute a normalized, geometry-dependent distribution for each, weight by estimated productivity, then accumulate at tile centers. Feed the change relative to the background mixture into the displacement expert, stabilizing small denominators by adding 0.05. This is a finite sample of possible starts. The common radial component still supplies 15% of the static prior and 20% of active ring mass. Only the active task uses known evaluation starts.

### Training Makoto Learn

10. **Pretrain on depth reconstruction.** At every eighth occupied grid index, omit every fifth eligible historical report by assigned row index across all patches. Require two withheld reports and a supported fit. Makoto learns how well support, inclination, plane noise, curvature, fitted depth and offset explain the weighted mean of 1/(1 + (error in km / 20)²). Apply the learned reliability after refitting on all available reports. Repeat for each assignment. A withheld report can be scored in several neighborhoods.
11. **Optimize normalized probabilities.** The [learner](../research/transport/src/ensemble.rs) evaluates the exact multinomial gradient using all alternatives. Dependent static outcomes have half weight for slope training. Take one regularized Fisher scoring step per half and window. Approximate the covariance with 1,024 stratified draws from the prior, standardize with RMS floor 0.025, clip at eight units and use ridge 0.5. Encode the gradient and a Cholesky factor as 64 signed rows for Makoto's affine search. Bound each expert's logit at ±0.7. Separately choose a multiplier from 0, ¼, ½, ¾ and 1 by bounded hit improvements across all five budgets, retaining at least 75% of the best positive normalized validation log gain. Stay at zero if there is no gain.
12. **Check transfer across time, sequences and geography.** Validate on the four two-year windows beginning in 2016, 2018, 2020 and 2022. Each forecast uses only earlier slope estimates from the opposite half of six alternating 60° longitude sectors. Keep all 100 choices for a sequence together. Normalize static validation within each half. This tests geographic transfer of the added slopes. The pre-issue geometry, displacement estimates and upstream forecasts can use historical records from both halves. Fit nonnegative expert weights jointly with cross-information terms. Penalize excess scatter of validation gradients relative to statistical information across time or sectors, whichever is larger. Limit total weight to one. Average slopes across both halves and all ten training windows for deployment.

## Reproduction

Use Node 24, Python 3, Rust 1.94 or later and the project pin installed by `sh scripts/setup-makoto.sh` in a clean checkout. The [workspace](../research/transport/src) is separate from the website and registered forecasts.

For this run, the training workspace contained the verified earlier inputs and no evaluation catalog. The model, design and scoring code were frozen before replay. Replaying with 24 and 17 worker threads produced byte-identical score files. The nine transport tests independently checked the static scores, earlier controls, assignments, calibration, shuffle counts and consistency decision.

- `npm run transport` prepares the two historical archives and rolling inputs, verifies their hashes, retrains every assignment, checks the frozen bytes and scores the replay.
- `npm run transport:score` uses the verified pre-issue inputs and [model](../research/transport/results/model.json). The [freeze](../research/transport/results/freeze.json) binds sources, design, earlier controls, four stored maps, 999 map hashes and catalog acquisition digest. Scoring checks all 1,003 field fingerprints and static maps with the active starts added.
- `cargo test --release --locked --manifest-path research/transport/Cargo.toml` checks geometry, matching, learning, timing and scoring. `node --test tests/transport.test.mjs` checks the [results](../research/transport/results/score.json) against earlier samples, maps, archived controls and decision rules.
- `node scripts/transport-diagnostics.mjs` counts wins against the same shuffle across tasks and years, shows the effect of removing each expert and lists the occupied cells crossing the primary static cutoff relative to the depth summary.
