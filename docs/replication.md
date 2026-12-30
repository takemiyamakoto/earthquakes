# Can fine depth geometry win on both location tasks?

**No.** On 2024–2025 the selected forecasts beat improved history and fixed 30 km on mean log probability in each year on both tasks. The static map used the shared summary without any extra geometry. The active forecast found 279 follow-ups, five fewer than history and one fewer than fixed depth. Neither selected forecast beat a single one of the 1,998 retrained shuffles on both primary metrics pooled.

The strongest result was the **full static correction**. It reached 5,701 hits and beat 991 original and 997 tighter shuffles on log probability. Earlier years had rejected this correction. Its hit count fell short of the required permutation ranks and its paired ranges against the shuffle means include zero. This previously inspected period is exploratory. The results concern recorded locations and fitted surfaces, with no inference about a future event or a physical cause.

## Primary comparison

A hit uses the highest probability 5% of area. We scored 6,382 M4.8+ epicenters on one fixed map and 854 matched follow-ups among 2,765 eligible sequence starts. Higher mean natural log probability is better. Each set has 999 independently fitted controls. The original set preserves cell, decade and magnitude class. The tight set also preserves the quadrant of the cell. “On both” requires strict wins for hits and mean log probability against the same assignment. Medians are computed separately for each score.

### Both years combined

| Forecast | Map hits | Map mean log | Active hits | Active mean log |
| --- | ---: | ---: | ---: | ---: |
| Selected real depths | 5698 | -8.196628 | 279 | -3.844908 |
| Improved history | 5696 | -8.212305 | 284 | -3.862637 |
| Fixed 30 km | 5694 | -8.210964 | 280 | -3.865679 |
| Shared summary | 5698 | -8.196628 | 281 | -3.854148 |
| Original median | 5698 | -8.196628 | 280 | -3.844865 |
| Quadrant median | 5698 | -8.196628 | 280 | -3.844865 |

### Static maps

| Year and control set | Cases | Real hits | History | Fixed | Median | Beaten on hits | On log | On both | Hit ties | Log ties |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Pooled original | 6382 | 5698 | 5696 | 5694 | 5698 | 0 | 8 | 0 | 994 | 979 |
| 2024 original | 2678 | 2431 | 2430 | 2429 | 2431 | 0 | 5 | 0 | 995 | 979 |
| 2025 original | 3704 | 3267 | 3266 | 3265 | 3267 | 1 | 8 | 0 | 996 | 979 |
| Pooled tight | 6382 | 5698 | 5696 | 5694 | 5698 | 1 | 10 | 0 | 994 | 978 |
| 2024 tight | 2678 | 2431 | 2430 | 2429 | 2431 | 0 | 8 | 0 | 996 | 978 |
| 2025 tight | 3704 | 3267 | 3266 | 3265 | 3267 | 1 | 11 | 0 | 997 | 978 |

### Active sequences

| Year and control set | Cases | Real hits | History | Fixed | Median | Beaten on hits | On log | On both | Hit ties | Log ties |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Pooled original | 854 | 279 | 284 | 280 | 280 | 0 | 3 | 0 | 34 | 0 |
| 2024 original | 430 | 138 | 145 | 145 | 138 | 3 | 966 | 2 | 828 | 0 |
| 2025 original | 424 | 141 | 139 | 135 | 142 | 1 | 0 | 0 | 53 | 0 |
| Pooled tight | 854 | 279 | 284 | 280 | 280 | 1 | 0 | 0 | 40 | 0 |
| 2024 tight | 430 | 138 | 145 | 145 | 138 | 4 | 961 | 3 | 820 | 0 |
| 2025 tight | 424 | 141 | 139 | 135 | 142 | 0 | 0 | 0 | 52 | 0 |

### Annual mean log probability

| Task and year | Real | History | Fixed | Summary | Original median | Quadrant median |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| static 2024 | -8.080801 | -8.090921 | -8.087497 | -8.080801 | -8.080801 | -8.080801 |
| static 2025 | -8.280370 | -8.300066 | -8.300230 | -8.280370 | -8.280370 | -8.280370 |
| active 2024 | -3.845266 | -3.860053 | -3.863392 | -3.855529 | -3.845288 | -3.845288 |
| active 2025 | -3.844545 | -3.865257 | -3.867999 | -3.852747 | -3.844437 | -3.844437 |

The static forecast tied 979 original and 978 tighter shuffles on log probability. It caught two more events than history and four more than fixed depth. Those gains were already in the summary. The active forecast missed seven more follow-ups than either baseline in 2024, then caught two more than history and six more than fixed depth in 2025. The 2025 log score beat neither family of shuffles even once.

### Joint wins against the same assignments

| Steps and comparison | All four pooled | Pooled and in both years | Pass |
| --- | ---: | ---: | ---: |
| Selected original | 0 | 0 | No |
| Selected tight | 0 | 0 | No |
| Full original | 0 | 0 | No |
| Full tight | 0 | 0 | No |

### Consistency across both years for each metric

| Forecast and controls | Hits pooled and both years | Log pooled and both years | Both metrics pooled and both years |
| --- | ---: | ---: | ---: |
| Selected static original | 0 | 1 | 0 |
| Selected static tight | 0 | 3 | 0 |
| Selected active original | 0 | 0 | 0 |
| Selected active tight | 0 | 0 | 0 |
| Full static original | 530 | 953 | 510 |
| Full static tight | 496 | 973 | 481 |
| Full active original | 0 | 0 | 0 |
| Full active tight | 0 | 0 | 0 |

### Change from the previous experiment

| Task and strength | Hits before | Hits now | Log change | Original log wins before | Now | Tight log wins before | Now |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| static selected | 5698 | 5698 | 0.0000000 | 43 | 8 | 42 | 10 |
| static full | 5697 | 5701 | +0.0011659 | 749 | 991 | 818 | 997 |
| active selected | 273 | 279 | +0.0014323 | 845 | 3 | 640 | 0 |
| active full | 273 | 278 | +0.0014003 | 845 | 1 | 640 | 0 |

The comparison above uses [the previous experiment](contrastive.md) with the same held-out events and baselines. The new selected active forecast caught six more events and gained 0.001432 in mean log probability. Its competitors also improved. On pooled log probability the number of original shuffles beaten fell from 845 to three, and tighter wins fell from 640 to zero.

## What earlier years selected

**Static maps kept the shared summary.** The movement fit saw 9,271 historical transfers. The membership fit included 14,693 candidate cell-years, of which 13,185 were empty. In the five reliability years, the pooled model gained 19.46 total log units in areas with fewer default-depth reports and lost 14.60 in areas with many. It gained overall in two of five years. That failed the regional check. The separate calibration against the training permutations also assigned zero final weight to the static change. All three calibrated static choices tied over the five selection years.

**Active forecasts selected both calibrated changes and the fifth-tile fit.** The earlier comparisons with training shuffles retained 61.2% of the geometric distance correction and 63.2% of the bearing correction. These percentages apply to changes from the common distance distribution and summary bearing, respectively. They are not shares of the total forecast probability. The final candidate uses a full step of each of those calibrated changes, followed by the fifth-tile fit. The latter trained on 138 outcomes that had ranked fifth through seventh on earlier forecasts.

On the five selection years, common plus geometric distance alone gained nine hits and 41.237 total log units over the summary. Adding calibrated direction kept those nine hits and raised the log gain to 41.306. Adding the fifth-tile adjustment raised the hit gain to eleven and reduced the log gain to 41.277. The selection rule prioritizes hits among candidates satisfying the log checks. No 2024 or 2025 scores entered that choice.

### Earlier selection

| Task and steps | Hit change | Total log gain | Low default | High default | Years gaining log | Chosen |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| map 0 | 0 | 0.00000 | 0.00000 | 0.00000 | 0 / 5 | Yes |
| map 0.5 | 0 | 0.00000 | 0.00000 | 0.00000 | 0 / 5 |  |
| map 1 | 0 | 0.00000 | 0.00000 | 0.00000 | 0 / 5 |  |
| active 0 / 0 | 0 | 0.00000 | 0.00000 | 0.00000 | 0 / 5 |  |
| active 0 / 0.5 | 0 | +0.03497 | +0.02232 | +0.01265 | 4 / 5 |  |
| active 0 / 1 | 0 | +0.06918 | +0.04402 | +0.02516 | 4 / 5 |  |
| active 0.5 / 0 | +4 | +23.57644 | +10.25415 | +13.11978 | 5 / 5 |  |
| active 0.5 / 0.5 | +4 | +23.61141 | +10.27647 | +13.13243 | 5 / 5 |  |
| active 0.5 / 1 | +4 | +23.64562 | +10.29817 | +13.14494 | 5 / 5 |  |
| active 1 / 0 | +9 | +41.23658 | +17.45111 | +23.40028 | 5 / 5 |  |
| active 1 / 0.5 | +9 | +41.27155 | +17.47343 | +23.41293 | 5 / 5 |  |
| active 1 / 1 | +9 | +41.30576 | +17.49513 | +23.42544 | 5 / 5 |  |
| active 0.5 / 0.5 + fifth | +2 | +23.58874 | +10.25307 | +13.13315 | 5 / 5 |  |
| active 0.5 / 1 + fifth | +2 | +23.62207 | +10.27459 | +13.14497 | 5 / 5 |  |
| active 1 / 0.5 + fifth | +11 | +41.24244 | +17.45281 | +23.40443 | 5 / 5 |  |
| active 1 / 1 + fifth | +11 | +41.27726 | +17.47571 | +23.41636 | 5 / 5 | Yes |

### Earlier static reporting checks

| Comparison | Total log gain | Low default | High default | Years gaining log |
| --- | ---: | ---: | ---: | ---: |
| Protected vs summary | +3.29651 | +4.07731 | -0.78422 | 3 / 5 |
| Pooled vs protected | +1.56645 | +15.38338 | -13.81693 | 2 / 5 |
| Pooled vs summary | +4.86296 | +19.46069 | -14.60116 | 2 / 5 |

### Earlier training against independent permutations

| Component | Original slope | Tight slope | Years with positive gradient | Sectors with positive gradient | Final weight |
| --- | ---: | ---: | ---: | ---: | ---: |
| Map | -3.92347 | -3.97668 | 1/5 and 1/5 | 1/6 and 1/6 | 0.00000 |
| Distance | +13.73463 | +13.89799 | 3/4 and 3/4 | 3/6 and 3/6 | 0.61237 |
| Direction | +8.27103 | +8.09999 | 3/5 and 3/5 | 4/6 and 4/6 | 0.63246 |

### Which corrections survived selection

| Fit | Eligible maps | Map used | Common distance used | 3D distance used | Direction used | Fifth-tile fit used |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Real | 0 | 0 | 1 | 1 | 1 | 1 |
| Original | 363 | 25 | 999 | 536 | 247 | 542 |
| Tight | 336 | 29 | 999 | 511 | 280 | 553 |

### Annual forecasts before each update

| Year | Map step | Distance / direction | Map hit change | Map log gain | Active hit change | Active log gain |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2015 | 0 | 1 / 1 + fifth | 0 | 0.00000 | +3 | +3.84058 |
| 2016 | 0 | 1 / 1 + fifth | 0 | 0.00000 | +2 | +9.26376 |
| 2017 | 0 | 1 / 1 + fifth | 0 | 0.00000 | +1 | +6.35860 |
| 2018 | 0 | 1 / 1 + fifth | 0 | 0.00000 | +1 | +0.20578 |
| 2019 | 0 | 1 / 1 + fifth | 0 | 0.00000 | +1 | +4.95656 |
| 2020 | 0 | 1 / 1 + fifth | 0 | 0.00000 | -2 | +3.95859 |
| 2021 | 0 | 1 / 1 + fifth | 0 | 0.00000 | -1 | +3.50479 |
| 2022 | 0 | 1 / 1 + fifth | 0 | 0.00000 | -5 | +5.14470 |
| 2023 | 0 | 1 / 1 + fifth | 0 | 0.00000 | +5 | +7.69788 |

The two training-shuffle slopes are raw Makoto estimates. The final weight follows clipping, the year and sector discounts and taking the lower weight. The first reliability year supplied no distance contrast because the common distance gate had not yet been trained. Counts of map steps refer to selected nonzero steps. A later zero weight can still bring the issued probability back to the summary.

## What full geometry changed

The following diagnostic bypasses the final shrinkage and step choice on every assignment. The static probability still uses the earlier regional pooling fit. Active probabilities use both corrections and the fifth-tile adjustment. The comparison of unrefined with full uses the same distance and bearing forecasts. The calibrated row puts the two-ensemble weights back at the unit step. The raw and shared distance gates are shown before the fifth-tile fit.

### Full-strength diagnostics

| Inputs or check | Map hits | Map mean log | Active hits | Active mean log |
| --- | ---: | ---: | ---: | ---: |
| summary | 5698 | -8.196628 | 281 | -3.854148 |
| quadrant | 5698 | -8.196628 | 280 | -3.844865 |
| real | 5701 | -8.195356 | 278 | -3.844940 |
| unguarded | 5701 | -8.195281 | 279 | -3.844949 |
| distance | — | — | 280 | -3.844961 |
| direction | — | — | 281 | -3.854133 |
| sharedGate | — | — | 279 | -3.844949 |
| common | — | — | 280 | -3.844865 |
| unrefined | — | — | 279 | -3.844946 |
| calibrated | 5698 | -8.196628 | 279 | -3.844908 |

### Full-strength shuffle comparisons

| Task and set | Real hits | Median hits | Beaten on hits | Real mean log | Median log | On log | On both |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| static original | 5701 | 5698 | 892 | -8.195356 | -8.196497 | 991 | 884 |
| static tight | 5701 | 5698 | 894 | -8.195356 | -8.196555 | 997 | 892 |
| active original | 278 | 280 | 0 | -3.844940 | -3.844867 | 1 | 0 |
| active tight | 278 | 280 | 0 | -3.844940 | -3.844866 | 0 | 0 |

### Full static correction by year

| Year and set | Hits | Mean log | Hit wins | Log wins | Won both | Hit ties | Log ties |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2024 original | 2432 | -8.080282 | 602 | 966 | 585 | 361 | 0 |
| 2025 original | 3269 | -8.278555 | 865 | 986 | 852 | 61 | 0 |
| 2024 tight | 2432 | -8.080282 | 581 | 980 | 569 | 387 | 0 |
| 2025 tight | 3269 | -8.278555 | 851 | 992 | 845 | 87 | 0 |

### Full static changes and 95% block ranges

| Reference | Hit rate in percentage points | Mean log |
| --- | ---: | ---: |
| history | +0.078 [-0.110, +0.288] | +0.016949 [+0.006131, +0.029244] |
| fixed | +0.110 [-0.077, +0.325] | +0.015607 [+0.005794, +0.026672] |
| summary | +0.047 [-0.034, +0.171] | +0.001271 [-0.000441, +0.002899] |
| original mean | +0.043 [-0.029, +0.149] | +0.001146 [-0.000429, +0.002676] |
| tight mean | +0.042 [-0.032, +0.150] | +0.001190 [-0.000408, +0.002726] |

The full map improved on both baselines in both years. Its three extra hits relative to the summary came entirely from the net gain on events reported at exactly 10 km. Only 510 original and 481 tighter assignments lost to it on both metrics in each year and pooled. Replacing the selected map after reviewing these scores would invalidate the comparison.

## Active sequences

**The shared recalibration accounts for the active improvement.** Common distance alone reached 280 hits and −3.844865 mean log probability. The selected forecast lost one hit and 0.000043 log units to it. The active model placed 254 follow-ups in its first four tiles, two more than history. History gained seven more from tile five. At full strength the fifth-tile adjustment improved log probability slightly and lost one hit.

### What the fifth position added

| Forecast | Top four hits | Fifth alone | Top five hits | Mean log |
| --- | ---: | ---: | ---: | ---: |
| Selected | 254 | 25 | 279 | -3.8449079 |
| History | 252 | 32 | 284 | -3.8626367 |
| Fixed | 250 | 30 | 280 | -3.8656793 |
| Summary | 254 | 27 | 281 | -3.8541481 |
| Full before fifth | 254 | 25 | 279 | -3.8449458 |
| Full after fifth | 254 | 24 | 278 | -3.8449399 |

### Fifth tile at full strength

| Comparison | Cases | Hits | Mean log | Over original mean | Over tight mean | Original hit wins | Original log wins | Tight hit wins | Tight log wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Before in 2024 | 430 | 138 | +0.0102312 | -0.0000080 | -0.0000089 | 0 | 291 | 0 | 238 |
| Before in 2025 | 424 | 141 | +0.0081588 | -0.0001510 | -0.0001512 | 0 | 0 | 0 | 0 |
| Before pooled | 854 | 279 | +0.0092023 | -0.0000790 | -0.0000795 | 0 | 0 | 0 | 0 |
| After pooled | 854 | 278 | +0.0092082 | -0.0000736 | -0.0000740 | 0 | 1 | 0 | 0 |

### Full active model by year

| Year and set | Hits | Hit change vs summary | Mean log | Log change vs summary | Log change vs median | Beaten on hits | On log | On both |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2024 original | 137 | -3 | -3.845272 | +0.0102574 | +0.0000170 | 0 | 823 | 0 |
| 2025 original | 141 | 0 | -3.844603 | +0.0081442 | -0.0001655 | 1 | 0 | 0 |
| 2024 tight | 137 | -3 | -3.845272 | +0.0102574 | +0.0000163 | 1 | 813 | 0 |
| 2025 tight | 141 | 0 | -3.844603 | +0.0081442 | -0.0001650 | 0 | 0 | 0 |

### Did the direction reversal persist?

Yes. On its own the full direction correction beat every member of both families on both scores in 2024 and beat none in 2025. Only six of the 854 starts changed their top-five tiles relative to the summary, one replacement apiece. The mean log gain over the tighter shuffles inside 80 km was positive in both years. The outermost ring contributed 99.3% of the swing in the annual mean log gap after weighting by its 82 cases in each year. The earlier damping gave this ring 39% of its axial weight and 48% of its signed weight. Actual displacement is used solely to describe errors after issuance.

In the tables below, mean log is gain over the shared forecast. The next two columns give the difference from each set's mean. Distance and direction log gains add up before the fifth-tile correction. Their hit differences need not add up.

### Distance and direction separately

| Comparison | Cases | Hits | Mean log | Over original mean | Over tight mean | Original hit wins | Original log wins | Tight hit wins | Tight log wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Distance 2024 | 430 | 138 | +0.0101603 | -0.0000787 | -0.0000796 | 0 | 1 | 0 | 0 |
| Direction 2024 | 430 | 141 | +0.0000709 | +0.0000707 | +0.0000707 | 999 | 999 | 999 | 999 |
| Distance 2025 | 424 | 142 | +0.0082000 | -0.0001096 | -0.0001098 | 0 | 0 | 0 | 1 |
| Direction 2025 | 424 | 140 | -0.0000412 | -0.0000414 | -0.0000414 | 0 | 0 | 0 | 0 |

### Bearing at long and short distances

| Comparison | Cases | Hits | Mean log | Over original mean | Over tight mean | Original hit wins | Original log wins | Tight hit wins | Tight log wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 80–100 km in 2024 | 82 | 9 | +0.0003513 | +0.0003518 | +0.0003516 | 0 | 999 | 0 | 999 |
| 80–100 km in 2025 | 82 | 10 | -0.0002290 | -0.0002289 | -0.0002291 | 0 | 0 | 0 | 0 |
| Under 80 km in 2024 | 348 | 132 | +0.0000048 | +0.0000045 | +0.0000046 | 999 | 978 | 999 | 971 |
| Under 80 km in 2025 | 342 | 130 | +0.0000038 | +0.0000036 | +0.0000037 | 0 | 950 | 0 | 950 |

### Direction weights carried into the replay

| Range | Axis weight | Polarity weight | Axis years positive | Polarity years positive |
| --- | ---: | ---: | ---: | ---: |
| 0–20 km | 0.2595 | 0.6427 | 2 / 5 | 4 / 5 |
| 20–40 km | 0.2106 | 0.3425 | 3 / 5 | 3 / 5 |
| 40–60 km | 0.6935 | 0.8200 | 4 / 5 | 4 / 5 |
| 60–80 km | 0.5437 | 0.6796 | 5 / 5 | 4 / 5 |
| 80–100 km | 0.3939 | 0.4820 | 3 / 5 | 3 / 5 |

### Reliability weight and magnitude checks

| Comparison | Cases | Hits | Mean log | Over original mean | Over tight mean | Original hit wins | Original log wins | Tight hit wins | Tight log wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Common distance only | 854 | 280 | +0.0092828 | 0.0000000 | 0.0000000 | 0 | 0 | 0 | 0 |
| Full joint | 854 | 278 | +0.0092082 | -0.0000736 | -0.0000740 | 0 | 1 | 0 | 0 |
| Shared weight | 854 | 279 | +0.0091995 | -0.0000836 | -0.0000839 | 0 | 0 | 0 | 0 |
| Weight one | 854 | 279 | +0.0091995 | -0.0000836 | -0.0000839 | 0 | 0 | 0 | 0 |
| Shared weight 2024 | 430 | 138 | +0.0102277 | -0.0000140 | -0.0000144 | 0 | 175 | 0 | 154 |
| Shared weight 2025 | 424 | 141 | +0.0081567 | -0.0001542 | -0.0001544 | 0 | 0 | 0 | 0 |
| Weight one 2024 | 430 | 138 | +0.0102277 | -0.0000140 | -0.0000144 | 0 | 175 | 0 | 154 |
| Weight one 2025 | 424 | 141 | +0.0081567 | -0.0001542 | -0.0001544 | 0 | 0 | 0 | 0 |
| Below M6 | 790 | 249 | +0.0111108 | -0.0000474 | -0.0000480 | 0 | 8 | 1 | 4 |
| M6 and larger | 64 | 29 | -0.0142761 | -0.0003981 | -0.0003948 | 0 | 0 | 0 | 0 |
| Inner three rings | 552 | 256 | -0.0162200 | +0.0002364 | +0.0002376 | 0 | 999 | 1 | 999 |
| Outer two rings | 302 | 22 | +0.0556862 | -0.0006404 | -0.0006434 | 0 | 0 | 0 | 0 |

## Sensitivity to reporting and clustering

Removing outcomes reported at exactly 10 km left 483 follow-ups. On this subset the selected active forecast beat all 999 members of each set on log probability and zero on hits. It also lost hits to both baselines. The full static correction beat both sets on log probability on the reduced sample, but fixed depth still had higher log probability. The selected static map trailed both baselines on both scores there. The exact-10 km filter is a retrospective sensitivity check. It cannot be used to decide how to forecast an individual case.

### Excluding outcomes reported at exactly 10 km

| Task and steps | Cases | Real hits | History | Fixed | Real log | History log | Fixed log | Original hit wins | Original log wins | Tight hit wins | Tight log wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Static selected | 3406 | 3222 | 3227 | 3225 | -7.700118 | -7.695300 | -7.693210 | 0 | 5 | 1 | 9 |
| Static full | 3406 | 3222 | 3227 | 3225 | -7.695105 | -7.695300 | -7.693210 | 191 | 999 | 168 | 999 |
| Active selected | 483 | 124 | 126 | 125 | -4.010299 | -4.035208 | -4.037998 | 0 | 999 | 0 | 999 |
| Active full | 483 | 124 | 126 | 125 | -4.010263 | -4.035208 | -4.037998 | 0 | 999 | 0 | 999 |

### Active differences by reported depth

| Shuffle family | Cases at 10 km | Log difference at 10 km | Other cases | Log difference on others |
| --- | ---: | ---: | ---: | ---: |
| original | 371 | -0.0002138 | 483 | +0.0000888 |
| tight | 371 | -0.0002131 | 483 | +0.0000880 |

### Full static results by quiet status and reported depth

| Comparison | Cases | Hits | Mean log | Over original mean | Over tight mean | Original hit wins | Original log wins | Tight hit wins | Tight log wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Quiet at 10 km | 1341 | 1043 | -9.1475097 | -0.0072937 | -0.0072511 | 934 | 0 | 937 | 0 |
| Quiet excluding 10 km | 1532 | 1389 | -8.1170983 | +0.0014849 | +0.0014135 | 39 | 999 | 23 | 999 |
| Clustered at 10 km | 1635 | 1436 | -8.4565296 | +0.0001588 | +0.0002809 | 895 | 595 | 902 | 694 |
| Clustered excluding 10 km | 1874 | 1833 | -7.3501243 | +0.0077709 | +0.0078399 | 790 | 999 | 797 | 999 |

### Full static differences by reporting and activity

| Sample | Hits vs history | Log vs history | Hits vs fixed | Log vs fixed | Hits vs summary | Log vs summary |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Quiet at 10 km | +3 | +0.0324857 | +4 | +0.0305675 | +1 | -0.0071157 |
| Other quiet | -6 | -0.0307091 | -4 | -0.0282233 | -1 | +0.0009772 |
| Clustered at 10 km | +7 | +0.0391061 | +6 | +0.0397989 | +2 | +0.0003551 |
| Other clustered | +1 | +0.0254589 | +1 | +0.0196278 | +1 | +0.0083124 |

### Reduced samples

| Subset | Outcomes | Real hits | History | Fixed | Real mean log | History | Fixed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Static quiet | 2873 | 2432 | 2435 | 2432 | -8.595252 | -8.596840 | -8.597270 |
| Static first per cell-month | 4175 | 3663 | 3661 | 3659 | -8.305039 | -8.306182 | -8.306286 |
| Static excluding 10 km | 3406 | 3222 | 3227 | 3225 | -7.700118 | -7.695300 | -7.693210 |
| Active excluding 10 km | 483 | 124 | 126 | 125 | -4.010299 | -4.035208 | -4.037998 |

### Grouping and historical reporting checks

| Subset | Cases | Weight | Real hits % | History % | Fixed % | Real mean log | History | Fixed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Equal static region-months | 6382 | 2542 | 83.19 | 83.17 | 83.11 | -8.688036 | -8.691287 | -8.690760 |
| Static high default share | 2746 | 2746 | 83.47 | 83.36 | 83.32 | -8.588278 | -8.618852 | -8.617841 |
| Static low default share | 3599 | 3599 | 94.64 | 94.67 | 94.64 | -7.831001 | -7.835200 | -7.833595 |
| Equal sequence blocks | 854 | 720 | 33.34 | 34.10 | 33.41 | -3.793375 | -3.813259 | -3.815242 |
| Isolated sequences | 624 | 624 | 33.49 | 34.62 | 33.65 | -3.756950 | -3.777425 | -3.779147 |
| Active high default share | 369 | 369 | 39.02 | 37.94 | 38.21 | -3.641565 | -3.651745 | -3.656372 |
| Active low default share | 483 | 483 | 27.95 | 29.81 | 28.78 | -3.993579 | -4.017760 | -4.019450 |

## Additional checks

The paired ranges below refer to the selected forecasts. Both active log differences against the named baselines are positive throughout their ranges. The paired differences against each shuffle mean span zero. The varying ranks reflect very similar forecasts evaluated on one sample of earthquakes.

### Paired differences and 95% block ranges

| Real minus reference | Hit rate in percentage points | Mean log |
| --- | ---: | ---: |
| static vs history | +0.031 [-0.149, +0.222] | +0.015677 [+0.005451, +0.027189] |
| static vs fixed | +0.063 [-0.110, +0.247] | +0.014336 [+0.005266, +0.024918] |
| static vs summary | 0.000 [0.000, 0.000] | 0.000000 [0.000000, 0.000000] |
| static vs original mean | 0.000 [0.000, 0.000] | -0.000001 [-0.000002, 0.000000] |
| static vs tight mean | 0.000 [0.000, 0.000] | 0.000000 [-0.000001, +0.000002] |
| active vs history | -0.585 [-2.021, +0.809] | +0.017729 [+0.004275, +0.030660] |
| active vs fixed | -0.117 [-1.443, +1.147] | +0.020771 [+0.009505, +0.031792] |
| active vs summary | -0.234 [-1.030, +0.571] | +0.009240 [+0.002861, +0.015608] |
| active vs original mean | -0.130 [-0.537, +0.199] | -0.000043 [-0.000139, +0.000055] |
| active vs tight mean | -0.131 [-0.538, +0.197] | -0.000043 [-0.000139, +0.000055] |

### Changes in hit count by area

| Real minus reference | 2% | 4% | 5% | 6% | 10% |
| --- | ---: | ---: | ---: | ---: | ---: |
| static vs history | +18 | +8 | +2 | 0 | -7 |
| static vs fixed | +4 | +3 | +4 | -1 | 0 |
| static vs original | 0 | 0 | 0 | 0 | 0 |
| static vs tight | 0 | 0 | 0 | 0 | 0 |
| active vs history | +4 | +2 | -5 | -9 | 0 |
| active vs fixed | +6 | +4 | -1 | -5 | +6 |
| active vs original | 0 | 0 | -1 | 0 | 0 |
| active vs tight | 0 | 0 | -1 | 0 | 0 |

### Randomized orientations

| Task and strength | Beaten on hits | Hit ties | On log | Log ties | On both |
| --- | ---: | ---: | ---: | ---: | ---: |
| static selected | 0 | 19 | 0 | 19 | 0 |
| static full | 1 | 18 | 4 | 0 | 0 |
| active selected | 1 | 2 | 14 | 0 | 1 |
| active full | 1 | 2 | 14 | 0 | 1 |

### Numerical agreement with continuous ridge

| Fits | Regressions | Coefficients | Scale 1 | Scale 2 | Scale 3 | Average | Peak error of average |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Real | 147 | 1000 | 4.318e-6 | 2.002e-6 | 1.420e-6 | 1.511e-6 | 3.268e-5 |
| Original | 146853 | 999000 | 1.948e-6 | 1.113e-6 | 7.557e-7 | 7.401e-7 | 3.212e-5 |
| Tight | 146853 | 999000 | 1.903e-6 | 1.087e-6 | 7.405e-7 | 7.172e-7 | 3.705e-5 |

## What was tested

This is an exploratory comparison on previously examined years. The 2024 and 2025 outcomes did not enter fitting, calibration, model selection or the independent training shuffles. The hypotheses themselves reflect earlier inspections of these years. A future test on unseen data would be needed for confirmation. The study concerns conditional locations. Neither a fitted sheet nor a change in log probability establishes a physical cause, a hazard estimate or the timing of a future earthquake.

The [design](../research/replication/design.json) specifies one forecast issued at the start of 2024 for the following two years. A static hit means one of the highest-scoring 3,667 of 73,336 equal-area cells. Every M4.8+ outcome counts, including repeats. An active hit means one of five of the 100 equal-area tiles around a known start. The score is the natural logarithm of the assigned cell or tile probability, averaged over the same observations for every competitor. Higher is better within each task. Ties count against a strict win.

The two tasks share the [Boundary](boundary.md) baselines. Improved history uses past activity. Fixed depth sets historical depth to 30 km. The shared summary keeps earlier depth information that survives both permutation schemes. A candidate can keep that summary unchanged. The original shuffles preserve cell, decade and magnitude class. Tighter shuffles also preserve the quadrant inside the cell. Both families use seeds 800001 through 800999 on different random streams. They preserve each fit's weighted depth histogram. A single assignment is kept consistent across historical windows. The ranks below count separately fitted alternatives on a common set of outcomes.

An eligible start has no prior M4.8+ event within 100 km and 30 days and has a complete 30-day window inside the two-year interval. A successor is assigned to the latest eligible unmatched start within that distance and time. The active task scores the known start's matched follow-up, by start year. The location model receives the start's epicenter and magnitude. It receives neither reported depth, the outcome tile, the eventual displacement nor the delay. All calibrated competitors receive identical observations. The score examines the spatial distribution conditional on a match.

### Training before 2024

The [rolling trainer](../research/replication/src/train.rs) reconstructs all 20 annual forecasts from 2004 through 2023 and verifies the shared coefficients against the earlier study. Those years provide 65,251 static events and 8,032 matched starts among 26,537 eligible starts with a full horizon before the next January. The integration keeps the original issue date of each two-year pair when assigning follow-ups. No label from an incomplete window enters the annual update.

- Slope years were 2004–2009, 2012, 2015, 2018 and 2021.
- Reliability years were 2010, 2013, 2016, 2019 and 2022. Each evaluation preceded that year's update.
- Selection years were 2011, 2014, 2017, 2020 and 2023. Their earlier predictions select strength and whether to use the fifth-tile fit. The geometry and shared forecasts are rebuilt from historical data as they become available. The target labels from selection years supply no new correction slopes.

The [geometry](../research/replication/src/spatial.rs) uses earlier M4+ reports from 1973, excluding default depths. A local fit includes whole cells with centers within 150 km and uses a 100 km Gaussian scale. The expected surface replaces location–depth products with their expected values under the quadrant shuffle. Subtracting it from each assignment's fit gives the finer spatial contrast. The expectation is identical across the real and tight assignments and recomputed for each broader assignment. Nineteen rotations and a fit with all fine contrasts removed give secondary checks. The [Makoto adapter](../research/replication/src/stable.rs) fits three rescaled versions of each regularized equation, averages restored coefficients and audits the continuous solution separately.

### Ten changes since [Contrastive](contrastive.md)

1. **Separate rapid and diffuse directions.** During slope fitting, the [active model](../research/replication/src/active.rs) uses the earlier delay, fitted rate ratio, and the class probabilities for the observed distance ring to assign fractional responsibility. At issue, each class has a distribution within every candidate ring. Its weight is integrated over the unknown delay and conditioned on that candidate ring.
2. **Split orientation and polarity.** The [angular model](../research/replication/src/active/angular.rs) compares the fitted gradient and opposite rays with the quadrant expectation. Four features are invariant when the ray reverses. Four change sign. The second set can therefore support a preference for deeper or shallower fitted locations independently of a preferred axis.
3. **Dampen unstable directions by distance.** Each ring tracks separate reliability for orientation and polarity. A family retains one tenth of its strength unless it gains overall, in at least two reliability years and in at least two longitude sectors. The remaining weight depends on the fraction of winning years, fraction of winning represented sectors and the ratio of net to absolute sector gains.
4. **Integrate within a tile.** Each tile uses two radial nodes and two angular quadrature points in the local tangent frame. The radial law uses observed distances from earlier slope years, with eight uniform-area pseudo-observations per class and ring. The calculation averages likelihood ratios before normalizing inside each ring.
5. **Use matched and unmatched starts.** The [competing rates](../research/replication/src/priors/competition.rs) use 1990 as background, then 1991–2003 and the ten slope years. Among 27,230 starts, the 8,037 matches supply exposure through their observed delays and 19,193 unmatched starts supply the complete 30 days. Two Makoto regressions use magnitude, quiet starts within 100 km, nearby starts in the 100–200 km annulus, companions and recency. Rapid and diffuse are statistical components with different delay densities. Integrating the loss of survival probability over 64 time bins estimates the rapid fraction among first matches.
6. **Learn the fifth tile after recalibration.** The conditional likelihood compares ranks five through seven from prior joint forecasts. A bounded tilt keeps their combined probability fixed and preserves the leading four and remaining tail. The learner can exchange tiles across rings. The ordinary direction score preserves ring masses. Compare full strength before and after the extra fit to isolate its contribution.
7. **Learn where companions move.** The [static model](../research/replication/src/maps.rs) fits quiet activity, expected companion count and departure as before. It now estimates a conditional destination distribution from actual historical departures. Eight geometry contrasts tilt a 90 km Gaussian kernel within 200 km, with historical destination activity included. Each departure is weighted by the inverse square root of its connected group size. Normalizing at every source conserves its outgoing mass.
8. **Pool regional adjustments.** Each 5° square borrows strength from other areas according to reporting quality and support. Local deviations enter when at least eight events were expected in an earlier reliability year. Transfers require two such calibration years overall. Squares with unknown historical reporting retain their summary mass. Only transferable mass is renormalized.
9. **Separate map membership and density.** A second count likelihood considers disagreements among the three historical forecasts over top-5% membership and summary ranks from 4% to 6% of area. Empty cells remain in the likelihood. Agreements receive quarter weight. The model allocates the density fit's probability values to supported candidates in expected-count order before the regional adjustment. All final ranks come from the resulting probability map.
10. **Train against both null distributions.** Two [training ensembles](../research/replication/src/train/inner.rs) use 16 additional assignments each with seeds 420001–420016. Each predicts before updating on a reliability year. For map, distance and direction separately, Makoto learns how much of the log ratio between the candidate and each ensemble mean agrees with observed locations. The score is centered against that ensemble's probabilities and scaled by expected information. Every connected group receives one total vote. Static groups join events within 100 km and 30 days. Active groups use 200 km and 30 days to account for overlapping search windows. Slopes are clipped to 0–1 and discounted by the geometric mean of positive year and positive sector fractions. The smaller of the two weights applies. Static and direction corrections shrink toward the summary. The geometric distance term shrinks toward common distance recalibration. The fifth-tile fit is selected separately and can remain active when the direction weight is zero.

### Selection and sensitivity

A nonzero step must increase log probability overall, in a majority of selection years and in both historical reporting groups, with no net loss of 5% hits relative to the shared summary. The pooled static model must first pass the reporting and log checks on reliability years. Among qualifying choices the most hits wins, then greater total log probability. Steps are 0, ½ and 1 of the calibrated change. Distance and bearing use all nine combinations. Four more joint choices apply the fifth-tile fit after nonzero steps on both components.

Full strength forces unit steps before the two-ensemble shrinkage and includes the fifth-tile adjustment. It retains regional pooling and the angular reliability rules. These comparisons cannot replace the selected result. The quadrant model removes the fine contrasts. Its active forecast can still benefit from common distance recalibration. The unguarded static map allows unrestricted regional transfers. The unrefined active forecast omits the fifth-tile adjustment.

The [scoring code](../research/replication/src/evaluate.rs) verifies the issued map hashes, the historical competition coefficients, and matched controls. A literal sweep needs 999 strict wins in each set on each metric. The existing consistency rule also tests annual scores, each longitude-sector omission, removal of exact-10 km outcomes, historical default reporting groups, four of five area budgets, and quiet and first-in-cell-month events on maps. It requires at least 950 pooled wins per metric per set. Paired 95% ranges use 2,000 resamples of 5° square by quarter blocks including empty blocks, with sequences assigned by start. Permutation ranks and resampling ranges answer different questions. All 999 alternatives are scored on the same earthquakes.

## Reproduce the study

Use Node 24 and the project's pinned Makoto checkout. Use the historical archives listed in [the training manifest](../research/robust/design.json). The commands run from the repository root.

```sh
sh scripts/setup-makoto.sh
cargo fmt --check --manifest-path research/replication/Cargo.toml
cargo clippy --release --locked --all-targets --manifest-path research/replication/Cargo.toml -- -D warnings
cargo test --release --locked --manifest-path research/replication/Cargo.toml
npm run replication
node --test tests/replication.test.mjs
npm run replication:report
```

The [lock checker](../scripts/lock-replication.mjs) verifies historical inputs, the pinned learner, prior controls and all local source files. Fitting against an existing freeze checks both forecasts byte for byte. With the training inputs already prepared, use `npm run replication:score` to replay the frozen models without refitting. It checks both static hashes for each assignment. A different score fails the replay. The [independent tests](../tests/replication.test.mjs) also reconstruct the top areas of the four saved maps, recount eligible and matched starts and check every annual and pooled permutation rank.

The [freeze](../research/replication/results/freeze.json), [model coefficients](../research/replication/results/model.json), [issued map bytes](../research/replication/results/maps.bin) and [scores](../research/replication/results/score.json) are local research artifacts. No live forecast or registered test uses them.
