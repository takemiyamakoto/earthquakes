# Does the arrangement of reported depths improve location forecasts?

**Neither task passed.** Makoto Learn trained on earlier years and assigned zero weight to the extra 3D corrections for both primary forecasts. Both therefore used the same local depth summaries available to every shuffle. The static map caught two more events than improved history. The active forecast caught three fewer follow-ups. Neither result shows a gain from the arrangement of reported depths within cells.

This is an exploratory replay. The model, comparisons and selection rules were frozen before scoring this run, but the project has examined 2024–2025 repeatedly. The study asks where recorded earthquakes fall given that they occur. It leaves the live forecast and registered tests unchanged.

## The two location tests

A hit means a recorded location fell inside the highest-probability 5% of area. The map covers 6,382 M4.8+ earthquakes. Of 2,765 eligible sequence starts, 854 had a matched follow-up. The sequence task scores those 854 locations only. Higher mean natural log probability is better. Compare scores within each task because they use different spatial units.

### Pooled scores

| Forecast | Static hits | Static mean log | Active hits | Active mean log |
| --- | ---: | ---: | ---: | ---: |
| Real depths | 5,698 | -8.196628 | 281 | -3.854148 |
| Improved history | 5,696 | -8.212305 | 284 | -3.862637 |
| Fixed 30 km | 5,694 | -8.210964 | 280 | -3.865679 |
| Median of 999 shuffles | 5,698 | -8.196628 | 281 | -3.854148 |
| Depth summary | 5,698 | -8.196628 | 281 | -3.854148 |

“Real depths” means the model trained with the actual historical arrangement, including the option of assigning zero weight to its fitted correction. Each median is computed separately. The matched history and fixed-depth controls come from [Partition](partition.md). The older [Conditional](conditional.md) history map still had five more hits than this static forecast.

### Year and shuffle comparisons

| Task | Outcomes | Real hits | History | Fixed | Median | Beaten on hits | On log | On both | Hit ties | Log ties |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Static 2024 | 2,678 | 2,431 | 2,430 | 2,429 | 2,431 | 0 | 182 | 0 | 955 | 658 |
| Static 2025 | 3,704 | 3,267 | 3,266 | 3,265 | 3,267 | 40 | 189 | 28 | 937 | 658 |
| Static pooled | 6,382 | 5,698 | 5,696 | 5,694 | 5,698 | 32 | 187 | 21 | 921 | 658 |
| Active 2024 | 430 | 140 | 145 | 145 | 140 | 31 | 271 | 17 | 772 | 542 |
| Active 2025 | 424 | 141 | 139 | 135 | 141 | 91 | 241 | 48 | 764 | 542 |
| Active pooled | 854 | 281 | 284 | 280 | 281 | 60 | 256 | 37 | 721 | 542 |

Of the 999 separately retrained shuffles, **658 static and 542 active fits also switched off the correction**. That accounts for every pooled tie on mean log probability. More models tied on hits because a change in probability can leave the same events inside the cutoff. For example, 921 static shuffles tied on hits, 32 lost and 46 won. Ties count against a strict win.

### Mean log probability by year

| Task | Real depths | History | Fixed | Median |
| --- | ---: | ---: | ---: | ---: |
| Static 2024 | -8.080801 | -8.090921 | -8.087497 | -8.080801 |
| Static 2025 | -8.280370 | -8.300066 | -8.300230 | -8.280370 |
| Active 2024 | -3.855529 | -3.860053 | -3.863392 | -3.855529 |
| Active 2025 | -3.852747 | -3.865257 | -3.867999 | -3.852747 |

On the full samples, the static model beat history and fixed depth on both metrics in both years. On active sequences it missed five more follow-ups than either control in 2024. The 2025 improvement of two hits over history and six over fixed depth did not erase the pooled deficit against history. Both tasks tied the shuffle median on both metrics in each year.

## One change at a time

| Stage | Static hits | Static mean log | Active hits | Active mean log | Won all four pooled | Won all four pooled and in each year |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Original | 5,698 | -8.196628 | 282 | -3.853669 | 19 | 0 |
| Cluster weighting | 5,698 | -8.196628 | 283 | -3.853271 | 15 | 0 |
| Add cutoff training | 5,698 | -8.196628 | 283 | -3.853271 | 20 | 0 |
| Fix active distance | 5,698 | -8.196628 | 281 | -3.854148 | 1 | 0 |

Each row adds one change to the previous row. The last row gives the two primary tests. The rightmost columns count **the same shuffle assignment** losing on hits and mean log probability for both tasks. The primary forecasts beat one of 999 on all four pooled measures, and zero when each year also had to pass. The stated consistency rule requires at least 950 wins on each pooled measure separately, plus the checks below. Neither task met that rule or swept all 999.

### Strict wins and matched changes

| Stage | Hits | Mean log | Hits vs summary | Log vs summary | Beat on hits | On log | On both |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Static original | 5,698 | -8.196628 | 0 | 0.0000000 | 48 | 294 | 33 |
| Static cluster weighting | 5,698 | -8.196628 | 0 | 0.0000000 | 26 | 180 | 15 |
| Static add cutoff training | 5,698 | -8.196628 | 0 | 0.0000000 | 32 | 187 | 21 |
| Active original | 282 | -3.853669 | +1 | +0.0004788 | 517 | 974 | 512 |
| Active cluster weighting | 283 | -3.853271 | +2 | +0.0008773 | 867 | 996 | 864 |
| Active add cutoff training | 283 | -3.853271 | +2 | +0.0008773 | 844 | 992 | 841 |
| Active fixed distance | 281 | -3.854148 | 0 | 0.0000000 | 60 | 256 | 37 |
| Static half step | 5,697 | -8.198129 | -1 | -0.0015016 | 7 | 4 | 0 |
| Active distance only | 281 | -3.854148 | 0 | 0.0000000 | 2 | 180 | 2 |
| Active half bearing | 283 | -3.853985 | +2 | +0.0001636 | 766 | 893 | 698 |

The comparisons against the summary isolate the fitted correction. The scores of the real static forecast stayed fixed while the shuffled models changed. Adding cutoff training also changed the active competitors without changing the real joint forecast. This is why a change in shuffle rank alone is insufficient evidence of progress.

## Why the joint active model looked promising

Allowing both distance and bearing to change added two hits over the shared summary and one over the earlier Partition forecast. It still trailed improved history by one. The table separates the gain in mean log probability over the summary into two parts. The distance term scores the ring that contained the follow-up. The bearing term scores its tile given that ring.

### Where the active log gain came from

| Diagnostic | Distance | Bearing | Total | Won both scores pooled and in each year |
| --- | ---: | ---: | ---: | ---: |
| Original | +0.00047877 | 0.00000000 | +0.00047877 | 14 |
| Cluster weighting | +0.00079388 | +0.00008347 | +0.00087734 | 7 |
| Add cutoff training | +0.00079388 | +0.00008347 | +0.00087734 | 6 |
| Fix active distance | 0.00000000 | 0.00000000 | 0.00000000 | 2 |
| Half bearing | 0.00000000 | +0.00016355 | +0.00016355 | 229 |

Distance accounted for **90.5%** of the joint gain. The joint forecast beat 992 shuffles on pooled log probability, but the advantage reversed between years. It beat 998 on log probability in 2024 and 35 in 2025. Only six shuffles lost on both measures in both years and pooled.

### Yearly changes against the depth summary

| Diagnostic | Year | Hit change | Mean log change | Beat on hits | On log | On both |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Static half step | 2024 | 0 | +0.0004021 | 0 | 958 | 0 |
| Static half step | 2025 | -1 | -0.0028780 | 8 | 2 | 0 |
| Active joint | 2024 | +1 | +0.0021855 | 723 | 998 | 723 |
| Active joint | 2025 | +1 | -0.0004493 | 778 | 35 | 16 |
| Active half bearing | 2024 | +1 | +0.0000021 | 563 | 581 | 338 |
| Active half bearing | 2025 | +1 | +0.0003273 | 667 | 936 | 641 |

The half steps were frozen diagnostics. Forcing the static correction to half strength lost a hit and reduced mean log probability by 0.001502 overall. Its log score went from beating 958 shuffles in 2024 to beating two in 2025. Half-strength bearing added one hit in each year, but still trailed history overall and failed both shuffle thresholds.

### Bearing controls

| Correction | Hits | Mean log | Within-ring log | Changed caps | Replaced tiles |
| --- | ---: | ---: | ---: | ---: | ---: |
| Real selected | 281 | -3.854148 | -2.344510 | 0 | 0 |
| Horizontal selected | 281 | -3.854148 | -2.344510 | 0 | 0 |
| Real half step | 283 | -3.853985 | -2.344346 | 11 | 11 |
| Horizontal half step | 280 | -3.851548 | -2.341909 | 43 | 45 |

“Changed caps” counts starts whose top five tiles changed relative to the summary. Across all 854 starts and all real and shuffled assignments, the largest change in any ring probability was below 4.45 × 10⁻¹⁶ for both selected and half-strength corrections. At half strength the horizontal correction improved mean log probability more than the geometry correction while losing one hit. The two scores measure different properties of the distribution.

## Why the selected forecasts kept the summary

**The large cluster was only part of the static problem.** In the previous run one cell with 46 events crossed the coverage boundary. In the new validation, taking both corrections at full strength lost 44 raw hits, equivalent to four cell-month votes and 0.874 connected-group votes. The new procedure substantially reduced the influence of that cluster. Other losses remained.

Every nonzero static pair of multipliers gained log probability over the summary in aggregate on 2016–2023. Twenty-two of 24 lost hits at 5% area. The two pairs gaining hits depended on a half-strength regional step that improved log probability in two windows, short of the required three. The pair that gained two raw hits broke even by cell-month and gained half a connected-group vote. Removing the largest contributor gave losses of one and half a vote respectively. The zero decision therefore had more than one reason.

**The cutoff expert had little independent support.** The training data supplied 10,805 informative static pairs and 2,624 active pairs before mirroring. Cases can appear in multiple pairs. The initial blend assigned the cutoff expert a coefficient of 0.01053 for regional mass and zero for within-region placement, distance and direction. Its within-region and direction validation gradients at zero were negative. Adding the expert left the real model's primary validation hit changes identical in all 25 combinations for both tasks. It did change the chosen combination for 107 static and 618 active shuffled fits when both components were available. Changes in shuffle rank can therefore occur even when the real forecast stays the same.

**For active sequences, the choice of direction weight depended on whether distance could change.** With distance held to the summary, a quarter-strength direction correction gained two validation hits at 5% and 0.120 cumulative log units. Across 2%, 4%, 5%, 6% and 10% of area, the hit changes were −3, 0, +2, +2 and −3. After group weighting, its coverage score was −0.112. All four nonzero direction-only choices had negative coverage scores. The equal-width horizontal correction also stayed off.

The previous distance-only step gained one raw hit but just 0.2 connected-group votes, so omitting the largest positive group left a loss of 0.8 votes. When both components could change, full distance plus quarter-strength direction gained one raw hit and 1.367 connected-group votes. Its score at the five budgets changed by +3, +8, +1, −2 and +5 hits. These were calibration choices made before the 2024–2025 replay.

### Choices on earlier data

| Calibration period | Task | Original | Cluster weighting | With cutoff | Selected | Next hit change | Next total log change |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2010–2017 | Static | 1 / 0 | 1 / 0 | 0 / 0 | 0 / 0 | 0 | 0.0000 |
| 2010–2017 | Active | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 | 0.0000 |
| 2012–2019 | Static | 0 / 0 | 0 / 0 | 0.25 / 0 | 0.25 / 0 | 0 | +0.0089 |
| 2012–2019 | Active | 0.75 / 0 | 0.25 / 0 | 0.25 / 0 | 0 / 0 | 0 | 0.0000 |
| 2014–2021 | Static | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 | 0.0000 |
| 2014–2021 | Active | 1 / 0 | 0.75 / 0.25 | 0.75 / 0.25 | 0 / 0 | 0 | 0.0000 |
| 2016–2023 | Static | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | — | — |
| 2016–2023 | Active | 0.5 / 0 | 1 / 0.25 | 1 / 0.25 | 0 / 0 | — | — |

Each pair gives the multiplier on regional mass and within-region location for maps, or distance and bearing for sequences. The last two columns compare the selected correction to the summary on the next two-year interval, where that interval ended by 2023. No earlier period selected bearing when distance was fixed. Only one selected a static correction, which gained 0.0089 total log units and no hits in the following two years.

## Sensitivity to coverage, clustering and depth

### Area budgets

| Real minus control | 2% | 4% | 5% | 6% | 10% |
| --- | ---: | ---: | ---: | ---: | ---: |
| Static vs history | +18 | +8 | +2 | 0 | -7 |
| Static vs fixed | +4 | +3 | +4 | -1 | 0 |
| Static vs median | 0 | 0 | 0 | 0 | 0 |
| Active vs history | -1 | +2 | -3 | -1 | -3 |
| Active vs fixed | +1 | +4 | +1 | +3 | +3 |
| Active vs median | 0 | 0 | 0 | 0 | 0 |

Each entry is a change in hit count. The static forecast beat history and fixed depth at three of five budgets, short of the required four. Active sequences beat fixed depth at all five and history at one.

### Paired differences and 95% block resampling ranges

| Real minus control | Hit rate in percentage points | Mean log |
| --- | ---: | ---: |
| Static vs history | +0.031 [-0.149, +0.222] | +0.015677 [+0.005451, +0.027189] |
| Static vs fixed | +0.063 [-0.110, +0.247] | +0.014336 [+0.005266, +0.024918] |
| Static vs summary | 0.000 [0.000, 0.000] | 0.000000 [0.000000, 0.000000] |
| Static vs mean shuffle | -0.001 [-0.004, +0.001] | +0.000019 [0.000000, +0.000041] |
| Active vs history | -0.351 [-1.700, +0.912] | +0.008489 [-0.000766, +0.017320] |
| Active vs fixed | +0.117 [-0.945, +1.193] | +0.011531 [+0.004288, +0.018670] |
| Active vs summary | 0.000 [0.000, 0.000] | 0.000000 [0.000000, 0.000000] |
| Active vs mean shuffle | -0.038 [-0.112, +0.039] | +0.000011 [-0.000003, +0.000026] |

All four primary hit-rate differences against history and fixed depth have ranges spanning zero. The static log gains over both controls persist across the central 95% of the block resamples. The summary reproduces those gains exactly.

### Reduced samples

| Subset | Outcomes | Real hits | History | Fixed | Real mean log | History | Fixed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Static quiet | 2,873 | 2,432 | 2,435 | 2,432 | -8.595252 | -8.596840 | -8.597270 |
| Static first per cell-month | 4,175 | 3,663 | 3,661 | 3,659 | -8.305039 | -8.306182 | -8.306286 |
| Static excluding 10 km | 3,406 | 3,222 | 3,227 | 3,225 | -7.700118 | -7.695300 | -7.693210 |
| Active excluding 10 km | 483 | 129 | 126 | 125 | -4.018923 | -4.035208 | -4.037998 |

The quiet static sample removes events with an earlier M4.8+ earthquake within 100 km and 30 days. Removing outcomes reported at exactly 10 km takes the static hit change against history from +2 to −5 and reverses the log advantage. The active comparison uses the follow-up depth only to define this subset after scoring. Depth is unavailable to the prediction at either end of a sequence.

### Cluster and depth checks

| Subset | Events | Weight | Real | History | Fixed | Median | Beat on hits | On log |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Static equal region-months | 6,382 | 2,542 | 83.19% | 83.17% | 83.11% | 83.19% | 32 | 161 |
| Static high default share | 2,746 | 2,746 | 83.47% | 83.36% | 83.32% | 83.47% | 4 | 161 |
| Static low default share | 3,599 | 3,599 | 94.64% | 94.67% | 94.64% | 94.64% | 33 | 212 |
| Active equal blocks | 854 | 720 | 33.27% | 34.10% | 33.41% | 33.27% | 55 | 270 |
| Active isolated starts | 624 | 624 | 33.17% | 34.62% | 33.65% | 33.17% | 0 | 273 |
| Active high default share | 369 | 369 | 38.75% | 37.94% | 38.21% | 38.75% | 8 | 270 |
| Active low default share | 483 | 483 | 28.57% | 29.81% | 28.78% | 28.57% | 59 | 236 |

The four forecast columns give 5% hit rates. Weight counts equally weighted groups for the two grouped comparisons and events otherwise. A high default share means at least half the historical depth reports had default values. The split requires eight or more reports, so a few cases are outside both groups. Active performance against history weakened among the 624 isolated starts. The real forecast beat no shuffle on hits in that subset.

## What the experiment tested

The [design](../research/boundary/design.json) keeps the study population, improved history, fixed-depth treatment, summary prior and shuffle assignments from [Partition](partition.md). The 2024–2025 outcomes have been examined many times. Freezing another replay on these years can prevent accidental leakage within the run. It cannot make these years an independent confirmation set.

- **Static maps.** Train on the earlier catalog, then assign one normalized distribution over all 73,336 equal-area cells for two years. Empty cells retain probability. The top 3,667 cells cover the primary area budget. A static hit is a recorded M4.8+ epicenter inside that set. An occupied cell can contribute several hits.
- **Active sequences.** Start with an M4.8+ event with no earlier M4.8+ event within 100 km and 30 days. Require a full 30-day follow-up window. Assign a qualifying follow-up to the latest unmatched eligible start within 100 km and 30 days. Each start and each follow-up can be used once. The model sees the known start location and magnitude. It sees neither depth nor the follow-up time. Score the location of a matched follow-up among 100 equal-area tiles in the cap, taking five for the primary hit count. A start without a match has no location score. Use the starting year for the year comparison.
- **Training.** Ten successive two-year intervals from 2004 through 2023 contain 65,251 map outcomes and 8,416 matched follow-ups from 27,742 eligible starts. The final historical geometry fit used 269,389 eligible M4+ depth reports since 1973, excluding default depths under the project's rule. Each interval uses only pre-issue observations for forecasting. The last four intervals provide calibration predictions made before updating the slopes. Predict each alternating set of 60° sectors with earlier slopes from the opposite set. Reassemble the entire map for normalization and ranking. Fit the deployment slopes on both halves.
- **Controls.** Improved history uses earlier horizontal activity. The fixed-depth stage adds horizontal geometry on the original support with eligible depths set to 30 km. The shared summary adds local depth distributions invariant to shuffling. Only the further increment is attributable to how the model uses the arrangement of those depths. All 999 competitors retrain with the same opportunities to select zero weight. Each permutes eligible depths within cell, decade and magnitude class split at M4.8. Chronological insertion retains closed strata. The 999 seeds, 800001–800999, are separate from the 12 centering and four contrast seeds. These controls test the value of the measured arrangement conditional on the retained information.

### Four changes

1. **Bound the effect of clusters in calibration.** The [grouping code](../research/boundary/src/clusters.rs) gives one total vote per occupied grid cell and UTC month. A second calculation gives one total vote per connected component. Within each two-year interval, join static events up to 100 km and 30 days apart, transitively. Join matched starts up to 200 km and 30 days apart because their search areas may overlap. Both groupings use the start for active sequences. Average the individual hit changes within each group. For each grouping, require the total at 5% to stay nonnegative after dropping any one group. Subtracting the largest positive contribution checks the worst case exactly. Count every event at evaluation.
2. **Train on decisions near the boundary.** The [cutoff learner](../research/boundary/src/cutoff.rs) pairs alternatives just inside the summary cutoff with alternatives just outside. Use ranks 2,201–5,134 on each complete map and 4–7 in each cap. Match relative rank distances within each geographic half and include an adjacent outside partner. The binary comparison uses the observed share of training mass after subtracting the prior share. Limit each pair's exposure and the size of the response. Makoto fits 16 inputs from the original seven representations with mirrored signs. The eighth expert uses those earlier slopes to create signed features that taper toward the band edges. The existing probability learner estimates its final effect. All assignments see identical contests and responses.
3. **Isolate direction.** The [conditional model](../research/boundary/src/ensemble.rs) estimates mass by 5° square on the map or by distance ring on the cap, then estimates position within that group. The primary active test fixes the five ring masses to the shared summary on every start. Ring boundaries are 0, 20, 40, 60, 80 and 100 km. Only bearing can change. The [replay](../research/boundary/src/score.rs) checks every single ring within an absolute tolerance of 10⁻¹². An additional [horizontal model](../research/boundary/src/horizontal.rs) learns direction from earlier activity contrasts, angular harmonics and start magnitude. It uses the same summary, number and width of experts, cutoff learner and calibration. Its extra features omit depth. This comparator is separate from the improved-history baseline.
4. **Measure one change at a time.** Start with the original seven experts and original event-count calibration. Recalibrate those same slopes with bounded group contributions. Then include the cutoff expert and refit the blend. Finally constrain active predictions to bearing only. All stages use the same shared forecasts and persistent assignments. Each stage has its own 999 paired competitors. The active joint and distance-only fits are diagnostics. The two primary forecasts are the complete static fit and the constrained active fit.

### Calibration and scoring rules

Choose among 25 combinations of two multipliers drawn from 0, ¼, ½, ¾ and 1. For isolated direction the first multiplier must be zero. Require each nonzero component to improve cumulative log probability, preserve the weighted log score and improve in at least two of four validation intervals, or three for static regional mass. Apply the two-window log safeguard to the combination as well. The weighted static score uses an equal blend of raw event weights and weights equalized by 5° square-month, as in Partition.

At each of five area budgets, divide the sum of group-mean hit changes by the larger of one and 0.1 times the square root of the number of groups. Apply tanh, average across the two groupings and five budgets, and sum over validation intervals. Among combinations passing the safeguards, maximize that score, then log gain, then prefer the first combination in row-major order. Zero is always available.

The [stability check](../research/boundary/src/stability.rs) repeats selection for real depths on eight-year calibration periods ending in 2017, 2019, 2021 and 2023. Only the final one supplies the main decision. Apply each of the first three fixed choices to the following two-year interval with earlier opposite-half slopes. Overlapping periods measure selection stability and give dependent results.

Two secondary checks use half of the fitted expert blend irrespective of the chosen step. The active check keeps the ring masses fixed. The matching static check uses both components and was added after seeing earlier calibration, before this replay. These checks help distinguish a weak learned correction from a conservative decision to keep it off. Neither can replace a primary forecast.

**Passing requires both tasks.** Require strictly more hits at 5% and higher mean natural log probability than improved history, fixed depth and the shuffle median pooled and in each year. Require the same after omitting each 60° sector and after dropping outcomes reported at exactly 10 km. Static maps must also win among quiet events and first events per cell per UTC month. Require more pooled hits at four or more of the five area budgets against each comparator. At least 950 of 999 assignments must lose on each primary metric separately. Count ties against real geometry. Report joint wins against the same shuffles and a literal sweep separately.

The paired ranges resample 5° squares by UTC quarter 2,000 times including empty blocks. For sequences use the start. The resampling comparison averages event scores over assignments. The primary test compares real geometry to the median of whole-model scores, computed separately per metric. The two comparisons answer different questions.

## Reproduction

Run from a clean checkout with Node 24, Python 3 and the pinned Makoto source installed by `sh scripts/setup-makoto.sh`. The recorded run used Rust 1.95.0 on Apple Silicon. Training ran in a separate workspace with pre-issue inputs and a clean copy of the pinned Makoto revision. The evaluation catalog was available to the replay only.

**Compiler sensitivity.** The default release build fitted the models successfully. During replay, one archived comparison map failed its hash check for shuffle 101. The historical activity calculation was sensitive to whether the compiler evaluated sine and cosine separately or together. At one cell the difference was enough to cross a float32 rounding boundary. The [replay launcher](../scripts/replay-boundary.mjs) uses 64 code generation units for the final Rust binary, leaving training, forecasts and all checks unchanged. Other compiler or platform combinations may fail the byte comparisons. A failed comparison stops scoring.

Both replays passed every fingerprint check. Independent builds using 21 and 17 replay workers produced byte-identical score files with SHA-256 `148fa68bd60c785c002291556d4e6e83cb466686573d25a19453d1109b4e9565`.

- `npm run boundary` prepares and verifies historical inputs, fits the models, reproduces the earlier selection study and scores the replay. A rebuild must match the locked forecast files byte for byte.
- `npm run boundary:score` verifies the [freeze](../research/boundary/results/freeze.json), including [coefficients](../research/boundary/results/model.json), [static maps](../research/boundary/results/maps.bin), [earlier choices](../research/boundary/results/stability.json), design, code and reference inputs. It checks the catalog digest and reconstructs all assignments, including their static map hashes, before writing the [scores](../research/boundary/results/score.json).
- `node scripts/boundary-diagnostics.mjs` prints the comparisons from the saved forecasts. `node --test tests/boundary.test.mjs` checks the calibration decisions, fixed controls, maps, ranks and consistency verdicts. Use `cargo test --release --locked --manifest-path research/boundary/Cargo.toml` for the Rust checks.

The study tests the location of recorded earthquakes conditional on occurrence. A catalog depth is a reported measurement. Fitted geometry is a representation learned from those reports. Neither model selection nor forecast performance establishes fault identity, causation, hazard or future event times.
