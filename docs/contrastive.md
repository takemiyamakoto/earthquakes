# What finer depth geometry adds to earthquake location forecasts

**Neither task passed the consistency test.** The selected static forecast was identical to the shared depth summary. For active sequences, the new forecast assigned more probability to observed locations on average than improved history and fixed depth did in both years. It caught 11 fewer follow-ups than history and seven fewer than fixed depth. The overwhelming majority of the active log improvement over the summary came from recalibrating distance with information available to every shuffled competitor.

The [design](../research/contrastive/design.json) and forecasts were frozen before this replay. The project has already examined 2024–2025 repeatedly, so the results remain exploratory. We tested where an event or a matched follow-up fell. No result establishes a geological cause, a unique fault surface or a future event time. The live forecast and registered experiments are unchanged.

## Primary comparison

A hit falls in the highest-probability 5% of area. On the static map that is 3,667 out of 73,336 cells. On an active sequence it is five out of 100 equal-area tiles within 100 km of a known start. We scored all 6,382 M4.8+ events on one static map and 854 matched follow-ups from 2,765 eligible starts. Higher mean natural log probability is better. The two tasks have different spatial units.

### Both years combined

| Forecast | Map hits | Map mean log | Active hits | Active mean log |
| --- | ---: | ---: | ---: | ---: |
| Selected real depths | 5698 | -8.196628 | 273 | -3.846340 |
| Improved history | 5696 | -8.212305 | 284 | -3.862637 |
| Fixed 30 km | 5694 | -8.210964 | 280 | -3.865679 |
| Shared summary | 5698 | -8.196628 | 281 | -3.854148 |
| Original median | 5698 | -8.196628 | 273 | -3.846374 |
| Quadrant median | 5698 | -8.196628 | 273 | -3.846345 |

“Real” means the forecast trained with the observed arrangement of earlier reported depths, including its option to retain the shared summary. Each alternative underwent the same fitting and selection procedure. Original shuffles preserve cell, decade and magnitude class. Tight shuffles additionally preserve the quadrant within each cell. Each set has 999 members. The medians in each column are computed independently.

**Static maps.** Selection kept the summary for real depths and 938 original and 936 tighter shuffles. Those forecasts tied exactly. The two extra hits over history and four over fixed depth are already present in the shared summary. Full-strength results below isolate what happened when the added correction was forced on.

**Active sequences.** The real forecast gained three hits and lost 11 relative to the summary. It gained 16 and lost 27 relative to history. The model beat the original shuffle median on mean log probability by 0.000034 and the tighter median by about 0.000005. Both shuffle medians tied the real hit count. The paired block ranges for both log differences against the shuffle means include zero.

In the next two tables, history, fixed and median are hit counts. The three win columns count individual shuffles strictly beaten by real geometry. “On both” requires both gains against the same assignment.

### Static maps

| Year and control set | Cases | Real hits | History | Fixed | Median | Beaten on hits | On log | On both | Hit ties | Log ties |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Pooled original | 6382 | 5698 | 5696 | 5694 | 5698 | 23 | 43 | 15 | 975 | 938 |
| 2024 original | 2678 | 2431 | 2430 | 2429 | 2431 | 0 | 33 | 0 | 999 | 938 |
| 2025 original | 3704 | 3267 | 3266 | 3265 | 3267 | 23 | 43 | 15 | 975 | 938 |
| Pooled tight | 6382 | 5698 | 5696 | 5694 | 5698 | 14 | 42 | 9 | 983 | 936 |
| 2024 tight | 2678 | 2431 | 2430 | 2429 | 2431 | 0 | 35 | 0 | 996 | 936 |
| 2025 tight | 3704 | 3267 | 3266 | 3265 | 3267 | 16 | 45 | 10 | 982 | 936 |

### Active sequences

| Year and control set | Cases | Real hits | History | Fixed | Median | Beaten on hits | On log | On both | Hit ties | Log ties |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Pooled original | 854 | 273 | 284 | 280 | 273 | 0 | 845 | 0 | 801 | 0 |
| 2024 original | 430 | 136 | 145 | 145 | 136 | 0 | 987 | 0 | 813 | 0 |
| 2025 original | 424 | 137 | 139 | 135 | 137 | 0 | 133 | 0 | 987 | 0 |
| Pooled tight | 854 | 273 | 284 | 280 | 273 | 30 | 640 | 18 | 966 | 0 |
| 2024 tight | 430 | 136 | 145 | 145 | 136 | 30 | 999 | 30 | 966 | 0 |
| 2025 tight | 424 | 137 | 139 | 135 | 137 | 0 | 2 | 0 | 999 | 0 |

### Annual mean log probability

| Task and year | Real | History | Fixed | Summary | Original median | Quadrant median |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| static 2024 | -8.080801 | -8.090921 | -8.087497 | -8.080801 | -8.080801 | -8.080801 |
| static 2025 | -8.280370 | -8.300066 | -8.300230 | -8.280370 | -8.280370 | -8.280370 |
| active 2024 | -3.845972 | -3.860053 | -3.863392 | -3.855529 | -3.846087 | -3.846056 |
| active 2025 | -3.846713 | -3.865257 | -3.867999 | -3.852747 | -3.846667 | -3.846638 |

### Joint wins against the same assignments

| Steps and comparison | All four pooled | Pooled and in both years | Pass |
| --- | ---: | ---: | ---: |
| Selected original | 0 | 0 | No |
| Selected tight | 0 | 0 | No |
| Full original | 0 | 0 | No |
| Full tight | 1 | 0 | No |

“All four” requires higher hits and log probability for both tasks against the same assignment. No selected forecast pair achieved that even once. No task swept either set of 999. Both failed the less demanding requirement of 950 pooled wins per metric as well.

### Change from the previous experiment

| Task and strength | Hits before | Hits now | Log change | Original log wins before | Now | Tight log wins before | Now |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| static selected | 5698 | 5698 | 0.0000000 | 0 | 43 | 0 | 42 |
| static full | 5697 | 5697 | +0.0157934 | 0 | 749 | 0 | 818 |
| active selected | 277 | 273 | +0.0019606 | 28 | 845 | 129 | 640 |
| active full | 276 | 273 | +0.0015636 | 173 | 845 | 151 | 640 |

The [previous experiment](reliability.md) used the same controls and events. The selected active model improved by 0.001961 mean log units but lost four hits. Its pooled log rank rose from 28 to 845 wins against original shuffles and from 129 to 640 against tighter ones. The full static correction recovered 0.015793 log units with no hit change. Several parts of the model changed together, so the comparison cannot attribute the combined change to one intervention.

## How the earlier forecasts chose the steps

Each nonzero step had to gain total log probability overall and in both historical reporting groups. It also had to improve log probability in a strict majority of selection years, without losing hits overall. Among qualifying candidates the one with the most hits won, with higher log score breaking ties. At least two earlier selection years were required. Active steps give the distance multiplier first and direction second. The table compares candidates with the shared summary on the five selection years. Log changes are totals across those years.

### Earlier selection

| Task and steps | Hit change | Total log gain | Low default | High default | Years gaining log | Chosen |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| map 0 | 0 | 0.00000 | 0.00000 | 0.00000 | 0 / 5 | Yes |
| map 0.5 | -8 | +2.65463 | +1.55780 | +1.07737 | 5 / 5 |  |
| map 1 | -10 | +4.97888 | +2.84295 | +2.09729 | 4 / 5 |  |
| active 0 / 0 | 0 | 0.00000 | 0.00000 | 0.00000 | 0 / 5 |  |
| active 0 / 0.5 | +1 | +0.32716 | +0.19364 | +0.13368 | 4 / 5 |  |
| active 0 / 1 | 0 | +0.61629 | +0.35824 | +0.25837 | 4 / 5 |  |
| active 0.5 / 0 | +3 | +22.87027 | +10.62102 | +12.07093 | 5 / 5 |  |
| active 0.5 / 0.5 | +3 | +23.19743 | +10.81466 | +12.20461 | 5 / 5 |  |
| active 0.5 / 1 | +3 | +23.48656 | +10.97926 | +12.32931 | 5 / 5 |  |
| active 1 / 0 | +7 | +39.75194 | +17.98452 | +21.42632 | 5 / 5 |  |
| active 1 / 0.5 | +9 | +40.07909 | +18.17817 | +21.56000 | 5 / 5 |  |
| active 1 / 1 | +10 | +40.36823 | +18.34277 | +21.68470 | 5 / 5 | Yes |

**Static maps had two reasons to keep the summary.** Half and full corrections improved total log probability but lost eight and ten hits respectively. They also faced a separate review on the five reliability years. Protecting regional mass improved total log score by 2.51 but lost 0.55 in regions with many historical default depths. Allowing probability to move between regions lost 18.21 against the summary in those regions. Neither passed. These checks used the region's earlier reporting practices. No outcome depths were available to the models.

### Earlier static reporting checks

| Comparison | Total log gain | Low default | High default | Years gaining log |
| --- | ---: | ---: | ---: | ---: |
| Protected vs summary | +2.51304 | +3.06037 | -0.54911 | 3 / 5 |
| Free vs protected | +18.67159 | +36.78170 | -17.66520 | 4 / 5 |
| Free vs summary | +21.18463 | +39.84207 | -18.21431 | 4 / 5 |

**Active sequences selected both corrections.** Distance alone gained seven hits and 39.75 total log units over the summary. Adding full direction increased the gains to ten hits and 40.37 log units. The combined log score improved in all five selection years. All 1,998 shuffled alternatives also selected both corrections at full strength. The active rank differences therefore arise with the same step sizes.

### Which corrections survived selection

| Fit | Eligible maps | Regional releases | Map used | Distance used | Direction used | Both active |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Real | 0 | 0 | 0 | 1 | 1 | 1 |
| Original | 450 | 25 | 61 | 999 | 999 | 999 |
| Tight | 410 | 39 | 63 | 999 | 999 | 999 |

“Eligible” counts maps passing the reporting checks. “Regional releases” counts the models permitted to move probability between regions. Each must still pass step selection to change the forecast. The following rolling forecasts show the steps available after two earlier years of selection. Gains are annual totals against the shared summary.

### Annual forecasts before each update

| Year | Map step | Distance / direction | Map hit change | Map log gain | Active hit change | Active log gain |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2015 | 0 | 1 / 1 | 0 | 0.00000 | 0 | +4.11073 |
| 2016 | 0 | 1 / 1 | 0 | 0.00000 | +3 | +8.66191 |
| 2017 | 0 | 1 / 1 | 0 | 0.00000 | +2 | +6.96254 |
| 2018 | 0 | 1 / 1 | 0 | 0.00000 | +1 | -0.39874 |
| 2019 | 0 | 1 / 1 | 0 | 0.00000 | +1 | +4.58627 |
| 2020 | 0 | 1 / 1 | 0 | 0.00000 | -1 | +3.60441 |
| 2021 | 0 | 1 / 1 | 0 | 0.00000 | -2 | +1.88907 |
| 2022 | 0 | 1 / 1 | 0 | 0.00000 | -3 | +5.83556 |
| 2023 | 0 | 1 / 1 | 0 | 0.00000 | +4 | +6.89666 |

## Where the active gain came from

The common distance model used historical activity, support, reporting practices and the known start magnitude. Its additional predictors were invariant under depth reassignment. It improved mean log probability by 0.007709 over the shared depth summary. The joint model improved by 0.007808. **The common distance recalibration accounted for 98.7% of that gain.** Adding shape to the common distance model lost three hits. Relative to a refit retaining only quadrant-level geometry, the finer arrangement added just 0.00000435 mean log units, with identical 5% hits on the same cases.

### Full active model by year

| Year and set | Hits | Hit change vs summary | Mean log | Log change vs summary | Log change vs median | Beaten on hits | On log | On both |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2024 original | 136 | -4 | -3.845972 | +0.0095569 | +0.0001141 | 0 | 987 | 0 |
| 2025 original | 137 | -4 | -3.846713 | +0.0060340 | -0.0000460 | 0 | 133 | 0 |
| 2024 tight | 136 | -4 | -3.845972 | +0.0095569 | +0.0000832 | 30 | 999 | 30 |
| 2025 tight | 137 | -4 | -3.846713 | +0.0060340 | -0.0000755 | 0 | 2 | 0 |

The active full and selected comparisons are identical for the real model and all depth shuffles. The 2024 forecast beat all tighter shuffles on log probability. The 2025 forecast beat two. Relative to the tight median, the changes were +0.0000832 and −0.0000755. All 999 tied on hits in 2025.

### Distance and direction separately

| Comparison | Cases | Hits | Mean log | Over original mean | Over tight mean | Original hit wins | Original log wins | Tight hit wins | Tight log wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Distance 2024 | 430 | 136 | +0.0090832 | -0.0000186 | -0.0000238 | 0 | 271 | 0 | 38 |
| Direction 2024 | 430 | 141 | +0.0004738 | +0.0001314 | +0.0001069 | 0 | 999 | 30 | 999 |
| Distance 2025 | 424 | 139 | +0.0061542 | -0.0000215 | -0.0000134 | 0 | 258 | 0 | 129 |
| Direction 2025 | 424 | 141 | -0.0001202 | -0.0000246 | -0.0000619 | 690 | 182 | 0 | 1 |

Here and in the next table, mean log is **gain over the summary**. The two “Over” columns subtract the mean gain of the corresponding refits. Each distance-only forecast changes ring masses and retains the conditional bearings. Each direction-only forecast retains ring masses and redistributes probability within each ring. Their log gains add exactly. Their hit counts need not add.

Distance trailed the tighter mean in both years. Direction went from +0.000107 over that mean in 2024 to −0.000062 in 2025. It beat 999 tighter fits in 2024 and one in 2025. That change more than accounts for the joint reversal. A small score difference can move the real model across nearly the entire distribution when the competitors produce very similar forecasts.

### Reliability weight and magnitude checks

| Comparison | Cases | Hits | Mean log | Over original mean | Over tight mean | Original hit wins | Original log wins | Tight hit wins | Tight log wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Common distance only | 854 | 276 | +0.0077092 | 0.0000000 | 0.0000000 | 0 | 0 | 0 | 0 |
| Full joint | 854 | 273 | +0.0078079 | +0.0000339 | +0.0000044 | 0 | 845 | 30 | 640 |
| Shared weight | 854 | 273 | +0.0078037 | +0.0000343 | +0.0000025 | 0 | 846 | 30 | 586 |
| Weight one | 854 | 273 | +0.0078037 | +0.0000343 | +0.0000025 | 0 | 846 | 30 | 586 |
| Shared weight 2024 | 430 | 136 | +0.0095583 | +0.0001123 | +0.0000806 | 0 | 985 | 30 | 998 |
| Shared weight 2025 | 424 | 137 | +0.0060244 | -0.0000448 | -0.0000767 | 0 | 140 | 0 | 2 |
| Weight one 2024 | 430 | 136 | +0.0095583 | +0.0001123 | +0.0000806 | 0 | 985 | 30 | 998 |
| Weight one 2025 | 424 | 137 | +0.0060244 | -0.0000448 | -0.0000767 | 0 | 140 | 0 | 2 |
| Below M6 | 790 | 244 | +0.0092051 | +0.0000010 | +0.0000018 | 0 | 506 | 30 | 572 |
| M6 and larger | 64 | 29 | -0.0094396 | +0.0004401 | +0.0000372 | 0 | 999 | 0 | 819 |
| Inner three rings | 552 | 251 | -0.0154687 | +0.0002836 | -0.0000538 | 0 | 999 | 0 | 7 |
| Outer two rings | 302 | 22 | +0.0503531 | -0.0004226 | +0.0001108 | 0 | 4 | 30 | 995 |

The “Shared weight” comparison removes the small geometry-dependent weight adjustment, retaining geometry in the forecasts. “Weight one” takes the entire distance correction. Both gave the same results to the displayed precision, including only two tighter wins on log probability in 2025. The reversal therefore persists with the weight adjustment disabled. The joint model gained log probability over the summary on the 790 matches following starts below M6 and lost on the 64 larger starts. The wider tail gained probability on the outer 40 km while the inner three rings lost. These outcome-based splits describe how probability moved.

## What happened to static geometry at full strength?

These are diagnostics regardless of step selection. The full map keeps the regional constraint when earlier years did not support lifting it. The unguarded map removes that constraint. For active sequences, “unguarded” sets the distance weight to one. “Quadrant” refits with all finer geometry differences set to zero. “Common” omits the additional shape terms.

### Full-strength diagnostics

| Inputs or check | Map hits | Map mean log | Active hits | Active mean log |
| --- | ---: | ---: | ---: | ---: |
| summary | 5698 | -8.196628 | 281 | -3.854148 |
| quadrant | 5698 | -8.196628 | 273 | -3.846345 |
| real | 5697 | -8.196522 | 273 | -3.846340 |
| unguarded | 5701 | -8.195682 | 273 | -3.846344 |
| distance | — | — | 275 | -3.846519 |
| direction | — | — | 282 | -3.853969 |
| sharedGate | — | — | 273 | -3.846344 |
| common | — | — | 276 | -3.846439 |

The full protected map gained 0.000105 mean log probability over the summary and lost one hit. It preserved the summary's mean regional log score within 0.000000001. The unprotected version would have reached 5,701 hits with a better log score on this replay. Moving probability between regions had failed earlier reporting checks. We did not replace the selected forecast or use an unmatched comparison against protected shuffles to claim a win.

### Full-strength shuffle comparisons

| Task and set | Real hits | Median hits | Beaten on hits | Real mean log | Median log | On log | On both |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| static original | 5697 | 5698 | 23 | -8.196522 | -8.196654 | 749 | 16 |
| static tight | 5697 | 5698 | 17 | -8.196522 | -8.196677 | 818 | 13 |
| active original | 273 | 273 | 0 | -3.846340 | -3.846374 | 845 | 0 |
| active tight | 273 | 273 | 30 | -3.846340 | -3.846345 | 640 | 18 |

### Full static results by quiet status and reported depth

| Comparison | Cases | Hits | Mean log | Over original mean | Over tight mean | Original hit wins | Original log wins | Tight hit wins | Tight log wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Quiet at 10 km | 1341 | 1042 | -9.1418342 | -0.0014790 | -0.0014462 | 0 | 0 | 0 | 0 |
| Quiet excluding 10 km | 1532 | 1389 | -8.1178891 | +0.0004311 | +0.0003871 | 7 | 989 | 5 | 992 |
| Clustered at 10 km | 1635 | 1434 | -8.4575836 | -0.0005002 | -0.0004340 | 46 | 156 | 36 | 175 |
| Clustered excluding 10 km | 1874 | 1832 | -7.3565900 | +0.0016099 | +0.0016441 | 0 | 996 | 0 | 995 |

For this static table, mean log is absolute. The next table compares the same predictions with each matched control on the same subset.

### Full static differences by reporting and activity

| Sample | Hits vs history | Log vs history | Hits vs fixed | Log vs fixed | Hits vs summary | Log vs summary |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Quiet at 10 km | +2 | +0.0381612 | +3 | +0.0362430 | 0 | -0.0014402 |
| Other quiet | -6 | -0.0314999 | -4 | -0.0290141 | -1 | +0.0001864 |
| Clustered at 10 km | +5 | +0.0380521 | +4 | +0.0387448 | 0 | -0.0006989 |
| Other clustered | 0 | +0.0189931 | 0 | +0.0131620 | 0 | +0.0018467 |

### Excluding outcomes reported at exactly 10 km

| Task and steps | Cases | Real hits | History | Fixed | Real log | History log | Fixed log | Original hit wins | Original log wins | Tight hit wins | Tight log wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Static selected | 3406 | 3222 | 3227 | 3225 | -7.700118 | -7.695300 | -7.693210 | 21 | 33 | 13 | 29 |
| Static full | 3406 | 3221 | 3227 | 3225 | -7.699018 | -7.695300 | -7.693210 | 7 | 998 | 5 | 998 |
| Active selected and full | 483 | 121 | 126 | 125 | -4.010917 | -4.035208 | -4.037998 | 0 | 869 | 30 | 999 |

Among 3,406 outcomes away from exactly 10 km, the full static correction beat 998 of each shuffle set on log probability. It beat only seven original and five tight shuffles on hits and trailed both history and fixed depth on both metrics. Among 483 active follow-ups away from 10 km, real geometry beat every tight shuffle on log probability but only 30 on hits. These differences are sensitive to reporting practice and geographic composition. The outcome depths were used only to score subsets.

### Randomized orientations

| Task and strength | Beaten on hits | Hit ties | On log | Log ties | On both |
| --- | ---: | ---: | ---: | ---: | ---: |
| static selected | 1 | 17 | 0 | 17 | 0 |
| static full | 0 | 13 | 3 | 0 | 0 |
| active selected | 0 | 0 | 18 | 0 | 0 |
| active full | 0 | 0 | 16 | 0 | 0 |

These additional comparisons count strict wins over 19 rotated fits. Rotation changes the direction of both fitted gradients at each site. It preserves their magnitudes. The selected active forecast beat 18 rotated fits on log score but every rotation caught more follow-ups.

## Robustness of the selected forecasts

### Changes in hit count by area

| Real minus reference | 2% | 4% | 5% | 6% | 10% |
| --- | ---: | ---: | ---: | ---: | ---: |
| static vs history | +18 | +8 | +2 | 0 | -7 |
| static vs fixed | +4 | +3 | +4 | -1 | 0 |
| static vs original | 0 | 0 | 0 | 0 | 0 |
| static vs tight | 0 | 0 | 0 | 0 | 0 |
| active vs history | +6 | 0 | -11 | -11 | -2 |
| active vs fixed | +8 | +2 | -7 | -7 | +4 |
| active vs original | +3 | +1 | 0 | +1 | 0 |
| active vs tight | +1 | 0 | 0 | 0 | 0 |

The two shuffle references are medians. At 2% area the active forecast caught six more follow-ups than improved history and eight more than fixed depth. That gain disappeared at the primary 5% cutoff. Choosing a smaller budget after seeing this comparison would answer a different question.

### Paired differences and 95% block ranges

| Real minus reference | Hit rate in percentage points | Mean log |
| --- | ---: | ---: |
| static vs history | +0.031 [-0.149, +0.222] | +0.015677 [+0.005451, +0.027189] |
| static vs fixed | +0.063 [-0.110, +0.247] | +0.014336 [+0.005266, +0.024918] |
| static vs summary | 0.000 [0.000, 0.000] | 0.000000 [0.000000, 0.000000] |
| static vs original mean | 0.000 [0.000, +0.001] | +0.000005 [-0.000001, +0.000010] |
| static vs tight mean | 0.000 [0.000, +0.001] | +0.000004 [-0.000002, +0.000011] |
| active vs history | -1.288 [-2.854, +0.224] | +0.016297 [+0.002807, +0.029105] |
| active vs fixed | -0.820 [-2.100, +0.373] | +0.019339 [+0.008197, +0.030180] |
| active vs summary | -0.937 [-1.792, -0.115] | +0.007808 [+0.001521, +0.014038] |
| active vs original mean | -0.023 [-0.070, 0.000] | +0.000034 [-0.000217, +0.000293] |
| active vs tight mean | +0.003 [-0.001, +0.011] | +0.000004 [-0.000114, +0.000124] |

The paired ranges use 2,000 resamples of 5° square by calendar quarter blocks including empty blocks. For active sequences the block belongs to the start. The comparisons with shuffles use the mean of paired changes, while the rank comparisons use the distribution of individual model scores. The active gain versus the summary is positive throughout the log range and negative throughout the hit-rate range.

### Reduced samples

| Subset | Outcomes | Real hits | History | Fixed | Real mean log | History | Fixed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Static quiet | 2873 | 2432 | 2435 | 2432 | -8.595252 | -8.596840 | -8.597270 |
| Static first per cell-month | 4175 | 3663 | 3661 | 3659 | -8.305039 | -8.306182 | -8.306286 |
| Static excluding 10 km | 3406 | 3222 | 3227 | 3225 | -7.700118 | -7.695300 | -7.693210 |
| Active excluding 10 km | 483 | 121 | 126 | 125 | -4.010917 | -4.035208 | -4.037998 |

### Grouping and historical reporting checks

| Subset | Cases | Weight | Real hits % | History % | Fixed % | Real mean log | History | Fixed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Equal static region-months | 6382 | 2542 | 83.19 | 83.17 | 83.11 | -8.688036 | -8.691287 | -8.690760 |
| Static high default share | 2746 | 2746 | 83.47 | 83.36 | 83.32 | -8.588278 | -8.618852 | -8.617841 |
| Static low default share | 3599 | 3599 | 94.64 | 94.67 | 94.64 | -7.831001 | -7.835200 | -7.833595 |
| Equal sequence blocks | 854 | 720 | 32.62 | 34.10 | 33.41 | -3.794836 | -3.813259 | -3.815242 |
| Isolated sequences | 624 | 624 | 32.85 | 34.62 | 33.65 | -3.758513 | -3.777425 | -3.779147 |
| Active high default share | 369 | 369 | 38.21 | 37.94 | 38.21 | -3.643733 | -3.651745 | -3.656372 |
| Active low default share | 483 | 483 | 27.33 | 29.81 | 28.78 | -3.994509 | -4.017760 | -4.019450 |

The weight column counts groups in equally weighted comparisons and outcomes otherwise. Static groups are 5° squares by month. Active groups transitively connect matched starts within 200 km and 30 days, where search windows can overlap. The isolated subset contains groups of size one. The historical reporting split requires eight earlier reports per region and uses the location of the start for sequences.

## Numerical check

### Numerical agreement with continuous ridge

| Fits | Regressions | Coefficients | Scale 1 | Scale 2 | Scale 3 | Average | Peak error of average |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Real | 80 | 745 | 1.763e-6 | 1.139e-6 | 7.083e-7 | 7.976e-7 | 6.791e-6 |
| Original | 79920 | 744255 | 1.603e-6 | 1.053e-6 | 6.538e-7 | 7.288e-7 | 1.205e-5 |
| Tight | 79920 | 744255 | 1.574e-6 | 1.040e-6 | 6.446e-7 | 7.185e-7 | 6.791e-6 |

The first three error columns and the error of the averaged coefficients are root mean square differences from the continuous solution over all newly fitted coefficients. The last column is the maximum absolute difference of the average. The third scale alone was slightly closer in root mean square error than the three-scale average. We kept the planned average. The audit verifies numerical agreement, while the score comparisons test the value of the fits.

## The eight changes

1. **Stabilize the Makoto fits.** [The affine adapter](../research/contrastive/src/stable.rs) standardizes each column of the regularized information matrix and forms an equivalent triangular regression. Opposite rows cancel the intercept. Three fits use input scales 64, 113 and 181 with response peaks 997, 1,301 and 1,499. Restore units and average the coefficients. A continuous ridge solution to the same equations measures numerical disagreement. It never supplies forecast coefficients or chooses scales.
2. **Share the distance calibration.** [The active model](../research/contrastive/src/active.rs) learns a common distance distribution from earlier matches. Its weight depends on start magnitude, historical density, sample support and local reporting practices. The training errors of that common distribution determine the shared weight. A separate five-term adjustment using fitted geometry can change it by at most 0.10 before clipping to [0, 1]. Missing geometry support leaves the original summary in place.
3. **Allow longer displacements after larger starts.** The active model fits compact and diffuse components using a decreasing and a uniform lag density over 30 days. The diffuse component mixes in area-proportional mass, increasing from zero at M5.5 to 35% at M7. Fifteen distance terms include a shared magnitude trend, the outer 40 km and four ring-specific deviations. Only training sees the follow-up delay. The forecast averages over the unobserved component and lag.
4. **Isolate finer geometry.** [The surface fit](../research/contrastive/src/spatial.rs) computes what remains after taking the expected location–depth products within each cell, decade, magnitude class and quadrant. It replaces each location vector by its group mean for those products, keeping the actual distribution of locations for the design matrix. This isolates within-group covariance. The shared surface is fitted to the expected statistics. It is identical for the real and tight assignments. Each original shuffle gets its own conditional surface. Differences in fitted depth, slope and curvature supply additional predictors.
5. **Use actual locations.** The same local quadratic is evaluated at the observed start and the 100 candidate tile centers in the start cell's tangent frame. Depth estimates are clipped to 0–700 km. The model uses changes in fitted depth and the gradient relative to travel direction. Bearing corrections redistribute mass within each of five distance rings and preserve the probability of every ring.
6. **Separate quiet events and clusters.** [The static model](../research/contrastive/src/maps.rs) estimates the quiet-event rate, expected companions per quiet start and probability a companion leaves its source cell. A quiet event has no earlier M4.8+ neighbor in 100 km and 30 days. Connected groups use those distances and times transitively within training years. A later event contributes to the latest preceding quiet member in its group, when available. Departures use a 90 km Gaussian kernel out to 200 km, weighted by the square root of one plus the destination's historical count. The model corrects the summary by the ratio of expected total intensity with and without the fitted effects. No future cluster label enters the issued map.
7. **Protect regional probability.** The static map retains the shared summary's total probability in each 5° square unless moving mass improves both the protected forecast and the summary on earlier reliability years. Both comparisons must gain overall and in each historical reporting group and win on log score in a strict majority of those years. At least two earlier years are required. If regional changes fail, the protected map must independently pass against the summary to be eligible.
8. **Account for default reporting.** Earlier M4+ reports from 1973 onward estimate the local default-depth share with eight reports of shrinkage toward the global share. Default depths are excluded from the geometry. Static fits discount residual features with weak support or many default depths and remove reporting-group intercepts during fitting. The active model includes the local default share directly. High and low reporting groups have at least eight reports per 5° square. High means at least half are default depths. Unknown regions remain in overall scores. The exact-10 km sensitivity uses the recorded outcome depth only after forecasting.

## Training and scoring

The [experiment design](../research/contrastive/design.json) specifies all steps and comparison rules. The [training code](../research/contrastive/src/train.rs) rebuilds the earlier two-year forecasts used in [Boundary](boundary.md) and verifies the resulting shared coefficients. Geometry uses every eligible report from cells centered within 150 km of the query cell with Gaussian weights at 100 km scale. Every contributing cell gets a constant weight, so either shuffle preserves the patch's weighted depth distribution. Both use 999 seeds from 800001 through 800999 on separate streams. The first preserves cell, decade and magnitude class split at M4.8. The second also preserves the geographical quadrant of each cell. The 19 auxiliary controls rotate gradients at each site by an angle held fixed through time.

The 20 annual training windows include 65,251 M4.8+ map events and 8,032 matches whose 30-day horizon closes before the next annual update. Each forecast precedes that year's update. The learned corrections use ten slope years (2004–2009, 2012, 2015, 2018 and 2021), five reliability years (2010, 2013, 2016, 2019 and 2022) and five separate selection years (2011, 2014, 2017, 2020 and 2023). The earlier shared forecasts keep their original two-year issue schedule.

The [replay](../research/contrastive/src/evaluate.rs) scores every event on the same fixed map. An eligible start is a quiet event with a complete 30-day window inside the evaluation pair. A later M4.8+ event within 100 km and 30 days goes to the most recent eligible unmatched start. Each start receives at most one follow-up. Active cases use the year of the start, including across New Year. Inputs exclude both actual depths, the follow-up location and its delay. Earlier and later matches use the same matching rule. The annual training cutoff is stricter about complete horizons.

A consistent win requires more 5% hits and greater mean log probability than improved history, fixed depth and each shuffle median, pooled and in each year. The same comparisons must hold after dropping each longitude sector, excluding exact-10 km outcomes, in both reporting groups and, for maps, among quiet events and first events per cell-month. The rule also requires strict hit wins at four of five area budgets against each comparator and at least 950 pooled wins on each metric against each set of 999. Ties never count. A literal sweep and the number of assignments beaten simultaneously are separate checks.

## Reproduction

Use Node 24, Python 3, Rust 1.94 or newer, the verified historical inputs and the Makoto revision pinned by [the setup script](../scripts/setup-makoto.sh). This run used a clean copy of the pinned source in a separate training workspace without the evaluation catalog. The main dependency checkout had unrelated changes and was left intact.

- `npm run contrastive` rebuilds the inputs and fits, checks the saved model and maps byte for byte and replays them. The [freeze](../research/contrastive/results/freeze.json) covers the design, sources, shared references, catalog digest and issued forecasts. On a different platform, the strict floating-point comparisons may stop a rebuild.
- `npm run contrastive:score` checks the freeze and replays the saved [parameters](../research/contrastive/results/model.json) and [maps](../research/contrastive/results/maps.bin) into the [scores](../research/contrastive/results/score.json). An existing score must match exactly. In the tighter score tables, shuffle001 denotes the fit tight001, and so on. An isolated source tree with the same verified inputs can be specified with `CONTRASTIVE_WORKSPACE` for scoring.
- `node scripts/contrastive-diagnostics.mjs` prints the tables. `node --test tests/contrastive.test.mjs` checks the selections, forecasts, paired comparisons and reported ranks. `cargo test --release --locked --manifest-path research/contrastive/Cargo.toml` runs the Rust tests.
