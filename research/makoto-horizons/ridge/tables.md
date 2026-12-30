# Matched ridge diagnostics

All score entries are **millionths of a nat per M5+ event**. For example, +7354 means +0.007354. Higher is better. Both reporting scenarios have the same labels. [Methods and conclusions](README.md) · [Path accounting](attribution.json) · [Refits](refits.json) · [Flat comparison](flat.json)

Intervals give the central 95% of all six-window paired draws. The extension contains only one partial fitting period. A blank range indicates that whole-window uncertainty cannot be estimated there.

## 2014–25

### Daily Outlook controls

The first three forecasts compare with Soon. The differences use two refitted corrections on the same events.

| Forecast | Reports | Gain | Range | Positive blocks |
| --- | ---: | ---: | ---: | ---: |
| Folded | revised | +7354 | [+4795, +10269] | 6 |
| Flat | revised | +7209 | [+4662, +10033] | 6 |
| Omitted | revised | +6241 | [+3335, +9399] | 6 |
| Folded − flat | revised | +144 | [-148, +468] | 4 |
| Flat − omitted | revised | +968 | [+390, +1599] | 5 |
| Folded − omitted | revised | +1112 | [+448, +1779] | 5 |
| Folded | delayed | +7128 | [+4064, +10366] | 6 |
| Flat | delayed | +6964 | [+3747, +10166] | 6 |
| Omitted | delayed | +6177 | [+2664, +9744] | 5 |
| Folded − flat | delayed | +164 | [-203, +608] | 4 |
| Flat − omitted | delayed | +786 | [+228, +1373] | 5 |
| Folded − omitted | delayed | +951 | [+230, +1640] | 5 |

### 24 hours

20,821 events in 6 fitting windows.

#### Count gain over Soon

Dynamic plus fixed, totals plus placement, and the three count terms each sum to ridge before rounding.

| Measure | Revised | Range | Wins | Delayed | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Makoto mix | +7639 | [+4558, +10412] | 6 | +7405 | [+4306, +10118] | 6 |
| Ridge | +7354 | [+4795, +10269] | 6 | +7128 | [+4064, +10366] | 6 |
| Dynamic ridge | +5885 | [+2948, +9361] | 6 | +5619 | [+2335, +9498] | 5 |
| Fixed ridge | +1469 | [+634, +2270] | 6 | +1509 | [+668, +2334] | 6 |
| World totals | +87 | [-245, +423] | 4 | -63 | [-1125, +794] | 4 |
| Within-issue placement | +7267 | [+4417, +10541] | 6 | +7191 | [+3283, +11491] | 5 |
| First log term | +1226 | [-3089, +4768] | 4 | +2876 | [-1399, +6574] | 5 |
| Repeat log term | +187 | [-1947, +2212] | 3 | -3300 | [-6994, -1045] | 0 |
| Exposure term | +5941 | [+975, +11579] | 5 | +7552 | [+1764, +15605] | 6 |

#### Retraining

Each reduced score compares with Soon. A positive difference and each win favor full ridge over that reduced fit.

| Fit | Revised | Difference | Range | Wins | Delayed | Difference | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Intercept only | -312 | +7666 | [+5189, +10300] | 6 | -334 | +7462 | [+4518, +10599] | 6 |
| Remove forecast terms | +3822 | +3532 | [+2655, +4913] | 6 | +3896 | +3232 | [+1428, +5510] | 5 |
| Remove all direct and engineered terms | +5243 | +2110 | [+871, +3346] | 6 | +5243 | +1885 | [+1000, +3056] | 6 |
| Remove engineered sequence terms | +5273 | +2080 | [+1336, +2895] | 6 | +5142 | +1986 | [+1444, +2883] | 6 |
| Remove spatial history | +5967 | +1387 | [+160, +2637] | 5 | +5627 | +1501 | [+275, +2754] | 5 |
| Remove earlier fixed errors | +6941 | +413 | [-163, +963] | 4 | +6683 | +445 | [-143, +1024] | 4 |
| Remove Outlook contrast | +6241 | +1112 | [+448, +1779] | 5 | +6177 | +951 | [+230, +1640] | 5 |

#### Fixed-coefficient decomposition

These additive allocations depend on the fitted coefficients and the chosen path. They need not agree with the effects of refitting.

| Population and group | Revised | Range | Wins | Delayed | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| dynamic · Intercept | -410 | [-797, -47] | 2 | -444 | [-843, -86] | 2 |
| dynamic · Forecast terms | +4399 | [+210, +8581] | 4 | +3132 | [-758, +6872] | 4 |
| dynamic · Direct recent summaries | -258 | [-2360, +1962] | 3 | +252 | [-1912, +2484] | 3 |
| dynamic · Engineered sequence | +1434 | [+705, +2162] | 6 | +1551 | [-574, +3506] | 4 |
| dynamic · Local history | +1514 | [+234, +2538] | 5 | +1318 | [+163, +2218] | 5 |
| dynamic · Reporting flags | -794 | [-2320, +754] | 3 | -189 | [-2495, +2068] | 3 |
| fixed · Intercept | +7 | [-193, +137] | 4 | -1 | [-206, +129] | 4 |
| fixed · Steady rate | +1055 | [+389, +1763] | 5 | +1050 | [+404, +1772] | 5 |
| fixed · Catalog activity | -395 | [-789, +179] | 1 | -349 | [-730, +228] | 1 |
| fixed · Magnitude and depth | +171 | [-52, +382] | 4 | +138 | [-70, +313] | 5 |
| fixed · Earlier errors | +631 | [+22, +1195] | 4 | +670 | [+23, +1279] | 4 |

#### Additional nonlinear correction

The incremental gain over ridge equals residual alignment minus the cost of moving the rates. Both use the same original fitted rules.

| Reports | Model | Alignment | Cost | Net | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| revised | Mix | +1250 | +965 | +285 | [-1023, +1672] | 3 |
| revised | CART | +1397 | +1678 | -281 | [-1741, +1165] | 3 |
| delayed | Mix | +1166 | +889 | +277 | [-967, +1453] | 3 |
| delayed | CART | +1248 | +1605 | -357 | [-1538, +1029] | 1 |

#### Dynamic Outlook contrast

Nominal log slopes in chronological order, -0.0929, -0.0942, -0.0998, -0.0961, -0.0887, -0.0920. The comparison uses the compressed ratio. The last column allocates the gain of input 21 relative to all events at this horizon.

| Ratio of Soon to folded Outlook | Reports | Cell issues | Observed | Soon | Ridge | Contribution |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Below half | revised | 380,363 | 628 | 526.6 | 575.3 | +526 |
| Half to double | revised | 6,500,077 | 10254 | 9686.9 | 9826.0 | +1103 |
| Above double | revised | 802,648 | 2046 | 2493.5 | 2173.5 | +2669 |
| Below half | delayed | 367,250 | 626 | 524.2 | 577.1 | +513 |
| Half to double | delayed | 6,133,884 | 10137 | 9565.6 | 9763.8 | +1044 |
| Above double | delayed | 702,889 | 2030 | 2467.3 | 2051.5 | +2108 |

### 7 days

20,761 events in 6 fitting windows.

#### Count gain over Soon

Dynamic plus fixed, totals plus placement, and the three count terms each sum to ridge before rounding.

| Measure | Revised | Range | Wins | Delayed | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Makoto mix | +1189 | [-2692, +4812] | 3 | +3342 | [-966, +7298] | 4 |
| Ridge | +1972 | [-1600, +4993] | 4 | +3876 | [+128, +7130] | 4 |
| Dynamic ridge | -197 | [-4008, +3591] | 2 | +1604 | [-2374, +5032] | 4 |
| Fixed ridge | +2169 | [+1058, +3321] | 6 | +2272 | [+1197, +3387] | 6 |
| World totals | +177 | [-384, +778] | 4 | +505 | [+122, +906] | 4 |
| Within-issue placement | +1795 | [-1734, +4780] | 4 | +3371 | [-62, +6414] | 4 |
| First log term | +160 | [-1947, +2097] | 3 | +4228 | [+1728, +6807] | 5 |
| Repeat log term | +4445 | [+1846, +6982] | 5 | +2038 | [-1116, +4170] | 5 |
| Exposure term | -2632 | [-3743, -1301] | 1 | -2389 | [-4440, +48] | 1 |

#### Retraining

Each reduced score compares with Soon. A positive difference and each win favor full ridge over that reduced fit.

| Fit | Revised | Difference | Range | Wins | Delayed | Difference | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Intercept only | -309 | +2281 | [-762, +5005] | 4 | -319 | +4195 | [+981, +7135] | 4 |
| Remove forecast terms | +601 | +1371 | [+354, +2669] | 6 | +2138 | +1738 | [+442, +3075] | 5 |
| Remove all direct and engineered terms | +1224 | +748 | [-2159, +3900] | 2 | +1546 | +2330 | [-184, +4720] | 4 |
| Remove engineered sequence terms | +931 | +1041 | [-393, +2670] | 4 | +2114 | +1762 | [+261, +3238] | 5 |
| Remove spatial history | -103 | +2076 | [+935, +3372] | 6 | +1615 | +2261 | [+1097, +3569] | 6 |
| Remove earlier fixed errors | +1528 | +445 | [-18, +853] | 5 | +3406 | +470 | [+35, +849] | 5 |
| Remove Outlook contrast | +1812 | +160 | [-114, +432] | 4 | +3748 | +128 | [-143, +394] | 4 |

#### Fixed-coefficient decomposition

These additive allocations depend on the fitted coefficients and the chosen path. They need not agree with the effects of refitting.

| Population and group | Revised | Range | Wins | Delayed | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| dynamic · Intercept | -368 | [-895, -71] | 0 | -384 | [-955, -70] | 0 |
| dynamic · Forecast terms | -710 | [-4131, +4023] | 2 | -1743 | [-4804, +2342] | 2 |
| dynamic · Direct recent summaries | -840 | [-1951, +226] | 1 | -774 | [-1719, +229] | 2 |
| dynamic · Engineered sequence | -279 | [-4519, +3785] | 2 | +1099 | [-1698, +3878] | 3 |
| dynamic · Local history | +1877 | [+580, +3255] | 5 | +1780 | [+417, +3216] | 5 |
| dynamic · Reporting flags | +123 | [-1503, +1431] | 4 | +1625 | [-1014, +3557] | 5 |
| fixed · Intercept | -63 | [-187, +26] | 3 | -64 | [-203, +41] | 3 |
| fixed · Steady rate | +1242 | [+521, +1949] | 5 | +1185 | [+459, +1919] | 5 |
| fixed · Catalog activity | +288 | [-1343, +1481] | 4 | +354 | [-1155, +1516] | 4 |
| fixed · Magnitude and depth | -102 | [-750, +485] | 3 | -22 | [-653, +539] | 3 |
| fixed · Earlier errors | +805 | [+223, +1316] | 5 | +820 | [+258, +1302] | 5 |

#### Additional nonlinear correction

The incremental gain over ridge equals residual alignment minus the cost of moving the rates. Both use the same original fitted rules.

| Reports | Model | Alignment | Cost | Net | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| revised | Mix | +647 | +1430 | -784 | [-1789, +173] | 1 |
| revised | CART | +1540 | +2568 | -1028 | [-2338, -8] | 2 |
| delayed | Mix | +764 | +1298 | -534 | [-1836, +546] | 3 |
| delayed | CART | +2148 | +2435 | -287 | [-1651, +1059] | 3 |

#### Dynamic Outlook contrast

Nominal log slopes in chronological order, -0.0056, -0.0241, -0.0379, -0.0468, -0.0391, -0.0439. The comparison uses the compressed ratio. The last column allocates the gain of input 21 relative to all events at this horizon.

| Ratio of Soon to folded Outlook | Reports | Cell issues | Observed | Soon | Ridge | Contribution |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Below half | revised | 48,821 | 476 | 440.8 | 470.0 | -6 |
| Half to double | revised | 999,549 | 10937 | 10220.3 | 10238.7 | +403 |
| Above double | revised | 101,679 | 1005 | 1088.6 | 1067.4 | +114 |
| Below half | delayed | 46,736 | 475 | 437.3 | 460.1 | -3 |
| Half to double | delayed | 945,131 | 10806 | 10091.8 | 10173.3 | +387 |
| Above double | delayed | 88,327 | 981 | 1063.6 | 983.1 | +36 |

### 30 days

20,550 events in 6 fitting windows.

#### Count gain over Soon

Dynamic plus fixed, totals plus placement, and the three count terms each sum to ridge before rounding.

| Measure | Revised | Range | Wins | Delayed | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Makoto mix | -68 | [-3554, +3236] | 3 | -2145 | [-7204, +2014] | 3 |
| Ridge | +461 | [-2931, +3629] | 4 | -1165 | [-4854, +2332] | 2 |
| Dynamic ridge | -67 | [-3104, +3268] | 2 | -2167 | [-5336, +1007] | 2 |
| Fixed ridge | +527 | [-761, +1803] | 4 | +1002 | [-513, +2259] | 5 |
| World totals | +831 | [+177, +1401] | 5 | +831 | [+10, +1589] | 5 |
| Within-issue placement | -370 | [-3697, +2784] | 3 | -1995 | [-5810, +1377] | 2 |
| First log term | +11634 | [+9692, +13740] | 6 | +13533 | [+11784, +15288] | 6 |
| Repeat log term | +3395 | [+1246, +5573] | 6 | +2141 | [-482, +4805] | 4 |
| Exposure term | -14569 | [-17371, -11892] | 0 | -16838 | [-19980, -13642] | 0 |

#### Retraining

Each reduced score compares with Soon. A positive difference and each win favor full ridge over that reduced fit.

| Fit | Revised | Difference | Range | Wins | Delayed | Difference | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Intercept only | -580 | +1041 | [-2600, +4171] | 3 | -576 | -589 | [-4054, +2669] | 3 |
| Remove forecast terms | -917 | +1378 | [-816, +3275] | 5 | -1792 | +627 | [-905, +1660] | 5 |
| Remove all direct and engineered terms | -1881 | +2342 | [-511, +4621] | 5 | -1129 | -35 | [-1577, +1339] | 3 |
| Remove engineered sequence terms | -193 | +654 | [-878, +1872] | 4 | -669 | -496 | [-1538, +513] | 2 |
| Remove spatial history | -451 | +912 | [-1053, +2643] | 4 | -2606 | +1441 | [-856, +3444] | 4 |
| Remove earlier fixed errors | +215 | +246 | [-42, +529] | 4 | -1463 | +299 | [+20, +591] | 4 |
| Remove Outlook contrast | +102 | +359 | [-1230, +1469] | 5 | -1498 | +334 | [-1233, +1462] | 5 |

#### Fixed-coefficient decomposition

These additive allocations depend on the fitted coefficients and the chosen path. They need not agree with the effects of refitting.

| Population and group | Revised | Range | Wins | Delayed | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| dynamic · Intercept | -654 | [-1432, +59] | 2 | -634 | [-1408, +53] | 2 |
| dynamic · Forecast terms | -3322 | [-8839, +1732] | 2 | -3849 | [-9176, +791] | 2 |
| dynamic · Direct recent summaries | +2903 | [-775, +7199] | 4 | +1717 | [-1094, +5111] | 3 |
| dynamic · Engineered sequence | +879 | [-1180, +2471] | 4 | -423 | [-1593, +582] | 3 |
| dynamic · Local history | +495 | [-929, +1851] | 4 | +746 | [-1078, +2505] | 3 |
| dynamic · Reporting flags | -368 | [-779, +129] | 2 | +277 | [-693, +1146] | 3 |
| fixed · Intercept | -155 | [-392, +77] | 1 | -144 | [-378, +91] | 2 |
| fixed · Steady rate | +1883 | [+813, +2996] | 5 | +1940 | [+813, +3077] | 5 |
| fixed · Catalog activity | -1455 | [-4267, +1200] | 3 | -1146 | [-3995, +1330] | 3 |
| fixed · Magnitude and depth | -104 | [-1477, +1083] | 3 | -102 | [-1549, +1175] | 3 |
| fixed · Earlier errors | +358 | [-78, +789] | 4 | +454 | [-26, +943] | 5 |

#### Additional nonlinear correction

The incremental gain over ridge equals residual alignment minus the cost of moving the rates. Both use the same original fitted rules.

| Reports | Model | Alignment | Cost | Net | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| revised | Mix | +497 | +1026 | -529 | [-1435, +445] | 1 |
| revised | CART | +2915 | +2709 | +205 | [-1554, +1921] | 3 |
| delayed | Mix | -12 | +969 | -981 | [-2650, +482] | 2 |
| delayed | CART | +1197 | +2583 | -1386 | [-3099, +209] | 2 |

#### Dynamic Outlook contrast

Nominal log slopes in chronological order, -0.0449, -0.0985, -0.0974, -0.1110, -0.1154, -0.1221. The comparison uses the compressed ratio. The last column allocates the gain of input 21 relative to all events at this horizon.

| Ratio of Soon to folded Outlook | Reports | Cell issues | Observed | Soon | Ridge | Contribution |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Below half | revised | 9,383 | 232 | 161.1 | 171.0 | +118 |
| Half to double | revised | 247,250 | 11194 | 10619.3 | 10885.6 | +909 |
| Above double | revised | 18,631 | 565 | 442.0 | 395.3 | -831 |
| Below half | delayed | 8,775 | 231 | 158.6 | 170.6 | +116 |
| Half to double | delayed | 233,545 | 11076 | 10481.5 | 10806.4 | +889 |
| Above double | delayed | 16,028 | 502 | 422.6 | 364.8 | -743 |

## 2026 to December 21

### Daily Outlook controls

The first three forecasts compare with Soon. The differences use two refitted corrections on the same events.

| Forecast | Reports | Gain | Range | Positive blocks |
| --- | ---: | ---: | ---: | ---: |
| Folded | revised | +16577 | — | 1 |
| Flat | revised | +14919 | — | 1 |
| Omitted | revised | +12804 | — | 1 |
| Folded − flat | revised | +1658 | — | 1 |
| Flat − omitted | revised | +2116 | — | 1 |
| Folded − omitted | revised | +3774 | — | 1 |
| Folded | delayed | +19148 | — | 1 |
| Flat | delayed | +17684 | — | 1 |
| Omitted | delayed | +15385 | — | 1 |
| Folded − flat | delayed | +1463 | — | 1 |
| Flat − omitted | delayed | +2300 | — | 1 |
| Folded − omitted | delayed | +3763 | — | 1 |

### 24 hours

1,971 events in 1 fitting windows.

#### Count gain over Soon

Dynamic plus fixed, totals plus placement, and the three count terms each sum to ridge before rounding.

| Measure | Revised | Range | Wins | Delayed | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Makoto mix | +18192 | — | 1 | +20447 | — | 1 |
| Ridge | +16577 | — | 1 | +19148 | — | 1 |
| Dynamic ridge | +15720 | — | 1 | +18232 | — | 1 |
| Fixed ridge | +857 | — | 1 | +916 | — | 1 |
| World totals | +816 | — | 1 | +784 | — | 1 |
| Within-issue placement | +15761 | — | 1 | +18364 | — | 1 |
| First log term | +2017 | — | 1 | +3472 | — | 1 |
| Repeat log term | +1467 | — | 1 | -3116 | — | 0 |
| Exposure term | +13093 | — | 1 | +18791 | — | 1 |

#### Retraining

Each reduced score compares with Soon. A positive difference and each win favor full ridge over that reduced fit.

| Fit | Revised | Difference | Range | Wins | Delayed | Difference | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Intercept only | +298 | +16280 | — | 1 | +247 | +18901 | — | 1 |
| Remove forecast terms | +6584 | +9994 | — | 1 | +6426 | +12721 | — | 1 |
| Remove all direct and engineered terms | +15810 | +767 | — | 1 | +16297 | +2851 | — | 1 |
| Remove engineered sequence terms | +15589 | +988 | — | 1 | +17935 | +1213 | — | 1 |
| Remove spatial history | +15276 | +1302 | — | 1 | +17484 | +1664 | — | 1 |
| Remove earlier fixed errors | +16366 | +211 | — | 1 | +18986 | +161 | — | 1 |
| Remove Outlook contrast | +12804 | +3774 | — | 1 | +15385 | +3763 | — | 1 |

#### Fixed-coefficient decomposition

These additive allocations depend on the fitted coefficients and the chosen path. They need not agree with the effects of refitting.

| Population and group | Revised | Range | Wins | Delayed | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| dynamic · Intercept | -116 | — | 0 | -205 | — | 0 |
| dynamic · Forecast terms | +18038 | — | 1 | +16022 | — | 1 |
| dynamic · Direct recent summaries | -1902 | — | 0 | +583 | — | 1 |
| dynamic · Engineered sequence | -1313 | — | 0 | -1903 | — | 0 |
| dynamic · Local history | +1667 | — | 1 | +1559 | — | 1 |
| dynamic · Reporting flags | -653 | — | 0 | +2175 | — | 1 |
| fixed · Intercept | +249 | — | 1 | +224 | — | 1 |
| fixed · Steady rate | +341 | — | 1 | +196 | — | 1 |
| fixed · Catalog activity | +121 | — | 1 | +348 | — | 1 |
| fixed · Magnitude and depth | -64 | — | 0 | +3 | — | 1 |
| fixed · Earlier errors | +210 | — | 1 | +144 | — | 1 |

#### Additional nonlinear correction

The incremental gain over ridge equals residual alignment minus the cost of moving the rates. Both use the same original fitted rules.

| Reports | Model | Alignment | Cost | Net | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| revised | Mix | +2598 | +983 | +1615 | — | 1 |
| revised | CART | +875 | +1055 | -180 | — | 0 |
| delayed | Mix | +2065 | +766 | +1300 | — | 1 |
| delayed | CART | +321 | +998 | -677 | — | 0 |

#### Dynamic Outlook contrast

Nominal log slopes in chronological order, -0.0898. The comparison uses the compressed ratio. The last column allocates the gain of input 21 relative to all events at this horizon.

| Ratio of Soon to folded Outlook | Reports | Cell issues | Observed | Soon | Ridge | Contribution |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Below half | revised | 32,939 | 57 | 46.2 | 49.7 | +635 |
| Half to double | revised | 551,842 | 1032 | 966.2 | 977.2 | +1939 |
| Above double | revised | 58,724 | 198 | 276.4 | 233.8 | +10102 |
| Below half | delayed | 31,741 | 57 | 46.0 | 50.0 | +631 |
| Half to double | delayed | 523,027 | 1026 | 957.0 | 970.2 | +1920 |
| Above double | delayed | 51,953 | 197 | 274.8 | 218.1 | +9211 |

### 7 days

1,949 events in 1 fitting windows.

#### Count gain over Soon

Dynamic plus fixed, totals plus placement, and the three count terms each sum to ridge before rounding.

| Measure | Revised | Range | Wins | Delayed | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Makoto mix | -1114 | — | 0 | -554 | — | 0 |
| Ridge | -268 | — | 0 | -559 | — | 0 |
| Dynamic ridge | -2581 | — | 0 | -2680 | — | 0 |
| Fixed ridge | +2314 | — | 1 | +2121 | — | 1 |
| World totals | -1249 | — | 0 | -696 | — | 0 |
| Within-issue placement | +981 | — | 1 | +137 | — | 1 |
| First log term | -3549 | — | 0 | -629 | — | 0 |
| Repeat log term | -1244 | — | 0 | -5750 | — | 0 |
| Exposure term | +4525 | — | 1 | +5821 | — | 1 |

#### Retraining

Each reduced score compares with Soon. A positive difference and each win favor full ridge over that reduced fit.

| Fit | Revised | Difference | Range | Wins | Delayed | Difference | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Intercept only | -120 | -148 | — | 0 | -120 | -439 | — | 0 |
| Remove forecast terms | +1173 | -1440 | — | 0 | +1334 | -1893 | — | 0 |
| Remove all direct and engineered terms | +2247 | -2515 | — | 0 | +2223 | -2782 | — | 0 |
| Remove engineered sequence terms | -223 | -44 | — | 0 | +479 | -1037 | — | 0 |
| Remove spatial history | -2461 | +2194 | — | 1 | -2309 | +1751 | — | 1 |
| Remove earlier fixed errors | -673 | +406 | — | 1 | -941 | +383 | — | 1 |
| Remove Outlook contrast | -1131 | +863 | — | 1 | -1401 | +842 | — | 1 |

#### Fixed-coefficient decomposition

These additive allocations depend on the fitted coefficients and the chosen path. They need not agree with the effects of refitting.

| Population and group | Revised | Range | Wins | Delayed | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| dynamic · Intercept | -4 | — | 0 | -2 | — | 0 |
| dynamic · Forecast terms | -2935 | — | 0 | -4188 | — | 0 |
| dynamic · Direct recent summaries | -1024 | — | 0 | -153 | — | 0 |
| dynamic · Engineered sequence | +802 | — | 1 | +1078 | — | 1 |
| dynamic · Local history | +399 | — | 1 | +335 | — | 1 |
| dynamic · Reporting flags | +179 | — | 1 | +250 | — | 1 |
| fixed · Intercept | -13 | — | 0 | -13 | — | 0 |
| fixed · Steady rate | +1294 | — | 1 | +1164 | — | 1 |
| fixed · Catalog activity | +1572 | — | 1 | +1384 | — | 1 |
| fixed · Magnitude and depth | -937 | — | 0 | -837 | — | 0 |
| fixed · Earlier errors | +398 | — | 1 | +423 | — | 1 |

#### Additional nonlinear correction

The incremental gain over ridge equals residual alignment minus the cost of moving the rates. Both use the same original fitted rules.

| Reports | Model | Alignment | Cost | Net | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| revised | Mix | +230 | +1076 | -846 | — | 0 |
| revised | CART | +1550 | +2114 | -564 | — | 0 |
| delayed | Mix | +1036 | +1031 | +5 | — | 1 |
| delayed | CART | +1247 | +1996 | -749 | — | 0 |

#### Dynamic Outlook contrast

Nominal log slopes in chronological order, -0.0390. The comparison uses the compressed ratio. The last column allocates the gain of input 21 relative to all events at this horizon.

| Ratio of Soon to folded Outlook | Reports | Cell issues | Observed | Soon | Ridge | Contribution |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Below half | revised | 2,953 | 17 | 21.0 | 21.8 | -102 |
| Half to double | revised | 87,436 | 1096 | 1090.5 | 1091.4 | +548 |
| Above double | revised | 9,164 | 128 | 133.2 | 129.5 | +113 |
| Below half | delayed | 2,837 | 17 | 20.8 | 21.8 | -100 |
| Half to double | delayed | 83,441 | 1090 | 1080.9 | 1087.9 | +521 |
| Above double | delayed | 8,021 | 122 | 131.1 | 119.0 | +131 |

### 30 days

1,839 events in 1 fitting windows.

#### Count gain over Soon

Dynamic plus fixed, totals plus placement, and the three count terms each sum to ridge before rounding.

| Measure | Revised | Range | Wins | Delayed | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Makoto mix | +1470 | — | 1 | -51 | — | 0 |
| Ridge | +4368 | — | 1 | +2667 | — | 1 |
| Dynamic ridge | +4198 | — | 1 | +2370 | — | 1 |
| Fixed ridge | +170 | — | 1 | +297 | — | 1 |
| World totals | +621 | — | 1 | +495 | — | 1 |
| Within-issue placement | +3747 | — | 1 | +2172 | — | 1 |
| First log term | -3146 | — | 0 | -2901 | — | 0 |
| Repeat log term | -1924 | — | 0 | -4460 | — | 0 |
| Exposure term | +9438 | — | 1 | +10028 | — | 1 |

#### Retraining

Each reduced score compares with Soon. A positive difference and each win favor full ridge over that reduced fit.

| Fit | Revised | Difference | Range | Wins | Delayed | Difference | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Intercept only | -609 | +4977 | — | 1 | -602 | +3269 | — | 1 |
| Remove forecast terms | +1803 | +2565 | — | 1 | +386 | +2281 | — | 1 |
| Remove all direct and engineered terms | +3419 | +949 | — | 1 | +2286 | +381 | — | 1 |
| Remove engineered sequence terms | +2230 | +2138 | — | 1 | +1263 | +1404 | — | 1 |
| Remove spatial history | +4729 | -361 | — | 0 | +2962 | -295 | — | 0 |
| Remove earlier fixed errors | +4528 | -160 | — | 0 | +2833 | -166 | — | 0 |
| Remove Outlook contrast | +2170 | +2198 | — | 1 | +619 | +2048 | — | 1 |

#### Fixed-coefficient decomposition

These additive allocations depend on the fitted coefficients and the chosen path. They need not agree with the effects of refitting.

| Population and group | Revised | Range | Wins | Delayed | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| dynamic · Intercept | -16 | — | 0 | -15 | — | 0 |
| dynamic · Forecast terms | +6665 | — | 1 | +6245 | — | 1 |
| dynamic · Direct recent summaries | -12219 | — | 0 | -10260 | — | 0 |
| dynamic · Engineered sequence | +1929 | — | 1 | +1759 | — | 1 |
| dynamic · Local history | +6531 | — | 1 | +5868 | — | 1 |
| dynamic · Reporting flags | +1308 | — | 1 | -1228 | — | 0 |
| fixed · Intercept | -5 | — | 0 | -12 | — | 0 |
| fixed · Steady rate | +3209 | — | 1 | +3127 | — | 1 |
| fixed · Catalog activity | -1505 | — | 0 | -1332 | — | 0 |
| fixed · Magnitude and depth | -1408 | — | 0 | -1332 | — | 0 |
| fixed · Earlier errors | -121 | — | 0 | -153 | — | 0 |

#### Additional nonlinear correction

The incremental gain over ridge equals residual alignment minus the cost of moving the rates. Both use the same original fitted rules.

| Reports | Model | Alignment | Cost | Net | Range | Wins |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| revised | Mix | -1375 | +1524 | -2898 | — | 0 |
| revised | CART | +1954 | +2520 | -566 | — | 0 |
| delayed | Mix | -1360 | +1358 | -2718 | — | 0 |
| delayed | CART | -300 | +2444 | -2744 | — | 0 |

#### Dynamic Outlook contrast

Nominal log slopes in chronological order, -0.0917. The comparison uses the compressed ratio. The last column allocates the gain of input 21 relative to all events at this horizon.

| Ratio of Soon to folded Outlook | Reports | Cell issues | Observed | Soon | Ridge | Contribution |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Below half | revised | 387 | 11 | 8.9 | 8.8 | +154 |
| Half to double | revised | 20,434 | 1049 | 1081.4 | 1079.6 | +1018 |
| Above double | revised | 2,107 | 64 | 128.3 | 117.9 | +3582 |
| Below half | delayed | 365 | 11 | 8.7 | 8.8 | +159 |
| Half to double | delayed | 19,639 | 1044 | 1072.4 | 1075.3 | +968 |
| Above double | delayed | 1,839 | 64 | 126.4 | 110.6 | +3299 |
