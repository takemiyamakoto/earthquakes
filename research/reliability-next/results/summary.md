# Full forecast comparison

[Study](../README.md) · [Fixed tests](../PLAN.md) · [Verdict](verdict.json) · [Interactive view](../index.html)

All count gains use nats per M5+ event. A positive gain favors the named model over Soon. A positive difference favors the selected Makoto mix over that row. Brackets give paired 95% resampling ranges. The 2026 extension has only one fitting window. No annual or whole-window range is available there.

Both scenarios score the same events. Delays change only the extra correction. Years were used in earlier studies. None of these comparisons is prospective.

## [2014–25](replay.json)

### Revised

#### 24 hours

4,383 issues · 571,508,136 cell forecasts · 20,821 events · 17,664 occupied · Soon expected 20,512.4

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | +0.007354 | [+0.005435, +0.009455] | +0.000285 | [-0.000749, +0.001310] | [-0.001023, +0.001672] | 20,388.65 |
| CART | +0.007072 | [+0.004815, +0.009422] | +0.000566 | [-0.000493, +0.001636] | [-0.000910, +0.001807] | 20,380.23 |
| Makoto mix | +0.007639 | [+0.005431, +0.010038] | +0.000000 | [+0.000000, +0.000000] | [+0.000000, +0.000000] | 20,367.20 |
| Earlier ridge | +0.006519 | [+0.004611, +0.008490] | +0.001120 | [-0.000410, +0.002728] | [-0.001468, +0.003697] | 20,374.67 |
| Earlier CART | +0.006533 | [+0.004548, +0.008517] | +0.001106 | [-0.000375, +0.002711] | [-0.000697, +0.003084] | 20,359.76 |
| Earlier Deep | +0.007231 | [+0.005184, +0.009295] | +0.000408 | [-0.001074, +0.001979] | [-0.001725, +0.002516] | 20,350.52 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | +0.005885 | +0.001469 | +0.007354 |
| CART | +0.005795 | +0.001277 | +0.007072 |
| ReLU pairs | +0.006247 | +0.001349 | +0.007595 |
| Deep pairs | +0.005997 | +0.001403 | +0.007400 |
| Geometry pairs | +0.005615 | +0.001127 | +0.006742 |
| Makoto mix | +0.006155 | +0.001483 | +0.007639 |

Mix gain after dropping the busiest region-quarter +0.007513, after dropping ten +0.006921. Total log-rate terms for the first event +4.163 and repeats +9.721. The expected-count term adds +145.158 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 30.278956 | -135693.061 | 0.079242 | 16913.5 | 474 | 70.25% | 55.27% |
| Ridge | 30.233498 | -135532.531 | 0.067011 | 16719.9 | 469 | 56.75% | 57.36% |
| CART | 30.232797 | -135531.424 | 0.067157 | 16709.0 | 494 | 55.59% | 56.88% |
| Makoto mix | 30.233752 | -135523.863 | 0.068883 | 16724.7 | 481 | 56.10% | 58.21% |
| Mix at old conversion | 30.258471 | -135560.056 | 0.081787 | 16793.0 | 481 | 70.26% | 58.21% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | +0.045204 [+0.026027, +0.067946] | +0.009579 [+0.006606, +0.012439] | +0.010359 [-0.002291, +0.020091] |
| Ridge | -0.000254 [-0.003778, +0.003310] | +0.000491 [-0.000180, +0.001136] | -0.001872 [-0.006365, -0.000204] |
| CART | -0.000955 [-0.004163, +0.002449] | +0.000428 [-0.000256, +0.001171] | -0.001727 [-0.005962, +0.001711] |
| Mix at old conversion | +0.024719 [+0.011879, +0.038374] | +0.002049 [+0.000506, +0.003572] | +0.012904 [+0.002729, +0.020187] |

Annual and longitudinal differences use the mix minus each reference. Sectors start at 180° W and run east in 90° steps.

| Subset | Events | Soon | Ridge | CART | Earlier Deep |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2014 | 1749 | +0.012382 | +0.003050 | +0.003747 | +0.005400 |
| 2015 | 1571 | +0.007045 | +0.002780 | +0.000736 | +0.002869 |
| 2016 | 1706 | +0.001075 | -0.001457 | +0.000371 | +0.000760 |
| 2017 | 1566 | +0.002804 | +0.000078 | +0.004027 | -0.003817 |
| 2018 | 1768 | +0.003517 | -0.001366 | -0.000916 | -0.003843 |
| 2019 | 1645 | +0.003569 | -0.001279 | +0.001037 | -0.003824 |
| 2020 | 1449 | +0.010308 | +0.001806 | -0.000492 | +0.004526 |
| 2021 | 2227 | +0.010454 | +0.002319 | -0.000229 | -0.002418 |
| 2022 | 1725 | +0.006888 | -0.003149 | +0.001701 | +0.000335 |
| 2023 | 1780 | +0.007615 | +0.003401 | +0.002250 | +0.006117 |
| 2024 | 1507 | +0.008542 | -0.002942 | -0.002701 | -0.001819 |
| 2025 | 2128 | +0.014793 | -0.000402 | -0.002155 | +0.001131 |
| Sector 1 | 4283 | +0.006540 | +0.001580 | +0.000844 | +0.000708 |
| Sector 2 | 4088 | +0.011062 | +0.000626 | +0.000025 | +0.001824 |
| Sector 3 | 1869 | +0.011089 | -0.002753 | -0.000320 | -0.005473 |
| Sector 4 | 10581 | +0.006151 | +0.000165 | +0.000820 | +0.000778 |

| Start | Previous factor | Group rate a | Dispersion k |
| --- | ---: | ---: | ---: |
| 2014 | 0.843603 | 0.805041 | 0.639578 |
| 2016 | 0.860234 | 0.831261 | 0.722167 |
| 2018 | 0.861507 | 0.859417 | 0.789366 |
| 2020 | 0.861372 | 0.882850 | 1.010045 |
| 2022 | 0.842161 | 0.887094 | 0.894667 |
| 2024 | 0.855201 | 0.893088 | 1.481849 |

#### 7 days

624 issues · 81,364,608 cell forecasts · 20,761 events · 16,357 occupied · Soon expected 20,194.0

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | +0.001972 | [-0.000823, +0.005203] | -0.000784 | [-0.002135, +0.000626] | [-0.001789, +0.000173] | 20,248.70 |
| CART | +0.000945 | [-0.002757, +0.005278] | +0.000244 | [-0.001203, +0.001810] | [-0.000785, +0.001621] | 20,317.77 |
| Makoto mix | +0.001189 | [-0.002371, +0.005238] | +0.000000 | [+0.000000, +0.000000] | [+0.000000, +0.000000] | 20,212.34 |
| Earlier ridge | +0.001327 | [-0.001358, +0.004404] | -0.000139 | [-0.002437, +0.002110] | [-0.003009, +0.003083] | 20,289.13 |
| Earlier CART | +0.000741 | [-0.002095, +0.004040] | +0.000448 | [-0.001747, +0.002526] | [-0.002270, +0.003402] | 20,293.64 |
| Earlier Deep | +0.000951 | [-0.002540, +0.005063] | +0.000237 | [-0.002572, +0.003418] | [-0.002733, +0.004369] | 20,284.17 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | -0.000197 | +0.002169 | +0.001972 |
| CART | -0.000678 | +0.001623 | +0.000945 |
| ReLU pairs | -0.001396 | +0.002531 | +0.001134 |
| Deep pairs | -0.001369 | +0.002143 | +0.000774 |
| Geometry pairs | -0.001376 | +0.001458 | +0.000083 |
| Makoto mix | -0.001097 | +0.002285 | +0.001189 |

Mix gain after dropping the busiest region-quarter +0.000537, after dropping ten -0.000698. Total log-rate terms for the first event -60.269 and repeats +103.238. The expected-count term adds -18.294 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 196.088658 | -101058.462 | 0.061029 | 15675.3 | 336 | 69.88% | 52.38% |
| Ridge | 196.008448 | -101046.458 | 0.053079 | 15540.5 | 367 | 53.33% | 50.14% |
| CART | 196.020541 | -101067.495 | 0.057026 | 15533.0 | 422 | 51.16% | 50.00% |
| Makoto mix | 196.037743 | -101062.562 | 0.060433 | 15523.4 | 405 | 51.34% | 50.37% |
| Mix at old conversion | 196.291894 | -101104.908 | 0.074141 | 15627.8 | 405 | 69.58% | 50.37% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | +0.050914 [-0.055737, +0.150032] | -0.000251 [-0.003133, +0.002646] | +0.000596 [-0.009798, +0.009566] |
| Ridge | -0.029295 [-0.063881, +0.002441] | -0.000984 [-0.001709, -0.000318] | -0.007354 [-0.010228, -0.000861] |
| CART | -0.017203 [-0.041303, +0.006528] | +0.000302 [-0.000532, +0.001128] | -0.003407 [-0.005090, +0.000037] |
| Mix at old conversion | +0.254151 [+0.148145, +0.361372] | +0.002589 [+0.000868, +0.004461] | +0.013708 [+0.004678, +0.021581] |

#### 30 days

144 issues · 18,776,448 cell forecasts · 20,550 events · 15,195 occupied · Soon expected 19,951.3

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | +0.000461 | [-0.002884, +0.003814] | -0.000529 | [-0.002202, +0.000976] | [-0.001435, +0.000445] | 20,250.72 |
| CART | +0.000666 | [-0.003559, +0.005127] | -0.000734 | [-0.003810, +0.001942] | [-0.003335, +0.002030] | 20,223.36 |
| Makoto mix | -0.000068 | [-0.003981, +0.003313] | +0.000000 | [+0.000000, +0.000000] | [+0.000000, +0.000000] | 20,245.28 |
| Earlier ridge | -0.000980 | [-0.004299, +0.002147] | +0.000912 | [-0.001697, +0.003401] | [-0.002302, +0.004046] | 20,151.81 |
| Earlier CART | -0.001103 | [-0.004612, +0.002334] | +0.001035 | [-0.001390, +0.003479] | [-0.001889, +0.004169] | 20,147.19 |
| Earlier Deep | -0.001246 | [-0.004952, +0.002216] | +0.001178 | [-0.001529, +0.003820] | [-0.001708, +0.004111] | 20,116.37 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | -0.000067 | +0.000527 | +0.000461 |
| CART | +0.000289 | +0.000377 | +0.000666 |
| ReLU pairs | -0.000636 | +0.000588 | -0.000047 |
| Deep pairs | -0.001485 | +0.000886 | -0.000599 |
| Geometry pairs | -0.000896 | -0.000571 | -0.001467 |
| Makoto mix | -0.000687 | +0.000619 | -0.000068 |

Mix gain after dropping the busiest region-quarter +0.000556, after dropping ten -0.000333. Total log-rate terms for the first event +243.692 and repeats +48.851. The expected-count term adds -293.944 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 767.785452 | -75115.108 | 0.054221 | 14503.4 | 192 | 70.32% | 70.31% |
| Ridge | 768.113928 | -75126.708 | 0.045464 | 14542.4 | 189 | 60.60% | 68.78% |
| CART | 768.312210 | -75152.894 | 0.051329 | 14470.8 | 193 | 59.84% | 66.32% |
| Makoto mix | 768.161613 | -75116.555 | 0.049253 | 14478.3 | 194 | 60.11% | 67.53% |
| Mix at old conversion | 767.820188 | -75083.173 | 0.036057 | 14706.5 | 194 | 71.31% | 67.53% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | -0.376161 [-0.697870, -0.064785] | -0.000095 [-0.002465, +0.002204] | +0.004967 [-0.005820, +0.015114] |
| Ridge | -0.047685 [-0.117392, +0.011564] | +0.000668 [-0.000157, +0.001406] | -0.003789 [-0.005716, +0.004564] |
| CART | +0.150596 [+0.008483, +0.301968] | +0.002392 [+0.001256, +0.003577] | +0.002076 [-0.000547, +0.003891] |
| Mix at old conversion | -0.341426 [-0.585194, -0.115264] | -0.002197 [-0.003718, -0.000766] | -0.013196 [-0.023406, -0.002814] |

### Delayed

#### 24 hours

4,383 issues · 571,508,136 cell forecasts · 20,821 events · 17,664 occupied · Soon expected 20,512.4

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | +0.007128 | [+0.004922, +0.009498] | +0.000277 | [-0.000648, +0.001245] | [-0.000967, +0.001453] | 20,355.12 |
| CART | +0.006771 | [+0.004389, +0.009217] | +0.000633 | [-0.000428, +0.001712] | [-0.000488, +0.001807] | 20,348.16 |
| Makoto mix | +0.007405 | [+0.005036, +0.009859] | +0.000000 | [+0.000000, +0.000000] | [+0.000000, +0.000000] | 20,319.94 |
| Earlier ridge | +0.004078 | [+0.002135, +0.006135] | +0.003327 | [+0.001378, +0.005369] | [+0.000803, +0.005785] | 20,174.85 |
| Earlier CART | +0.003938 | [+0.001898, +0.005971] | +0.003467 | [+0.001547, +0.005515] | [+0.001525, +0.005424] | 20,156.41 |
| Earlier Deep | +0.004826 | [+0.002869, +0.006903] | +0.002579 | [+0.000698, +0.004525] | [+0.000449, +0.004635] | 20,132.84 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | +0.005619 | +0.001509 | +0.007128 |
| CART | +0.005446 | +0.001326 | +0.006771 |
| ReLU pairs | +0.006053 | +0.001383 | +0.007436 |
| Deep pairs | +0.005841 | +0.001424 | +0.007265 |
| Geometry pairs | +0.005074 | +0.001136 | +0.006209 |
| Makoto mix | +0.005897 | +0.001508 | +0.007405 |

Mix gain after dropping the busiest region-quarter +0.007627, after dropping ten +0.007306. Total log-rate terms for the first event +31.513 and repeats -69.754. The expected-count term adds +192.412 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 30.278956 | -135693.061 | 0.079242 | 16913.5 | 474 | 70.25% | 55.27% |
| Ridge | 30.233810 | -135522.497 | 0.061822 | 16722.5 | 432 | 58.14% | 57.41% |
| CART | 30.233133 | -135523.109 | 0.061966 | 16717.1 | 443 | 57.67% | 57.56% |
| Makoto mix | 30.234602 | -135516.775 | 0.061145 | 16732.4 | 445 | 57.87% | 56.40% |
| Mix at old conversion | 30.249511 | -135531.244 | 0.068717 | 16821.7 | 445 | 69.17% | 56.40% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | +0.044354 [+0.023901, +0.068247] | +0.009980 [+0.007067, +0.012838] | +0.018097 [+0.002903, +0.027594] |
| Ridge | -0.000792 [-0.003887, +0.002211] | +0.000324 [-0.000283, +0.000909] | +0.000677 [-0.003567, +0.002357] |
| CART | -0.001469 [-0.004621, +0.001728] | +0.000359 [-0.000306, +0.001025] | +0.000821 [-0.003832, +0.003425] |
| Mix at old conversion | +0.014910 [+0.005525, +0.025123] | +0.000819 [-0.000487, +0.002117] | +0.007571 [-0.003362, +0.014681] |

Annual and longitudinal differences use the mix minus each reference. Sectors start at 180° W and run east in 90° steps.

| Subset | Events | Soon | Ridge | CART | Earlier Deep |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2014 | 1749 | +0.011974 | +0.002679 | +0.004277 | +0.009418 |
| 2015 | 1571 | +0.002626 | +0.001469 | +0.000582 | +0.002942 |
| 2016 | 1706 | +0.001464 | -0.001639 | -0.000398 | +0.003004 |
| 2017 | 1566 | -0.000389 | +0.000908 | +0.005098 | -0.005173 |
| 2018 | 1768 | +0.005062 | -0.000806 | -0.001157 | +0.000944 |
| 2019 | 1645 | +0.004359 | -0.001083 | +0.001348 | -0.003032 |
| 2020 | 1449 | +0.011957 | +0.001543 | -0.000415 | +0.005168 |
| 2021 | 2227 | +0.008892 | +0.002064 | -0.001054 | +0.000302 |
| 2022 | 1725 | +0.009685 | -0.001557 | +0.001631 | +0.001623 |
| 2023 | 1780 | +0.007615 | +0.003697 | +0.001090 | +0.006329 |
| 2024 | 1507 | +0.010513 | -0.002900 | -0.000049 | +0.002492 |
| 2025 | 2128 | +0.013092 | -0.001414 | -0.002075 | +0.006069 |
| Sector 1 | 4283 | +0.005929 | +0.001343 | +0.000301 | +0.001693 |
| Sector 2 | 4088 | +0.011257 | +0.000466 | +0.000494 | +0.006085 |
| Sector 3 | 1869 | +0.015877 | -0.002214 | +0.000404 | +0.003122 |
| Sector 4 | 10581 | +0.005017 | +0.000212 | +0.000862 | +0.001487 |

| Start | Previous factor | Group rate a | Dispersion k |
| --- | ---: | ---: | ---: |
| 2014 | 0.843603 | 0.802542 | 0.478707 |
| 2016 | 0.860234 | 0.828309 | 0.531269 |
| 2018 | 0.861507 | 0.855809 | 0.579065 |
| 2020 | 0.861372 | 0.878361 | 0.744025 |
| 2022 | 0.842161 | 0.882925 | 0.688932 |
| 2024 | 0.855201 | 0.887690 | 1.169637 |

#### 7 days

624 issues · 81,364,608 cell forecasts · 20,761 events · 16,357 occupied · Soon expected 20,194.0

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | +0.003876 | [+0.001284, +0.006617] | -0.000534 | [-0.001964, +0.000895] | [-0.001836, +0.000546] | 20,243.65 |
| CART | +0.003589 | [+0.000101, +0.007452] | -0.000248 | [-0.001856, +0.001415] | [-0.000945, +0.000562] | 20,260.50 |
| Makoto mix | +0.003342 | [+0.000399, +0.006455] | +0.000000 | [+0.000000, +0.000000] | [+0.000000, +0.000000] | 20,175.57 |
| Earlier ridge | +0.001123 | [-0.001281, +0.003400] | +0.002219 | [-0.000255, +0.004952] | [-0.000827, +0.005183] | 20,026.25 |
| Earlier CART | +0.000651 | [-0.001867, +0.003067] | +0.002690 | [+0.000217, +0.005270] | [+0.000097, +0.005247] | 20,023.07 |
| Earlier Deep | +0.000617 | [-0.002570, +0.003834] | +0.002724 | [-0.000534, +0.007069] | [-0.000524, +0.006918] | 19,978.13 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | +0.001604 | +0.002272 | +0.003876 |
| CART | +0.001783 | +0.001807 | +0.003589 |
| ReLU pairs | +0.000830 | +0.002704 | +0.003534 |
| Deep pairs | +0.000468 | +0.002254 | +0.002722 |
| Geometry pairs | +0.000794 | +0.001577 | +0.002370 |
| Makoto mix | +0.000921 | +0.002421 | +0.003342 |

Mix gain after dropping the busiest region-quarter +0.002457, after dropping ten +0.001415. Total log-rate terms for the first event +18.007 and repeats +32.882. The expected-count term adds +18.484 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 196.088658 | -101058.462 | 0.061029 | 15675.3 | 336 | 69.88% | 52.38% |
| Ridge | 195.973408 | -101012.315 | 0.052282 | 15535.3 | 324 | 55.18% | 52.47% |
| CART | 195.985757 | -101030.640 | 0.053923 | 15519.9 | 347 | 53.73% | 52.45% |
| Makoto mix | 196.002219 | -101026.146 | 0.057960 | 15518.3 | 344 | 53.63% | 51.45% |
| Mix at old conversion | 196.133702 | -101035.525 | 0.062259 | 15675.8 | 344 | 68.29% | 51.45% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | +0.086438 [-0.023262, +0.191778] | +0.001976 [-0.000936, +0.004852] | +0.003069 [-0.008514, +0.012439] |
| Ridge | -0.028811 [-0.054286, -0.006128] | -0.000846 [-0.001531, -0.000221] | -0.005678 [-0.010127, -0.000294] |
| CART | -0.016463 [-0.042588, +0.009144] | +0.000275 [-0.000565, +0.001095] | -0.004037 [-0.006052, +0.000305] |
| Mix at old conversion | +0.131483 [+0.051169, +0.214447] | +0.000573 [-0.001047, +0.002273] | +0.004299 [-0.005764, +0.012622] |

#### 30 days

144 issues · 18,776,448 cell forecasts · 20,550 events · 15,195 occupied · Soon expected 19,951.3

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | -0.001165 | [-0.004994, +0.002434] | -0.000981 | [-0.002570, +0.000445] | [-0.002650, +0.000482] | 20,297.36 |
| CART | -0.002551 | [-0.006608, +0.001682] | +0.000406 | [-0.002150, +0.002621] | [-0.000894, +0.002047] | 20,332.33 |
| Makoto mix | -0.002145 | [-0.006549, +0.001680] | +0.000000 | [+0.000000, +0.000000] | [+0.000000, +0.000000] | 20,315.64 |
| Earlier ridge | -0.003739 | [-0.008754, +0.000582] | +0.001594 | [-0.001334, +0.004624] | [-0.001999, +0.005097] | 19,964.82 |
| Earlier CART | -0.005098 | [-0.010393, -0.000630] | +0.002953 | [+0.000001, +0.006065] | [-0.000231, +0.006090] | 19,962.27 |
| Earlier Deep | -0.004381 | [-0.010132, +0.000337] | +0.002236 | [-0.000910, +0.005630] | [-0.000895, +0.005562] | 19,925.23 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | -0.002167 | +0.001002 | -0.001165 |
| CART | -0.003288 | +0.000738 | -0.002551 |
| ReLU pairs | -0.003509 | +0.000777 | -0.002732 |
| Deep pairs | -0.003594 | +0.001075 | -0.002520 |
| Geometry pairs | -0.002679 | -0.000297 | -0.002976 |
| Makoto mix | -0.002984 | +0.000839 | -0.002145 |

Mix gain after dropping the busiest region-quarter -0.001072, after dropping ten -0.002093. Total log-rate terms for the first event +302.328 and repeats +17.893. The expected-count term adds -364.306 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 767.785452 | -75115.108 | 0.054221 | 14503.4 | 192 | 70.32% | 70.31% |
| Ridge | 768.218887 | -75135.424 | 0.045398 | 14535.4 | 181 | 59.99% | 71.27% |
| CART | 768.406646 | -75163.322 | 0.050910 | 14472.6 | 179 | 59.41% | 70.39% |
| Makoto mix | 768.275759 | -75127.707 | 0.050126 | 14468.6 | 182 | 59.54% | 69.78% |
| Mix at old conversion | 767.897416 | -75091.309 | 0.030381 | 14778.7 | 182 | 70.05% | 69.78% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | -0.490306 [-0.860697, -0.140624] | -0.000829 [-0.003255, +0.001508] | +0.004095 [-0.006253, +0.014232] |
| Ridge | -0.056871 [-0.126889, +0.011440] | +0.000508 [-0.000344, +0.001259] | -0.004728 [-0.006572, +0.003267] |
| CART | +0.130888 [-0.017677, +0.279253] | +0.002344 [+0.001170, +0.003531] | +0.000785 [-0.001964, +0.002754] |
| Mix at old conversion | -0.378343 [-0.612055, -0.161878] | -0.002395 [-0.003950, -0.000989] | -0.019745 [-0.028961, -0.005997] |

## [2026 to December 21](extension.json)

### Revised

#### 24 hours

355 issues · 46,289,160 cell forecasts · 1,971 events · 1,649 occupied · Soon expected 1,931.3

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | +0.016577 | [+0.010745, +0.023786] | +0.001615 | [-0.001927, +0.004959] | — | 1,905.54 |
| CART | +0.016397 | [+0.009893, +0.023657] | +0.001795 | [-0.000514, +0.004077] | — | 1,900.61 |
| Makoto mix | +0.018192 | [+0.011434, +0.025787] | +0.000000 | [+0.000000, +0.000000] | — | 1,900.04 |
| Earlier ridge | +0.013298 | [+0.007494, +0.020586] | +0.004895 | [-0.000932, +0.010564] | — | 1,911.65 |
| Earlier CART | +0.014065 | [+0.008123, +0.021451] | +0.004127 | [-0.002049, +0.009837] | — | 1,908.17 |
| Earlier Deep | +0.013395 | [+0.007221, +0.021051] | +0.004797 | [-0.000927, +0.010367] | — | 1,904.73 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | +0.015720 | +0.000857 | +0.016577 |
| CART | +0.015744 | +0.000654 | +0.016397 |
| ReLU pairs | +0.017324 | +0.000929 | +0.018254 |
| Deep pairs | +0.017143 | +0.000859 | +0.018002 |
| Geometry pairs | +0.017782 | -0.000271 | +0.017511 |
| Makoto mix | +0.017553 | +0.000639 | +0.018192 |

Mix gain after dropping the busiest region-quarter +0.019106, after dropping ten +0.020752. Total log-rate terms for the first event +0.703 and repeats +3.848. The expected-count term adds +31.306 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 34.972651 | -12375.277 | 0.137186 | 1538.8 | 59 | 71.31% | 35.59% |
| Ridge | 34.799622 | -12332.945 | 0.065581 | 1595.1 | 53 | 54.22% | 39.62% |
| CART | 34.801543 | -12332.566 | 0.064976 | 1593.6 | 52 | 53.92% | 42.31% |
| Makoto mix | 34.787295 | -12330.827 | 0.065532 | 1591.9 | 54 | 53.34% | 40.74% |
| Mix at old conversion | 34.864468 | -12348.957 | 0.131813 | 1517.5 | 54 | 72.11% | 40.74% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | +0.185356 [+0.119370, +0.268289] | +0.026956 [+0.021923, +0.034769] | +0.071654 [+0.039905, +0.079092] |
| Ridge | +0.012327 [+0.002696, +0.021575] | +0.001285 [-0.000112, +0.002511] | +0.000049 [-0.009457, +0.006479] |
| CART | +0.014249 [+0.009630, +0.020192] | +0.001054 [-0.000088, +0.002195] | -0.000556 [-0.006989, +0.009655] |
| Mix at old conversion | +0.077174 [+0.035410, +0.146694] | +0.010995 [+0.003755, +0.019548] | +0.066281 [+0.032064, +0.072420] |

Annual and longitudinal differences use the mix minus each reference. Sectors start at 180° W and run east in 90° steps.

| Subset | Events | Soon | Ridge | CART | Earlier Deep |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2026 | 1971 | +0.018192 | +0.001615 | +0.001795 | +0.004797 |
| Sector 1 | 373 | -0.000449 | -0.003171 | +0.000931 | +0.002448 |
| Sector 2 | 322 | +0.020640 | -0.008544 | -0.004497 | -0.006268 |
| Sector 3 | 138 | +0.089793 | +0.006746 | +0.010343 | +0.011861 |
| Sector 4 | 1138 | +0.014927 | +0.005436 | +0.002822 | +0.007841 |

| Start | Previous factor | Group rate a | Dispersion k |
| --- | ---: | ---: | ---: |
| 2026 | 0.837483 | 0.899138 | 1.524894 |

#### 7 days

50 issues · 6,519,600 cell forecasts · 1,949 events · 1,494 occupied · Soon expected 1,965.2

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | -0.000268 | [-0.007668, +0.007627] | -0.000846 | [-0.004703, +0.003211] | — | 1,956.41 |
| CART | -0.000831 | [-0.011443, +0.008898] | -0.000282 | [-0.005152, +0.004242] | — | 1,947.34 |
| Makoto mix | -0.001114 | [-0.009156, +0.006912] | +0.000000 | [+0.000000, +0.000000] | — | 1,944.85 |
| Earlier ridge | -0.001257 | [-0.005365, +0.003360] | +0.000144 | [-0.006048, +0.005871] | — | 1,974.54 |
| Earlier CART | -0.000112 | [-0.004532, +0.004741] | -0.001002 | [-0.007369, +0.005028] | — | 1,971.48 |
| Earlier Deep | -0.000838 | [-0.005157, +0.003976] | -0.000276 | [-0.006925, +0.005731] | — | 1,973.12 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | -0.002581 | +0.002314 | -0.000268 |
| CART | -0.001689 | +0.000858 | -0.000831 |
| ReLU pairs | -0.003274 | +0.001374 | -0.001901 |
| Deep pairs | -0.003766 | +0.001333 | -0.002433 |
| Geometry pairs | -0.001946 | +0.002215 | +0.000268 |
| Makoto mix | -0.002842 | +0.001729 | -0.001114 |

Mix gain after dropping the busiest region-quarter -0.000505, after dropping ten +0.004049. Total log-rate terms for the first event -17.817 and repeats -4.740. The expected-count term adds +20.387 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 222.499978 | -8958.028 | 0.052873 | 1459.9 | 39 | 70.36% | 56.41% |
| Ridge | 222.246332 | -8950.764 | 0.027971 | 1525.2 | 39 | 54.68% | 53.85% |
| CART | 222.265630 | -8952.101 | 0.029615 | 1513.6 | 43 | 52.79% | 55.81% |
| Makoto mix | 222.296716 | -8953.401 | 0.030552 | 1521.1 | 43 | 52.27% | 53.49% |
| Mix at old conversion | 222.620272 | -8959.907 | 0.069611 | 1442.0 | 43 | 70.01% | 53.49% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | +0.203262 [+0.034960, +0.445938] | +0.003098 [-0.001467, +0.008881] | +0.022321 [-0.025767, +0.048888] |
| Ridge | -0.050384 [-0.105274, +0.022108] | -0.001765 [-0.003027, +0.000040] | -0.002580 [-0.015335, +0.018839] |
| CART | -0.031087 [-0.089562, +0.014611] | -0.000870 [-0.001960, +0.000331] | -0.000937 [-0.004450, +0.010074] |
| Mix at old conversion | +0.323556 [+0.243135, +0.415475] | +0.004355 [+0.001089, +0.007528] | +0.039060 [-0.036813, +0.067527] |

#### 30 days

11 issues · 1,434,312 cell forecasts · 1,839 events · 1,305 occupied · Soon expected 1,940.8

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | +0.004368 | [-0.003304, +0.012245] | -0.002898 | [-0.007390, +0.001775] | — | 1,923.46 |
| CART | +0.003802 | [-0.007146, +0.015112] | -0.002332 | [-0.006912, +0.002355] | — | 1,926.35 |
| Makoto mix | +0.001470 | [-0.008778, +0.012209] | +0.000000 | [+0.000000, +0.000000] | — | 1,920.25 |
| Earlier ridge | -0.000818 | [-0.008013, +0.006724] | +0.002288 | [-0.006311, +0.010873] | — | 1,947.40 |
| Earlier CART | -0.002252 | [-0.010039, +0.005490] | +0.003722 | [-0.004721, +0.012233] | — | 1,943.18 |
| Earlier Deep | -0.001430 | [-0.009428, +0.007449] | +0.002900 | [-0.004295, +0.010101] | — | 1,942.16 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | +0.004198 | +0.000170 | +0.004368 |
| CART | +0.004912 | -0.001109 | +0.003802 |
| ReLU pairs | +0.001972 | +0.000197 | +0.002169 |
| Deep pairs | +0.000481 | -0.000260 | +0.000221 |
| Geometry pairs | +0.000710 | -0.000073 | +0.000636 |
| Makoto mix | +0.001275 | +0.000195 | +0.001470 |

Mix gain after dropping the busiest region-quarter +0.001965, after dropping ten +0.009145. Total log-rate terms for the first event -10.313 and repeats -7.551. The expected-count term adds +20.567 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 853.914599 | -6216.354 | 0.053129 | 1326.9 | 39 | 71.04% | 58.97% |
| Ridge | 853.148755 | -6210.402 | 0.061766 | 1381.9 | 38 | 65.47% | 63.16% |
| CART | 853.116306 | -6205.767 | 0.060388 | 1379.3 | 39 | 66.12% | 64.10% |
| Makoto mix | 853.535507 | -6210.430 | 0.056662 | 1375.8 | 39 | 65.36% | 58.97% |
| Mix at old conversion | 853.762194 | -6212.842 | 0.049169 | 1312.2 | 39 | 71.65% | 58.97% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | +0.379092 [-0.469514, +0.743920] | +0.004539 [-0.004361, +0.009820] | -0.003532 [-0.027804, +0.033735] |
| Ridge | -0.386752 [-1.280221, +0.123802] | -0.000022 [-0.003149, +0.001761] | +0.005105 [-0.013791, +0.015521] |
| CART | -0.419201 [-1.026970, +0.093428] | -0.003573 [-0.005239, -0.001336] | +0.003726 [-0.016571, +0.011067] |
| Mix at old conversion | +0.226686 [-0.186199, +0.949237] | +0.001848 [+0.000072, +0.003508] | -0.007492 [-0.030732, +0.027184] |

### Delayed

#### 24 hours

355 issues · 46,289,160 cell forecasts · 1,971 events · 1,649 occupied · Soon expected 1,931.3

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | +0.019148 | [+0.011667, +0.028235] | +0.001300 | [-0.001770, +0.004356] | — | 1,894.31 |
| CART | +0.018471 | [+0.011408, +0.027519] | +0.001976 | [-0.000737, +0.004767] | — | 1,890.83 |
| Makoto mix | +0.020447 | [+0.013090, +0.029258] | +0.000000 | [+0.000000, +0.000000] | — | 1,887.35 |
| Earlier ridge | +0.005412 | [-0.001772, +0.013404] | +0.015035 | [+0.008386, +0.021729] | — | 1,895.23 |
| Earlier CART | +0.005981 | [-0.001501, +0.014292] | +0.014467 | [+0.007622, +0.021194] | — | 1,891.87 |
| Earlier Deep | +0.005599 | [-0.001822, +0.014021] | +0.014848 | [+0.008249, +0.021974] | — | 1,888.59 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | +0.018232 | +0.000916 | +0.019148 |
| CART | +0.017746 | +0.000725 | +0.018471 |
| ReLU pairs | +0.019279 | +0.001069 | +0.020348 |
| Deep pairs | +0.019229 | +0.000919 | +0.020148 |
| Geometry pairs | +0.020389 | -0.000301 | +0.020088 |
| Makoto mix | +0.019750 | +0.000697 | +0.020447 |

Mix gain after dropping the busiest region-quarter +0.022264, after dropping ten +0.023861. Total log-rate terms for the first event +2.228 and repeats -5.919. The expected-count term adds +43.992 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 34.972651 | -12375.277 | 0.137186 | 1538.8 | 59 | 71.31% | 35.59% |
| Ridge | 34.797009 | -12330.610 | 0.059212 | 1595.1 | 47 | 56.49% | 42.55% |
| CART | 34.797202 | -12330.212 | 0.059212 | 1593.2 | 47 | 56.17% | 42.55% |
| Makoto mix | 34.789186 | -12329.528 | 0.059382 | 1592.0 | 47 | 56.01% | 42.55% |
| Mix at old conversion | 34.841571 | -12342.868 | 0.118332 | 1518.2 | 47 | 71.70% | 42.55% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | +0.183465 [+0.105651, +0.266255] | +0.027743 [+0.022299, +0.036033] | +0.077804 [+0.034758, +0.085936] |
| Ridge | +0.007823 [-0.000950, +0.018262] | +0.000656 [-0.000912, +0.002491] | -0.000170 [-0.007166, +0.006144] |
| CART | +0.008016 [+0.003729, +0.012757] | +0.000415 [-0.001136, +0.002018] | -0.000170 [-0.003726, +0.006449] |
| Mix at old conversion | +0.052385 [+0.014128, +0.107823] | +0.008090 [+0.001324, +0.014664] | +0.058950 [+0.016287, +0.062705] |

Annual and longitudinal differences use the mix minus each reference. Sectors start at 180° W and run east in 90° steps.

| Subset | Events | Soon | Ridge | CART | Earlier Deep |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2026 | 1971 | +0.020447 | +0.001300 | +0.001976 | +0.014848 |
| Sector 1 | 373 | +0.002205 | -0.004233 | -0.000592 | +0.008594 |
| Sector 2 | 322 | +0.029951 | -0.007172 | -0.002241 | +0.008109 |
| Sector 3 | 138 | +0.103592 | +0.001519 | +0.001135 | +0.060648 |
| Sector 4 | 1138 | +0.013655 | +0.005483 | +0.004113 | +0.013252 |

| Start | Previous factor | Group rate a | Dispersion k |
| --- | ---: | ---: | ---: |
| 2026 | 0.837483 | 0.894008 | 1.205604 |

#### 7 days

50 issues · 6,519,600 cell forecasts · 1,949 events · 1,494 occupied · Soon expected 1,965.2

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | -0.000559 | [-0.008511, +0.007802] | +0.000005 | [-0.003342, +0.003451] | — | 1,953.89 |
| CART | -0.001308 | [-0.010795, +0.007636] | +0.000754 | [-0.003503, +0.004979] | — | 1,942.40 |
| Makoto mix | -0.000554 | [-0.008828, +0.007909] | +0.000000 | [+0.000000, +0.000000] | — | 1,938.83 |
| Earlier ridge | -0.001558 | [-0.006471, +0.003983] | +0.001004 | [-0.004800, +0.006551] | — | 1,955.72 |
| Earlier CART | -0.002969 | [-0.008918, +0.003653] | +0.002415 | [-0.003192, +0.007857] | — | 1,955.28 |
| Earlier Deep | -0.000832 | [-0.006036, +0.004888] | +0.000278 | [-0.005516, +0.005796] | — | 1,948.69 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | -0.002680 | +0.002121 | -0.000559 |
| CART | -0.002121 | +0.000813 | -0.001308 |
| ReLU pairs | -0.002959 | +0.001351 | -0.001609 |
| Deep pairs | -0.002860 | +0.001269 | -0.001591 |
| Geometry pairs | -0.001500 | +0.002117 | +0.000616 |
| Makoto mix | -0.002222 | +0.001668 | -0.000554 |

Mix gain after dropping the busiest region-quarter +0.000808, after dropping ten +0.006057. Total log-rate terms for the first event -12.795 and repeats -14.690. The expected-count term adds +26.406 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 222.499978 | -8958.028 | 0.052873 | 1459.9 | 39 | 70.36% | 56.41% |
| Ridge | 222.246959 | -8949.429 | 0.032873 | 1525.4 | 38 | 56.22% | 52.63% |
| CART | 222.268084 | -8951.625 | 0.040247 | 1515.4 | 42 | 54.37% | 54.76% |
| Makoto mix | 222.280106 | -8951.405 | 0.030769 | 1520.9 | 38 | 54.91% | 55.26% |
| Mix at old conversion | 222.490535 | -8955.568 | 0.064798 | 1445.8 | 38 | 69.32% | 55.26% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | +0.219873 [+0.055974, +0.428883] | +0.004433 [-0.000413, +0.010896] | +0.022104 [-0.026256, +0.058406] |
| Ridge | -0.033147 [-0.075499, +0.036936] | -0.001323 [-0.002208, +0.000109] | +0.002104 [-0.005718, +0.010023] |
| CART | -0.012022 [-0.099436, +0.039993] | +0.000147 [-0.000732, +0.000874] | +0.009478 [-0.006218, +0.017156] |
| Mix at old conversion | +0.210429 [+0.143919, +0.283040] | +0.002787 [-0.000340, +0.005657] | +0.034030 [-0.034652, +0.062479] |

#### 30 days

11 issues · 1,434,312 cell forecasts · 1,839 events · 1,305 occupied · Soon expected 1,940.8

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | +0.002667 | [-0.005209, +0.011043] | -0.002718 | [-0.006957, +0.001501] | — | 1,922.38 |
| CART | -0.000077 | [-0.011264, +0.011238] | +0.000026 | [-0.004696, +0.004483] | — | 1,925.34 |
| Makoto mix | -0.000051 | [-0.009896, +0.010299] | +0.000000 | [+0.000000, +0.000000] | — | 1,916.13 |
| Earlier ridge | +0.001032 | [-0.006629, +0.009019] | -0.001083 | [-0.010042, +0.008102] | — | 1,922.09 |
| Earlier CART | -0.000376 | [-0.008150, +0.007715] | +0.000325 | [-0.008595, +0.009412] | — | 1,918.18 |
| Earlier Deep | +0.001395 | [-0.007106, +0.010956] | -0.001446 | [-0.009671, +0.006760] | — | 1,912.32 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | +0.002370 | +0.000297 | +0.002667 |
| CART | +0.000939 | -0.001016 | -0.000077 |
| ReLU pairs | +0.000323 | +0.000292 | +0.000616 |
| Deep pairs | -0.001143 | -0.000146 | -0.001289 |
| Geometry pairs | -0.000802 | +0.000017 | -0.000786 |
| Makoto mix | -0.000350 | +0.000299 | -0.000051 |

Mix gain after dropping the busiest region-quarter +0.000682, after dropping ten +0.009007. Total log-rate terms for the first event -10.306 and repeats -14.472. The expected-count term adds +24.685 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 853.914599 | -6216.354 | 0.053129 | 1326.9 | 39 | 71.04% | 58.97% |
| Ridge | 853.516371 | -6211.966 | 0.066063 | 1381.0 | 38 | 64.25% | 60.53% |
| CART | 853.817106 | -6210.242 | 0.057315 | 1377.0 | 38 | 64.54% | 57.89% |
| Makoto mix | 853.987593 | -6212.525 | 0.056825 | 1374.2 | 35 | 65.66% | 62.86% |
| Mix at old conversion | 854.150764 | -6214.201 | 0.040550 | 1315.6 | 35 | 71.73% | 62.86% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | -0.072994 [-1.098243, +0.739348] | +0.002934 [-0.005795, +0.007168] | -0.003696 [-0.033857, +0.034332] |
| Ridge | -0.471222 [-1.169036, -0.072471] | -0.000428 [-0.003478, +0.001446] | +0.009238 [-0.011328, +0.020719] |
| CART | -0.170487 [-0.834405, +0.386701] | -0.001749 [-0.003909, +0.001135] | +0.000489 [-0.016697, +0.004649] |
| Mix at old conversion | +0.163171 [-0.149691, +0.656890] | +0.001284 [+0.000082, +0.002884] | -0.016275 [-0.025785, +0.014052] |

## [2004–13 development](dev.json)

### Revised

#### 24 hours

3,653 issues · 476,321,976 cell forecasts · 20,119 events · 16,686 occupied · Soon expected 20,504.6

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | +0.003455 | [+0.000277, +0.006458] | -0.001193 | [-0.002376, -0.000048] | [-0.002702, +0.000732] | 21,066.47 |
| CART | +0.000862 | [-0.002718, +0.004466] | +0.001400 | [-0.000107, +0.002877] | [-0.000716, +0.005235] | 21,071.42 |
| Makoto mix | +0.002262 | [-0.001294, +0.005767] | +0.000000 | [+0.000000, +0.000000] | [+0.000000, +0.000000] | 21,030.01 |
| Earlier ridge | +0.002059 | [-0.000886, +0.004750] | +0.000203 | [-0.001927, +0.002452] | [-0.002014, +0.003307] | 20,882.20 |
| Earlier CART | +0.002212 | [-0.000955, +0.005131] | +0.000050 | [-0.002203, +0.002466] | [-0.002155, +0.003002] | 20,904.78 |
| Earlier Deep | +0.002417 | [-0.000715, +0.005331] | -0.000155 | [-0.002276, +0.002103] | [-0.002484, +0.002683] | 20,882.27 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | +0.003614 | -0.000159 | +0.003455 |
| CART | +0.001492 | -0.000630 | +0.000862 |
| ReLU pairs | +0.002898 | -0.000544 | +0.002354 |
| Deep pairs | +0.002559 | -0.000751 | +0.001808 |
| Geometry pairs | +0.000978 | -0.000346 | +0.000632 |
| Makoto mix | +0.002548 | -0.000286 | +0.002262 |

Mix gain after dropping the busiest region-quarter +0.002724, after dropping ten +0.003175. Total log-rate terms for the first event +526.801 and repeats +44.147. The expected-count term adds -525.438 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 34.155420 | -125479.004 | 0.045417 | 16814.2 | 494 | 68.50% | 59.72% |
| Ridge | 34.135037 | -125382.765 | 0.061053 | 17556.8 | 482 | 53.65% | 60.79% |
| CART | 34.138633 | -125416.456 | 0.055437 | 17557.4 | 508 | 52.37% | 58.86% |
| Makoto mix | 34.139081 | -125389.173 | 0.057017 | 17561.9 | 501 | 52.70% | 58.48% |
| Mix at old conversion | 34.155213 | -125382.232 | 0.039849 | 17235.1 | 501 | 69.04% | 58.48% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | +0.016339 [-0.003225, +0.035915] | +0.005384 [+0.001767, +0.008827] | -0.011600 [-0.049986, +0.046361] |
| Ridge | -0.004043 [-0.007845, -0.000578] | -0.000384 [-0.001102, +0.000393] | +0.004037 [-0.000840, +0.007965] |
| CART | -0.000448 [-0.003769, +0.002806] | +0.001635 [+0.000518, +0.002967] | -0.001580 [-0.006031, +0.002100] |
| Mix at old conversion | +0.016132 [-0.004847, +0.036204] | -0.000416 [-0.002524, +0.001513] | -0.017168 [-0.031210, +0.015138] |

Annual and longitudinal differences use the mix minus each reference. Sectors start at 180° W and run east in 90° steps.

| Subset | Events | Soon | Ridge | CART | Earlier Deep |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2004 | 1670 | +0.007332 | +0.001490 | +0.007042 | +0.009366 |
| 2005 | 1844 | +0.008900 | +0.002388 | +0.010362 | +0.000871 |
| 2006 | 1879 | +0.007788 | -0.004112 | +0.001146 | -0.008222 |
| 2007 | 2284 | +0.003905 | -0.001187 | -0.000254 | +0.002510 |
| 2008 | 1965 | +0.001149 | +0.000774 | +0.003075 | -0.001291 |
| 2009 | 2071 | +0.012239 | -0.003945 | -0.001656 | +0.005212 |
| 2010 | 2397 | -0.012685 | -0.003184 | -0.002432 | -0.003446 |
| 2011 | 2701 | +0.000652 | -0.003360 | -0.000435 | +0.000300 |
| 2012 | 1698 | -0.002135 | +0.000295 | +0.001336 | -0.005070 |
| 2013 | 1610 | -0.001264 | +0.001495 | -0.001338 | -0.001763 |
| Sector 1 | 4022 | +0.007972 | -0.001374 | +0.001750 | +0.002408 |
| Sector 2 | 3135 | -0.002827 | -0.000300 | +0.000546 | +0.000750 |
| Sector 3 | 1673 | +0.005963 | -0.000064 | +0.003865 | +0.003295 |
| Sector 4 | 11289 | +0.001092 | -0.001543 | +0.001147 | -0.001830 |

| Start | Previous factor | Group rate a | Dispersion k |
| --- | ---: | ---: | ---: |
| 2004 | 0.895420 | 0.920000 | 1.500000 |
| 2006 | 0.828168 | 0.843965 | 0.914313 |
| 2008 | 0.839784 | 0.915483 | 1.542524 |
| 2010 | 0.864362 | 0.864056 | 1.335202 |
| 2012 | 0.800885 | 0.836259 | 0.787771 |

#### 7 days

520 issues · 67,803,840 cell forecasts · 20,058 events · 15,248 occupied · Soon expected 20,344.3

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | -0.004688 | [-0.010992, +0.001186] | -0.001398 | [-0.003795, +0.000889] | [-0.004222, +0.002522] | 20,841.13 |
| CART | -0.004370 | [-0.012024, +0.003201] | -0.001716 | [-0.004214, +0.000669] | [-0.002866, +0.000217] | 20,907.84 |
| Makoto mix | -0.006087 | [-0.013195, +0.000696] | +0.000000 | [+0.000000, +0.000000] | [+0.000000, +0.000000] | 20,801.12 |
| Earlier ridge | -0.002106 | [-0.006434, +0.002252] | -0.003981 | [-0.008557, +0.000415] | [-0.009474, +0.001120] | 20,795.83 |
| Earlier CART | -0.002332 | [-0.006546, +0.002029] | -0.003755 | [-0.008154, +0.000389] | [-0.009127, +0.001499] | 20,830.78 |
| Earlier Deep | -0.002569 | [-0.006874, +0.001684] | -0.003518 | [-0.008526, +0.000983] | [-0.010441, +0.002846] | 20,814.61 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | -0.003846 | -0.000842 | -0.004688 |
| CART | -0.003275 | -0.001095 | -0.004370 |
| ReLU pairs | -0.004149 | -0.001860 | -0.006009 |
| Deep pairs | -0.005808 | -0.001897 | -0.007705 |
| Geometry pairs | -0.005460 | -0.001345 | -0.006805 |
| Makoto mix | -0.004746 | -0.001341 | -0.006087 |

Mix gain after dropping the busiest region-quarter -0.004187, after dropping ten -0.002950. Total log-rate terms for the first event +301.284 and repeats +33.449. The expected-count term adds -456.820 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 218.617593 | -92643.319 | 0.039103 | 15374.8 | 394 | 69.70% | 56.60% |
| Ridge | 218.496847 | -92654.013 | 0.068774 | 16279.8 | 424 | 52.37% | 55.42% |
| CART | 218.505292 | -92679.257 | 0.069779 | 16293.6 | 443 | 52.23% | 54.40% |
| Makoto mix | 218.520413 | -92668.921 | 0.069667 | 16287.1 | 418 | 52.91% | 55.98% |
| Mix at old conversion | 218.736237 | -92680.677 | 0.032604 | 15686.2 | 418 | 70.75% | 55.98% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | +0.097179 [-0.041074, +0.247318] | -0.001679 [-0.006344, +0.002773] | -0.030563 [-0.066266, +0.032471] |
| Ridge | -0.023566 [-0.046935, -0.001282] | -0.000978 [-0.001749, -0.000140] | -0.000893 [-0.002909, +0.006402] |
| CART | -0.015122 [-0.047139, +0.016532] | +0.000678 [-0.000558, +0.001959] | +0.000112 [-0.003349, +0.002160] |
| Mix at old conversion | +0.215824 [+0.072901, +0.373473] | +0.000771 [-0.002540, +0.003942] | -0.037063 [-0.052331, +0.009830] |

#### 30 days

120 issues · 15,647,040 cell forecasts · 19,884 events · 14,068 occupied · Soon expected 20,224.0

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | +0.002599 | [-0.003138, +0.007963] | +0.000670 | [-0.002057, +0.003507] | [-0.000829, +0.002303] | 20,663.37 |
| CART | -0.000219 | [-0.006999, +0.006498] | +0.003488 | [+0.000978, +0.005868] | [+0.002010, +0.005106] | 20,869.16 |
| Makoto mix | +0.003269 | [-0.003769, +0.010658] | +0.000000 | [+0.000000, +0.000000] | [+0.000000, +0.000000] | 20,827.90 |
| Earlier ridge | +0.002045 | [-0.001777, +0.005654] | +0.001225 | [-0.004743, +0.007866] | [-0.004730, +0.008505] | 20,682.05 |
| Earlier CART | +0.001826 | [-0.002513, +0.005891] | +0.001444 | [-0.004303, +0.007872] | [-0.003600, +0.007963] | 20,709.02 |
| Earlier Deep | +0.002920 | [-0.001263, +0.007349] | +0.000349 | [-0.005670, +0.006431] | [-0.004707, +0.004858] | 20,663.62 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | +0.001343 | +0.001256 | +0.002599 |
| CART | -0.000697 | +0.000478 | -0.000219 |
| ReLU pairs | +0.002428 | +0.001365 | +0.003793 |
| Deep pairs | +0.001603 | +0.001024 | +0.002627 |
| Geometry pairs | +0.000160 | +0.000247 | +0.000407 |
| Makoto mix | +0.002009 | +0.001260 | +0.003269 |

Mix gain after dropping the busiest region-quarter +0.003695, after dropping ten -0.000142. Total log-rate terms for the first event +471.603 and repeats +197.329. The expected-count term adds -603.927 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 851.934192 | -68678.814 | 0.065506 | 13966.0 | 473 | 70.43% | 52.43% |
| Ridge | 851.044252 | -68623.101 | 0.082824 | 15198.4 | 438 | 49.53% | 53.88% |
| CART | 851.479462 | -68660.783 | 0.086156 | 15256.4 | 454 | 49.86% | 50.44% |
| Makoto mix | 851.304043 | -68627.134 | 0.083667 | 15244.1 | 446 | 49.05% | 53.14% |
| Mix at old conversion | 852.272669 | -68644.300 | 0.040543 | 14395.6 | 446 | 71.17% | 53.14% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | +0.630149 [-0.432220, +1.606613] | +0.003674 [-0.003067, +0.010300] | -0.018161 [-0.069288, +0.041841] |
| Ridge | -0.259791 [-0.471401, -0.086436] | -0.000287 [-0.001466, +0.000735] | -0.000843 [-0.005234, +0.004681] |
| CART | +0.175419 [+0.014871, +0.315098] | +0.002392 [+0.001130, +0.003534] | +0.002488 [-0.003026, +0.005146] |
| Mix at old conversion | +0.968626 [-0.025747, +2.163617] | +0.001220 [-0.004105, +0.007044] | -0.043124 [-0.068708, +0.009513] |

### Delayed

#### 24 hours

3,653 issues · 476,321,976 cell forecasts · 20,119 events · 16,686 occupied · Soon expected 20,504.6

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | +0.002100 | [-0.001082, +0.005240] | -0.000939 | [-0.002108, +0.000164] | [-0.002507, +0.001061] | 21,041.99 |
| CART | +0.000163 | [-0.003231, +0.003540] | +0.000997 | [-0.000695, +0.002676] | [-0.001293, +0.004728] | 21,033.75 |
| Makoto mix | +0.001161 | [-0.002464, +0.004659] | +0.000000 | [+0.000000, +0.000000] | [+0.000000, +0.000000] | 20,967.24 |
| Earlier ridge | -0.001546 | [-0.004803, +0.001564] | +0.002706 | [-0.000322, +0.005676] | [-0.001036, +0.008182] | 20,801.69 |
| Earlier CART | -0.001973 | [-0.005306, +0.001200] | +0.003133 | [+0.000172, +0.006034] | [-0.000719, +0.008806] | 20,815.28 |
| Earlier Deep | -0.001226 | [-0.004448, +0.001842] | +0.002387 | [-0.000505, +0.005279] | [-0.001817, +0.008198] | 20,784.92 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | +0.002025 | +0.000075 | +0.002100 |
| CART | +0.000471 | -0.000307 | +0.000163 |
| ReLU pairs | +0.001361 | -0.000282 | +0.001079 |
| Deep pairs | +0.001066 | -0.000482 | +0.000583 |
| Geometry pairs | +0.000030 | -0.000053 | -0.000023 |
| Makoto mix | +0.001169 | -0.000008 | +0.001161 |

Mix gain after dropping the busiest region-quarter +0.001702, after dropping ten +0.002131. Total log-rate terms for the first event +520.767 and repeats -34.744. The expected-count term adds -462.673 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 34.155420 | -125479.004 | 0.045417 | 16814.2 | 494 | 68.50% | 59.72% |
| Ridge | 34.140122 | -125387.250 | 0.063219 | 17564.8 | 429 | 55.17% | 59.91% |
| CART | 34.140804 | -125413.409 | 0.056734 | 17574.6 | 441 | 54.68% | 59.86% |
| Makoto mix | 34.142534 | -125392.061 | 0.059316 | 17570.4 | 433 | 54.84% | 60.74% |
| Mix at old conversion | 34.147822 | -125370.938 | 0.039887 | 17247.6 | 433 | 68.92% | 60.74% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | +0.012886 [-0.011832, +0.034717] | +0.005211 [+0.001420, +0.008818] | -0.013899 [-0.051774, +0.045668] |
| Ridge | -0.002412 [-0.005134, +0.000084] | -0.000288 [-0.000924, +0.000380] | +0.003903 [-0.001460, +0.006712] |
| CART | -0.001730 [-0.004595, +0.001027] | +0.001279 [+0.000240, +0.002509] | -0.002582 [-0.007033, +0.001852] |
| Mix at old conversion | +0.005288 [-0.011775, +0.020968] | -0.001266 [-0.003159, +0.000363] | -0.019429 [-0.032481, +0.003494] |

Annual and longitudinal differences use the mix minus each reference. Sectors start at 180° W and run east in 90° steps.

| Subset | Events | Soon | Ridge | CART | Earlier Deep |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2004 | 1670 | +0.004334 | +0.000216 | +0.004410 | +0.016337 |
| 2005 | 1844 | +0.006077 | +0.004325 | +0.012408 | +0.009121 |
| 2006 | 1879 | +0.009962 | -0.003791 | -0.000365 | -0.001711 |
| 2007 | 2284 | +0.001648 | -0.002199 | -0.002292 | -0.000036 |
| 2008 | 1965 | +0.004010 | +0.001091 | +0.003180 | +0.003801 |
| 2009 | 2071 | +0.013182 | -0.004362 | -0.001203 | +0.008282 |
| 2010 | 2397 | -0.013664 | -0.003213 | -0.002412 | -0.007559 |
| 2011 | 2701 | +0.000102 | -0.001845 | -0.000960 | +0.002955 |
| 2012 | 1698 | -0.004007 | +0.001017 | +0.001971 | -0.005239 |
| 2013 | 1610 | -0.008370 | +0.001713 | -0.001857 | +0.001009 |
| Sector 1 | 4022 | +0.007618 | -0.000846 | +0.002024 | +0.004112 |
| Sector 2 | 3135 | -0.008145 | -0.001499 | -0.000660 | -0.003743 |
| Sector 3 | 1673 | +0.003455 | +0.000193 | +0.004893 | +0.000763 |
| Sector 4 | 11289 | +0.001104 | -0.000985 | +0.000515 | +0.003715 |

| Start | Previous factor | Group rate a | Dispersion k |
| --- | ---: | ---: | ---: |
| 2004 | 0.895420 | 0.920000 | 1.500000 |
| 2006 | 0.828168 | 0.841902 | 0.760728 |
| 2008 | 0.839784 | 0.909564 | 1.196816 |
| 2010 | 0.864362 | 0.859911 | 1.022283 |
| 2012 | 0.800885 | 0.833774 | 0.580634 |

#### 7 days

520 issues · 67,803,840 cell forecasts · 20,058 events · 15,248 occupied · Soon expected 20,344.3

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | -0.003654 | [-0.008923, +0.001377] | -0.001334 | [-0.003528, +0.000943] | [-0.004227, +0.002175] | 20,838.03 |
| CART | -0.005516 | [-0.012344, +0.000801] | +0.000527 | [-0.001551, +0.002682] | [-0.001871, +0.003988] | 20,871.03 |
| Makoto mix | -0.004989 | [-0.011546, +0.001255] | +0.000000 | [+0.000000, +0.000000] | [+0.000000, +0.000000] | 20,779.87 |
| Earlier ridge | -0.001131 | [-0.004996, +0.002466] | -0.003857 | [-0.008261, +0.000593] | [-0.008323, -0.000115] | 20,501.27 |
| Earlier CART | -0.001514 | [-0.005515, +0.002452] | -0.003474 | [-0.007851, +0.000993] | [-0.007576, -0.000129] | 20,539.03 |
| Earlier Deep | -0.001188 | [-0.005602, +0.003036] | -0.003801 | [-0.008366, +0.000489] | [-0.009712, +0.001364] | 20,481.63 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | -0.002754 | -0.000900 | -0.003654 |
| CART | -0.004393 | -0.001122 | -0.005516 |
| ReLU pairs | -0.002881 | -0.001887 | -0.004768 |
| Deep pairs | -0.004286 | -0.001930 | -0.006216 |
| Geometry pairs | -0.004878 | -0.001385 | -0.006263 |
| Makoto mix | -0.003619 | -0.001370 | -0.004989 |

Mix gain after dropping the busiest region-quarter -0.003367, after dropping ten -0.002676. Total log-rate terms for the first event +370.913 and repeats -35.403. The expected-count term adds -435.571 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 218.617593 | -92643.319 | 0.039103 | 15374.8 | 394 | 69.70% | 56.60% |
| Ridge | 218.481336 | -92636.547 | 0.071086 | 16294.2 | 384 | 53.15% | 57.03% |
| CART | 218.499682 | -92665.627 | 0.071242 | 16308.4 | 376 | 53.18% | 57.18% |
| Makoto mix | 218.509131 | -92654.797 | 0.070556 | 16294.5 | 360 | 53.78% | 58.61% |
| Mix at old conversion | 218.616353 | -92644.624 | 0.037104 | 15761.4 | 360 | 69.17% | 58.61% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | +0.108462 [-0.037434, +0.255552] | -0.000753 [-0.005603, +0.003987] | -0.031452 [-0.067157, +0.028798] |
| Ridge | -0.027795 [-0.048201, -0.009352] | -0.001197 [-0.001913, -0.000412] | +0.000531 [-0.002186, +0.007824] |
| CART | -0.009450 [-0.038892, +0.018711] | +0.000710 [-0.000536, +0.001999] | +0.000686 [-0.002638, +0.003780] |
| Mix at old conversion | +0.107222 [+0.007191, +0.212761] | -0.000667 [-0.003536, +0.001987] | -0.033452 [-0.047845, -0.001790] |

#### 30 days

120 issues · 15,647,040 cell forecasts · 19,884 events · 14,068 occupied · Soon expected 20,224.0

| Model | Gain | Region-quarter range | Mix minus row | Paired region-quarter | Paired window | Expected |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Ridge | +0.002997 | [-0.002717, +0.008451] | +0.000999 | [-0.001530, +0.003765] | [-0.000641, +0.002433] | 20,677.89 |
| CART | +0.000664 | [-0.005801, +0.006851] | +0.003331 | [+0.000685, +0.005935] | [+0.001500, +0.005468] | 20,886.73 |
| Makoto mix | +0.003995 | [-0.002963, +0.010989] | +0.000000 | [+0.000000, +0.000000] | [+0.000000, +0.000000] | 20,848.64 |
| Earlier ridge | +0.002853 | [-0.001400, +0.007140] | +0.001142 | [-0.005083, +0.007759] | [-0.003758, +0.007003] | 20,405.09 |
| Earlier CART | +0.003453 | [-0.001152, +0.008334] | +0.000542 | [-0.005562, +0.007028] | [-0.003682, +0.005323] | 20,417.86 |
| Earlier Deep | +0.003841 | [-0.000643, +0.008428] | +0.000154 | [-0.006126, +0.006726] | [-0.004480, +0.005125] | 20,372.40 |

| Fit | Dynamic | Fixed | Gain |
| --- | ---: | ---: | ---: |
| Ridge | +0.001839 | +0.001158 | +0.002997 |
| CART | +0.000281 | +0.000383 | +0.000664 |
| ReLU pairs | +0.002499 | +0.001281 | +0.003780 |
| Deep pairs | +0.002180 | +0.000923 | +0.003103 |
| Geometry pairs | +0.001891 | +0.000159 | +0.002050 |
| Makoto mix | +0.002824 | +0.001172 | +0.003995 |

Mix gain after dropping the busiest region-quarter +0.004068, after dropping ten -0.000235. Total log-rate terms for the first event +541.348 and repeats +162.764. The expected-count term adds -624.667 nats.

| Conversion | Brier × 10⁶ | Log score | Band error | Expected occupied | Originally ≥50% | Mean now | Observed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | 851.934192 | -68678.814 | 0.065506 | 13966.0 | 473 | 70.43% | 52.43% |
| Ridge | 851.046383 | -68617.817 | 0.083381 | 15205.3 | 430 | 48.93% | 53.49% |
| CART | 851.397819 | -68654.486 | 0.085707 | 15271.8 | 415 | 49.77% | 54.94% |
| Makoto mix | 851.275530 | -68622.737 | 0.085046 | 15256.9 | 419 | 48.75% | 54.18% |
| Mix at old conversion | 851.961690 | -68624.214 | 0.045240 | 14472.8 | 419 | 70.27% | 54.18% |

The high group uses each model’s own original probabilities. The two mix rows use exactly the same cells. Each change below favors the calibrated mix when positive. Ranges resample whole quarters. Log changes are per occupied cell.

| Reference | Brier reduction × 10⁶ | Log gain | Band error reduction |
| --- | ---: | ---: | ---: |
| Soon | +0.658661 [-0.350110, +1.587137] | +0.003986 [-0.002625, +0.010487] | -0.019540 [-0.070216, +0.041733] |
| Ridge | -0.229147 [-0.403910, -0.073002] | -0.000350 [-0.001472, +0.000685] | -0.001665 [-0.005440, +0.004220] |
| CART | +0.122289 [-0.033952, +0.258401] | +0.002257 [+0.000990, +0.003382] | +0.000661 [-0.003025, +0.004232] |
| Mix at old conversion | +0.686159 [-0.270618, +1.845267] | +0.000105 [-0.004586, +0.005166] | -0.039806 [-0.064235, +0.005211] |

All ten bands, annual and sector values, fitting windows and conversion parameters are in each linked data file. The [transfer experiment](../transfer/README.md) has a separate daily comparison.
