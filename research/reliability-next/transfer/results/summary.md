# Daily transfer results

All gains are nats per M5+ event. The first table in each period compares every forecast with Soon. The following two compare the single Makoto transfer candidate with each reference directly. A positive paired value favors the candidate. The final column counts two-year fit windows with positive differences, with the partial 2026 interval counted once.

The paired 95% ranges use geographic region by fitting period, then entire fitting periods separately. In 2026 the time range instead resamples seven-day worldwide blocks. The two samples use the same predictions and differ only in resampling unit. Revised and simulated delayed histories share outcomes. [Method names and formulas](../METHODS.md) · [Decision rule](../PLAN.md)

## 2014–25 replay

[Full comparisons](replay.json) · [Pair decomposition](noise-replay.json) · 20,821 events

| Forecast | Revised vs Soon | Delayed vs Soon |
| --- | ---: | ---: |
| New ridge | +0.007354 | +0.007128 |
| New CART | +0.007072 | +0.006771 |
| New Makoto mix | +0.007639 | +0.007405 |
| Earlier ridge | +0.006519 | +0.004078 |
| Earlier CART | +0.006533 | +0.003938 |
| Earlier Deep | +0.007231 | +0.004826 |
| Linear transfer | +0.007349 | +0.006945 |
| CART transfer | +0.007333 | +0.006856 |
| **Makoto transfer** | +0.007889 | +0.007519 |
| Old chains only | +0.007892 | +0.007541 |
| Old CART only | +0.007342 | +0.006873 |
| Makoto pairs only | +0.007441 | +0.006991 |
| CART pairs only | +0.007354 | +0.006932 |

### Revised reports

| Compared with | Difference | Geographic range | Time range | Positive |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.007889 | [+0.005937, +0.009828] | [+0.005102, +0.010831] | 6/6 |
| New ridge | +0.000535 | [+0.000007, +0.001067] | [+0.000069, +0.001019] | 4/6 |
| New CART | +0.000817 | [−0.000330, +0.001969] | [−0.000290, +0.001951] | 4/6 |
| New Makoto mix | +0.000250 | [−0.000659, +0.001169] | [−0.000713, +0.001229] | 3/6 |
| Earlier ridge | +0.001370 | [+0.000199, +0.002489] | [−0.000700, +0.003365] | 4/6 |
| Earlier CART | +0.001356 | [+0.000217, +0.002457] | [+0.000092, +0.002687] | 4/6 |
| Earlier Deep | +0.000658 | [−0.000361, +0.001655] | [−0.000925, +0.002156] | 3/6 |
| Linear transfer | +0.000539 | [+0.000082, +0.000981] | [−0.000078, +0.001139] | 4/6 |
| CART transfer | +0.000555 | [+0.000167, +0.000941] | [+0.000339, +0.000849] | 6/6 |
| Old chains only | −0.000003 | [−0.000115, +0.000106] | [−0.000199, +0.000117] | 5/6 |
| Old CART only | +0.000547 | [+0.000156, +0.000936] | [+0.000281, +0.000897] | 6/6 |
| Makoto pairs only | +0.000448 | [+0.000043, +0.000845] | [−0.000077, +0.000999] | 4/6 |
| CART pairs only | +0.000534 | [+0.000101, +0.000957] | [+0.000037, +0.001080] | 4/6 |

### Delayed reports

| Compared with | Difference | Geographic range | Time range | Positive |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.007519 | [+0.005359, +0.009739] | [+0.004538, +0.010670] | 6/6 |
| New ridge | +0.000391 | [−0.000156, +0.000938] | [+0.000182, +0.000614] | 6/6 |
| New CART | +0.000748 | [−0.000326, +0.001860] | [−0.000524, +0.002030] | 5/6 |
| New Makoto mix | +0.000115 | [−0.000825, +0.001054] | [−0.000930, +0.001256] | 3/6 |
| Earlier ridge | +0.003442 | [+0.002001, +0.004829] | [+0.001135, +0.005969] | 6/6 |
| Earlier CART | +0.003582 | [+0.002134, +0.004979] | [+0.001772, +0.005790] | 6/6 |
| Earlier Deep | +0.002694 | [+0.001345, +0.004014] | [+0.000800, +0.004789] | 6/6 |
| Linear transfer | +0.000575 | [+0.000155, +0.000980] | [+0.000178, +0.000965] | 6/6 |
| CART transfer | +0.000663 | [+0.000240, +0.001079] | [+0.000323, +0.001044] | 6/6 |
| Old chains only | −0.000021 | [−0.000129, +0.000081] | [−0.000201, +0.000102] | 4/6 |
| Old CART only | +0.000647 | [+0.000241, +0.001039] | [+0.000394, +0.000922] | 6/6 |
| Makoto pairs only | +0.000528 | [+0.000132, +0.000916] | [+0.000140, +0.000927] | 5/6 |
| CART pairs only | +0.000588 | [+0.000148, +0.001013] | [+0.000189, +0.001011] | 6/6 |

### What changed after each refit

Old Deep denotes the weight on its earlier nonlinear contribution. The paired counts show how many of the new Makoto feature pairs had a positive weight.

| Refit year | Old Deep, dynamic | Old Deep, fixed | Active pair weights, dynamic | Active pair weights, fixed | Revised vs Soon | Delayed vs Soon |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [2014](2014.json) | 0.6838 | 0.5654 | 2/10 | 4/8 | +0.008336 | +0.006052 |
| [2016](2016.json) | 0.9130 | 0.6151 | 3/10 | 4/8 | +0.002875 | +0.001718 |
| [2018](2018.json) | 0.8545 | 0.5465 | 3/10 | 3/8 | +0.004848 | +0.005770 |
| [2020](2020.json) | 0.7671 | 0.7513 | 3/10 | 3/8 | +0.009552 | +0.008964 |
| [2022](2022.json) | 0.8094 | 0.7713 | 3/10 | 3/8 | +0.006903 | +0.007601 |
| [2024](2024.json) | 0.7946 | 0.7860 | 4/10 | 4/8 | +0.014116 | +0.014185 |

## 2026 through 21 December

[Full comparisons](extension.json) · [Pair decomposition](noise-extension.json) · 1,971 events

| Forecast | Revised vs Soon | Delayed vs Soon |
| --- | ---: | ---: |
| New ridge | +0.016577 | +0.019148 |
| New CART | +0.016397 | +0.018471 |
| New Makoto mix | +0.018192 | +0.020447 |
| Earlier ridge | +0.013298 | +0.005412 |
| Earlier CART | +0.014065 | +0.005981 |
| Earlier Deep | +0.013395 | +0.005599 |
| Linear transfer | +0.016106 | +0.017152 |
| CART transfer | +0.016442 | +0.017399 |
| **Makoto transfer** | +0.016052 | +0.017257 |
| Old chains only | +0.016144 | +0.017279 |
| Old CART only | +0.016515 | +0.017459 |
| Makoto pairs only | +0.016117 | +0.017207 |
| CART pairs only | +0.016079 | +0.017113 |

### Revised reports

| Compared with | Difference | Geographic range | Time range | Positive |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.016052 | [+0.009767, +0.023851] | [+0.010110, +0.022104] | 1/1 |
| New ridge | −0.000525 | [−0.002414, +0.001345] | [−0.002122, +0.001149] | 0/1 |
| New CART | −0.000345 | [−0.004367, +0.003194] | [−0.004171, +0.003300] | 0/1 |
| New Makoto mix | −0.002140 | [−0.005775, +0.001571] | [−0.005678, +0.001507] | 0/1 |
| Earlier ridge | +0.002754 | [−0.001185, +0.006107] | [−0.000672, +0.005901] | 1/1 |
| Earlier CART | +0.001986 | [−0.002298, +0.005504] | [−0.001661, +0.005308] | 1/1 |
| Earlier Deep | +0.002657 | [−0.000503, +0.005336] | [−0.000002, +0.005020] | 1/1 |
| Linear transfer | −0.000054 | [−0.001853, +0.001746] | [−0.001683, +0.001626] | 0/1 |
| CART transfer | −0.000390 | [−0.002194, +0.001357] | [−0.001943, +0.001207] | 0/1 |
| Old chains only | −0.000092 | [−0.000535, +0.000277] | [−0.000439, +0.000237] | 0/1 |
| Old CART only | −0.000463 | [−0.002343, +0.001318] | [−0.002141, +0.001266] | 0/1 |
| Makoto pairs only | −0.000065 | [−0.001380, +0.001254] | [−0.001252, +0.001221] | 0/1 |
| CART pairs only | −0.000027 | [−0.001740, +0.001687] | [−0.001495, +0.001537] | 0/1 |

### Delayed reports

| Compared with | Difference | Geographic range | Time range | Positive |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.017257 | [+0.009803, +0.027058] | [+0.009788, +0.025291] | 1/1 |
| New ridge | −0.001891 | [−0.004259, +0.000464] | [−0.003540, −0.000153] | 0/1 |
| New CART | −0.001214 | [−0.004961, +0.002120] | [−0.004341, +0.001823] | 0/1 |
| New Makoto mix | −0.003191 | [−0.006889, +0.000014] | [−0.006440, −0.000008] | 0/1 |
| Earlier ridge | +0.011844 | [+0.008233, +0.016034] | [+0.007657, +0.015780] | 1/1 |
| Earlier CART | +0.011276 | [+0.007288, +0.015615] | [+0.007002, +0.015252] | 1/1 |
| Earlier Deep | +0.011658 | [+0.008082, +0.016053] | [+0.008070, +0.015173] | 1/1 |
| Linear transfer | +0.000105 | [−0.001770, +0.001986] | [−0.001453, +0.001732] | 1/1 |
| CART transfer | −0.000142 | [−0.002184, +0.001892] | [−0.001682, +0.001482] | 0/1 |
| Old chains only | −0.000023 | [−0.000447, +0.000325] | [−0.000368, +0.000321] | 0/1 |
| Old CART only | −0.000203 | [−0.002219, +0.001827] | [−0.001866, +0.001484] | 0/1 |
| Makoto pairs only | +0.000050 | [−0.001431, +0.001537] | [−0.001110, +0.001252] | 1/1 |
| CART pairs only | +0.000143 | [−0.001759, +0.002028] | [−0.001318, +0.001682] | 1/1 |

### What changed after each refit

Old Deep denotes the weight on its earlier nonlinear contribution. The paired counts show how many of the new Makoto feature pairs had a positive weight.

| Refit year | Old Deep, dynamic | Old Deep, fixed | Active pair weights, dynamic | Active pair weights, fixed | Revised vs Soon | Delayed vs Soon |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [2026](2026.json) | 0.8721 | 0.8637 | 4/10 | 2/8 | +0.016052 | +0.017257 |

## 2004–13 development

[Full comparisons](dev.json) · [Pair decomposition](noise-dev.json) · 20,119 events

| Forecast | Revised vs Soon | Delayed vs Soon |
| --- | ---: | ---: |
| New ridge | +0.003455 | +0.002100 |
| New CART | +0.000862 | +0.000163 |
| New Makoto mix | +0.002262 | +0.001161 |
| Earlier ridge | +0.002059 | −0.001546 |
| Earlier CART | +0.002212 | −0.001973 |
| Earlier Deep | +0.002417 | −0.001226 |
| Linear transfer | +0.003657 | +0.002315 |
| CART transfer | +0.003792 | +0.002238 |
| **Makoto transfer** | +0.003680 | +0.002254 |
| Old chains only | +0.003799 | +0.002414 |
| Old CART only | +0.003814 | +0.002241 |
| Makoto pairs only | +0.003552 | +0.002167 |
| CART pairs only | +0.003670 | +0.002349 |

### Revised reports

| Compared with | Difference | Geographic range | Time range | Positive |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.003680 | [+0.000495, +0.006901] | [−0.000533, +0.007799] | 3/5 |
| New ridge | +0.000226 | [−0.000362, +0.000802] | [−0.000411, +0.001266] | 2/5 |
| New CART | +0.002818 | [+0.001401, +0.004208] | [+0.001488, +0.005175] | 5/5 |
| New Makoto mix | +0.001418 | [+0.000246, +0.002490] | [+0.000039, +0.002335] | 4/5 |
| Earlier ridge | +0.001622 | [−0.000285, +0.003485] | [−0.000005, +0.003562] | 3/5 |
| Earlier CART | +0.001468 | [−0.000551, +0.003512] | [−0.000222, +0.003179] | 3/5 |
| Earlier Deep | +0.001264 | [−0.000569, +0.003099] | [−0.000551, +0.002989] | 3/5 |
| Linear transfer | +0.000023 | [−0.000566, +0.000600] | [−0.000345, +0.000481] | 2/5 |
| CART transfer | −0.000111 | [−0.000645, +0.000399] | [−0.000331, +0.000141] | 2/5 |
| Old chains only | −0.000118 | [−0.000232, −0.000005] | [−0.000176, −0.000062] | 0/5 |
| Old CART only | −0.000134 | [−0.000659, +0.000367] | [−0.000454, +0.000233] | 2/5 |
| Makoto pairs only | +0.000128 | [−0.000427, +0.000674] | [−0.000226, +0.000574] | 2/5 |
| CART pairs only | +0.000011 | [−0.000572, +0.000580] | [−0.000267, +0.000439] | 2/5 |

### Delayed reports

| Compared with | Difference | Geographic range | Time range | Positive |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.002254 | [−0.000967, +0.005532] | [−0.002946, +0.007562] | 3/5 |
| New ridge | +0.000154 | [−0.000463, +0.000799] | [−0.000804, +0.001253] | 3/5 |
| New CART | +0.002091 | [+0.000520, +0.003639] | [+0.001016, +0.004389] | 5/5 |
| New Makoto mix | +0.001093 | [−0.000089, +0.002225] | [−0.000449, +0.002393] | 4/5 |
| Earlier ridge | +0.003799 | [+0.001370, +0.006206] | [+0.001137, +0.007775] | 5/5 |
| Earlier CART | +0.004226 | [+0.001771, +0.006643] | [+0.001381, +0.008617] | 4/5 |
| Earlier Deep | +0.003480 | [+0.001280, +0.005773] | [+0.000283, +0.007545] | 4/5 |
| Linear transfer | −0.000062 | [−0.000633, +0.000496] | [−0.000746, +0.000497] | 3/5 |
| CART transfer | +0.000016 | [−0.000534, +0.000575] | [−0.000614, +0.000560] | 3/5 |
| Old chains only | −0.000161 | [−0.000272, −0.000050] | [−0.000235, −0.000077] | 0/5 |
| Old CART only | +0.000013 | [−0.000566, +0.000588] | [−0.000757, +0.000614] | 4/5 |
| Makoto pairs only | +0.000087 | [−0.000459, +0.000623] | [−0.000559, +0.000602] | 3/5 |
| CART pairs only | −0.000095 | [−0.000617, +0.000443] | [−0.000690, +0.000383] | 3/5 |

### What changed after each refit

Old Deep denotes the weight on its earlier nonlinear contribution. The paired counts show how many of the new Makoto feature pairs had a positive weight.

| Refit year | Old Deep, dynamic | Old Deep, fixed | Active pair weights, dynamic | Active pair weights, fixed | Revised vs Soon | Delayed vs Soon |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [2004](2004.json) | 0.5000 | 0.5000 | 0/10 | 0/8 | +0.006990 | +0.003551 |
| [2006](2006.json) | 0.9790 | 0.5087 | 7/10 | 3/8 | +0.007786 | +0.008021 |
| [2008](2008.json) | 0.9170 | 0.3305 | 3/10 | 3/8 | +0.008164 | +0.008835 |
| [2010](2010.json) | 0.6393 | 0.1440 | 1/10 | 2/8 | −0.002812 | −0.003651 |
| [2012](2012.json) | 0.5640 | 0.3846 | 1/10 | 3/8 | −0.000467 | −0.005311 |
