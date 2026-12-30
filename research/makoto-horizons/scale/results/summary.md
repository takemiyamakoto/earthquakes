# The complete scale comparison

[Explanation](../README.md) · [Method](../METHODS.md) · [Choice](choice.json) · [Decision](decision.json)

The selected policy uses **local** conservation. All gains are nats per recorded M5+ event. Higher is better. Development determined only the normalization. The two reporting columns reuse the same outcomes.

## [2014–25](replay.json)

### 7 days

20,761 recorded. Every new forecast shares Soon’s expected 20,194.05 events. Soon’s count log score was -118920.501.

| Model | Revised vs Soon | Delayed vs Soon |
| --- | ---: | ---: |
| **Local Makoto mix** | +0.002116 | +0.002125 |
| Local matched ridge | +0.002040 | +0.002099 |
| Local matched CART | +0.001249 | +0.001303 |
| Local no daily inputs | +0.000175 | +0.000197 |
| Global Makoto mix | +0.002057 | +0.002083 |
| Global matched ridge | +0.001896 | +0.002003 |
| Global matched CART | +0.001290 | +0.001418 |
| Global no daily inputs | +0.000674 | +0.000634 |
| Prior ridge | +0.001972 | +0.003876 |
| Prior CART | +0.000945 | +0.003589 |
| Prior mix | +0.001189 | +0.003342 |

#### Revised reports

The selected mix scored -118876.579. Each row subtracts the reference from the mix. Ranges resample region-quarters or entire fitting windows. The last column counts positive fitting windows.

| Reference | Gain | Region-quarter 95% | Window 95% | Wins |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.002116 | [-0.000074, +0.004675] | [-0.000412, +0.004569] | 4/6 |
| Matched ridge | +0.000075 | [-0.000458, +0.000613] | [-0.000433, +0.000509] | 3/6 |
| Matched CART | +0.000867 | [+0.000023, +0.001730] | [+0.000036, +0.001673] | 4/6 |
| Prior ridge | +0.000143 | [-0.002703, +0.002858] | [-0.001309, +0.001929] | 2/6 |
| Prior CART | +0.001171 | [-0.002625, +0.004349] | [-0.000768, +0.004003] | 3/6 |
| Prior mix | +0.000927 | [-0.002631, +0.004241] | [-0.000679, +0.002656] | 4/6 |
| No daily inputs | +0.001940 | [+0.001036, +0.002959] | [+0.001392, +0.002704] | 6/6 |

#### Delayed reports

The selected mix scored -118876.391. Each row subtracts the reference from the mix. Ranges resample region-quarters or entire fitting windows. The last column counts positive fitting windows.

| Reference | Gain | Region-quarter 95% | Window 95% | Wins |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.002125 | [-0.000020, +0.004705] | [-0.000401, +0.004552] | 4/6 |
| Matched ridge | +0.000026 | [-0.000494, +0.000550] | [-0.000461, +0.000432] | 3/6 |
| Matched CART | +0.000822 | [+0.000006, +0.001665] | [+0.000025, +0.001583] | 4/6 |
| Prior ridge | -0.001751 | [-0.003998, +0.000556] | [-0.004179, +0.000467] | 3/6 |
| Prior CART | -0.001465 | [-0.004312, +0.001287] | [-0.004424, +0.001450] | 2/6 |
| Prior mix | -0.001217 | [-0.003693, +0.001292] | [-0.004048, +0.001324] | 2/6 |
| No daily inputs | +0.001927 | [+0.001027, +0.002927] | [+0.001399, +0.002681] | 6/6 |

### 30 days

20,550 recorded. Every new forecast shares Soon’s expected 19,951.33 events. Soon’s count log score was -92314.189.

| Model | Revised vs Soon | Delayed vs Soon |
| --- | ---: | ---: |
| **Local Makoto mix** | +0.000565 | +0.000419 |
| Local matched ridge | +0.000716 | +0.000609 |
| Local matched CART | -0.000449 | -0.000448 |
| Local no daily inputs | +0.000325 | +0.000051 |
| Global Makoto mix | +0.000780 | +0.000721 |
| Global matched ridge | +0.001008 | +0.001011 |
| Global matched CART | -0.000054 | -0.000042 |
| Global no daily inputs | +0.000657 | +0.000408 |
| Prior ridge | +0.000461 | -0.001165 |
| Prior CART | +0.000666 | -0.002551 |
| Prior mix | -0.000068 | -0.002145 |
| Earlier geometry-b-local | +0.002105 | — |

#### Revised reports

The selected mix scored -92302.579. Each row subtracts the reference from the mix. Ranges resample region-quarters or entire fitting windows. The last column counts positive fitting windows.

| Reference | Gain | Region-quarter 95% | Window 95% | Wins |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.000565 | [-0.001528, +0.002623] | [-0.001832, +0.002818] | 4/6 |
| Matched ridge | -0.000151 | [-0.000915, +0.000567] | [-0.001005, +0.000572] | 4/6 |
| Matched CART | +0.001014 | [+0.000040, +0.001990] | [+0.000027, +0.001889] | 5/6 |
| Prior ridge | +0.000104 | [-0.003304, +0.003576] | [-0.002502, +0.002637] | 3/6 |
| Prior CART | -0.000101 | [-0.004366, +0.004052] | [-0.003761, +0.002691] | 4/6 |
| Prior mix | +0.000633 | [-0.003429, +0.004866] | [-0.001874, +0.003162] | 3/6 |
| No daily inputs | +0.000240 | [-0.000784, +0.001229] | [-0.000987, +0.001651] | 3/6 |

#### Delayed reports

The selected mix scored -92305.581. Each row subtracts the reference from the mix. Ranges resample region-quarters or entire fitting windows. The last column counts positive fitting windows.

| Reference | Gain | Region-quarter 95% | Window 95% | Wins |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.000419 | [-0.001568, +0.002332] | [-0.002049, +0.002658] | 4/6 |
| Matched ridge | -0.000190 | [-0.000969, +0.000542] | [-0.001094, +0.000559] | 4/6 |
| Matched CART | +0.000867 | [-0.000106, +0.001794] | [-0.000155, +0.001763] | 5/6 |
| Prior ridge | +0.001583 | [-0.002262, +0.005888] | [-0.001122, +0.004283] | 4/6 |
| Prior CART | +0.002970 | [-0.001652, +0.007390] | [-0.000135, +0.006260] | 5/6 |
| Prior mix | +0.002564 | [-0.001842, +0.007419] | [-0.000591, +0.005819] | 4/6 |
| No daily inputs | +0.000368 | [-0.000725, +0.001404] | [-0.000830, +0.001777] | 3/6 |

## [2026 through December 21](extension.json)

### 7 days

1,949 recorded. Every new forecast shares Soon’s expected 1,965.23 events. Soon’s count log score was -10605.595.

| Model | Revised vs Soon | Delayed vs Soon |
| --- | ---: | ---: |
| **Local Makoto mix** | +0.004122 | +0.003800 |
| Local matched ridge | +0.003783 | +0.003472 |
| Local matched CART | +0.005702 | +0.005804 |
| Local no daily inputs | +0.000637 | +0.000226 |
| Global Makoto mix | +0.003904 | +0.003782 |
| Global matched ridge | +0.002830 | +0.002801 |
| Global matched CART | +0.004827 | +0.005387 |
| Global no daily inputs | +0.000759 | +0.000189 |
| Prior ridge | -0.000268 | -0.000559 |
| Prior CART | -0.000831 | -0.001308 |
| Prior mix | -0.001114 | -0.000554 |

#### Revised reports

The selected mix scored -10597.561. Each row subtracts the reference from the mix. Ranges resample region-quarters or entire fitting windows. The last column counts positive fitting windows.

| Reference | Gain | Region-quarter 95% | Window 95% | Wins |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.004122 | [+0.001377, +0.006813] | — | 1/1 |
| Matched ridge | +0.000339 | [-0.000959, +0.001588] | — | 1/1 |
| Matched CART | -0.001580 | [-0.003916, +0.000828] | — | 0/1 |
| Prior ridge | +0.004389 | [-0.003165, +0.011344] | — | 1/1 |
| Prior CART | +0.004953 | [-0.004300, +0.014965] | — | 1/1 |
| Prior mix | +0.005236 | [-0.002495, +0.012987] | — | 1/1 |
| No daily inputs | +0.003485 | [+0.001398, +0.005405] | — | 1/1 |

#### Delayed reports

The selected mix scored -10598.188. Each row subtracts the reference from the mix. Ranges resample region-quarters or entire fitting windows. The last column counts positive fitting windows.

| Reference | Gain | Region-quarter 95% | Window 95% | Wins |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.003800 | [+0.001220, +0.006339] | — | 1/1 |
| Matched ridge | +0.000329 | [-0.000967, +0.001584] | — | 1/1 |
| Matched CART | -0.002004 | [-0.004133, +0.000067] | — | 0/1 |
| Prior ridge | +0.004359 | [-0.003696, +0.011812] | — | 1/1 |
| Prior CART | +0.005108 | [-0.002854, +0.014269] | — | 1/1 |
| Prior mix | +0.004354 | [-0.003684, +0.012156] | — | 1/1 |
| No daily inputs | +0.003574 | [+0.001427, +0.005605] | — | 1/1 |

### 30 days

1,839 recorded. Every new forecast shares Soon’s expected 1,940.82 events. Soon’s count log score was -7901.247.

| Model | Revised vs Soon | Delayed vs Soon |
| --- | ---: | ---: |
| **Local Makoto mix** | +0.002018 | +0.002488 |
| Local matched ridge | +0.001642 | +0.002173 |
| Local matched CART | +0.001804 | +0.001918 |
| Local no daily inputs | +0.001644 | +0.002226 |
| Global Makoto mix | +0.000017 | +0.000413 |
| Global matched ridge | -0.000529 | -0.000249 |
| Global matched CART | -0.000608 | -0.000330 |
| Global no daily inputs | +0.000902 | +0.001085 |
| Prior ridge | +0.004368 | +0.002667 |
| Prior CART | +0.003802 | -0.000077 |
| Prior mix | +0.001470 | -0.000051 |
| Earlier geometry-b-local | -0.002761 | — |

#### Revised reports

The selected mix scored -7897.536. Each row subtracts the reference from the mix. Ranges resample region-quarters or entire fitting windows. The last column counts positive fitting windows.

| Reference | Gain | Region-quarter 95% | Window 95% | Wins |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.002018 | [-0.003392, +0.007073] | — | 1/1 |
| Matched ridge | +0.000375 | [-0.001618, +0.002358] | — | 1/1 |
| Matched CART | +0.000214 | [-0.002161, +0.002578] | — | 1/1 |
| Prior ridge | -0.002350 | [-0.011277, +0.007103] | — | 0/1 |
| Prior CART | -0.001784 | [-0.012708, +0.009709] | — | 0/1 |
| Prior mix | +0.000548 | [-0.010393, +0.011718] | — | 1/1 |
| No daily inputs | +0.000374 | [-0.003901, +0.004338] | — | 1/1 |

#### Delayed reports

The selected mix scored -7896.671. Each row subtracts the reference from the mix. Ranges resample region-quarters or entire fitting windows. The last column counts positive fitting windows.

| Reference | Gain | Region-quarter 95% | Window 95% | Wins |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.002488 | [-0.003053, +0.007684] | — | 1/1 |
| Matched ridge | +0.000315 | [-0.001665, +0.002247] | — | 1/1 |
| Matched CART | +0.000570 | [-0.001918, +0.003069] | — | 1/1 |
| Prior ridge | -0.000179 | [-0.009257, +0.009589] | — | 0/1 |
| Prior CART | +0.002565 | [-0.008739, +0.014192] | — | 1/1 |
| Prior mix | +0.002539 | [-0.008156, +0.013642] | — | 1/1 |
| No daily inputs | +0.000262 | [-0.004044, +0.004301] | — | 1/1 |

## [2004–13 development](dev.json)

### 7 days

20,058 recorded. Every new forecast shares Soon’s expected 20,344.30 events. Soon’s count log score was -112975.698.

| Model | Revised vs Soon | Delayed vs Soon |
| --- | ---: | ---: |
| **Local Makoto mix** | +0.002042 | +0.001754 |
| Local matched ridge | +0.002003 | +0.001937 |
| Local matched CART | +0.000996 | +0.000740 |
| Local no daily inputs | +0.000883 | +0.000515 |
| Global Makoto mix | +0.001248 | +0.000787 |
| Global matched ridge | +0.001315 | +0.001108 |
| Global matched CART | +0.000166 | -0.000058 |
| Global no daily inputs | -0.001344 | -0.001988 |
| Prior ridge | -0.004688 | -0.003654 |
| Prior CART | -0.004370 | -0.005516 |
| Prior mix | -0.006087 | -0.004989 |

#### Revised reports

The selected mix scored -112934.742. Each row subtracts the reference from the mix. Ranges resample region-quarters or entire fitting windows. The last column counts positive fitting windows.

| Reference | Gain | Region-quarter 95% | Window 95% | Wins |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.002042 | [-0.000715, +0.004643] | [+0.000531, +0.003560] | 4/5 |
| Matched ridge | +0.000039 | [-0.001195, +0.001176] | [-0.001003, +0.001190] | 3/5 |
| Matched CART | +0.001046 | [+0.000056, +0.001971] | [+0.000119, +0.002070] | 4/5 |
| Prior ridge | +0.006730 | [+0.000946, +0.013168] | [-0.001804, +0.016095] | 3/5 |
| Prior CART | +0.006412 | [-0.000948, +0.013918] | [-0.003604, +0.017247] | 3/5 |
| Prior mix | +0.008129 | [+0.001366, +0.015290] | [-0.001659, +0.019101] | 3/5 |
| No daily inputs | +0.001159 | [+0.000338, +0.001991] | [+0.000659, +0.001543] | 5/5 |

#### Delayed reports

The selected mix scored -112940.509. Each row subtracts the reference from the mix. Ranges resample region-quarters or entire fitting windows. The last column counts positive fitting windows.

| Reference | Gain | Region-quarter 95% | Window 95% | Wins |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.001754 | [-0.000845, +0.004154] | [+0.000357, +0.002965] | 4/5 |
| Matched ridge | -0.000183 | [-0.001387, +0.000910] | [-0.001097, +0.000677] | 3/5 |
| Matched CART | +0.001014 | [+0.000048, +0.001877] | [-0.000195, +0.002153] | 4/5 |
| Prior ridge | +0.005408 | [+0.000310, +0.011029] | [-0.002819, +0.014575] | 3/5 |
| Prior CART | +0.007270 | [+0.000591, +0.014404] | [-0.003828, +0.017914] | 3/5 |
| Prior mix | +0.006743 | [+0.000213, +0.013453] | [-0.002466, +0.017435] | 3/5 |
| No daily inputs | +0.001239 | [+0.000417, +0.002085] | [+0.000737, +0.001679] | 5/5 |

### 30 days

19,884 recorded. Every new forecast shares Soon’s expected 20,223.97 events. Soon’s count log score was -88169.390.

| Model | Revised vs Soon | Delayed vs Soon |
| --- | ---: | ---: |
| **Local Makoto mix** | +0.003730 | +0.003757 |
| Local matched ridge | +0.001925 | +0.002016 |
| Local matched CART | +0.003146 | +0.003252 |
| Local no daily inputs | +0.002892 | +0.002897 |
| Global Makoto mix | +0.003551 | +0.003807 |
| Global matched ridge | +0.001333 | +0.001641 |
| Global matched CART | +0.003478 | +0.003865 |
| Global no daily inputs | +0.002864 | +0.003044 |
| Prior ridge | +0.002599 | +0.002997 |
| Prior CART | -0.000219 | +0.000664 |
| Prior mix | +0.003269 | +0.003995 |
| Earlier geometry-b-local | +0.002146 | — |

#### Revised reports

The selected mix scored -88095.227. Each row subtracts the reference from the mix. Ranges resample region-quarters or entire fitting windows. The last column counts positive fitting windows.

| Reference | Gain | Region-quarter 95% | Window 95% | Wins |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.003730 | [+0.000996, +0.006993] | [+0.000727, +0.006585] | 4/5 |
| Matched ridge | +0.001805 | [+0.000843, +0.002838] | [+0.001095, +0.002645] | 5/5 |
| Matched CART | +0.000584 | [-0.000628, +0.001735] | [-0.000209, +0.001359] | 3/5 |
| Prior ridge | +0.001131 | [-0.004519, +0.006780] | [-0.002053, +0.003978] | 3/5 |
| Prior CART | +0.003949 | [-0.002506, +0.010340] | [-0.000478, +0.007646] | 4/5 |
| Prior mix | +0.000461 | [-0.006652, +0.007404] | [-0.003208, +0.004521] | 2/5 |
| No daily inputs | +0.000838 | [-0.000145, +0.001699] | [-0.000171, +0.002098] | 4/5 |

#### Delayed reports

The selected mix scored -88094.693. Each row subtracts the reference from the mix. Ranges resample region-quarters or entire fitting windows. The last column counts positive fitting windows.

| Reference | Gain | Region-quarter 95% | Window 95% | Wins |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.003757 | [+0.000949, +0.007144] | [+0.000786, +0.006712] | 4/5 |
| Matched ridge | +0.001741 | [+0.000788, +0.002774] | [+0.001059, +0.002558] | 5/5 |
| Matched CART | +0.000505 | [-0.000672, +0.001629] | [-0.000231, +0.001208] | 3/5 |
| Prior ridge | +0.000760 | [-0.005872, +0.006868] | [-0.003567, +0.004730] | 3/5 |
| Prior CART | +0.003093 | [-0.004146, +0.009982] | [-0.002672, +0.007622] | 4/5 |
| Prior mix | -0.000239 | [-0.007777, +0.006872] | [-0.005159, +0.004423] | 2/5 |
| No daily inputs | +0.000860 | [-0.000139, +0.001725] | [-0.000142, +0.002205] | 4/5 |
