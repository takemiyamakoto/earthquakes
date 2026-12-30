# Can Makoto Learn tell when 3D geometry improves a location forecast?

**Neither task passed.** On static maps, selection on earlier years switched off the extra geometry correction for the real depths and all 1,998 shuffled fits. On active sequences, learning how far a follow-up might fall improved mean log probability in both years, but the selected forecast caught seven fewer follow-ups than improved history and three fewer than fixed depth. In each shuffle set, most refitted models scored higher on mean log probability than real geometry did.

These are exploratory results. We froze this run before scoring, but earlier studies have repeatedly examined 2024–2025. We measure location given an event or a matched follow-up. This study neither establishes a physical cause nor estimates when an earthquake will occur. The live forecast and registered tests are unchanged.

## The forecasts selected through 2023

A hit falls in the highest-probability 5% of area. We scored 6,382 M4.8+ events on one static map and 854 matched follow-ups from 2,765 eligible starts on local maps. Higher mean natural log probability is better. Compare scores within each task because the map cells and local tiles cover different areas.

### Both years combined

| Forecast | Map hits | Map mean log | Active hits | Active mean log |
| --- | ---: | ---: | ---: | ---: |
| Selected real depths | 5698 | -8.196628 | 277 | -3.848301 |
| Improved history | 5696 | -8.212305 | 284 | -3.862637 |
| Fixed 30 km | 5694 | -8.210964 | 280 | -3.865679 |
| Shared summary | 5698 | -8.196628 | 281 | -3.854148 |
| Original median | 5698 | -8.196628 | 276 | -3.847621 |
| Quadrant median | 5698 | -8.196628 | 277 | -3.847824 |

The experiment uses the same improved history, fixed 30 km and local depth summary as [Boundary](boundary.md). Every correction starts from that summary. The real model can use the spatial arrangement of earlier reported depths or turn the correction off. Both shuffle sets preserve each patch's weighted depth distribution. The tighter set also keeps depths in the same quadrant of each cell. Each set has 999 independently refitted alternatives. Medians are computed separately for each metric.

**Static maps.** The selected map was byte-identical to the summary. Its two extra hits over history and four over fixed depth cannot be credited to the arrangement of depths. It tied every shuffle in both years.

**Active sequences.** The selected model changed probability across distance rings and left direction within each ring unchanged. Relative to the summary, it gained 0.006530 in mean log probability in 2024 and 0.005154 in 2025. Four previously missed locations moved inside the top five tiles and eight previous hits moved out. A better probability score across all tiles can coexist with fewer hits at a single cutoff. The 2025 hits beat both baselines, but the 2024 deficit was larger.

The columns headed “Beaten on hits”, “On log” and “On both” count strict wins by real depths against the comparison fits. The last of those requires both wins against the same fit. History, fixed and median in the next two tables are hit counts.

### Static maps

| Year and control set | Cases | Real hits | History | Fixed | Median | Beaten on hits | On log | On both | Hit ties | Log ties |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Pooled original | 6382 | 5698 | 5696 | 5694 | 5698 | 0 | 0 | 0 | 999 | 999 |
| 2024 original | 2678 | 2431 | 2430 | 2429 | 2431 | 0 | 0 | 0 | 999 | 999 |
| 2025 original | 3704 | 3267 | 3266 | 3265 | 3267 | 0 | 0 | 0 | 999 | 999 |
| Pooled tight | 6382 | 5698 | 5696 | 5694 | 5698 | 0 | 0 | 0 | 999 | 999 |
| 2024 tight | 2678 | 2431 | 2430 | 2429 | 2431 | 0 | 0 | 0 | 999 | 999 |
| 2025 tight | 3704 | 3267 | 3266 | 3265 | 3267 | 0 | 0 | 0 | 999 | 999 |

### Active sequences

| Year and control set | Cases | Real hits | History | Fixed | Median | Beaten on hits | On log | On both | Hit ties | Log ties |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Pooled original | 854 | 277 | 284 | 280 | 276 | 734 | 28 | 12 | 264 | 0 |
| 2024 original | 430 | 137 | 145 | 145 | 137 | 0 | 21 | 0 | 770 | 0 |
| 2025 original | 424 | 140 | 139 | 135 | 139 | 958 | 107 | 104 | 41 | 0 |
| Pooled tight | 854 | 277 | 284 | 280 | 277 | 122 | 129 | 0 | 877 | 0 |
| 2024 tight | 430 | 137 | 145 | 145 | 137 | 0 | 70 | 0 | 999 | 0 |
| 2025 tight | 424 | 140 | 139 | 135 | 140 | 122 | 151 | 21 | 877 | 0 |

### Annual mean log probability

| Task and year | Real | History | Fixed | Summary | Original median | Quadrant median |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| static 2024 | -8.080801 | -8.090921 | -8.087497 | -8.080801 | -8.080801 | -8.080801 |
| static 2025 | -8.280370 | -8.300066 | -8.300230 | -8.280370 | -8.280370 | -8.280370 |
| active 2024 | -3.848999 | -3.860053 | -3.863392 | -3.855529 | -3.848507 | -3.848778 |
| active 2025 | -3.847593 | -3.865257 | -3.867999 | -3.852747 | -3.846734 | -3.846868 |

### Joint wins against the same assignments

| Steps and comparison | All four pooled | Pooled and in both years | Pass |
| --- | ---: | ---: | ---: |
| Selected original | 0 | 0 | No |
| Selected tight | 0 | 0 | No |
| Full original | 0 | 0 | No |
| Full tight | 0 | 0 | No |

A win on all four requires more hits and higher log probability on both tasks against the same shuffled assignment. No assignment lost all four comparisons, even before requiring separate wins in both years. Neither task reached the required 950 wins per metric or a sweep of all 999 in either set.

## Why the model chose distance alone

We tested zero, half and full corrections against the shared summary in five earlier selection years. Active steps are listed as distance / direction. To qualify, a change had to gain log probability in a majority of years and overall, with no net loss of hits. Among qualifying steps, more hits took priority, followed by higher total log probability.

### Earlier selection

| Task and steps | Hit change | Total log gain | Years gaining log | Chosen |
| --- | ---: | ---: | ---: | ---: |
| map 0 | 0 | 0.00000 | 0 / 5 | Yes |
| map 0.5 | -26 | -77.95790 | 0 / 5 |  |
| map 1 | -21 | -217.53040 | 0 / 5 |  |
| active 0 / 0 | 0 | 0.00000 | 0 / 5 |  |
| active 0 / 0.5 | +1 | +0.78091 | 3 / 5 |  |
| active 0 / 1 | -1 | +1.29312 | 3 / 5 |  |
| active 0.5 / 0 | +4 | +18.74497 | 5 / 5 |  |
| active 0.5 / 0.5 | +8 | +19.52588 | 5 / 5 |  |
| active 0.5 / 1 | +4 | +20.03809 | 5 / 5 |  |
| active 1 / 0 | +17 | +32.45439 | 5 / 5 | Yes |
| active 1 / 0.5 | +15 | +33.23530 | 5 / 5 |  |
| active 1 / 1 | +10 | +33.74751 | 5 / 5 |  |

Neither static step improved log probability in any selection year. For sequences, full distance alone gained 17 hits. Adding full direction gave a slightly larger total log gain but reduced that advantage to ten hits. The rule therefore chose distance alone. The reliability weight learned from past errors added 0.000415 to the selected mean log score on the replay and left the hit count at 277.

### Which active competitors changed direction

| Shuffle set | Direction step | Models | Beaten on hits | Hit ties | On log | On both |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| original | 0 | 41 | 0 | 41 | 5 | 0 |
| original | 0.5 | 946 | 728 | 218 | 23 | 12 |
| original | 1 | 12 | 6 | 5 | 0 | 0 |
| tight | 0 | 877 | 0 | 877 | 129 | 0 |
| tight | 0.5 | 122 | 122 | 0 | 0 | 0 |

All shuffled fits also selected full distance. Every shuffle that chose the same direction step as the real model tied it on hits. Real depths beat just 5 of those 41 original shuffles and 129 of the 877 tighter ones on log probability. Most of the 734 hit wins in the original comparison came against shuffled models using half a direction step. That count gives little evidence for a benefit from the true spatial arrangement.

## What happened with the corrections forced on?

These diagnostics apply full steps to the real model and its controls regardless of earlier selection. None replaced the primary forecasts.

### Full active model by year

| Year and set | Hits | Hit change vs summary | Mean log | Log change vs summary | Log change vs median | Beaten on hits | On log | On both |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2024 original | 137 | -3 | -3.847917 | +0.0076124 | +0.0002851 | 0 | 998 | 0 |
| 2025 original | 139 | -2 | -3.847890 | +0.0048569 | -0.0009931 | 818 | 74 | 43 |
| 2024 tight | 137 | -3 | -3.847917 | +0.0076124 | -0.0001646 | 0 | 138 | 0 |
| 2025 tight | 139 | -2 | -3.847890 | +0.0048569 | -0.0007377 | 0 | 151 | 0 |

The [earlier joint model](boundary.md) beat 998 original shuffles on log probability in 2024 and 35 in 2025. The new full model beat **998 and 74**. Its own mean score barely changed between years. The original shuffle median improved from −3.848202 to −3.846897, enough to move the real model from just above it to below it. The 2024 lead disappears when shuffles also preserve quadrants. The high rank depends on which spatial detail the shuffle removes.

### Full-strength shuffle comparisons

| Task and set | Real hits | Median hits | Beaten on hits | Real mean log | Median log | On log | On both |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| static original | 5697 | 5700 | 19 | -8.212316 | -8.206294 | 0 | 0 |
| static tight | 5697 | 5697 | 394 | -8.212316 | -8.210815 | 0 | 0 |
| active original | 276 | 276 | 328 | -3.847904 | -3.847547 | 173 | 12 |
| active tight | 276 | 278 | 0 | -3.847904 | -3.847454 | 151 | 0 |

### Full-strength diagnostics

| Inputs or check | Map hits | Map mean log | Active hits | Active mean log |
| --- | ---: | ---: | ---: | ---: |
| depth | 5706 | -8.196564 | 277 | -3.848760 |
| dip | 5704 | -8.197840 | 277 | -3.848301 |
| oriented | 5703 | -8.199125 | 276 | -3.847909 |
| curvature | 5697 | -8.207308 | 276 | -3.847899 |
| crossing | 5697 | -8.208981 | 276 | -3.847904 |
| real | 5697 | -8.212316 | 276 | -3.847904 |
| unguarded | 5696 | -8.212320 | 276 | -3.848319 |
| distance | — | — | 277 | -3.848301 |
| direction | — | — | 281 | -3.853751 |

The first six rows add features cumulatively. “Real” adds neighbor transfer on static maps. “Unguarded” removes the check on individual map exchanges or the active reliability weight. Distance and direction alone hold the other component at zero.

- The full static model lost on mean log probability to every shuffle in both sets. The exchange check recovered one hit. The biggest drop between successive refits came when curvature entered, costing six hits and 0.008183 mean log probability. Neighbor transfer cost another 0.003335 with no hit change. These comparisons describe separately fitted models.
- The static model restricted to fitted center depth, spread and support reached 5,706 hits at full strength. Its pooled log gain over the summary was just 0.000064. It lost log probability in 2024 and in all five earlier selection years, where it also lost 22 hits overall. Its chosen step was zero. We did not run a separate set of 999 shuffles for this restricted model.
- Adding full direction to the selected distance forecast raised the pooled mean log score by 0.000397 and cost one hit. With distance held at the summary, direction alone changed one of the top five tiles for 49 of 854 starts. The largest change in any ring's total probability was 2.3 × 10⁻¹⁶ or less.

### Randomized orientations

| Task and strength | Beaten on hits | Hit ties | On log | Log ties | On both |
| --- | ---: | ---: | ---: | ---: | ---: |
| static selected | 0 | 19 | 0 | 19 | 0 |
| static full | 16 | 2 | 0 | 0 | 0 |
| active selected | 6 | 13 | 9 | 0 | 2 |
| active full | 4 | 7 | 18 | 0 | 4 |

The full active fit beat 18 of 19 rotated fits on log probability and four on hits. These 19 rotations test the orientation of the fitted gradient while retaining other features. They answer a narrower question than the depth shuffles.

## Sensitivity to clustering, region, area and reported depth

The selected active forecast gained log probability over improved history and fixed depth even when each 60° longitude sector was omitted in turn. It lost on hits to both in every such comparison. Leaving out the sector from 0° to 60° E turned the static lead of two hits over history into a deficit of four. Excluding outcomes reported at exactly 10 km reversed the static advantage over both baselines on both metrics. For sequences this exclusion applies to the follow-up.

### Changes in hit count by area

| Real minus reference | 2% | 4% | 5% | 6% | 10% |
| --- | ---: | ---: | ---: | ---: | ---: |
| static vs history | +18 | +8 | +2 | 0 | -7 |
| static vs fixed | +4 | +3 | +4 | -1 | 0 |
| static vs original | 0 | 0 | 0 | 0 | 0 |
| static vs tight | 0 | 0 | 0 | 0 | 0 |
| active vs history | +3 | +1 | -7 | -10 | -7 |
| active vs fixed | +5 | +3 | -3 | -6 | -1 |
| active vs original | +1 | +1 | +1 | 0 | -2 |
| active vs tight | 0 | 0 | 0 | 0 | -1 |

### Paired differences and 95% block ranges

| Real minus reference | Hit rate in percentage points | Mean log |
| --- | ---: | ---: |
| static vs history | +0.031 [-0.149, +0.222] | +0.015677 [+0.005451, +0.027189] |
| static vs fixed | +0.063 [-0.110, +0.247] | +0.014336 [+0.005266, +0.024918] |
| static vs summary | 0.000 [0.000, 0.000] | 0.000000 [0.000000, 0.000000] |
| static vs original mean | 0.000 [0.000, 0.000] | 0.000000 [0.000000, 0.000000] |
| static vs tight mean | 0.000 [0.000, 0.000] | 0.000000 [0.000000, 0.000000] |
| active vs history | -0.820 [-2.427, +0.657] | +0.014336 [+0.000563, +0.027063] |
| active vs fixed | -0.351 [-1.693, +0.938] | +0.017378 [+0.005809, +0.028884] |
| active vs summary | -0.468 [-1.266, +0.340] | +0.005847 [-0.000206, +0.011584] |
| active vs original mean | +0.090 [-0.069, +0.347] | -0.000589 [-0.001255, +0.000044] |
| active vs tight mean | +0.015 [0.000, +0.045] | -0.000420 [-0.000855, -0.000062] |

For active sequences, the paired range for the added distance correction relative to the summary includes zero. Relative to the mean of the tighter shuffles, the whole log range is below zero. The two static hit differences against history and fixed depth are small compared with their block ranges.

### Reduced samples

| Subset | Outcomes | Real hits | History | Fixed | Real mean log | History | Fixed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Static quiet | 2873 | 2432 | 2435 | 2432 | -8.595252 | -8.596840 | -8.597270 |
| Static first per cell-month | 4175 | 3663 | 3661 | 3659 | -8.305039 | -8.306182 | -8.306286 |
| Static excluding 10 km | 3406 | 3222 | 3227 | 3225 | -7.700118 | -7.695300 | -7.693210 |
| Active excluding 10 km | 483 | 125 | 126 | 125 | -4.012284 | -4.035208 | -4.037998 |

### Grouping and historical reporting checks

| Subset | Cases | Weight | Real hits % | History % | Fixed % | Real mean log | History | Fixed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Equal static region-months | 6382 | 2542 | 83.19 | 83.17 | 83.11 | -8.688036 | -8.691287 | -8.690760 |
| Static high default share | 2746 | 2746 | 83.47 | 83.36 | 83.32 | -8.588278 | -8.618852 | -8.617841 |
| Static low default share | 3599 | 3599 | 94.64 | 94.67 | 94.64 | -7.831001 | -7.835200 | -7.833595 |
| Equal sequence blocks | 854 | 720 | 33.01 | 34.10 | 33.41 | -3.796119 | -3.813259 | -3.815242 |
| Isolated sequences | 624 | 624 | 33.17 | 34.62 | 33.65 | -3.759340 | -3.777425 | -3.779147 |
| Active high default share | 369 | 369 | 38.48 | 37.94 | 38.21 | -3.644469 | -3.651745 | -3.656372 |
| Active low default share | 483 | 483 | 27.95 | 29.81 | 28.78 | -3.997455 | -4.017760 | -4.019450 |

The weight column counts equally weighted groups for the grouped rows and outcomes elsewhere. Static groups are 5° squares by month. Sequence groups link starts within 200 km and 30 days, including chains of overlapping search windows. An isolated sequence is the only member of its group. A high historical default share means at least half the reports were at default depths. The split requires eight or more reports in the 5° square, so some outcomes appear in neither group. The quiet sample excludes events with an earlier M4.8+ neighbor within 100 km and 30 days.

## Did annual updates help on earlier years?

Both schedules first issue the same forecast for each pair. The second year compares a fresh fit with keeping the first year's fit. The tables show changes from the shared summary. The annual forecast could first use two prior selection years in 2015. The two-year version then still used the 2014 fit.

### Annual versus two-year updates in second years

| Task and update | Cases | Hits vs summary | Log gain per case | Positive log years |
| --- | ---: | ---: | ---: | ---: |
| static annual | 15607 | 0 | 0.0000000 | 0 / 5 |
| static two-year | 15607 | 0 | 0.0000000 | 0 / 5 |
| active annual | 1966 | +11 | +0.0109796 | 5 / 5 |
| active two-year | 1966 | +10 | +0.0095418 | 4 / 5 |

### Earlier rolling comparisons

| Year | Map step | Distance / bearing | Annual map hits | Map log | Two-year map hits | Map log | Annual active hits | Active log | Two-year active hits | Active log |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2015 | 0 | 1 / 0.5 | 0 | 0.0000 | 0 | 0.0000 | +1 | +3.0893 | 0 | 0.0000 |
| 2016 | 0 | 1 / 0.5 | 0 | 0.0000 | 0 | 0.0000 | 0 | +7.6302 | 0 | +7.6302 |
| 2017 | 0 | 1 / 0.5 | 0 | 0.0000 | 0 | 0.0000 | +1 | +7.0246 | +2 | +7.1911 |
| 2018 | 0 | 1 / 0 | 0 | 0.0000 | 0 | 0.0000 | +2 | -1.2996 | +2 | -1.2996 |
| 2019 | 0 | 1 / 0 | 0 | 0.0000 | 0 | 0.0000 | +3 | +3.0727 | +2 | +2.7038 |
| 2020 | 0 | 1 / 0 | 0 | 0.0000 | 0 | 0.0000 | +2 | +1.7368 | +2 | +1.7368 |
| 2021 | 0 | 1 / 0 | 0 | 0.0000 | 0 | 0.0000 | 0 | +2.9873 | 0 | +3.2830 |
| 2022 | 0 | 1 / 0 | 0 | 0.0000 | 0 | 0.0000 | -2 | +2.1277 | -2 | +2.1277 |
| 2023 | 0 | 1 / 0 | 0 | 0.0000 | 0 | 0.0000 | +6 | +5.4120 | +6 | +5.5813 |

The year-by-year log columns are totals. Across 2017, 2019, 2021 and 2023, the two schedules caught the same total number of follow-ups and annual updating lost 0.263 total log units. Its apparent advantage across all five second years comes from getting started sooner in 2015. Neither schedule changed the selected static map. We held the 2024 forecast fixed through 2025.

## What changed

The [design](../research/reliability/design.json) defines the two primary forecasts, their controls and all secondary comparisons. The [Rust workspace](../research/reliability) reads the earlier modules without editing them.

1. **Conditional distance.** [Five concentric rings](../research/reliability/src/mixtures.rs) divide the 100 km search area at approximately 20 km intervals. A partially pooled model shares a smooth distance trend across rings and learns smaller deviations for individual rings. Its 16 inputs include start magnitude, earlier activity, estimated source depth, depth variation, dip and local fit quality.
2. **Learning when to use displacement.** A second Makoto fit sees how the earlier distance model changed the probability of the observed ring. It estimates a weight between zero and one from the known start magnitude, historical activity and geometry quality. It can decline a distance correction without changing bearing. The [bearing fit](../research/reliability/src/bearing.rs) works within each ring. It uses every tile in the training ring for the expected score and its covariance. No bearing adjustment can change a ring's total probability.
3. **Two kinds of displacement.** The model estimates a mixture of compact and diffuse spatial distributions around the common prior. Earlier follow-up times help estimate membership through a decreasing lag density proportional to 1/(lag in days + 0.1) and a uniform lag density. Both integrate to one over 30 days. Forecasts average over both components and three possible source depths around the historical estimate, clipped to 0–700 km. The association is statistical. It does not establish that one event caused the next.
4. **Learning from neighbors.** The [geometry fit](../research/reliability/src/relief.rs) uses eligible M4+ historical reports from 1973 through the year before each issue. It excludes default depths under the shared rule. One feature estimates slope from cells around the target, leaving out the target cell and discounting disagreement between pre-2000 and later observations. The [map learner](../research/reliability/src/swaps.rs) interacts this estimate with local sparsity, fit reliability and proximity to the top 5% boundary.
5. **Uncertainty in individual changes to the top 5%.** Each fit year gives one total vote to each connected group of events within 100 km and 30 days, linked transitively within year. For each proposed exchange, pair the strongest newly included cell with the weakest removed one. Require agreement across both halves of the earlier fit years and at least 13 of 16 resamples of complete groups. These resamples approximate coefficient changes at fixed information by updating the score gradient. Failed exchanges swap the assigned probabilities back, preserving total mass. The ranking uses the same float32 precision as map export.
6. **Separating geometry features.** Refit the entire learning procedure on successively larger sets of features from the same quadratic surface. The groups expose fitted center depth and spread, then dip magnitude, orientation, curvature, proximity to the intersection of shallow and deep fitted planes, and finally static neighbor transfer. They are input comparisons. Earlier groups still use estimates from the common fit. The two auxiliary planes divide reports at 60 km. Another 19 fits rotate each cell's gradient by a random angle held fixed through time, preserving slope magnitude and the other surface summaries.
7. **Two matched shuffle experiments.** The original 999 use the same seeds and chronological insertions within cell, decade and magnitude class as [Boundary](boundary.md). The other 999 also preserve the quadrant of the cell. Each forecast uses every eligible observation in contributing cells, with a Gaussian weight on distance between cell centers at 100 km scale and 150 km radius. Since each contributing cell has one weight, every permutation preserves the entire weighted depth distribution of each patch. The tighter control leaves fewer ways to change depth assignments.
8. **Nested annual validation.** Each [forecast](../research/reliability/src/train.rs) precedes the current year's update. The active residuals fit slopes on ten years, learn reliability on five disjoint years and choose steps on five more. Map slopes use the 15 years outside step selection. The shared priors retain Boundary's two-year issue schedule so the annual comparison measures refreshing the geometry and learned corrections on identical baselines. The 2024 forecast stays fixed through 2025.

## Population and selection

- The [earlier forecasts](../research/reliability/src/priors.rs) cover 65,251 M4.8+ events in 2004–2023. For annual residuals, require the entire 30-day horizon to end before the next January update. This leaves 8,032 matches compared with 8,416 under the two-year training rule. Of these, 4,031 fell in slope years, 2,007 in reliability years and 1,994 in selection years. Distance fitting skips starts without geometry support. It fitted on 3,849 supported cases in the slope years.
- Active slopes use 2004–2009, 2012, 2015, 2018 and 2021. Reliability uses 2010, 2013, 2016, 2019 and 2022. Selection uses 2011, 2014, 2017, 2020 and 2023. Each candidate uses only earlier parameters in each selection year. An annual update needs at least two prior selection years to turn on a correction.
- The primary comparison uses all 6,382 map events and all 854 matched follow-ups from 2,765 eligible starts. The [replay](../research/reliability/src/evaluate.rs) keeps the original two-year observation window, including cross-year pairs. Each active start has no earlier M4.8+ neighbor within 100 km and 30 days. The first available M4.8+ follow-up within that range goes to the most recent unmatched eligible start. Each start and follow-up can be used once. The model sees the known start location and magnitude. Its inputs exclude the follow-up location, delay and both reported depths. The location score conditions on a match.
- A hit is inside the 3,667 highest-probability map cells out of 73,336, or the five highest-probability tiles out of 100 within a start's search area. Count all outcomes at evaluation. Higher mean natural log probability is better. The two tasks have different spatial units.
- For each task require higher log probability and more hits than history, fixed depth and the shuffle median, pooled, in each year, leaving each longitude sector out and excluding reports at exactly 10 km. Maps must also pass on quiet events and first events per cell-month. Require four of five area budgets and at least 950 strict wins on each pooled metric in each set of 999. Ties do not count. Also check a literal sweep and count joint wins against the same assignments. The two shuffle sets are separate tests.
- The 95% paired ranges use 2,000 resamples of 5° squares by calendar quarter including empty blocks. Active blocks use the start. Resampling uses the mean of the paired event differences over shuffles. The rank comparison uses the median of individual model scores.

## Reproduction

Use Node 24, Python 3, Rust 1.94 or newer and the pinned Makoto revision from `sh scripts/setup-makoto.sh`. This run used Rust 1.95.0 on Apple Silicon in a separate build and training workspace containing the verified pre-issue archives and no evaluation catalog. The pinned Makoto sources were checked independently. The root dependency checkout and the registered experiments remain untouched.

- `npm run reliability` prepares earlier inputs, verifies both archives and 13 rolling packets, rebuilds the forecasts and runs the replay. Refitting with a freeze in place must reproduce the saved models and maps byte for byte.
- `npm run reliability:score` checks the [freeze](../research/reliability/results/freeze.json), the saved [parameters](../research/reliability/results/model.json) and [maps](../research/reliability/results/maps.bin), then replays the [scores](../research/reliability/results/score.json). An existing score file must match exactly. Inside the tight report the label `shuffle001` refers to the fit named `tight001`, and likewise for the other seeds.
- `node scripts/reliability-diagnostics.mjs` prints the tables. `node --test tests/reliability.test.mjs` independently reconstructs the issued map scores, earlier selections and shuffle decisions. `cargo test --release --locked --manifest-path research/reliability/Cargo.toml` runs the Rust tests.
