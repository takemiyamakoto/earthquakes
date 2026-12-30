# Binary occupancy comparisons

[Summary and method](README.md) · [Plan](PLAN.md)

Positive changes favor binary Makoto. Brier changes are per million
cell forecasts, log gains are nats per occupied cell. The main
period shows 95% ranges for paired two-year resamples. The JSON
also contains calendar-year ranges and 22 further old controls.
Binary learner comparisons hold inputs and anchor fixed.

## 2012–13

### 1 days

731 issues, 2,775 occupied cell forecasts and 3,308 reported events.

| Reports | Against | Brier | Log | Brier years won |
| --- | --- | ---: | ---: | ---: |
| revised | Soon | +0.009734 | +0.001477 | 1 |
| revised | Two-part | +0.003230 | +0.000108 | 1 |
| revised | Fifth | −0.000790 | +0.005264 | 1 |
| revised | Anchor | −0.001457 | +0.002254 | 1 |
| revised | Binary ridge | −0.001876 | +0.001842 | 0 |
| revised | Binary CART | +0.000540 | +0.002275 | 1 |
| delayed | Soon | +0.004384 | −0.000696 | 1 |
| delayed | Two-part | +0.002217 | −0.001231 | 1 |
| delayed | Fifth | −0.002226 | +0.004762 | 1 |
| delayed | Anchor | −0.002285 | +0.001479 | 0 |
| delayed | Binary ridge | −0.001736 | +0.001655 | 0 |
| delayed | Binary CART | +0.000625 | +0.002170 | 1 |

Capture counts use the highest 6,520 probabilities per issue.
At least 50% includes every chance at or above that threshold.
The last column uses fixed membership in the original two-part
model’s group at or above 50%.

| Reports | Model | Occupied hits | Events hit | ≥50% observed | Mean chance | Fixed mean |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| revised | Soon | 2,519 | 3,002 | 23/32 | 66.37% | 74.41% |
| revised | Two-part | 2,521 | 3,003 | 17/19 | 64.28% | 64.28% |
| revised | Fifth | 2,523 | 3,005 | 24/31 | 67.44% | 76.10% |
| revised | Anchor | 2,523 | 3,005 | 21/25 | 67.30% | 71.96% |
| revised | Binary ridge | 2,522 | 3,004 | 21/24 | 67.56% | 71.56% |
| revised | Binary CART | 2,521 | 3,003 | 23/29 | 65.84% | 72.72% |
| revised | Binary Makoto | 2,521 | 3,003 | 23/28 | 66.95% | 73.24% |
| delayed | Soon | 2,519 | 3,002 | 23/32 | 66.37% | 74.40% |
| delayed | Two-part | 2,521 | 3,003 | 17/19 | 64.36% | 64.36% |
| delayed | Fifth | 2,524 | 3,006 | 21/30 | 66.53% | 74.04% |
| delayed | Anchor | 2,522 | 3,004 | 20/24 | 66.90% | 70.65% |
| delayed | Binary ridge | 2,522 | 3,004 | 19/23 | 67.15% | 70.19% |
| delayed | Binary CART | 2,521 | 3,003 | 20/28 | 65.57% | 71.44% |
| delayed | Binary Makoto | 2,521 | 3,003 | 21/29 | 65.43% | 71.88% |

### 7 days

104 issues, 2,601 occupied cell forecasts and 3,293 reported events.

| Reports | Against | Brier | Log | Brier years won |
| --- | --- | ---: | ---: | ---: |
| revised | Soon | −0.025528 | +0.003943 | 1 |
| revised | Two-part | +0.005486 | +0.002557 | 1 |
| revised | Fifth | +0.049809 | +0.012831 | 1 |
| revised | Anchor | +0.005486 | +0.002557 | 1 |
| revised | Binary ridge | +0.025355 | +0.001855 | 1 |
| revised | Binary CART | +0.021372 | +0.000316 | 2 |
| delayed | Soon | −0.019242 | +0.003882 | 1 |
| delayed | Two-part | +0.003646 | +0.002075 | 1 |
| delayed | Fifth | +0.089392 | +0.013821 | 1 |
| delayed | Anchor | +0.003646 | +0.002075 | 1 |
| delayed | Binary ridge | +0.027987 | +0.002061 | 1 |
| delayed | Binary CART | +0.019309 | +0.000041 | 1 |

Capture counts use the highest 6,520 probabilities per issue.
At least 50% includes every chance at or above that threshold.
The last column uses fixed membership in the original two-part
model’s group at or above 50%.

| Reports | Model | Occupied hits | Events hit | ≥50% observed | Mean chance | Fixed mean |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| revised | Soon | 2,334 | 2,961 | 24/38 | 68.43% | 83.41% |
| revised | Two-part | 2,337 | 2,967 | 10/16 | 63.35% | 63.35% |
| revised | Fifth | 2,333 | 2,962 | 24/38 | 66.78% | 79.29% |
| revised | Anchor | 2,337 | 2,967 | 10/16 | 63.35% | 63.35% |
| revised | Binary ridge | 2,332 | 2,961 | 9/13 | 65.77% | 62.69% |
| revised | Binary CART | 2,336 | 2,965 | 10/17 | 63.31% | 63.96% |
| revised | Binary Makoto | 2,336 | 2,965 | 10/15 | 64.39% | 63.38% |
| delayed | Soon | 2,334 | 2,961 | 24/38 | 68.43% | 76.72% |
| delayed | Two-part | 2,337 | 2,967 | 17/24 | 61.45% | 61.45% |
| delayed | Fifth | 2,332 | 2,961 | 20/34 | 68.14% | 73.76% |
| delayed | Anchor | 2,337 | 2,967 | 17/24 | 61.45% | 61.45% |
| delayed | Binary ridge | 2,332 | 2,961 | 14/21 | 62.28% | 60.68% |
| delayed | Binary CART | 2,336 | 2,965 | 13/20 | 64.22% | 61.71% |
| delayed | Binary Makoto | 2,334 | 2,963 | 12/19 | 64.20% | 60.75% |

### 30 days

24 issues, 2,420 occupied cell forecasts and 3,264 reported events.

| Reports | Against | Brier | Log | Brier years won |
| --- | --- | ---: | ---: | ---: |
| revised | Soon | +0.340320 | +0.007745 | 1 |
| revised | Two-part | −0.056530 | −0.001858 | 1 |
| revised | Fifth | +0.650174 | +0.016225 | 2 |
| revised | Anchor | −0.056530 | −0.001858 | 1 |
| revised | Binary ridge | −0.097705 | −0.000115 | 1 |
| revised | Binary CART | −0.023805 | −0.000292 | 1 |
| delayed | Soon | +0.377356 | +0.008116 | 1 |
| delayed | Two-part | −0.057191 | −0.001689 | 1 |
| delayed | Fifth | +0.685740 | +0.017034 | 2 |
| delayed | Anchor | −0.057191 | −0.001689 | 1 |
| delayed | Binary ridge | −0.095179 | +0.000037 | 1 |
| delayed | Binary CART | −0.024945 | −0.000333 | 1 |

Capture counts use the highest 6,520 probabilities per issue.
At least 50% includes every chance at or above that threshold.
The last column uses fixed membership in the original two-part
model’s group at or above 50%.

| Reports | Model | Occupied hits | Events hit | ≥50% observed | Mean chance | Fixed mean |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| revised | Soon | 2,148 | 2,906 | 15/23 | 65.15% | 66.47% |
| revised | Two-part | 2,151 | 2,911 | 14/21 | 65.70% | 65.70% |
| revised | Fifth | 2,151 | 2,916 | 13/22 | 64.81% | 65.02% |
| revised | Anchor | 2,151 | 2,911 | 14/21 | 65.70% | 65.70% |
| revised | Binary ridge | 2,155 | 2,922 | 14/20 | 65.77% | 65.01% |
| revised | Binary CART | 2,154 | 2,921 | 13/19 | 65.00% | 63.24% |
| revised | Binary Makoto | 2,155 | 2,922 | 13/19 | 63.54% | 61.87% |
| delayed | Soon | 2,148 | 2,906 | 15/23 | 65.15% | 67.23% |
| delayed | Two-part | 2,151 | 2,911 | 13/20 | 66.04% | 66.04% |
| delayed | Fifth | 2,150 | 2,915 | 13/23 | 63.59% | 65.32% |
| delayed | Anchor | 2,151 | 2,911 | 13/20 | 66.04% | 66.04% |
| delayed | Binary ridge | 2,155 | 2,922 | 13/20 | 65.30% | 65.30% |
| delayed | Binary CART | 2,154 | 2,921 | 13/19 | 64.55% | 63.62% |
| delayed | Binary Makoto | 2,155 | 2,922 | 12/18 | 63.81% | 62.20% |

## 2014–25

### 1 days

4,383 issues, 17,664 occupied cell forecasts and 20,821 reported events.

| Reports | Against | Brier | Log | Brier years won |
| --- | --- | ---: | ---: | ---: |
| revised | Soon | +0.045408 [+0.016586, +0.087323] | +0.013476 [+0.006563, +0.020539] | 11 |
| revised | Two-part | +0.001412 [−0.003961, +0.007188] | +0.003440 [+0.002086, +0.004491] | 5 |
| revised | Fifth | −0.000546 [−0.007163, +0.006147] | +0.001923 [+0.000392, +0.003371] | 5 |
| revised | Anchor | −0.002445 [−0.006627, +0.001762] | +0.001554 [+0.000124, +0.002798] | 5 |
| revised | Binary ridge | −0.002740 [−0.007668, +0.002745] | +0.001393 [+0.000238, +0.002536] | 5 |
| revised | Binary CART | −0.001841 [−0.004596, +0.001292] | +0.000433 [−0.000070, +0.000961] | 4 |
| delayed | Soon | +0.046536 [+0.013686, +0.091711] | +0.013521 [+0.006142, +0.020846] | 11 |
| delayed | Two-part | +0.003204 [−0.001006, +0.007542] | +0.003152 [+0.001680, +0.004344] | 8 |
| delayed | Fifth | −0.000278 [−0.005038, +0.004341] | +0.001626 [+0.000134, +0.002913] | 5 |
| delayed | Anchor | −0.001062 [−0.004637, +0.002544] | +0.001294 [−0.000217, +0.002618] | 6 |
| delayed | Binary ridge | −0.000587 [−0.005443, +0.004465] | +0.001584 [+0.000317, +0.002821] | 6 |
| delayed | Binary CART | −0.000871 [−0.003232, +0.001696] | +0.000477 [−0.000048, +0.000976] | 4 |

Capture counts use the highest 6,520 probabilities per issue.
At least 50% includes every chance at or above that threshold.
The last column uses fixed membership in the original two-part
model’s group at or above 50%.

| Reports | Model | Occupied hits | Events hit | ≥50% observed | Mean chance | Fixed mean |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| revised | Soon | 16,303 | 19,317 | 262/474 | 70.25% | 78.67% |
| revised | Two-part | 16,315 | 19,328 | 182/289 | 63.32% | 63.32% |
| revised | Fifth | 16,310 | 19,317 | 233/392 | 66.00% | 70.07% |
| revised | Anchor | 16,316 | 19,325 | 211/349 | 65.19% | 67.71% |
| revised | Binary ridge | 16,318 | 19,326 | 204/337 | 65.15% | 67.17% |
| revised | Binary CART | 16,312 | 19,317 | 213/349 | 65.02% | 67.50% |
| revised | Binary Makoto | 16,320 | 19,332 | 224/368 | 64.79% | 67.99% |
| delayed | Soon | 16,303 | 19,317 | 262/474 | 70.25% | 78.65% |
| delayed | Two-part | 16,315 | 19,327 | 179/282 | 64.07% | 64.07% |
| delayed | Fifth | 16,309 | 19,316 | 207/343 | 66.38% | 68.81% |
| delayed | Anchor | 16,315 | 19,324 | 196/321 | 65.50% | 67.15% |
| delayed | Binary ridge | 16,314 | 19,322 | 189/312 | 65.32% | 66.56% |
| delayed | Binary CART | 16,309 | 19,314 | 195/316 | 65.43% | 66.87% |
| delayed | Binary Makoto | 16,318 | 19,330 | 204/332 | 65.25% | 67.43% |

### 7 days

624 issues, 16,357 occupied cell forecasts and 20,761 reported events.

| Reports | Against | Brier | Log | Brier years won |
| --- | --- | ---: | ---: | ---: |
| revised | Soon | +0.130678 [+0.020830, +0.253973] | +0.007903 [+0.002997, +0.012821] | 9 |
| revised | Two-part | −0.005615 [−0.024543, +0.012306] | +0.001859 [+0.000718, +0.002981] | 5 |
| revised | Fifth | +0.020690 [−0.034819, +0.076199] | +0.003624 [+0.002121, +0.005434] | 9 |
| revised | Anchor | −0.005615 [−0.024543, +0.012306] | +0.001859 [+0.000718, +0.002981] | 5 |
| revised | Binary ridge | −0.006463 [−0.026666, +0.014027] | +0.001848 [+0.000780, +0.002864] | 6 |
| revised | Binary CART | −0.004168 [−0.017123, +0.007277] | −0.000219 [−0.001099, +0.000419] | 5 |
| delayed | Soon | +0.140948 [+0.032375, +0.263654] | +0.008343 [+0.002874, +0.013590] | 9 |
| delayed | Two-part | −0.002527 [−0.016320, +0.011983] | +0.002051 [+0.001168, +0.003134] | 7 |
| delayed | Fifth | +0.009001 [−0.027067, +0.043306] | +0.002884 [+0.000860, +0.004906] | 8 |
| delayed | Anchor | −0.002527 [−0.016320, +0.011983] | +0.002051 [+0.001168, +0.003134] | 7 |
| delayed | Binary ridge | −0.006637 [−0.024794, +0.011826] | +0.001964 [+0.001321, +0.002702] | 6 |
| delayed | Binary CART | −0.005132 [−0.018937, +0.008252] | −0.000155 [−0.001095, +0.000420] | 5 |

Capture counts use the highest 6,520 probabilities per issue.
At least 50% includes every chance at or above that threshold.
The last column uses fixed membership in the original two-part
model’s group at or above 50%.

| Reports | Model | Occupied hits | Events hit | ≥50% observed | Mean chance | Fixed mean |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| revised | Soon | 14,937 | 19,093 | 176/336 | 69.88% | 80.74% |
| revised | Two-part | 14,954 | 19,112 | 102/176 | 60.57% | 60.57% |
| revised | Fifth | 14,945 | 19,095 | 144/257 | 63.60% | 67.18% |
| revised | Anchor | 14,954 | 19,112 | 102/176 | 60.57% | 60.57% |
| revised | Binary ridge | 14,953 | 19,112 | 99/173 | 60.35% | 60.14% |
| revised | Binary CART | 14,951 | 19,102 | 101/178 | 60.74% | 60.78% |
| revised | Binary Makoto | 14,954 | 19,104 | 102/183 | 60.57% | 60.87% |
| delayed | Soon | 14,937 | 19,093 | 176/336 | 69.88% | 79.50% |
| delayed | Two-part | 14,954 | 19,113 | 112/195 | 61.90% | 61.90% |
| delayed | Fifth | 14,948 | 19,099 | 135/235 | 63.91% | 65.55% |
| delayed | Anchor | 14,954 | 19,113 | 112/195 | 61.90% | 61.90% |
| delayed | Binary ridge | 14,953 | 19,112 | 109/191 | 61.66% | 61.39% |
| delayed | Binary CART | 14,953 | 19,105 | 111/201 | 61.68% | 61.94% |
| delayed | Binary Makoto | 14,955 | 19,105 | 109/198 | 61.94% | 61.98% |

### 30 days

144 issues, 15,195 occupied cell forecasts and 20,550 reported events.

| Reports | Against | Brier | Log | Brier years won |
| --- | --- | ---: | ---: | ---: |
| revised | Soon | +0.423005 [+0.160625, +0.669617] | +0.007693 [+0.005913, +0.009814] | 9 |
| revised | Two-part | +0.080374 [−0.012171, +0.175663] | +0.002150 [+0.001719, +0.002573] | 9 |
| revised | Fifth | +0.686472 [+0.307156, +1.043341] | +0.008000 [+0.004447, +0.011264] | 11 |
| revised | Anchor | +0.080374 [−0.012171, +0.175663] | +0.002150 [+0.001719, +0.002573] | 9 |
| revised | Binary ridge | +0.043105 [−0.010234, +0.096148] | +0.001833 [+0.001053, +0.002687] | 6 |
| revised | Binary CART | +0.019611 [−0.025654, +0.064875] | +0.000722 [+0.000218, +0.001343] | 7 |
| delayed | Soon | +0.411548 [+0.175397, +0.641222] | +0.007639 [+0.005766, +0.009536] | 10 |
| delayed | Two-part | +0.084513 [−0.018987, +0.200072] | +0.002158 [+0.001622, +0.002725] | 8 |
| delayed | Fifth | +0.745438 [+0.335759, +1.150868] | +0.008107 [+0.004570, +0.011346] | 11 |
| delayed | Anchor | +0.084513 [−0.018987, +0.200072] | +0.002158 [+0.001622, +0.002725] | 8 |
| delayed | Binary ridge | +0.053990 [−0.015992, +0.120475] | +0.001914 [+0.001285, +0.002617] | 6 |
| delayed | Binary CART | +0.025654 [−0.028334, +0.076905] | +0.000766 [+0.000236, +0.001375] | 9 |

Capture counts use the highest 6,520 probabilities per issue.
At least 50% includes every chance at or above that threshold.
The last column uses fixed membership in the original two-part
model’s group at or above 50%.

| Reports | Model | Occupied hits | Events hit | ≥50% observed | Mean chance | Fixed mean |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| revised | Soon | 13,769 | 18,812 | 135/192 | 70.32% | 70.84% |
| revised | Two-part | 13,784 | 18,825 | 130/186 | 70.68% | 70.68% |
| revised | Fifth | 13,774 | 18,810 | 114/157 | 61.53% | 58.53% |
| revised | Anchor | 13,784 | 18,825 | 130/186 | 70.68% | 70.68% |
| revised | Binary ridge | 13,786 | 18,828 | 130/192 | 69.88% | 70.49% |
| revised | Binary CART | 13,783 | 18,827 | 129/186 | 70.70% | 70.67% |
| revised | Binary Makoto | 13,785 | 18,824 | 127/177 | 70.84% | 69.78% |
| delayed | Soon | 13,769 | 18,812 | 135/192 | 70.32% | 70.70% |
| delayed | Two-part | 13,782 | 18,823 | 131/187 | 70.08% | 70.08% |
| delayed | Fifth | 13,774 | 18,810 | 112/153 | 61.12% | 57.79% |
| delayed | Anchor | 13,782 | 18,823 | 131/187 | 70.08% | 70.08% |
| delayed | Binary ridge | 13,784 | 18,826 | 130/189 | 69.72% | 69.91% |
| delayed | Binary CART | 13,783 | 18,829 | 130/186 | 70.21% | 70.08% |
| delayed | Binary Makoto | 13,786 | 18,825 | 127/177 | 70.36% | 69.19% |

## Partial 2026

### 1 days

355 issues, 1,649 occupied cell forecasts and 1,971 reported events.

| Reports | Against | Brier | Log | Brier years won |
| --- | --- | ---: | ---: | ---: |
| revised | Soon | +0.149603 | +0.027605 | 1 |
| revised | Two-part | −0.005364 | +0.001535 | 0 |
| revised | Fifth | +0.004225 | +0.001900 | 1 |
| revised | Anchor | −0.004276 | +0.000775 | 0 |
| revised | Binary ridge | −0.010574 | −0.001839 | 0 |
| revised | Binary CART | −0.001767 | −0.000839 | 0 |
| delayed | Soon | +0.156645 | +0.029442 | 1 |
| delayed | Two-part | −0.000812 | +0.002171 | 0 |
| delayed | Fifth | +0.000543 | +0.001885 | 1 |
| delayed | Anchor | −0.003533 | +0.001115 | 0 |
| delayed | Binary ridge | −0.004936 | −0.000648 | 0 |
| delayed | Binary CART | +0.003847 | +0.000354 | 1 |

Capture counts use the highest 6,520 probabilities per issue.
At least 50% includes every chance at or above that threshold.
The last column uses fixed membership in the original two-part
model’s group at or above 50%.

| Reports | Model | Occupied hits | Events hit | ≥50% observed | Mean chance | Fixed mean |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| revised | Soon | 1,525 | 1,842 | 21/59 | 71.31% | 82.08% |
| revised | Two-part | 1,526 | 1,845 | 16/32 | 60.63% | 60.63% |
| revised | Fifth | 1,525 | 1,844 | 20/46 | 66.28% | 71.00% |
| revised | Anchor | 1,524 | 1,843 | 20/42 | 64.06% | 67.37% |
| revised | Binary ridge | 1,524 | 1,843 | 19/38 | 63.73% | 65.72% |
| revised | Binary CART | 1,527 | 1,846 | 20/41 | 63.14% | 65.97% |
| revised | Binary Makoto | 1,528 | 1,847 | 18/37 | 63.82% | 65.31% |
| delayed | Soon | 1,525 | 1,842 | 21/59 | 71.31% | 81.82% |
| delayed | Two-part | 1,526 | 1,845 | 16/32 | 61.25% | 61.25% |
| delayed | Fifth | 1,525 | 1,844 | 19/43 | 64.92% | 68.61% |
| delayed | Anchor | 1,524 | 1,843 | 19/39 | 63.66% | 66.03% |
| delayed | Binary ridge | 1,525 | 1,844 | 19/36 | 62.95% | 64.27% |
| delayed | Binary CART | 1,527 | 1,846 | 19/37 | 62.85% | 64.48% |
| delayed | Binary Makoto | 1,528 | 1,847 | 19/35 | 63.10% | 64.02% |

### 7 days

50 issues, 1,494 occupied cell forecasts and 1,949 reported events.

| Reports | Against | Brier | Log | Brier years won |
| --- | --- | ---: | ---: | ---: |
| revised | Soon | +0.251268 | +0.010847 | 1 |
| revised | Two-part | −0.018782 | −0.000431 | 0 |
| revised | Fifth | −0.071504 | −0.001014 | 0 |
| revised | Anchor | −0.018782 | −0.000431 | 0 |
| revised | Binary ridge | −0.015677 | +0.000033 | 0 |
| revised | Binary CART | +0.004637 | −0.000203 | 1 |
| delayed | Soon | +0.252112 | +0.011309 | 1 |
| delayed | Two-part | −0.013665 | −0.000129 | 0 |
| delayed | Fifth | −0.065971 | −0.000886 | 0 |
| delayed | Anchor | −0.013665 | −0.000129 | 0 |
| delayed | Binary ridge | −0.020309 | +0.000097 | 0 |
| delayed | Binary CART | +0.002139 | −0.000165 | 1 |

Capture counts use the highest 6,520 probabilities per issue.
At least 50% includes every chance at or above that threshold.
The last column uses fixed membership in the original two-part
model’s group at or above 50%.

| Reports | Model | Occupied hits | Events hit | ≥50% observed | Mean chance | Fixed mean |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| revised | Soon | 1,368 | 1,794 | 22/39 | 70.36% | 80.99% |
| revised | Two-part | 1,369 | 1,813 | 10/19 | 61.43% | 61.43% |
| revised | Fifth | 1,372 | 1,817 | 16/29 | 60.51% | 63.91% |
| revised | Anchor | 1,369 | 1,813 | 10/19 | 61.43% | 61.43% |
| revised | Binary ridge | 1,368 | 1,812 | 10/17 | 61.13% | 59.86% |
| revised | Binary CART | 1,368 | 1,812 | 10/19 | 60.50% | 60.50% |
| revised | Binary Makoto | 1,368 | 1,812 | 10/16 | 61.66% | 59.62% |
| delayed | Soon | 1,368 | 1,794 | 22/39 | 70.36% | 77.71% |
| delayed | Two-part | 1,369 | 1,813 | 12/23 | 61.80% | 61.80% |
| delayed | Fifth | 1,372 | 1,817 | 16/29 | 59.77% | 61.16% |
| delayed | Anchor | 1,369 | 1,813 | 12/23 | 61.80% | 61.80% |
| delayed | Binary ridge | 1,368 | 1,812 | 11/21 | 61.29% | 60.21% |
| delayed | Binary CART | 1,368 | 1,812 | 11/21 | 61.85% | 60.65% |
| delayed | Binary Makoto | 1,368 | 1,812 | 10/20 | 61.63% | 59.91% |

### 30 days

11 issues, 1,305 occupied cell forecasts and 1,839 reported events.

| Reports | Against | Brier | Log | Brier years won |
| --- | --- | ---: | ---: | ---: |
| revised | Soon | +0.921889 | +0.009047 | 1 |
| revised | Two-part | −0.074623 | +0.001661 | 0 |
| revised | Fifth | −0.430941 | −0.001472 | 0 |
| revised | Anchor | −0.074623 | +0.001661 | 0 |
| revised | Binary ridge | −0.123773 | +0.000961 | 0 |
| revised | Binary CART | +0.010582 | +0.000865 | 1 |
| delayed | Soon | +0.817405 | +0.008577 | 1 |
| delayed | Two-part | −0.097899 | +0.001428 | 0 |
| delayed | Fifth | −0.323886 | −0.001297 | 0 |
| delayed | Anchor | −0.097899 | +0.001428 | 0 |
| delayed | Binary ridge | −0.137910 | +0.000849 | 0 |
| delayed | Binary CART | −0.006908 | +0.000814 | 0 |

Capture counts use the highest 6,520 probabilities per issue.
At least 50% includes every chance at or above that threshold.
The last column uses fixed membership in the original two-part
model’s group at or above 50%.

| Reports | Model | Occupied hits | Events hit | ≥50% observed | Mean chance | Fixed mean |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| revised | Soon | 1,192 | 1,696 | 23/39 | 71.04% | 69.37% |
| revised | Two-part | 1,193 | 1,698 | 24/42 | 69.80% | 69.80% |
| revised | Fifth | 1,191 | 1,696 | 20/31 | 63.60% | 59.23% |
| revised | Anchor | 1,193 | 1,698 | 24/42 | 69.80% | 69.80% |
| revised | Binary ridge | 1,192 | 1,697 | 23/40 | 70.05% | 69.07% |
| revised | Binary CART | 1,192 | 1,697 | 24/41 | 69.86% | 69.36% |
| revised | Binary Makoto | 1,192 | 1,697 | 24/40 | 70.52% | 69.51% |
| delayed | Soon | 1,192 | 1,696 | 23/39 | 71.04% | 69.39% |
| delayed | Two-part | 1,193 | 1,698 | 24/42 | 69.46% | 69.46% |
| delayed | Fifth | 1,191 | 1,696 | 20/31 | 63.05% | 58.72% |
| delayed | Anchor | 1,193 | 1,698 | 24/42 | 69.46% | 69.46% |
| delayed | Binary ridge | 1,192 | 1,697 | 23/40 | 69.66% | 68.69% |
| delayed | Binary CART | 1,192 | 1,697 | 24/42 | 69.01% | 68.99% |
| delayed | Binary Makoto | 1,192 | 1,697 | 23/39 | 70.68% | 69.18% |
