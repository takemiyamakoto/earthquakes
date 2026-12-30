# Does the M3 correction improve the M5+ forecast?

[Study](../README.md) · [Plan](../PLAN.md) · [Equations](../settings.md) · [Choice](choice.json) · [Decision](verdict.json)

The comparison starts with the previous two-part Makoto forecast. The added model can change a cell only when an eligible M3.00–3.99 report lies within 100 km of its center in the preceding seven days. The new ridge and CART receive the same inputs. Positive differences favor the selected correction.

**Daily counts.** In 2014–25 the half-strength correction changed the score by +0.000211 with revised reports and -0.000178 with delayed reports in nats per M5+ event. The threshold for a material gain was +0.005. Both reporting conditions are required. The historical comparisons are exploratory.

| Days | Count criteria | Probability criteria |
| --- | ---: | ---: |
| 1 | Fail | Fail |
| 7 | Fail | Fail |
| 30 | Fail | Fail |

### The increment over the starting model

The 95% paired ranges resample region-quarters or entire two-year fitting windows. The extension has only one fitting window. The last daily, weekly and 30-day issues cover data through December 21, December 16 and November 26, 2026 respectively.

| Days | Reports | 2014–25 | Region-quarter | Whole window | 2026 |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 | revised | +0.000211 | [-0.000581, +0.001088] | [-0.000466, +0.000844] | +0.002202 |
| 1 | delayed | -0.000178 | [-0.000829, +0.000444] | [-0.000924, +0.000518] | +0.001938 |
| 7 | revised | -0.000208 | [-0.000760, +0.000348] | [-0.000657, +0.000295] | +0.000772 |
| 7 | delayed | -0.000352 | [-0.000851, +0.000164] | [-0.000972, +0.000323] | +0.000857 |
| 30 | revised | -0.000159 | [-0.000615, +0.000303] | [-0.000509, +0.000153] | +0.000901 |
| 30 | delayed | -0.000121 | [-0.000578, +0.000328] | [-0.000430, +0.000162] | +0.000781 |

### Where the gain comes from

Each row adds the previous two-part gain against Soon, the change from fitting the M3 ridge, then the additional change from Makoto’s nonlinear terms. Their sum is the selected model’s gain against Soon. The final column compares the selected method directly with matched CART. All entries are nats per recorded event.

| Period | Days | Reports | Starting gain | Ridge increment | Makoto increment | Total | Selected − CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2014–25 | 1 | revised | +0.009368 | +0.000762 | -0.000551 | +0.009579 | +0.000042 |
| 2014–25 | 1 | delayed | +0.009459 | +0.000331 | -0.000509 | +0.009281 | +0.000086 |
| 2014–25 | 7 | revised | +0.006742 | +0.000316 | -0.000524 | +0.006533 | +0.000224 |
| 2014–25 | 7 | delayed | +0.007343 | +0.000219 | -0.000571 | +0.006991 | +0.000055 |
| 2014–25 | 30 | revised | +0.007707 | -0.000034 | -0.000125 | +0.007548 | +0.000260 |
| 2014–25 | 30 | delayed | +0.007423 | -0.000020 | -0.000101 | +0.007302 | +0.000218 |
| Partial 2026 | 1 | revised | +0.012375 | +0.001461 | +0.000741 | +0.014577 | +0.000149 |
| Partial 2026 | 1 | delayed | +0.015243 | +0.001396 | +0.000542 | +0.017181 | -0.000019 |
| Partial 2026 | 7 | revised | +0.004919 | +0.000292 | +0.000479 | +0.005690 | -0.000546 |
| Partial 2026 | 7 | delayed | +0.004813 | +0.000158 | +0.000700 | +0.005670 | -0.000051 |
| Partial 2026 | 30 | revised | +0.001007 | +0.000700 | +0.000201 | +0.001908 | -0.000220 |
| Partial 2026 | 30 | delayed | +0.000743 | +0.000689 | +0.000092 | +0.001525 | -0.000448 |

### Count gain and calibration against the starting model

The count columns use the same denominators as above. The remaining columns measure changes in top-area coverage and probability scores. A positive value means fewer misses, less squared error or a higher binary log score.

| Period | Days | Reports | Rate | Placement | Fewer misses | Brier saved | Binary gain |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2014–25 | 1 | revised | -0.000037 | +0.000249 | 2 | -0.002848 | +0.000617 |
| 2014–25 | 1 | delayed | -0.000023 | -0.000155 | 2 | -0.002447 | +0.000139 |
| 2014–25 | 7 | revised | -0.000091 | -0.000117 | 1 | -0.005480 | +0.000163 |
| 2014–25 | 7 | delayed | -0.000088 | -0.000264 | 0 | -0.006889 | -0.000134 |
| 2014–25 | 30 | revised | -0.000008 | -0.000151 | -7 | -0.036183 | -0.000082 |
| 2014–25 | 30 | delayed | -0.000013 | -0.000108 | 0 | -0.033499 | -0.000030 |
| Partial 2026 | 1 | revised | +0.000130 | +0.002073 | 1 | +0.004045 | +0.002164 |
| Partial 2026 | 1 | delayed | +0.000081 | +0.001858 | 1 | +0.005749 | +0.002194 |
| Partial 2026 | 7 | revised | +0.000295 | +0.000477 | 1 | -0.025441 | +0.000552 |
| Partial 2026 | 7 | delayed | +0.000273 | +0.000584 | 0 | -0.003873 | +0.000519 |
| Partial 2026 | 30 | revised | +0.000089 | +0.000812 | 0 | +0.047367 | -0.000221 |
| Partial 2026 | 30 | delayed | +0.000097 | +0.000685 | 0 | +0.030177 | -0.000318 |

### Which requirements failed?

Count criteria compare the selected correction with nine references. The material, year, sector, omission and miss checks use two-part Makoto as the starting forecast. Total means expected counts within 5% of observations. Each list below gives the failures. A dash means none.

| Days | Reports | Other count checks | Region-quarter | Whole window | 2026 comparison | Probability criteria |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | revised | material, years, sectors | Two-part ridge, Two-part CART, Two-part Makoto, State Makoto, Half · ridge, Half · CART | Two-part CART, Two-part Makoto, State Makoto, Half · ridge, Half · CART | Earlier ridge, Earlier CART | Fail |
| 1 | delayed | material, years, sectors, omit | Two-part ridge, Two-part CART, Two-part Makoto, State Makoto, Half · ridge, Half · CART | Two-part ridge, Two-part CART, Two-part Makoto, State Makoto, Half · ridge, Half · CART | Earlier ridge, Earlier CART, Half · CART | Fail |
| 7 | revised | material, years, omit | Two-part ridge, Two-part CART, Two-part Makoto, State Makoto, Half · ridge, Half · CART | Two-part CART, Two-part Makoto, State Makoto, Half · ridge, Half · CART | Half · CART | Fail |
| 7 | delayed | material, years, sectors, omit | Two-part ridge, Two-part CART, Two-part Makoto, State Makoto, Half · ridge, Half · CART | Earlier ridge, Earlier CART, Two-part CART, Two-part Makoto, State Makoto, Half · ridge, Half · CART | Half · CART | Fail |
| 30 | revised | material, years, sectors, omit, misses | Two-part Makoto, State Makoto, Half · ridge, Half · CART | Two-part Makoto, State Makoto, Half · ridge, Half · CART | Earlier ridge, Earlier CART, Two-part ridge, State Makoto, Half · CART | Fail |
| 30 | delayed | material, years, sectors, omit | Two-part Makoto, State Makoto, Half · ridge, Half · CART | Two-part Makoto, State Makoto, Half · ridge, Half · CART | Earlier ridge, Two-part ridge, State Makoto, Half · CART | Fail |

Probability criteria require lower Brier loss and higher binary log score than two-part Makoto in both periods, with positive lower bounds on both paired gains in the main period. No result is a prospective test or a basis for a hazard assessment.

## Find a forecast comparison

The linked tables give every forecast, paired comparison, annual and geographic result, omission test and probability band for the selected model.

| Period | Reports | 1 day | 7 days | 30 days |
| --- | ---: | ---: | ---: | ---: |
| 2014–25 | revised | [1 d](#replay-1-day-revised) | [7 d](#replay-7-days-revised) | [30 d](#replay-30-days-revised) |
| 2014–25 | delayed | [1 d](#replay-1-day-delayed) | [7 d](#replay-7-days-delayed) | [30 d](#replay-30-days-delayed) |
| Partial 2026 | revised | [1 d](#extension-1-day-revised) | [7 d](#extension-7-days-revised) | [30 d](#extension-30-days-revised) |
| Partial 2026 | delayed | [1 d](#extension-1-day-delayed) | [7 d](#extension-7-days-delayed) | [30 d](#extension-30-days-delayed) |
| Development 2010–13 | revised | [1 d](#dev-1-day-revised) | [7 d](#dev-7-days-revised) | [30 d](#dev-30-days-revised) |
| Development 2010–13 | delayed | [1 d](#dev-1-day-delayed) | [7 d](#dev-7-days-delayed) | [30 d](#dev-30-days-delayed) |

## Input coverage and concentration

The [M3 catalog](coverage.json) retained 203,753 of 203,756 rows. It excluded 2 outside the magnitude and type selection and 1 already present in an earlier catalog. Coverage varies sharply. Recorded activity mixes detection and seismicity. Missing reports leave the starting model unchanged.

Cells below count distinct cells with a smaller report each year. This differs from the larger set eligible through nearby reports at issue time. The final year ends December 21 UTC.

| Year | M3.00–3.99 | M3.50–3.99 | Cells |
| --- | ---: | ---: | ---: |
| 1990 | 2,861 | 1,141 | 1,040 |
| 1991 | 3,333 | 1,307 | 1,244 |
| 1992 | 5,489 | 2,240 | 1,377 |
| 1993 | 4,382 | 1,865 | 1,364 |
| 1994 | 5,086 | 2,045 | 1,225 |
| 1995 | 5,086 | 2,486 | 1,713 |
| 1996 | 5,156 | 3,252 | 2,162 |
| 1997 | 4,658 | 2,469 | 1,879 |
| 1998 | 6,334 | 3,297 | 2,155 |
| 1999 | 5,954 | 2,773 | 1,710 |
| 2000 | 4,970 | 2,613 | 1,796 |
| 2001 | 6,511 | 3,494 | 1,869 |
| 2002 | 7,310 | 3,569 | 1,741 |
| 2003 | 8,205 | 3,633 | 1,804 |
| 2004 | 8,280 | 3,624 | 2,073 |
| 2005 | 9,297 | 4,342 | 2,330 |
| 2006 | 10,573 | 4,833 | 2,710 |
| 2007 | 10,318 | 4,665 | 2,486 |
| 2008 | 12,148 | 5,949 | 2,967 |
| 2009 | 2,915 | 697 | 654 |
| 2010 | 4,471 | 1,192 | 650 |
| 2011 | 2,842 | 701 | 616 |
| 2012 | 2,827 | 604 | 601 |
| 2013 | 2,629 | 642 | 659 |
| 2014 | 3,787 | 959 | 729 |
| 2015 | 4,315 | 1,090 | 746 |
| 2016 | 3,623 | 1,062 | 772 |
| 2017 | 3,679 | 1,124 | 676 |
| 2018 | 8,571 | 1,926 | 761 |
| 2019 | 4,631 | 1,165 | 728 |
| 2020 | 6,360 | 1,768 | 710 |
| 2021 | 4,461 | 1,366 | 717 |
| 2022 | 4,309 | 1,368 | 738 |
| 2023 | 4,426 | 1,476 | 764 |
| 2024 | 4,357 | 1,343 | 747 |
| 2025 | 4,388 | 1,346 | 710 |
| 2026 | 5,211 | 1,522 | 766 |

### How much of the grid could change?

Eligible cell-issues have at least one qualifying report. Report links count each report once per affected cell and issue. One origin may supply many links. The global model and its starting forecast agree outside the eligible set. All observations remain in the main comparison.

Expected counts below cover only eligible cell-issues. The conditional gain divides the entire score difference by the events inside that set. It does not estimate the effect of extending catalog coverage.

| Period | Days | Reports | Links | Eligible cell-issues | Grid share | Events | Event share | Base expected | Selected expected | Conditional gain |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2014–25 | 1 | revised | 3,206,175 | 1,287,673 | 0.2253% | 852 | 4.09% | 835.63 | 815.56 | +0.005163 |
| 2014–25 | 1 | delayed | 2,845,173 | 1,195,416 | 0.2092% | 753 | 3.62% | 758.08 | 736.34 | -0.004921 |
| 2014–25 | 7 | revised | 456,507 | 183,129 | 0.2251% | 697 | 3.36% | 747.28 | 715.45 | -0.006210 |
| 2014–25 | 7 | delayed | 404,763 | 169,769 | 0.2087% | 642 | 3.09% | 689.04 | 657.86 | -0.011398 |
| 2014–25 | 30 | revised | 106,388 | 42,380 | 0.2257% | 623 | 3.03% | 605.28 | 593.47 | -0.005252 |
| 2014–25 | 30 | delayed | 95,618 | 39,392 | 0.2098% | 595 | 2.90% | 578.21 | 566.83 | -0.004177 |
| Partial 2026 | 1 | revised | 291,839 | 120,591 | 0.2605% | 85 | 4.31% | 72.10 | 70.57 | +0.051069 |
| Partial 2026 | 1 | delayed | 259,317 | 112,011 | 0.2420% | 73 | 3.70% | 67.68 | 65.86 | +0.052332 |
| Partial 2026 | 7 | revised | 40,517 | 16,979 | 0.2604% | 75 | 3.85% | 66.64 | 65.28 | +0.020055 |
| Partial 2026 | 7 | delayed | 35,759 | 15,840 | 0.2430% | 71 | 3.64% | 64.73 | 63.60 | +0.023539 |
| Partial 2026 | 30 | revised | 8,854 | 3,853 | 0.2686% | 56 | 3.05% | 62.72 | 60.17 | +0.029591 |
| Partial 2026 | 30 | delayed | 7,937 | 3,571 | 0.2490% | 56 | 3.05% | 59.52 | 57.23 | +0.025660 |
| Development 2010–13 | 1 | revised | 717,754 | 331,437 | 0.1740% | 234 | 2.78% | 241.61 | 225.58 | +0.005877 |
| Development 2010–13 | 1 | delayed | 634,286 | 303,997 | 0.1596% | 217 | 2.58% | 225.78 | 209.37 | +0.002634 |
| Development 2010–13 | 7 | revised | 102,182 | 47,205 | 0.1740% | 208 | 2.48% | 233.99 | 219.13 | +0.022869 |
| Development 2010–13 | 7 | delayed | 90,113 | 42,989 | 0.1585% | 185 | 2.21% | 218.11 | 203.00 | +0.012097 |
| Development 2010–13 | 30 | revised | 21,967 | 11,112 | 0.1775% | 171 | 2.06% | 226.09 | 209.92 | +0.017569 |
| Development 2010–13 | 30 | delayed | 19,319 | 10,345 | 0.1653% | 167 | 2.01% | 213.82 | 197.74 | +0.021954 |

## Model choice and coefficients

Only the adjustment strength was selected. The mean gives equal weight to the six development comparisons against two-part Makoto. Both candidates remain in every table. Models for each even January used earlier completed blocks only.

| Strength | 1 d revised | 1 d delayed | 7 d revised | 7 d delayed | 30 d revised | 30 d delayed | Mean |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| half | +0.000164 | +0.000068 | +0.000568 | +0.000267 | +0.000361 | +0.000441 | +0.000311 |
| full | -0.000528 | -0.000515 | +0.000521 | -0.000009 | +0.000171 | +0.000357 | -0.000000 |

Training rows group identical predictor codes. Expected and observed masses include a weight of one sixth per reporting condition and horizon. Nonlinear columns include all recovered units and leaves, before projection and shrinkage. Open a fit for exact coefficients, standardization, rules and projections.

| Fit | Rows | Expected | Events | Fisher steps | CART columns | Makoto columns |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [2010](fits/2010.json) | 133,492 | 442.06 | 394.67 | 4 | 35 | 62 |
| [2012](fits/2012.json) | 166,090 | 593.37 | 532.17 | 4 | 36 | 64 |
| [2014](fits/2014.json) | 190,506 | 668.62 | 591.67 | 4 | 36 | 65 |
| [2016](fits/2016.json) | 233,052 | 811.56 | 786.67 | 4 | 34 | 63 |
| [2018](fits/2018.json) | 265,279 | 928.72 | 898.17 | 4 | 34 | 59 |
| [2020](fits/2020.json) | 302,456 | 1024.57 | 972.00 | 4 | 34 | 58 |
| [2022](fits/2022.json) | 335,323 | 1143.32 | 1096.50 | 4 | 33 | 57 |
| [2024](fits/2024.json) | 361,793 | 1251.07 | 1178.00 | 4 | 33 | 60 |
| [2026](fits/2026.json) | 385,128 | 1370.87 | 1285.33 | 4 | 31 | 62 |

The ridge coefficients act on the encoded and scaled predictors before clipping or multiplying by the chosen strength. The kernel term has a prior center of 1.5. Coefficients cannot be interpreted as causal effects.

| Fit | Intercept | Kernel | Rate | Age | Distance | Magnitude | Reports | History | Horizon |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2010 | -0.1190 | +1.5095 | -0.0227 | -0.0108 | -0.0028 | +0.0218 | -0.1472 | +0.0366 | +0.0141 |
| 2012 | -0.1226 | +1.4194 | -0.0390 | -0.0221 | -0.0488 | +0.0185 | -0.1597 | +0.0659 | +0.0042 |
| 2014 | -0.1343 | +1.3740 | -0.0121 | -0.0056 | -0.0669 | +0.0450 | -0.1421 | +0.0597 | -0.0065 |
| 2016 | -0.0632 | +1.3256 | +0.0118 | +0.0232 | -0.1086 | +0.0553 | -0.1724 | +0.0068 | +0.0237 |
| 2018 | -0.0669 | +1.3273 | +0.0217 | +0.0226 | -0.0888 | +0.0527 | -0.1710 | +0.0015 | +0.0137 |
| 2020 | -0.0871 | +1.2272 | +0.0036 | +0.0243 | -0.0927 | +0.0500 | -0.1623 | -0.0090 | +0.0136 |
| 2022 | -0.0811 | +1.2799 | -0.0093 | +0.0148 | -0.0830 | +0.0552 | -0.1500 | +0.0069 | +0.0139 |
| 2024 | -0.0973 | +1.2255 | -0.0124 | +0.0152 | -0.0796 | +0.0369 | -0.1401 | -0.0117 | +0.0046 |
| 2026 | -0.1037 | +1.2549 | -0.0138 | +0.0094 | -0.0804 | +0.0277 | -0.1384 | +0.0054 | +0.0043 |

## Reading the detailed tables

- Every count gain compares the sum of y log m − m with Soon and divides by recorded M5+ events. The raw score omits the common factorial term. Rate measures the daily or longer issue’s worldwide total. Placement measures its spatial distribution.
- First and extra are total log-rate changes on observed first and subsequent events. Exposure is Soon’s expected count minus the forecast’s. These three terms sum to the total gain before division by events.
- Count misses and occupied misses fall outside the 6,520 highest-mean cells at issue. An occupied cell-issue contains one or more events. Brier losses are per million cell-issues. Binary scores are totals and their gains are per occupied cell-issue. Band error sums absolute observed-minus-expected occupancy across bands, divided by occupied cells.
- All paired gains favor the selected correction when positive. The 95% ranges use 2,000 region-quarter draws for counts, 2,000 worldwide quarter draws for probabilities and exhaustive ordered draws of complete fitting windows for counts. A dash denotes an unavailable range. Years and sectors won compare the selected count forecast with each row’s method.
- Omission columns are paired gains after removing the one or ten region-quarters with most recorded events. Remaining events supply the denominator. They diagnose concentration and leave the primary comparison intact.
- Masked keeps the eligibility indicator implicitly and omits short-term report characteristics. The shift uses reports from 28 days earlier. On Soon applies the same Makoto multiplier directly to Soon. The last two diagnostics did not select a model.
- Both scenarios use revised upstream grids. The delayed simulation imposes assumed reporting lags on corrections, including six hours for M3.50–3.99 and 24 hours below M3.50. Scenarios and horizons share events. Do not add their sample sizes.

## [2014–25](replay.json)

### Replay 1 day revised

4,383 issues · 571,508,136 cell forecasts · 20,821 events · 17,664 occupied · 48 quarters

In the eligible set, 647 cell-issues were occupied. Two-part Makoto expected 619.35 and the selected correction expected 609.13.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -149865.479 | 20512.35 | -0.000000 | +0.000000 | +0.000 | +0.000 | +0.000 | 1504 |
| Earlier ridge | +0.007354 | -149712.371 | 20388.65 | +0.000087 | +0.007267 | +25.519 | +3.887 | +123.702 | 1496 |
| Earlier CART | +0.007072 | -149718.231 | 20380.23 | +0.000171 | +0.006901 | +1.664 | +13.457 | +132.127 | 1501 |
| Two-part ridge | +0.008816 | -149681.919 | 20355.78 | -0.000276 | +0.009092 | -50.771 | +77.751 | +156.579 | 1500 |
| Two-part CART | +0.009064 | -149676.756 | 20377.27 | -0.000339 | +0.009403 | -33.461 | +87.099 | +135.086 | 1496 |
| Two-part Makoto | +0.009368 | -149670.427 | 20388.45 | -0.000261 | +0.009629 | -26.154 | +97.303 | +123.903 | 1494 |
| State ridge | +0.009393 | -149669.917 | 20197.62 | -0.000358 | +0.009751 | -165.708 | +46.534 | +314.736 | 1490 |
| State CART | +0.008882 | -149680.555 | 20183.57 | -0.000346 | +0.009227 | -184.083 | +40.221 | +328.786 | 1486 |
| State Makoto | +0.009755 | -149662.373 | 20249.98 | -0.000498 | +0.010252 | -129.334 | +70.067 | +262.373 | 1489 |
| Half · masked | +0.009336 | -149671.103 | 20367.25 | -0.000237 | +0.009572 | -38.643 | +87.913 | +145.107 | 1493 |
| Half · ridge | +0.010130 | -149654.554 | 20369.37 | -0.000248 | +0.010378 | -21.256 | +89.197 | +142.984 | 1491 |
| Half · CART | +0.009538 | -149666.894 | 20372.14 | -0.000209 | +0.009747 | -25.934 | +84.303 | +140.216 | 1493 |
| **Half · Makoto** | +0.009579 | -149666.028 | 20368.38 | -0.000298 | +0.009878 | -25.910 | +81.383 | +143.978 | 1492 |
| Half · 28-day shift | +0.009504 | -149667.594 | 20388.00 | -0.000289 | +0.009793 | -23.820 | +97.352 | +124.354 | 1490 |
| Half · on Soon | +0.000142 | -149862.516 | 20493.72 | -0.000018 | +0.000160 | +0.244 | -15.920 | +18.639 | 1501 |
| Full · masked | +0.009219 | -149673.537 | 20347.80 | -0.000234 | +0.009452 | -51.133 | +78.522 | +164.553 | 1492 |
| Full · ridge | +0.010120 | -149654.761 | 20366.37 | -0.000246 | +0.010366 | -16.358 | +81.091 | +145.985 | 1489 |
| Full · CART | +0.008381 | -149690.979 | 20383.44 | -0.000222 | +0.008603 | -25.715 | +71.303 | +128.912 | 1489 |
| Full · Makoto | +0.008664 | -149685.080 | 20371.75 | -0.000346 | +0.009010 | -25.666 | +65.464 | +140.602 | 1490 |
| Full · 28-day shift | +0.008693 | -149684.491 | 20407.28 | -0.000294 | +0.008987 | -21.487 | +97.402 | +105.074 | 1491 |
| Full · on Soon | -0.000876 | -149883.720 | 20499.24 | -0.000049 | -0.000827 | +0.487 | -31.839 | +13.111 | 1498 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.009579 | [+0.006607, +0.012842] | [+0.005314, +0.014291] | 12 | 4 | +0.009036 | +0.008178 |
| Earlier ridge | +0.002226 | [+0.000385, +0.004092] | [+0.000340, +0.004194] | 7 | 4 | +0.001859 | +0.001355 |
| Earlier CART | +0.002507 | [+0.000404, +0.004629] | [+0.000948, +0.004059] | 10 | 3 | +0.002281 | +0.001921 |
| Two-part ridge | +0.000763 | [-0.000391, +0.001952] | [+0.000297, +0.001201] | 9 | 3 | +0.000605 | +0.000441 |
| Two-part CART | +0.000515 | [-0.000664, +0.001631] | [-0.000000, +0.000910] | 8 | 3 | +0.000540 | +0.000621 |
| Two-part Makoto | +0.000211 | [-0.000581, +0.001088] | [-0.000466, +0.000844] | 7 | 2 | +0.000187 | +0.000192 |
| State ridge | +0.000187 | [-0.000926, +0.001298] | [-0.000373, +0.000875] | 7 | 1 | +0.000167 | -0.000010 |
| State CART | +0.000698 | [-0.000560, +0.001914] | [+0.000053, +0.001277] | 9 | 2 | +0.000698 | +0.000553 |
| State Makoto | -0.000176 | [-0.001381, +0.001038] | [-0.000815, +0.000508] | 4 | 2 | -0.000112 | -0.000187 |
| Half · masked | +0.000244 | [-0.000517, +0.001083] | [-0.000523, +0.000958] | 8 | 2 | +0.000226 | +0.000245 |
| Half · ridge | -0.000551 | [-0.001041, -0.000121] | [-0.000979, -0.000145] | 3 | 0 | -0.000580 | -0.000612 |
| Half · CART | +0.000042 | [-0.000411, +0.000483] | [-0.000825, +0.000663] | 7 | 2 | +0.000041 | +0.000066 |
| Half · 28-day shift | +0.000075 | [-0.000764, +0.000970] | [-0.000590, +0.000607] | 6 | 2 | +0.000055 | +0.000056 |
| Half · on Soon | +0.009437 | [+0.006571, +0.012668] | [+0.005796, +0.013650] | 12 | 4 | +0.008898 | +0.008034 |
| Full · masked | +0.000361 | [-0.000456, +0.001224] | [-0.000623, +0.001372] | 8 | 3 | +0.000350 | +0.000385 |
| Full · ridge | -0.000541 | [-0.001354, +0.000209] | [-0.001009, -0.000062] | 2 | 1 | -0.000563 | -0.000597 |
| Full · CART | +0.001198 | [+0.000059, +0.002311] | [-0.000318, +0.002267] | 9 | 3 | +0.001235 | +0.001333 |
| Full · Makoto | +0.000915 | [+0.000039, +0.001744] | [+0.000202, +0.001685] | 7 | 3 | +0.000948 | +0.000980 |
| Full · 28-day shift | +0.000887 | [-0.000223, +0.001992] | [+0.000149, +0.001535] | 8 | 3 | +0.000886 | +0.000933 |
| Full · on Soon | +0.010455 | [+0.007291, +0.013808] | [+0.007415, +0.014067] | 12 | 4 | +0.009933 | +0.009102 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 16913.48 | -135693.061 | 30.278956 | 7.924% | 1361 |
| Earlier ridge | 16719.85 | -135532.531 | 30.233498 | 6.701% | 1352 |
| Earlier CART | 16709.01 | -135531.424 | 30.232797 | 6.716% | 1356 |
| Two-part ridge | 16584.11 | -135516.932 | 30.235931 | 7.082% | 1356 |
| Two-part CART | 16626.85 | -135518.387 | 30.236807 | 6.906% | 1354 |
| Two-part Makoto | 16642.94 | -135515.772 | 30.234960 | 6.944% | 1350 |
| State ridge | 16666.77 | -135510.925 | 30.238453 | 6.123% | 1347 |
| State CART | 16684.70 | -135512.928 | 30.236843 | 6.330% | 1346 |
| State Makoto | 16751.50 | -135488.981 | 30.233002 | 5.994% | 1346 |
| Half · masked | 16632.78 | -135516.595 | 30.235633 | 6.863% | 1349 |
| Half · ridge | 16634.59 | -135500.933 | 30.235726 | 6.796% | 1347 |
| Half · CART | 16636.72 | -135508.655 | 30.238216 | 6.777% | 1349 |
| **Half · Makoto** | 16632.72 | -135504.880 | 30.237808 | 6.936% | 1348 |
| Half · 28-day shift | 16643.47 | -135513.940 | 30.235118 | 6.926% | 1349 |
| Half · on Soon | 16902.85 | -135680.509 | 30.280519 | 7.876% | 1358 |
| Full · masked | 16623.29 | -135518.359 | 30.236603 | 6.823% | 1348 |
| Full · ridge | 16638.29 | -135498.860 | 30.237508 | 6.657% | 1347 |
| Full · CART | 16650.10 | -135523.004 | 30.244004 | 6.681% | 1347 |
| Full · Makoto | 16639.47 | -135512.436 | 30.242652 | 6.753% | 1348 |
| Full · 28-day shift | 16660.32 | -135528.729 | 30.235868 | 6.845% | 1350 |
| Full · on Soon | 16910.05 | -135687.885 | 30.284420 | 7.812% | 1357 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.041148 | [+0.019944, +0.063780] | +0.010653 | [+0.006996, +0.014309] |
| Earlier ridge | -0.004310 | [-0.008650, -0.000074] | +0.001565 | [+0.000133, +0.003160] |
| Earlier CART | -0.005011 | [-0.011042, +0.000934] | +0.001503 | [-0.000294, +0.003367] |
| Two-part ridge | -0.001876 | [-0.004894, +0.001132] | +0.000682 | [-0.000262, +0.001672] |
| Two-part CART | -0.001000 | [-0.004050, +0.001839] | +0.000765 | [-0.000198, +0.001690] |
| Two-part Makoto | -0.002848 | [-0.005712, -0.000227] | +0.000617 | [-0.000066, +0.001355] |
| State ridge | +0.000646 | [-0.005968, +0.007629] | +0.000342 | [-0.001120, +0.001746] |
| State CART | -0.000965 | [-0.009523, +0.006935] | +0.000456 | [-0.001222, +0.002128] |
| State Makoto | -0.004806 | [-0.013745, +0.003271] | -0.000900 | [-0.002701, +0.000821] |
| Half · masked | -0.002175 | [-0.004373, -0.000126] | +0.000663 | [+0.000015, +0.001370] |
| Half · ridge | -0.002081 | [-0.003912, -0.000481] | -0.000223 | [-0.000557, +0.000104] |
| Half · CART | +0.000408 | [-0.001281, +0.001906] | +0.000214 | [-0.000086, +0.000503] |
| Half · 28-day shift | -0.002690 | [-0.005519, -0.000168] | +0.000513 | [-0.000285, +0.001336] |
| Half · on Soon | +0.042712 | [+0.022081, +0.066033] | +0.009943 | [+0.006305, +0.013653] |
| Full · masked | -0.001205 | [-0.003226, +0.000712] | +0.000763 | [+0.000118, +0.001450] |
| Full · ridge | -0.000300 | [-0.002555, +0.001928] | -0.000341 | [-0.000941, +0.000240] |
| Full · CART | +0.006196 | [+0.001976, +0.010750] | +0.001026 | [+0.000098, +0.001997] |
| Full · Makoto | +0.004845 | [+0.001986, +0.008122] | +0.000428 | [-0.000339, +0.001140] |
| Full · 28-day shift | -0.001939 | [-0.004744, +0.000491] | +0.001350 | [+0.000313, +0.002399] |
| Full · on Soon | +0.046612 | [+0.025412, +0.070374] | +0.010360 | [+0.006656, +0.014151] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2014 | 1749 | +0.012614 | -0.001001 | +0.002385 | -0.001075 | -0.002349 | -0.010511 | +0.000125 |
| 2015 | 1571 | +0.008152 | +0.001330 | -0.000216 | -0.001058 | -0.001533 | -0.001213 | +0.002031 |
| 2016 | 1706 | +0.002246 | -0.000945 | -0.000369 | -0.001519 | -0.000202 | -0.007789 | -0.000495 |
| 2017 | 1566 | +0.002328 | -0.001257 | -0.000672 | -0.001196 | +0.000753 | -0.005317 | -0.001410 |
| 2018 | 1768 | +0.000839 | -0.001848 | -0.001161 | -0.001490 | -0.000045 | -0.001479 | -0.000025 |
| 2019 | 1645 | +0.007259 | +0.000977 | -0.000694 | +0.000642 | +0.000045 | +0.000673 | +0.000973 |
| 2020 | 1449 | +0.008357 | +0.000620 | +0.001531 | -0.000710 | +0.001298 | -0.004511 | +0.000852 |
| 2021 | 2227 | +0.012004 | +0.000770 | +0.000260 | -0.000553 | -0.000294 | +0.002352 | +0.000554 |
| 2022 | 1725 | +0.009292 | -0.000544 | -0.003248 | -0.000428 | +0.000280 | +0.001638 | -0.000385 |
| 2023 | 1780 | +0.008962 | +0.001333 | +0.002363 | +0.000253 | +0.000465 | -0.001278 | +0.001366 |
| 2024 | 1507 | +0.016639 | +0.001289 | -0.000819 | -0.000134 | +0.001978 | +0.000990 | +0.002822 |
| 2025 | 2128 | +0.022455 | +0.001556 | -0.001305 | +0.000404 | +0.000486 | -0.007724 | +0.001169 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 4283 | +0.010977 | +0.003379 | +0.002307 | -0.000733 | +0.000582 |
| -90° to 0° | 4088 | +0.010706 | -0.001037 | -0.000901 | -0.000656 | -0.000546 |
| 0° to 90° | 1869 | +0.016620 | +0.000260 | +0.000370 | -0.000215 | -0.000641 |
| 90° to 180° | 10581 | +0.007335 | -0.000597 | -0.000997 | -0.000496 | +0.000170 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 450,480,571 | 0.0000210 | 0.0000284 | 128 |
| 0.0001–0.001 | 61,422,902 | 0.0003493 | 0.0004168 | 256 |
| 0.001–0.01 | 35,714,754 | 0.0036770 | 0.0038751 | 1384 |
| 0.01–0.1 | 21,124,701 | 0.0313020 | 0.0337709 | 7134 |
| 0.1–1 | 2,689,057 | 0.2129435 | 0.2298575 | 6181 |
| 1–5 | 65,411 | 1.8572466 | 1.8299674 | 1197 |
| 5–10 | 6,042 | 6.9313521 | 6.7692817 | 409 |
| 10–25 | 3,460 | 15.3095818 | 13.3526012 | 462 |
| 25–50 | 947 | 34.2903814 | 34.9524815 | 331 |
| 50–100 | 291 | 63.1058818 | 62.5429553 | 182 |

### Replay 1 day delayed

4,383 issues · 571,508,136 cell forecasts · 20,821 events · 17,664 occupied · 48 quarters

In the eligible set, 593 cell-issues were occupied. Two-part Makoto expected 576.17 and the selected correction expected 562.33.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -149865.479 | 20512.35 | -0.000000 | +0.000000 | +0.000 | +0.000 | +0.000 | 1504 |
| Earlier ridge | +0.007128 | -149717.067 | 20355.12 | -0.000063 | +0.007191 | +59.881 | -68.704 | +157.235 | 1495 |
| Earlier CART | +0.006771 | -149724.497 | 20348.16 | +0.000044 | +0.006727 | +45.003 | -68.215 | +164.193 | 1503 |
| Two-part ridge | +0.008844 | -149681.344 | 20309.23 | -0.000113 | +0.008956 | -20.826 | +1.836 | +203.125 | 1497 |
| Two-part CART | +0.009116 | -149675.672 | 20329.59 | -0.000169 | +0.009285 | -4.074 | +11.114 | +182.767 | 1498 |
| Two-part Makoto | +0.009459 | -149668.528 | 20339.37 | -0.000048 | +0.009508 | +2.636 | +21.334 | +172.981 | 1492 |
| State ridge | +0.009216 | -149673.594 | 20157.70 | -0.000326 | +0.009542 | -134.689 | -28.084 | +354.658 | 1489 |
| State CART | +0.008630 | -149685.802 | 20145.22 | -0.000366 | +0.008996 | -153.064 | -34.397 | +367.138 | 1485 |
| State Makoto | +0.009608 | -149665.437 | 20209.45 | -0.000441 | +0.010049 | -98.316 | -4.551 | +302.908 | 1489 |
| Half · masked | +0.009427 | -149669.205 | 20321.73 | -0.000041 | +0.009468 | -8.620 | +14.270 | +190.624 | 1493 |
| Half · ridge | +0.009791 | -149661.627 | 20322.55 | -0.000050 | +0.009841 | +0.037 | +14.013 | +189.802 | 1490 |
| Half · CART | +0.009195 | -149674.028 | 20317.57 | -0.000025 | +0.009220 | -11.865 | +8.535 | +194.780 | 1491 |
| **Half · Makoto** | +0.009281 | -149672.234 | 20317.63 | -0.000072 | +0.009353 | -8.852 | +7.371 | +194.726 | 1490 |
| Half · 28-day shift | +0.009483 | -149668.025 | 20332.64 | -0.000073 | +0.009556 | -3.393 | +21.132 | +179.716 | 1490 |
| Half · on Soon | -0.000212 | -149869.898 | 20491.32 | -0.000003 | -0.000209 | -11.488 | -13.963 | +21.032 | 1501 |
| Full · masked | +0.009324 | -149671.343 | 20305.55 | -0.000050 | +0.009374 | -19.875 | +7.205 | +206.807 | 1492 |
| Full · ridge | +0.009578 | -149666.059 | 20317.06 | -0.000053 | +0.009631 | -2.563 | +6.692 | +195.290 | 1493 |
| Full · CART | +0.007894 | -149701.119 | 20317.37 | -0.000053 | +0.007947 | -26.365 | -4.264 | +194.989 | 1491 |
| Full · Makoto | +0.008202 | -149694.715 | 20314.66 | -0.000107 | +0.008309 | -20.339 | -6.593 | +197.697 | 1492 |
| Full · 28-day shift | +0.008794 | -149682.382 | 20340.76 | -0.000079 | +0.008873 | -9.422 | +20.929 | +171.590 | 1489 |
| Full · on Soon | -0.001357 | -149893.739 | 20489.71 | -0.000027 | -0.001330 | -22.976 | -27.927 | +22.643 | 1502 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.009281 | [+0.006263, +0.012527] | [+0.004742, +0.014701] | 11 | 4 | +0.008823 | +0.008052 |
| Earlier ridge | +0.002153 | [+0.000172, +0.004190] | [+0.000344, +0.004525] | 8 | 4 | +0.001559 | +0.001012 |
| Earlier CART | +0.002510 | [+0.000241, +0.004778] | [+0.000388, +0.005134] | 9 | 4 | +0.001955 | +0.001666 |
| Two-part ridge | +0.000438 | [-0.000712, +0.001463] | [-0.000250, +0.001101] | 8 | 3 | +0.000241 | +0.000099 |
| Two-part CART | +0.000165 | [-0.000879, +0.001196] | [-0.000458, +0.000741] | 7 | 3 | +0.000153 | +0.000229 |
| Two-part Makoto | -0.000178 | [-0.000829, +0.000444] | [-0.000924, +0.000518] | 5 | 2 | -0.000202 | -0.000209 |
| State ridge | +0.000065 | [-0.001007, +0.001068] | [-0.000920, +0.000828] | 8 | 1 | -0.000068 | -0.000274 |
| State CART | +0.000652 | [-0.000622, +0.001922] | [+0.000184, +0.001146] | 8 | 3 | +0.000515 | +0.000319 |
| State Makoto | -0.000326 | [-0.001483, +0.000763] | [-0.000551, -0.000096] | 5 | 1 | -0.000353 | -0.000414 |
| Half · masked | -0.000145 | [-0.000754, +0.000407] | [-0.000506, +0.000316] | 6 | 2 | -0.000165 | -0.000165 |
| Half · ridge | -0.000509 | [-0.000955, -0.000103] | [-0.000955, -0.000094] | 5 | 0 | -0.000533 | -0.000558 |
| Half · CART | +0.000086 | [-0.000342, +0.000477] | [-0.000734, +0.000675] | 7 | 2 | +0.000087 | +0.000104 |
| Half · 28-day shift | -0.000202 | [-0.000952, +0.000496] | [-0.000966, +0.000540] | 5 | 2 | -0.000220 | -0.000225 |
| Half · on Soon | +0.009494 | [+0.006522, +0.012667] | [+0.005342, +0.014403] | 11 | 4 | +0.009046 | +0.008282 |
| Full · masked | -0.000043 | [-0.000668, +0.000541] | [-0.000496, +0.000417] | 5 | 3 | -0.000056 | -0.000051 |
| Full · ridge | -0.000297 | [-0.000889, +0.000265] | [-0.000921, +0.000332] | 6 | 2 | -0.000312 | -0.000330 |
| Full · CART | +0.001387 | [+0.000561, +0.002313] | [+0.000545, +0.002051] | 10 | 3 | +0.001421 | +0.001500 |
| Full · Makoto | +0.001080 | [+0.000427, +0.001776] | [+0.000300, +0.001939] | 9 | 4 | +0.001109 | +0.001141 |
| Full · 28-day shift | +0.000487 | [-0.000491, +0.001398] | [-0.000304, +0.001248] | 9 | 3 | +0.000487 | +0.000521 |
| Full · on Soon | +0.010639 | [+0.007735, +0.013848] | [+0.006810, +0.015001] | 12 | 4 | +0.010210 | +0.009480 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 16913.48 | -135693.061 | 30.278956 | 7.924% | 1361 |
| Earlier ridge | 16722.45 | -135522.497 | 30.233810 | 6.182% | 1351 |
| Earlier CART | 16717.08 | -135523.109 | 30.233133 | 6.197% | 1358 |
| Two-part ridge | 16590.38 | -135511.014 | 30.236675 | 6.582% | 1353 |
| Two-part CART | 16633.15 | -135512.456 | 30.237495 | 6.481% | 1356 |
| Two-part Makoto | 16649.33 | -135509.904 | 30.235624 | 6.433% | 1348 |
| State ridge | 16718.74 | -135503.692 | 30.239020 | 5.510% | 1346 |
| State CART | 16735.13 | -135506.944 | 30.236940 | 5.685% | 1345 |
| State Makoto | 16786.59 | -135482.940 | 30.232142 | 5.367% | 1346 |
| Half · masked | 16640.17 | -135510.736 | 30.235947 | 6.424% | 1349 |
| Half · ridge | 16640.09 | -135502.132 | 30.236054 | 6.412% | 1346 |
| Half · CART | 16636.57 | -135511.176 | 30.238565 | 6.429% | 1347 |
| **Half · Makoto** | 16635.49 | -135507.443 | 30.238071 | 6.510% | 1346 |
| Half · 28-day shift | 16644.75 | -135511.226 | 30.235665 | 6.420% | 1349 |
| Half · on Soon | 16898.86 | -135689.261 | 30.280564 | 7.917% | 1358 |
| Full · masked | 16631.62 | -135512.411 | 30.236535 | 6.447% | 1348 |
| Full · ridge | 16639.50 | -135503.484 | 30.237162 | 6.318% | 1349 |
| Full · CART | 16638.64 | -135528.997 | 30.243795 | 6.331% | 1347 |
| Full · Makoto | 16635.13 | -135519.733 | 30.242289 | 6.441% | 1348 |
| Full · 28-day shift | 16652.43 | -135525.016 | 30.236137 | 6.410% | 1348 |
| Full · on Soon | 16898.42 | -135701.471 | 30.284346 | 7.895% | 1359 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.040884 | [+0.018317, +0.065268] | +0.010508 | [+0.006798, +0.014209] |
| Earlier ridge | -0.004262 | [-0.008468, -0.000209] | +0.000852 | [-0.000621, +0.002397] |
| Earlier CART | -0.004939 | [-0.010181, +0.000300] | +0.000887 | [-0.000841, +0.002640] |
| Two-part ridge | -0.001396 | [-0.004395, +0.001345] | +0.000202 | [-0.000758, +0.001170] |
| Two-part CART | -0.000577 | [-0.003452, +0.002121] | +0.000284 | [-0.000669, +0.001181] |
| Two-part Makoto | -0.002447 | [-0.005003, -0.000226] | +0.000139 | [-0.000412, +0.000739] |
| State ridge | +0.000949 | [-0.006307, +0.008601] | -0.000212 | [-0.001681, +0.001144] |
| State CART | -0.001132 | [-0.008539, +0.005966] | -0.000028 | [-0.001721, +0.001571] |
| State Makoto | -0.005929 | [-0.013314, +0.000871] | -0.001387 | [-0.003039, +0.000211] |
| Half · masked | -0.002124 | [-0.004189, -0.000258] | +0.000186 | [-0.000312, +0.000740] |
| Half · ridge | -0.002017 | [-0.003660, -0.000511] | -0.000301 | [-0.000617, +0.000004] |
| Half · CART | +0.000494 | [-0.001113, +0.001977] | +0.000211 | [-0.000093, +0.000469] |
| Half · 28-day shift | -0.002406 | [-0.005023, -0.000095] | +0.000214 | [-0.000475, +0.000938] |
| Half · on Soon | +0.042493 | [+0.020455, +0.067175] | +0.010293 | [+0.006548, +0.013940] |
| Full · masked | -0.001536 | [-0.003570, +0.000410] | +0.000281 | [-0.000222, +0.000816] |
| Full · ridge | -0.000910 | [-0.002814, +0.001016] | -0.000224 | [-0.000673, +0.000295] |
| Full · CART | +0.005724 | [+0.001884, +0.009938] | +0.001220 | [+0.000441, +0.001996] |
| Full · Makoto | +0.004217 | [+0.001624, +0.007175] | +0.000696 | [+0.000067, +0.001283] |
| Full · 28-day shift | -0.001934 | [-0.004711, +0.000534] | +0.000995 | [+0.000052, +0.001948] |
| Full · on Soon | +0.046275 | [+0.023739, +0.071273] | +0.010984 | [+0.007141, +0.014839] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2014 | 1749 | +0.012238 | -0.001760 | +0.002005 | -0.001057 | -0.002290 | -0.010127 | -0.000498 |
| 2015 | 1571 | +0.001667 | -0.001853 | -0.003479 | -0.001448 | -0.001344 | -0.000692 | +0.000881 |
| 2016 | 1706 | +0.003030 | -0.000778 | -0.000130 | -0.001450 | -0.000085 | -0.007000 | -0.000363 |
| 2017 | 1566 | -0.000647 | -0.000419 | +0.000265 | -0.000698 | +0.000624 | -0.001904 | -0.000891 |
| 2018 | 1768 | +0.002728 | -0.000988 | -0.000108 | -0.000140 | +0.000984 | -0.005281 | -0.000538 |
| 2019 | 1645 | +0.007213 | +0.000318 | -0.001119 | +0.000164 | -0.000075 | +0.001190 | +0.000532 |
| 2020 | 1449 | +0.008803 | -0.000718 | +0.000278 | -0.001504 | +0.000606 | -0.008517 | -0.000401 |
| 2021 | 2227 | +0.010773 | +0.000535 | -0.000011 | -0.000682 | -0.000416 | +0.001768 | +0.000024 |
| 2022 | 1725 | +0.011058 | -0.000172 | -0.002726 | +0.000026 | +0.000434 | +0.001832 | -0.000051 |
| 2023 | 1780 | +0.008054 | +0.000694 | +0.001811 | +0.000174 | +0.000536 | -0.001020 | +0.000566 |
| 2024 | 1507 | +0.019113 | +0.002167 | +0.000233 | +0.000054 | +0.002004 | +0.001190 | +0.002562 |
| 2025 | 2128 | +0.023222 | +0.000531 | -0.001057 | +0.000152 | +0.000370 | -0.000791 | +0.000088 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 4283 | +0.008134 | +0.000951 | -0.000010 | -0.001099 | +0.000343 |
| -90° to 0° | 4088 | +0.010835 | -0.001144 | -0.000905 | -0.000778 | -0.000590 |
| 0° to 90° | 1869 | +0.020556 | +0.000205 | +0.000601 | -0.000228 | -0.000690 |
| 90° to 180° | 10581 | +0.007154 | -0.000329 | -0.000395 | -0.000217 | +0.000381 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 450,655,291 | 0.0000209 | 0.0000284 | 128 |
| 0.0001–0.001 | 61,325,565 | 0.0003494 | 0.0004240 | 260 |
| 0.001–0.01 | 35,666,058 | 0.0036765 | 0.0038748 | 1382 |
| 0.01–0.1 | 21,068,386 | 0.0312878 | 0.0337283 | 7106 |
| 0.1–1 | 2,716,704 | 0.2135438 | 0.2286226 | 6211 |
| 1–5 | 65,686 | 1.8489590 | 1.8375301 | 1207 |
| 5–10 | 5,914 | 6.9003641 | 6.9665201 | 412 |
| 10–25 | 3,346 | 15.1709207 | 13.6580992 | 457 |
| 25–50 | 902 | 34.4330294 | 35.6984479 | 322 |
| 50–100 | 284 | 63.9484488 | 63.0281690 | 179 |

### Replay 7 days revised

624 issues · 81,364,608 cell forecasts · 20,761 events · 16,357 occupied · 48 quarters

In the eligible set, 484 cell-issues were occupied. Two-part Makoto expected 493.52 and the selected correction expected 477.80.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -118920.501 | 20194.05 | -0.000000 | +0.000000 | +0.000 | +0.000 | +0.000 | 1668 |
| Earlier ridge | +0.001972 | -118879.554 | 20248.70 | +0.000177 | +0.001795 | +3.323 | +92.273 | -54.648 | 1662 |
| Earlier CART | +0.000945 | -118900.891 | 20317.77 | +0.000331 | +0.000614 | +11.818 | +131.509 | -123.717 | 1661 |
| Two-part ridge | +0.005424 | -118807.886 | 20118.41 | -0.000649 | +0.006073 | -60.354 | +97.332 | +75.636 | 1656 |
| Two-part CART | +0.005753 | -118801.067 | 20126.11 | -0.000664 | +0.006416 | -60.770 | +112.268 | +67.936 | 1651 |
| Two-part Makoto | +0.006742 | -118780.538 | 20116.40 | -0.000644 | +0.007385 | -62.770 | +125.084 | +77.648 | 1645 |
| State ridge | +0.006344 | -118788.787 | 19985.80 | -0.000684 | +0.007028 | -180.115 | +103.578 | +208.251 | 1651 |
| State CART | +0.005692 | -118802.331 | 19988.76 | -0.000734 | +0.006426 | -183.699 | +96.577 | +205.292 | 1635 |
| State Makoto | +0.006628 | -118782.897 | 20029.56 | -0.000816 | +0.007444 | -152.143 | +125.257 | +164.489 | 1637 |
| Half · masked | +0.006680 | -118781.821 | 20096.75 | -0.000677 | +0.007357 | -72.065 | +113.446 | +97.298 | 1645 |
| Half · ridge | +0.007058 | -118773.979 | 20093.72 | -0.000755 | +0.007812 | -67.503 | +113.693 | +100.332 | 1643 |
| Half · CART | +0.006309 | -118789.511 | 20089.64 | -0.000623 | +0.006933 | -77.550 | +104.133 | +104.407 | 1645 |
| **Half · Makoto** | +0.006533 | -118784.867 | 20084.57 | -0.000735 | +0.007268 | -76.905 | +103.060 | +109.479 | 1644 |
| Half · 28-day shift | +0.006656 | -118782.321 | 20103.56 | -0.000687 | +0.007343 | -71.592 | +119.282 | +90.489 | 1645 |
| Half · on Soon | -0.000299 | -118926.707 | 20164.10 | -0.000101 | -0.000198 | -14.135 | -22.024 | +29.952 | 1669 |
| Full · masked | +0.006552 | -118784.479 | 20078.48 | -0.000714 | +0.007266 | -81.359 | +101.808 | +115.572 | 1645 |
| Full · ridge | +0.006958 | -118776.050 | 20079.66 | -0.000849 | +0.007807 | -72.236 | +102.303 | +114.385 | 1644 |
| Full · CART | +0.004978 | -118817.159 | 20081.56 | -0.000627 | +0.005604 | -92.330 | +83.181 | +112.490 | 1644 |
| Full · Makoto | +0.005555 | -118805.176 | 20068.72 | -0.000818 | +0.006373 | -91.039 | +81.036 | +125.328 | 1644 |
| Full · 28-day shift | +0.005986 | -118796.222 | 20102.84 | -0.000717 | +0.006704 | -80.413 | +113.479 | +91.213 | 1643 |
| Full · on Soon | -0.001361 | -118948.764 | 20150.00 | -0.000187 | -0.001174 | -28.270 | -44.048 | +44.054 | 1667 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.006533 | [+0.003247, +0.010492] | [+0.004328, +0.009782] | 12 | 4 | +0.005188 | +0.004872 |
| Earlier ridge | +0.004561 | [+0.001907, +0.007381] | [+0.000578, +0.008091] | 11 | 4 | +0.003790 | +0.004740 |
| Earlier CART | +0.005589 | [+0.002269, +0.008874] | [+0.001110, +0.009910] | 10 | 4 | +0.005205 | +0.006381 |
| Two-part ridge | +0.001109 | [-0.000241, +0.002530] | [+0.000102, +0.002076] | 8 | 3 | +0.000738 | +0.000633 |
| Two-part CART | +0.000780 | [-0.000490, +0.002122] | [-0.000038, +0.001593] | 7 | 3 | +0.000497 | +0.000472 |
| Two-part Makoto | -0.000208 | [-0.000760, +0.000348] | [-0.000657, +0.000295] | 3 | 3 | -0.000304 | -0.000361 |
| State ridge | +0.000189 | [-0.001174, +0.001560] | [-0.000790, +0.001069] | 7 | 3 | -0.000125 | +0.000300 |
| State CART | +0.000841 | [-0.000916, +0.002616] | [-0.000582, +0.002226] | 6 | 4 | +0.000399 | +0.000706 |
| State Makoto | -0.000095 | [-0.001812, +0.001522] | [-0.001878, +0.001889] | 7 | 2 | -0.000178 | +0.000391 |
| Half · masked | -0.000147 | [-0.000602, +0.000306] | [-0.000467, +0.000263] | 4 | 2 | -0.000219 | -0.000247 |
| Half · ridge | -0.000524 | [-0.000951, -0.000131] | [-0.000966, -0.000100] | 3 | 2 | -0.000606 | -0.000664 |
| Half · CART | +0.000224 | [-0.000129, +0.000595] | [-0.000002, +0.000433] | 9 | 3 | +0.000242 | +0.000250 |
| Half · 28-day shift | -0.000123 | [-0.000772, +0.000540] | [-0.000588, +0.000349] | 5 | 3 | -0.000231 | -0.000279 |
| Half · on Soon | +0.006832 | [+0.003513, +0.010758] | [+0.004826, +0.009789] | 12 | 4 | +0.005533 | +0.005279 |
| Full · masked | -0.000019 | [-0.000519, +0.000479] | [-0.000549, +0.000594] | 5 | 3 | -0.000068 | -0.000068 |
| Full · ridge | -0.000425 | [-0.001005, +0.000099] | [-0.000947, +0.000053] | 4 | 2 | -0.000486 | -0.000528 |
| Full · CART | +0.001555 | [+0.000670, +0.002543] | [+0.000928, +0.002224] | 10 | 3 | +0.001653 | +0.001764 |
| Full · Makoto | +0.000978 | [+0.000413, +0.001554] | [+0.000445, +0.001510] | 11 | 3 | +0.001056 | +0.001141 |
| Full · 28-day shift | +0.000547 | [-0.000455, +0.001597] | [-0.000146, +0.001169] | 8 | 3 | +0.000432 | +0.000423 |
| Full · on Soon | +0.007894 | [+0.004422, +0.011880] | [+0.006047, +0.010511] | 12 | 4 | +0.006632 | +0.006469 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 15675.30 | -101058.462 | 196.088658 | 6.103% | 1420 |
| Earlier ridge | 15540.53 | -101046.458 | 196.008448 | 5.308% | 1422 |
| Earlier CART | 15532.99 | -101067.495 | 196.020541 | 5.703% | 1420 |
| Two-part ridge | 15424.01 | -100965.679 | 195.946317 | 5.790% | 1418 |
| Two-part CART | 15460.24 | -100965.499 | 195.951726 | 5.572% | 1412 |
| Two-part Makoto | 15470.66 | -100959.609 | 195.952365 | 5.548% | 1408 |
| State ridge | 15516.20 | -100994.417 | 195.991677 | 5.284% | 1413 |
| State CART | 15513.51 | -100996.997 | 196.003490 | 5.293% | 1405 |
| State Makoto | 15503.16 | -100988.481 | 195.978670 | 5.602% | 1405 |
| Half · masked | 15462.28 | -100959.551 | 195.954332 | 5.591% | 1408 |
| Half · ridge | 15460.28 | -100952.750 | 195.950729 | 5.615% | 1406 |
| Half · CART | 15458.98 | -100962.161 | 195.963978 | 5.611% | 1408 |
| **Half · Makoto** | 15454.94 | -100956.950 | 195.957845 | 5.620% | 1407 |
| Half · 28-day shift | 15462.13 | -100959.742 | 195.953054 | 5.600% | 1408 |
| Half · on Soon | 15658.92 | -101052.940 | 196.078412 | 6.150% | 1421 |
| Full · masked | 15454.31 | -100960.091 | 195.958103 | 5.652% | 1408 |
| Full · ridge | 15455.27 | -100951.821 | 195.955434 | 5.656% | 1407 |
| Full · CART | 15457.69 | -100976.732 | 195.990210 | 5.646% | 1407 |
| Full · Makoto | 15448.64 | -100964.923 | 195.975383 | 5.678% | 1407 |
| Full · 28-day shift | 15462.47 | -100969.095 | 195.958561 | 5.599% | 1406 |
| Full · on Soon | 15652.10 | -101059.149 | 196.082379 | 6.213% | 1419 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.130813 | [+0.034551, +0.232228] | +0.006206 | [+0.003244, +0.009334] |
| Earlier ridge | +0.050603 | [+0.014512, +0.088517] | +0.005472 | [+0.003795, +0.007214] |
| Earlier CART | +0.062696 | [+0.009871, +0.119035] | +0.006758 | [+0.004480, +0.008960] |
| Two-part ridge | -0.011528 | [-0.031131, +0.005722] | +0.000534 | [-0.000415, +0.001474] |
| Two-part CART | -0.006119 | [-0.026343, +0.012393] | +0.000523 | [-0.000361, +0.001407] |
| Two-part Makoto | -0.005480 | [-0.020992, +0.008537] | +0.000163 | [-0.000289, +0.000630] |
| State ridge | +0.033832 | [-0.018525, +0.086600] | +0.002291 | [+0.000630, +0.003752] |
| State CART | +0.045645 | [+0.002600, +0.088563] | +0.002448 | [+0.000623, +0.004166] |
| State Makoto | +0.020825 | [-0.041975, +0.079196] | +0.001928 | [+0.000064, +0.003754] |
| Half · masked | -0.003513 | [-0.015377, +0.007885] | +0.000159 | [-0.000278, +0.000605] |
| Half · ridge | -0.007116 | [-0.016625, +0.002632] | -0.000257 | [-0.000521, -0.000003] |
| Half · CART | +0.006133 | [-0.003698, +0.017435] | +0.000319 | [+0.000085, +0.000556] |
| Half · 28-day shift | -0.004791 | [-0.023509, +0.012057] | +0.000171 | [-0.000416, +0.000867] |
| Half · on Soon | +0.120567 | [+0.021655, +0.222424] | +0.005868 | [+0.002939, +0.009010] |
| Full · masked | +0.000258 | [-0.012977, +0.013353] | +0.000192 | [-0.000255, +0.000658] |
| Full · ridge | -0.002411 | [-0.016339, +0.012032] | -0.000314 | [-0.000775, +0.000131] |
| Full · CART | +0.032365 | [+0.009020, +0.057685] | +0.001209 | [+0.000445, +0.001936] |
| Full · Makoto | +0.017538 | [+0.005233, +0.032227] | +0.000487 | [+0.000002, +0.000960] |
| Full · 28-day shift | +0.000716 | [-0.022121, +0.022029] | +0.000742 | [-0.000130, +0.001713] |
| Full · on Soon | +0.124534 | [+0.020930, +0.229459] | +0.006248 | [+0.003191, +0.009430] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2014 | 1772 | +0.007679 | -0.001531 | +0.006588 | -0.001074 | +0.000372 | -0.049550 | +0.000756 |
| 2015 | 1542 | +0.001838 | -0.000349 | +0.001237 | -0.000196 | +0.000002 | -0.019862 | +0.000313 |
| 2016 | 1746 | +0.005705 | -0.000619 | +0.000758 | -0.001356 | -0.000204 | -0.018995 | +0.000170 |
| 2017 | 1514 | +0.004636 | -0.000397 | +0.000405 | -0.000655 | +0.000083 | -0.014338 | -0.000208 |
| 2018 | 1802 | +0.005236 | +0.000553 | +0.002747 | +0.000073 | +0.000996 | +0.024293 | +0.000208 |
| 2019 | 1606 | +0.008158 | -0.000274 | -0.000304 | -0.000259 | +0.000010 | +0.010188 | -0.000238 |
| 2020 | 1465 | +0.003897 | -0.000172 | +0.002884 | -0.001962 | +0.000532 | -0.015108 | +0.000588 |
| 2021 | 2192 | +0.002675 | -0.000984 | -0.007096 | -0.000910 | +0.000497 | +0.002513 | -0.000577 |
| 2022 | 1754 | +0.004571 | -0.000735 | -0.002756 | -0.000598 | +0.000198 | +0.003121 | -0.000735 |
| 2023 | 1742 | +0.005366 | +0.000393 | -0.002075 | +0.000015 | -0.000585 | +0.010369 | +0.000346 |
| 2024 | 1534 | +0.008505 | -0.000501 | -0.002129 | -0.000100 | +0.001093 | -0.005617 | +0.000293 |
| 2025 | 2092 | +0.018016 | +0.001831 | +0.000521 | +0.000481 | -0.000226 | +0.008362 | +0.001080 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 4266 | +0.005290 | +0.000139 | +0.001100 | -0.001700 | +0.000453 |
| -90° to 0° | 4081 | +0.003419 | -0.001914 | -0.002321 | -0.001126 | +0.000144 |
| 0° to 90° | 1861 | +0.010206 | +0.000488 | +0.002904 | +0.000225 | -0.000006 |
| 90° to 180° | 10553 | +0.007592 | +0.000188 | -0.000246 | +0.000051 | +0.000203 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 34,222,113 | 0.0000848 | 0.0000672 | 23 |
| 0.0001–0.001 | 30,907,269 | 0.0002945 | 0.0003786 | 117 |
| 0.001–0.01 | 8,508,849 | 0.0035000 | 0.0038078 | 324 |
| 0.01–0.1 | 4,854,850 | 0.0370330 | 0.0383328 | 1861 |
| 0.1–1 | 2,624,059 | 0.2938616 | 0.3126073 | 8203 |
| 1–5 | 234,455 | 1.7739912 | 1.8690154 | 4382 |
| 5–10 | 9,356 | 6.6171050 | 7.1077383 | 665 |
| 10–25 | 2,807 | 14.8426155 | 15.2475953 | 428 |
| 25–50 | 686 | 34.0458829 | 37.4635569 | 257 |
| 50–100 | 164 | 60.7438495 | 59.1463415 | 97 |

### Replay 7 days delayed

624 issues · 81,364,608 cell forecasts · 20,761 events · 16,357 occupied · 48 quarters

In the eligible set, 461 cell-issues were occupied. Two-part Makoto expected 466.27 and the selected correction expected 449.97.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -118920.501 | 20194.05 | -0.000000 | +0.000000 | +0.000 | +0.000 | +0.000 | 1668 |
| Earlier ridge | +0.003876 | -118840.035 | 20243.65 | +0.000505 | +0.003371 | +87.771 | +42.301 | -49.606 | 1658 |
| Earlier CART | +0.003589 | -118845.983 | 20260.50 | +0.000782 | +0.002807 | +78.526 | +62.444 | -66.452 | 1659 |
| Two-part ridge | +0.005982 | -118796.307 | 20110.47 | -0.000525 | +0.006507 | -43.474 | +84.086 | +83.582 | 1656 |
| Two-part CART | +0.006336 | -118788.965 | 20117.05 | -0.000536 | +0.006872 | -44.417 | +98.951 | +77.002 | 1649 |
| Two-part Makoto | +0.007343 | -118768.045 | 20106.22 | -0.000510 | +0.007853 | -47.234 | +111.860 | +87.830 | 1643 |
| State ridge | +0.007397 | -118766.925 | 19979.11 | -0.000455 | +0.007852 | -137.014 | +75.654 | +214.936 | 1650 |
| State CART | +0.006705 | -118781.294 | 19982.90 | -0.000511 | +0.007216 | -140.598 | +68.654 | +211.151 | 1637 |
| State Makoto | +0.007702 | -118760.604 | 20022.44 | -0.000575 | +0.008276 | -109.042 | +97.334 | +171.604 | 1636 |
| Half · masked | +0.007304 | -118768.864 | 20088.70 | -0.000559 | +0.007863 | -56.156 | +102.448 | +105.345 | 1643 |
| Half · ridge | +0.007562 | -118763.507 | 20086.74 | -0.000601 | +0.008163 | -53.535 | +103.221 | +107.308 | 1642 |
| Half · CART | +0.006936 | -118776.511 | 20078.15 | -0.000531 | +0.007467 | -66.270 | +94.358 | +115.902 | 1642 |
| **Half · Makoto** | +0.006991 | -118775.363 | 20075.04 | -0.000598 | +0.007589 | -66.717 | +92.842 | +119.013 | 1643 |
| Half · 28-day shift | +0.007202 | -118770.974 | 20092.20 | -0.000555 | +0.007758 | -57.105 | +104.787 | +101.845 | 1643 |
| Half · on Soon | -0.000407 | -118928.947 | 20163.99 | -0.000090 | -0.000317 | -19.483 | -19.018 | +30.055 | 1667 |
| Full · masked | +0.007206 | -118770.895 | 20072.40 | -0.000610 | +0.007816 | -65.078 | +93.037 | +121.648 | 1643 |
| Full · ridge | +0.007443 | -118765.985 | 20074.28 | -0.000681 | +0.008123 | -59.836 | +94.582 | +119.769 | 1643 |
| Full · CART | +0.005726 | -118801.620 | 20066.72 | -0.000575 | +0.006301 | -85.306 | +76.856 | +127.331 | 1644 |
| Full · Makoto | +0.005938 | -118797.228 | 20058.40 | -0.000678 | +0.006616 | -86.200 | +73.825 | +135.648 | 1643 |
| Full · 28-day shift | +0.006542 | -118784.687 | 20088.97 | -0.000588 | +0.007130 | -66.976 | +97.714 | +105.076 | 1643 |
| Full · on Soon | -0.001512 | -118951.892 | 20148.44 | -0.000169 | -0.001343 | -38.966 | -38.036 | +45.610 | 1668 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.006991 | [+0.003761, +0.011040] | [+0.004505, +0.010270] | 12 | 4 | +0.005569 | +0.005256 |
| Earlier ridge | +0.003115 | [+0.000661, +0.005696] | [-0.000800, +0.006983] | 9 | 4 | +0.002493 | +0.003299 |
| Earlier CART | +0.003402 | [+0.000710, +0.006155] | [-0.000878, +0.007615] | 9 | 4 | +0.003366 | +0.004246 |
| Two-part ridge | +0.001009 | [-0.000295, +0.002424] | [+0.000111, +0.001879] | 8 | 3 | +0.000634 | +0.000529 |
| Two-part CART | +0.000655 | [-0.000581, +0.001965] | [-0.000292, +0.001601] | 6 | 3 | +0.000371 | +0.000342 |
| Two-part Makoto | -0.000352 | [-0.000851, +0.000164] | [-0.000972, +0.000323] | 4 | 2 | -0.000444 | -0.000500 |
| State ridge | -0.000406 | [-0.001643, +0.000822] | [-0.001531, +0.000670] | 6 | 1 | -0.000637 | -0.000263 |
| State CART | +0.000286 | [-0.001355, +0.001931] | [-0.001305, +0.001738] | 7 | 2 | -0.000080 | +0.000171 |
| State Makoto | -0.000711 | [-0.002312, +0.000801] | [-0.002584, +0.001212] | 4 | 1 | -0.000700 | -0.000167 |
| Half · masked | -0.000313 | [-0.000718, +0.000120] | [-0.000755, +0.000114] | 5 | 2 | -0.000383 | -0.000414 |
| Half · ridge | -0.000571 | [-0.000976, -0.000192] | [-0.001068, -0.000111] | 2 | 2 | -0.000648 | -0.000703 |
| Half · CART | +0.000055 | [-0.000294, +0.000415] | [-0.000159, +0.000260] | 7 | 2 | +0.000068 | +0.000071 |
| Half · 28-day shift | -0.000211 | [-0.000781, +0.000383] | [-0.000849, +0.000461] | 6 | 2 | -0.000314 | -0.000359 |
| Half · on Soon | +0.007398 | [+0.004117, +0.011313] | [+0.005330, +0.010308] | 12 | 4 | +0.006024 | +0.005772 |
| Full · masked | -0.000215 | [-0.000655, +0.000268] | [-0.000735, +0.000336] | 4 | 2 | -0.000264 | -0.000272 |
| Full · ridge | -0.000452 | [-0.000975, +0.000028] | [-0.000998, -0.000009] | 4 | 2 | -0.000510 | -0.000551 |
| Full · CART | +0.001265 | [+0.000412, +0.002172] | [+0.000680, +0.001888] | 10 | 3 | +0.001348 | +0.001443 |
| Full · Makoto | +0.001053 | [+0.000503, +0.001605] | [+0.000360, +0.001764] | 9 | 3 | +0.001127 | +0.001208 |
| Full · 28-day shift | +0.000449 | [-0.000432, +0.001411] | [-0.000380, +0.001210] | 6 | 2 | +0.000339 | +0.000333 |
| Full · on Soon | +0.008503 | [+0.005123, +0.012386] | [+0.006751, +0.010891] | 12 | 4 | +0.007167 | +0.007002 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 15675.30 | -101058.462 | 196.088658 | 6.103% | 1420 |
| Earlier ridge | 15535.31 | -101012.315 | 195.973408 | 5.228% | 1419 |
| Earlier CART | 15519.86 | -101030.640 | 195.985757 | 5.392% | 1419 |
| Two-part ridge | 15370.92 | -100961.679 | 195.938731 | 6.188% | 1418 |
| Two-part CART | 15407.04 | -100961.434 | 195.944172 | 5.987% | 1412 |
| Two-part Makoto | 15417.45 | -100955.559 | 195.945183 | 5.926% | 1407 |
| State ridge | 15557.58 | -100974.668 | 195.972683 | 4.991% | 1412 |
| State CART | 15553.28 | -100977.391 | 195.985762 | 5.067% | 1407 |
| State Makoto | 15537.90 | -100969.171 | 195.956711 | 5.274% | 1405 |
| Half · masked | 15409.36 | -100955.383 | 195.945565 | 5.979% | 1407 |
| Half · ridge | 15407.96 | -100951.204 | 195.942572 | 5.999% | 1406 |
| Half · CART | 15403.43 | -100960.117 | 195.957353 | 6.020% | 1406 |
| **Half · Makoto** | 15401.16 | -100957.758 | 195.952072 | 6.031% | 1407 |
| Half · 28-day shift | 15407.69 | -100955.479 | 195.944074 | 5.979% | 1407 |
| Half · on Soon | 15658.36 | -101058.105 | 196.081768 | 6.144% | 1419 |
| Full · masked | 15401.67 | -100955.785 | 195.947718 | 6.018% | 1407 |
| Full · ridge | 15402.88 | -100951.743 | 195.945305 | 6.020% | 1407 |
| Full · CART | 15398.41 | -100975.303 | 195.983027 | 6.046% | 1408 |
| Full · Makoto | 15393.37 | -100969.669 | 195.970362 | 6.089% | 1407 |
| Full · 28-day shift | 15405.78 | -100963.575 | 195.947260 | 5.991% | 1407 |
| Full · on Soon | 15650.13 | -101068.454 | 196.088517 | 6.201% | 1420 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.136586 | [+0.046146, +0.227994] | +0.006157 | [+0.003136, +0.009284] |
| Earlier ridge | +0.021336 | [-0.015936, +0.060193] | +0.003335 | [+0.001651, +0.005058] |
| Earlier CART | +0.033685 | [-0.012617, +0.083486] | +0.004456 | [+0.002395, +0.006455] |
| Two-part ridge | -0.013341 | [-0.032408, +0.003890] | +0.000240 | [-0.000651, +0.001124] |
| Two-part CART | -0.007900 | [-0.028388, +0.011750] | +0.000225 | [-0.000613, +0.001076] |
| Two-part Makoto | -0.006889 | [-0.022483, +0.007015] | -0.000134 | [-0.000504, +0.000237] |
| State ridge | +0.020611 | [-0.021210, +0.064949] | +0.001034 | [-0.000714, +0.002576] |
| State CART | +0.033690 | [-0.004557, +0.072518] | +0.001200 | [-0.000729, +0.003014] |
| State Makoto | +0.004639 | [-0.040114, +0.048950] | +0.000698 | [-0.001241, +0.002496] |
| Half · masked | -0.006507 | [-0.018268, +0.004745] | -0.000145 | [-0.000506, +0.000199] |
| Half · ridge | -0.009500 | [-0.018008, -0.000959] | -0.000401 | [-0.000648, -0.000170] |
| Half · CART | +0.005282 | [-0.004242, +0.015757] | +0.000144 | [-0.000110, +0.000381] |
| Half · 28-day shift | -0.007997 | [-0.026409, +0.008760] | -0.000139 | [-0.000631, +0.000391] |
| Half · on Soon | +0.129696 | [+0.037373, +0.222527] | +0.006135 | [+0.003186, +0.009227] |
| Full · masked | -0.004354 | [-0.017499, +0.008251] | -0.000121 | [-0.000493, +0.000239] |
| Full · ridge | -0.006767 | [-0.017104, +0.004410] | -0.000368 | [-0.000807, +0.000031] |
| Full · CART | +0.030955 | [+0.007963, +0.056064] | +0.001073 | [+0.000418, +0.001721] |
| Full · Makoto | +0.018291 | [+0.005184, +0.033472] | +0.000728 | [+0.000339, +0.001120] |
| Full · 28-day shift | -0.004812 | [-0.026860, +0.015619] | +0.000356 | [-0.000370, +0.001138] |
| Full · on Soon | +0.136445 | [+0.038691, +0.231863] | +0.006767 | [+0.003740, +0.009899] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2014 | 1772 | +0.006975 | -0.002040 | +0.006442 | -0.001372 | +0.000060 | -0.051142 | +0.000334 |
| 2015 | 1542 | +0.002697 | -0.000780 | -0.000503 | -0.000594 | -0.000192 | -0.030523 | -0.000135 |
| 2016 | 1746 | +0.005499 | -0.001194 | -0.000006 | -0.001229 | -0.000132 | -0.018880 | -0.000601 |
| 2017 | 1514 | +0.003222 | -0.000767 | +0.000829 | -0.000816 | -0.000476 | -0.018192 | -0.000503 |
| 2018 | 1802 | +0.006622 | +0.000762 | +0.001671 | +0.000248 | +0.000581 | +0.026788 | +0.000316 |
| 2019 | 1606 | +0.009210 | -0.000075 | -0.000422 | -0.000056 | +0.000036 | +0.016027 | -0.000053 |
| 2020 | 1465 | +0.003220 | -0.001532 | +0.000669 | -0.002852 | +0.000238 | -0.037639 | -0.000560 |
| 2021 | 2192 | +0.003448 | -0.000382 | -0.005844 | -0.000528 | +0.000172 | +0.004678 | -0.000521 |
| 2022 | 1754 | +0.006928 | -0.000681 | -0.004838 | -0.000266 | +0.000216 | +0.002433 | -0.000754 |
| 2023 | 1742 | +0.006209 | +0.000384 | -0.003193 | -0.000049 | -0.000737 | +0.007262 | +0.000320 |
| 2024 | 1534 | +0.009807 | +0.000678 | -0.000807 | -0.000116 | +0.001416 | +0.004997 | +0.000545 |
| 2025 | 2092 | +0.017747 | +0.000985 | -0.000888 | +0.000277 | -0.000384 | +0.012785 | +0.000057 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 4266 | +0.005897 | -0.000292 | -0.000371 | -0.001705 | -0.000337 |
| -90° to 0° | 4081 | +0.003377 | -0.002074 | -0.002490 | -0.001449 | +0.000091 |
| 0° to 90° | 1861 | +0.010086 | +0.000361 | +0.003163 | +0.000242 | -0.000036 |
| 90° to 180° | 10553 | +0.008285 | +0.000163 | -0.000843 | +0.000084 | +0.000216 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 34,588,551 | 0.0000843 | 0.0000665 | 23 |
| 0.0001–0.001 | 30,581,028 | 0.0002955 | 0.0003859 | 118 |
| 0.001–0.01 | 8,489,435 | 0.0035003 | 0.0038401 | 326 |
| 0.01–0.1 | 4,847,477 | 0.0370430 | 0.0386180 | 1872 |
| 0.1–1 | 2,611,652 | 0.2935311 | 0.3140924 | 8203 |
| 1–5 | 233,475 | 1.7742939 | 1.8717207 | 4370 |
| 5–10 | 9,307 | 6.6192844 | 7.0806920 | 659 |
| 10–25 | 2,821 | 14.8273913 | 15.0301312 | 424 |
| 25–50 | 670 | 33.9993563 | 37.7611940 | 253 |
| 50–100 | 192 | 61.5437797 | 56.7708333 | 109 |

### Replay 30 days revised

144 issues · 18,776,448 cell forecasts · 20,550 events · 15,195 occupied · 48 quarters

In the eligible set, 409 cell-issues were occupied. Two-part Makoto expected 410.08 and the selected correction expected 404.16.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -92314.189 | 19951.33 | -0.000000 | +0.000000 | +0.000 | +0.000 | +0.000 | 1738 |
| Earlier ridge | +0.000461 | -92304.716 | 20250.72 | +0.000831 | -0.000370 | +239.080 | +69.777 | -299.384 | 1736 |
| Earlier CART | +0.000666 | -92300.498 | 20223.36 | +0.001196 | -0.000530 | +193.678 | +92.038 | -272.025 | 1727 |
| Two-part ridge | +0.005596 | -92199.199 | 19831.57 | -0.000031 | +0.005627 | -97.567 | +92.798 | +119.759 | 1716 |
| Two-part CART | +0.006193 | -92186.921 | 19809.60 | -0.000014 | +0.006207 | -114.157 | +99.692 | +141.733 | 1720 |
| Two-part Makoto | +0.007707 | -92155.813 | 19791.24 | +0.000053 | +0.007654 | -123.422 | +121.701 | +160.096 | 1727 |
| State ridge | +0.006716 | -92176.174 | 19801.00 | +0.000061 | +0.006655 | -110.778 | +98.456 | +150.336 | 1726 |
| State CART | +0.006033 | -92190.205 | 19812.06 | +0.000077 | +0.005956 | -107.733 | +92.447 | +139.270 | 1732 |
| State Makoto | +0.007052 | -92169.263 | 19839.99 | +0.000062 | +0.006990 | -88.737 | +122.326 | +111.337 | 1740 |
| Half · masked | +0.007446 | -92161.172 | 19777.52 | +0.000040 | +0.007406 | -132.500 | +111.704 | +173.812 | 1734 |
| Half · ridge | +0.007672 | -92156.519 | 19776.48 | +0.000046 | +0.007627 | -130.953 | +113.769 | +174.854 | 1728 |
| Half · CART | +0.007287 | -92164.434 | 19780.66 | -0.000002 | +0.007289 | -131.356 | +110.434 | +170.675 | 1734 |
| **Half · Makoto** | +0.007548 | -92159.085 | 19779.43 | +0.000045 | +0.007502 | -131.045 | +114.245 | +171.904 | 1734 |
| Half · 28-day shift | +0.007341 | -92163.339 | 19784.67 | +0.000026 | +0.007314 | -130.003 | +114.192 | +166.661 | 1732 |
| Half · on Soon | -0.000196 | -92318.221 | 19940.28 | +0.000005 | -0.000202 | -7.622 | -7.457 | +11.047 | 1734 |
| Full · masked | +0.007150 | -92167.261 | 19764.53 | +0.000026 | +0.007124 | -141.578 | +101.707 | +186.799 | 1733 |
| Full · ridge | +0.007455 | -92160.991 | 19765.49 | +0.000045 | +0.007410 | -138.484 | +105.837 | +185.846 | 1727 |
| Full · CART | +0.006326 | -92184.194 | 19781.22 | -0.000057 | +0.006382 | -139.289 | +99.168 | +170.115 | 1735 |
| Full · Makoto | +0.006873 | -92172.948 | 19778.21 | +0.000046 | +0.006828 | -138.667 | +106.788 | +173.120 | 1734 |
| Full · 28-day shift | +0.006529 | -92180.013 | 19787.25 | +0.000018 | +0.006512 | -136.584 | +106.682 | +164.078 | 1734 |
| Full · on Soon | -0.000907 | -92332.823 | 19939.81 | +0.000014 | -0.000921 | -15.245 | -14.913 | +11.524 | 1737 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.007548 | [+0.003746, +0.012585] | [+0.004178, +0.011991] | 12 | 4 | +0.005640 | +0.004637 |
| Earlier ridge | +0.007087 | [+0.003093, +0.012339] | [+0.002855, +0.012200] | 12 | 3 | +0.005035 | +0.005364 |
| Earlier CART | +0.006881 | [+0.002622, +0.011948] | [+0.001955, +0.012238] | 10 | 3 | +0.005076 | +0.005592 |
| Two-part ridge | +0.001952 | [+0.000641, +0.003419] | [+0.000991, +0.003195] | 9 | 3 | +0.001602 | +0.001328 |
| Two-part CART | +0.001355 | [+0.000122, +0.002705] | [+0.000651, +0.001992] | 8 | 3 | +0.001104 | +0.000844 |
| Two-part Makoto | -0.000159 | [-0.000615, +0.000303] | [-0.000509, +0.000153] | 7 | 1 | -0.000162 | -0.000191 |
| State ridge | +0.000832 | [-0.001052, +0.003092] | [-0.000503, +0.002312] | 7 | 3 | +0.000033 | +0.000323 |
| State CART | +0.001514 | [-0.000978, +0.004263] | [-0.000335, +0.003183] | 7 | 4 | +0.000580 | +0.000943 |
| State Makoto | +0.000495 | [-0.001654, +0.002836] | [-0.001537, +0.002278] | 7 | 3 | -0.000111 | +0.000270 |
| Half · masked | +0.000102 | [-0.000328, +0.000562] | [-0.000265, +0.000540] | 8 | 2 | +0.000103 | +0.000108 |
| Half · ridge | -0.000125 | [-0.000498, +0.000253] | [-0.000363, +0.000091] | 6 | 1 | -0.000127 | -0.000132 |
| Half · CART | +0.000260 | [-0.000153, +0.000743] | [-0.000200, +0.001002] | 4 | 2 | +0.000265 | +0.000287 |
| Half · 28-day shift | +0.000207 | [-0.000288, +0.000760] | [-0.000408, +0.000704] | 8 | 3 | +0.000211 | +0.000203 |
| Half · on Soon | +0.007744 | [+0.003881, +0.012824] | [+0.004133, +0.012397] | 12 | 4 | +0.005839 | +0.004875 |
| Full · masked | +0.000398 | [-0.000204, +0.001183] | [-0.000327, +0.001548] | 7 | 2 | +0.000405 | +0.000439 |
| Full · ridge | +0.000093 | [-0.000447, +0.000643] | [-0.000374, +0.000690] | 6 | 1 | +0.000094 | +0.000120 |
| Full · CART | +0.001222 | [+0.000269, +0.002359] | [+0.000087, +0.003008] | 8 | 3 | +0.001243 | +0.001339 |
| Full · Makoto | +0.000675 | [+0.000199, +0.001149] | [+0.000371, +0.001047] | 10 | 3 | +0.000686 | +0.000725 |
| Full · 28-day shift | +0.001018 | [+0.000170, +0.002020] | [+0.000048, +0.001931] | 9 | 3 | +0.001036 | +0.001073 |
| Full · on Soon | +0.008454 | [+0.004570, +0.013683] | [+0.004625, +0.013310] | 12 | 4 | +0.006562 | +0.005645 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 14503.41 | -75115.108 | 767.785452 | 5.422% | 1426 |
| Earlier ridge | 14542.45 | -75126.708 | 768.113928 | 4.546% | 1424 |
| Earlier CART | 14470.80 | -75152.894 | 768.312210 | 5.133% | 1421 |
| Two-part ridge | 14402.81 | -75036.788 | 767.407715 | 5.538% | 1418 |
| Two-part CART | 14432.64 | -75035.916 | 767.369629 | 5.436% | 1415 |
| Two-part Makoto | 14442.26 | -75030.868 | 767.442821 | 5.192% | 1417 |
| State ridge | 14278.34 | -75140.045 | 768.654676 | 6.116% | 1413 |
| State CART | 14323.93 | -75129.288 | 768.339950 | 5.899% | 1423 |
| State Makoto | 14348.65 | -75119.773 | 768.048919 | 5.750% | 1429 |
| Half · masked | 14434.64 | -75031.625 | 767.452042 | 5.238% | 1419 |
| Half · ridge | 14433.15 | -75028.783 | 767.450263 | 5.270% | 1418 |
| Half · CART | 14435.84 | -75032.419 | 767.499165 | 5.259% | 1419 |
| **Half · Makoto** | 14436.34 | -75032.121 | 767.479004 | 5.234% | 1419 |
| Half · 28-day shift | 14438.37 | -75033.553 | 767.462085 | 5.193% | 1417 |
| Half · on Soon | 14497.30 | -75116.081 | 767.817591 | 5.465% | 1424 |
| Full · masked | 14427.34 | -75032.800 | 767.465314 | 5.275% | 1418 |
| Full · ridge | 14426.29 | -75029.246 | 767.470704 | 5.309% | 1417 |
| Full · CART | 14435.57 | -75041.416 | 767.610151 | 5.279% | 1420 |
| Full · Makoto | 14436.50 | -75040.530 | 767.567016 | 5.220% | 1419 |
| Full · 28-day shift | 14440.40 | -75042.797 | 767.521545 | 5.221% | 1419 |
| Full · on Soon | 14497.42 | -75124.368 | 767.902384 | 5.451% | 1425 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.306448 | [+0.146075, +0.476177] | +0.005461 | [+0.003745, +0.007174] |
| Earlier ridge | +0.634924 | [+0.301428, +0.963944] | +0.006225 | [+0.004335, +0.008033] |
| Earlier CART | +0.833205 | [+0.492328, +1.208634] | +0.007948 | [+0.005638, +0.010229] |
| Two-part ridge | -0.071289 | [-0.188944, +0.045386] | +0.000307 | [-0.000668, +0.001273] |
| Two-part CART | -0.109375 | [-0.224441, -0.008419] | +0.000250 | [-0.000669, +0.001120] |
| Two-part Makoto | -0.036183 | [-0.094348, +0.018097] | -0.000082 | [-0.000520, +0.000376] |
| State ridge | +1.175672 | [+0.729257, +1.767903] | +0.007103 | [+0.005094, +0.009477] |
| State CART | +0.860946 | [+0.529724, +1.264796] | +0.006395 | [+0.004197, +0.008674] |
| State Makoto | +0.569915 | [+0.260316, +0.906577] | +0.005768 | [+0.003275, +0.008282] |
| Half · masked | -0.026962 | [-0.076340, +0.019913] | -0.000033 | [-0.000443, +0.000396] |
| Half · ridge | -0.028742 | [-0.076776, +0.016901] | -0.000220 | [-0.000497, +0.000065] |
| Half · CART | +0.020161 | [-0.009110, +0.052982] | +0.000020 | [-0.000211, +0.000243] |
| Half · 28-day shift | -0.016919 | [-0.079386, +0.038593] | +0.000094 | [-0.000350, +0.000548] |
| Half · on Soon | +0.338587 | [+0.198953, +0.481080] | +0.005526 | [+0.003933, +0.007080] |
| Full · masked | -0.013690 | [-0.065168, +0.033174] | +0.000045 | [-0.000366, +0.000481] |
| Full · ridge | -0.008300 | [-0.066334, +0.050337] | -0.000189 | [-0.000566, +0.000203] |
| Full · CART | +0.131147 | [+0.039088, +0.231988] | +0.000612 | [+0.000040, +0.001172] |
| Full · Makoto | +0.088012 | [+0.029493, +0.149879] | +0.000553 | [+0.000094, +0.000992] |
| Full · 28-day shift | +0.042541 | [-0.042204, +0.122640] | +0.000703 | [-0.000028, +0.001419] |
| Full · on Soon | +0.423380 | [+0.279913, +0.564766] | +0.006071 | [+0.004498, +0.007572] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2014 | 1840 | +0.008793 | -0.002199 | +0.003309 | -0.000619 | +0.002195 | -0.093033 | -0.001002 |
| 2015 | 1450 | +0.004588 | +0.000827 | +0.004009 | +0.001309 | +0.001981 | -0.080676 | +0.000261 |
| 2016 | 1829 | +0.001124 | +0.000149 | +0.001745 | -0.000297 | -0.000168 | +0.011158 | +0.000234 |
| 2017 | 1405 | +0.002857 | +0.000606 | +0.002043 | +0.000133 | -0.000429 | +0.136206 | +0.000884 |
| 2018 | 1895 | +0.001873 | +0.000080 | +0.003389 | +0.000024 | +0.000858 | -0.006638 | -0.000084 |
| 2019 | 1470 | +0.008253 | +0.000457 | -0.000902 | +0.000152 | -0.000544 | +0.006856 | +0.000131 |
| 2020 | 1573 | +0.003400 | +0.000555 | +0.002763 | +0.000899 | -0.000270 | -0.122365 | +0.000496 |
| 2021 | 2051 | +0.010436 | -0.000310 | -0.004484 | -0.000625 | -0.000212 | -0.014057 | -0.000363 |
| 2022 | 1841 | +0.007354 | -0.001254 | -0.004182 | -0.000994 | -0.000155 | -0.213273 | -0.001761 |
| 2023 | 1609 | +0.003900 | +0.000744 | -0.003030 | +0.000445 | +0.000260 | +0.032481 | +0.000837 |
| 2024 | 1630 | +0.004211 | -0.000597 | -0.001019 | -0.001008 | -0.000279 | -0.080280 | -0.000421 |
| 2025 | 1957 | +0.029173 | -0.000269 | +0.003170 | -0.000315 | -0.000152 | +0.041665 | +0.000339 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 4228 | +0.007845 | -0.000045 | +0.001374 | -0.000311 | +0.000714 |
| -90° to 0° | 4043 | +0.002364 | -0.000931 | -0.002820 | -0.000179 | +0.001041 |
| 0° to 90° | 1839 | +0.009000 | +0.000556 | +0.003800 | +0.000151 | -0.000362 |
| 90° to 180° | 10440 | +0.009179 | -0.000032 | +0.000841 | -0.000077 | -0.000116 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 0 | — | — | 0 |
| 0.0001–0.001 | 11,668,077 | 0.0004768 | 0.0004028 | 47 |
| 0.001–0.01 | 4,176,380 | 0.0029687 | 0.0037592 | 157 |
| 0.01–0.1 | 1,588,120 | 0.0350187 | 0.0345062 | 548 |
| 0.1–1 | 1,002,084 | 0.3639474 | 0.3846983 | 3855 |
| 1–5 | 298,629 | 2.0283844 | 2.1481504 | 6415 |
| 5–10 | 32,582 | 6.8318715 | 7.2156405 | 2351 |
| 10–25 | 9,401 | 14.0463675 | 14.5197319 | 1365 |
| 25–50 | 988 | 32.2003914 | 33.0971660 | 327 |
| 50–100 | 187 | 70.3647239 | 69.5187166 | 130 |

### Replay 30 days delayed

144 issues · 18,776,448 cell forecasts · 20,550 events · 15,195 occupied · 48 quarters

In the eligible set, 388 cell-issues were occupied. Two-part Makoto expected 391.92 and the selected correction expected 385.97.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -92314.189 | 19951.33 | -0.000000 | +0.000000 | +0.000 | +0.000 | +0.000 | 1738 |
| Earlier ridge | -0.001165 | -92338.121 | 20297.36 | +0.000831 | -0.001995 | +278.097 | +44.000 | -346.029 | 1734 |
| Earlier CART | -0.002551 | -92366.609 | 20332.33 | +0.001115 | -0.003665 | +280.205 | +48.377 | -381.003 | 1732 |
| Two-part ridge | +0.005314 | -92204.995 | 19840.09 | -0.000018 | +0.005331 | -87.984 | +85.936 | +111.242 | 1716 |
| Two-part CART | +0.005908 | -92192.783 | 19818.17 | -0.000001 | +0.005908 | -104.576 | +92.815 | +133.166 | 1721 |
| Two-part Makoto | +0.007423 | -92161.645 | 19799.76 | +0.000066 | +0.007357 | -113.841 | +114.814 | +151.571 | 1735 |
| State ridge | +0.005980 | -92191.304 | 19823.04 | +0.000089 | +0.005891 | -89.422 | +84.013 | +128.294 | 1724 |
| State CART | +0.005275 | -92205.792 | 19834.56 | +0.000104 | +0.005171 | -86.377 | +78.004 | +116.771 | 1732 |
| State Makoto | +0.006322 | -92184.277 | 19861.92 | +0.000090 | +0.006231 | -67.382 | +107.883 | +89.411 | 1741 |
| Half · masked | +0.007166 | -92166.926 | 19786.63 | +0.000053 | +0.007113 | -122.399 | +104.957 | +164.705 | 1735 |
| Half · ridge | +0.007403 | -92162.062 | 19787.03 | +0.000062 | +0.007341 | -119.654 | +107.475 | +164.306 | 1729 |
| Half · CART | +0.007084 | -92168.603 | 19787.78 | +0.000011 | +0.007073 | -121.880 | +103.917 | +163.548 | 1735 |
| **Half · Makoto** | +0.007302 | -92164.130 | 19788.38 | +0.000052 | +0.007250 | -120.637 | +107.745 | +162.951 | 1735 |
| Half · 28-day shift | +0.007121 | -92167.845 | 19792.60 | +0.000027 | +0.007095 | -120.952 | +108.565 | +158.731 | 1732 |
| Half · on Soon | -0.000150 | -92317.275 | 19940.55 | +0.000000 | -0.000150 | -6.797 | -7.068 | +10.779 | 1734 |
| Full · masked | +0.006875 | -92172.903 | 19774.19 | +0.000039 | +0.006836 | -130.958 | +95.100 | +177.143 | 1734 |
| Full · ridge | +0.007219 | -92165.848 | 19777.66 | +0.000063 | +0.007155 | -125.468 | +100.136 | +173.673 | 1728 |
| Full · CART | +0.006245 | -92185.863 | 19786.11 | -0.000048 | +0.006293 | -129.919 | +93.021 | +165.224 | 1735 |
| Full · Makoto | +0.006684 | -92176.832 | 19787.22 | +0.000045 | +0.006639 | -127.434 | +100.677 | +164.114 | 1735 |
| Full · 28-day shift | +0.006404 | -92182.581 | 19793.98 | +0.000002 | +0.006402 | -128.063 | +102.316 | +157.354 | 1736 |
| Full · on Soon | -0.000797 | -92330.563 | 19939.98 | +0.000003 | -0.000799 | -13.593 | -14.137 | +11.356 | 1734 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.007302 | [+0.003639, +0.012149] | [+0.004077, +0.011809] | 12 | 4 | +0.005509 | +0.004489 |
| Earlier ridge | +0.008467 | [+0.003989, +0.014397] | [+0.003701, +0.013921] | 12 | 4 | +0.005987 | +0.006361 |
| Earlier CART | +0.009853 | [+0.005135, +0.015822] | [+0.004323, +0.015773] | 11 | 4 | +0.007497 | +0.007738 |
| Two-part ridge | +0.001989 | [+0.000656, +0.003428] | [+0.001064, +0.003193] | 9 | 3 | +0.001638 | +0.001367 |
| Two-part CART | +0.001394 | [+0.000178, +0.002735] | [+0.000726, +0.002029] | 7 | 3 | +0.001143 | +0.000883 |
| Two-part Makoto | -0.000121 | [-0.000578, +0.000328] | [-0.000430, +0.000162] | 7 | 2 | -0.000123 | -0.000151 |
| State ridge | +0.001322 | [-0.000847, +0.003876] | [+0.000094, +0.002798] | 7 | 4 | +0.000367 | +0.000674 |
| State CART | +0.002027 | [-0.000603, +0.005030] | [+0.000035, +0.003902] | 7 | 4 | +0.000934 | +0.001311 |
| State Makoto | +0.000980 | [-0.001355, +0.003507] | [-0.001175, +0.002969] | 7 | 3 | +0.000223 | +0.000625 |
| Half · masked | +0.000136 | [-0.000294, +0.000590] | [-0.000214, +0.000599] | 8 | 3 | +0.000138 | +0.000141 |
| Half · ridge | -0.000101 | [-0.000470, +0.000271] | [-0.000355, +0.000119] | 6 | 1 | -0.000102 | -0.000111 |
| Half · CART | +0.000218 | [-0.000190, +0.000704] | [-0.000241, +0.000976] | 5 | 2 | +0.000221 | +0.000235 |
| Half · 28-day shift | +0.000181 | [-0.000285, +0.000686] | [-0.000367, +0.000612] | 8 | 3 | +0.000184 | +0.000173 |
| Half · on Soon | +0.007452 | [+0.003634, +0.012302] | [+0.004099, +0.012119] | 12 | 4 | +0.005661 | +0.004681 |
| Full · masked | +0.000427 | [-0.000170, +0.001216] | [-0.000279, +0.001598] | 8 | 3 | +0.000434 | +0.000464 |
| Full · ridge | +0.000084 | [-0.000470, +0.000639] | [-0.000415, +0.000729] | 5 | 2 | +0.000085 | +0.000102 |
| Full · CART | +0.001058 | [+0.000129, +0.002166] | [+0.000020, +0.002836] | 7 | 3 | +0.001076 | +0.001152 |
| Full · Makoto | +0.000618 | [+0.000155, +0.001088] | [+0.000337, +0.000943] | 10 | 3 | +0.000629 | +0.000669 |
| Full · 28-day shift | +0.000898 | [+0.000120, +0.001724] | [+0.000082, +0.001606] | 10 | 3 | +0.000913 | +0.000943 |
| Full · on Soon | +0.008099 | [+0.004253, +0.013069] | [+0.004497, +0.012817] | 12 | 4 | +0.006319 | +0.005389 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 14503.41 | -75115.108 | 767.785452 | 5.422% | 1426 |
| Earlier ridge | 14535.45 | -75135.424 | 768.218887 | 4.540% | 1422 |
| Earlier CART | 14472.62 | -75163.322 | 768.406646 | 5.091% | 1424 |
| Two-part ridge | 14414.46 | -75037.705 | 767.422739 | 5.450% | 1418 |
| Two-part CART | 14444.32 | -75036.889 | 767.385883 | 5.336% | 1416 |
| Two-part Makoto | 14453.95 | -75031.828 | 767.458418 | 5.096% | 1420 |
| State ridge | 14310.82 | -75141.516 | 768.703862 | 5.902% | 1411 |
| State CART | 14354.48 | -75131.335 | 768.389239 | 5.698% | 1423 |
| State Makoto | 14387.84 | -75122.224 | 768.119342 | 5.492% | 1430 |
| Half · masked | 14446.62 | -75032.392 | 767.466303 | 5.144% | 1420 |
| Half · ridge | 14446.18 | -75029.446 | 767.468200 | 5.165% | 1419 |
| Half · CART | 14446.45 | -75032.450 | 767.516583 | 5.171% | 1420 |
| **Half · Makoto** | 14448.00 | -75032.283 | 767.491917 | 5.136% | 1420 |
| Half · 28-day shift | 14449.47 | -75034.518 | 767.481046 | 5.102% | 1417 |
| Half · on Soon | 14497.28 | -75115.266 | 767.814217 | 5.465% | 1424 |
| Full · masked | 14439.60 | -75033.358 | 767.478121 | 5.190% | 1419 |
| Full · ridge | 14440.40 | -75029.321 | 767.490041 | 5.197% | 1418 |
| Full · CART | 14444.57 | -75039.924 | 767.624127 | 5.201% | 1420 |
| Full · Makoto | 14447.93 | -75039.691 | 767.579084 | 5.126% | 1420 |
| Full · 28-day shift | 14450.51 | -75043.329 | 767.541464 | 5.131% | 1421 |
| Full · on Soon | 14497.18 | -75122.536 | 767.897969 | 5.453% | 1424 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.293535 | [+0.138390, +0.457950] | +0.005451 | [+0.003752, +0.007173] |
| Earlier ridge | +0.726970 | [+0.375020, +1.094651] | +0.006788 | [+0.004933, +0.008642] |
| Earlier CART | +0.914729 | [+0.515414, +1.332588] | +0.008624 | [+0.006349, +0.010974] |
| Two-part ridge | -0.069178 | [-0.184252, +0.044539] | +0.000357 | [-0.000584, +0.001317] |
| Two-part CART | -0.106035 | [-0.216090, -0.008872] | +0.000303 | [-0.000615, +0.001170] |
| Two-part Makoto | -0.033499 | [-0.088889, +0.017755] | -0.000030 | [-0.000463, +0.000400] |
| State ridge | +1.211945 | [+0.754377, +1.825738] | +0.007189 | [+0.005177, +0.009601] |
| State CART | +0.897322 | [+0.554286, +1.310801] | +0.006519 | [+0.004347, +0.008775] |
| State Makoto | +0.627425 | [+0.306932, +0.987269] | +0.005919 | [+0.003296, +0.008546] |
| Half · masked | -0.025615 | [-0.073110, +0.019515] | +0.000007 | [-0.000377, +0.000416] |
| Half · ridge | -0.023717 | [-0.066821, +0.019029] | -0.000187 | [-0.000453, +0.000093] |
| Half · CART | +0.024665 | [-0.007733, +0.059035] | +0.000011 | [-0.000225, +0.000255] |
| Half · 28-day shift | -0.010871 | [-0.070006, +0.042657] | +0.000147 | [-0.000279, +0.000591] |
| Half · on Soon | +0.322300 | [+0.184940, +0.460519] | +0.005461 | [+0.003897, +0.007060] |
| Full · masked | -0.013797 | [-0.063189, +0.030989] | +0.000071 | [-0.000319, +0.000478] |
| Full · ridge | -0.001877 | [-0.052297, +0.053937] | -0.000195 | [-0.000569, +0.000180] |
| Full · CART | +0.132210 | [+0.038944, +0.232831] | +0.000503 | [-0.000099, +0.001097] |
| Full · Makoto | +0.087167 | [+0.032411, +0.143736] | +0.000488 | [+0.000043, +0.000925] |
| Full · 28-day shift | +0.049547 | [-0.034100, +0.125430] | +0.000727 | [+0.000044, +0.001414] |
| Full · on Soon | +0.406052 | [+0.263787, +0.540906] | +0.005940 | [+0.004381, +0.007459] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2014 | 1840 | +0.006395 | -0.002304 | +0.006039 | -0.000768 | +0.002094 | -0.116457 | -0.001066 |
| 2015 | 1450 | +0.005052 | +0.001145 | +0.004329 | +0.001658 | +0.002137 | -0.019436 | +0.000713 |
| 2016 | 1829 | +0.002149 | +0.000232 | +0.000791 | -0.000139 | -0.000147 | +0.016838 | +0.000303 |
| 2017 | 1405 | +0.002311 | +0.000388 | +0.002294 | +0.000057 | -0.000507 | +0.120603 | +0.000702 |
| 2018 | 1895 | +0.001613 | +0.000230 | +0.004126 | +0.000117 | +0.000786 | +0.009912 | +0.000067 |
| 2019 | 1470 | +0.008450 | +0.000412 | -0.001146 | +0.000065 | -0.000661 | +0.001471 | +0.000087 |
| 2020 | 1573 | +0.002598 | +0.000028 | +0.002681 | +0.000331 | -0.000562 | -0.132381 | +0.000168 |
| 2021 | 2051 | +0.010373 | -0.000031 | -0.003671 | -0.000314 | +0.000051 | -0.005472 | -0.000080 |
| 2022 | 1841 | +0.007399 | -0.000964 | -0.003551 | -0.000822 | +0.000036 | -0.196981 | -0.001383 |
| 2023 | 1609 | +0.003758 | +0.000660 | -0.002986 | +0.000470 | -0.000173 | +0.016577 | +0.000649 |
| 2024 | 1630 | +0.004893 | -0.000608 | -0.001817 | -0.000938 | -0.000601 | -0.083692 | -0.000411 |
| 2025 | 1957 | +0.028261 | -0.000099 | +0.004891 | -0.000406 | -0.000023 | +0.041897 | +0.000397 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 4228 | +0.007655 | +0.000288 | +0.002419 | -0.000040 | +0.000478 |
| -90° to 0° | 4043 | +0.001654 | -0.001014 | -0.002071 | -0.000277 | +0.001108 |
| 0° to 90° | 1839 | +0.008778 | +0.000541 | +0.004185 | +0.000142 | -0.000363 |
| 90° to 180° | 10440 | +0.009086 | -0.000057 | +0.001015 | -0.000100 | -0.000130 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 0 | — | — | 0 |
| 0.0001–0.001 | 11,668,105 | 0.0004768 | 0.0004028 | 47 |
| 0.001–0.01 | 4,176,446 | 0.0029687 | 0.0037592 | 157 |
| 0.01–0.1 | 1,588,052 | 0.0350177 | 0.0345077 | 548 |
| 0.1–1 | 1,001,933 | 0.3639878 | 0.3846565 | 3854 |
| 1–5 | 298,595 | 2.0282950 | 2.1453809 | 6406 |
| 5–10 | 32,697 | 6.8328641 | 7.2055540 | 2356 |
| 10–25 | 9,439 | 14.0406143 | 14.4930607 | 1368 |
| 25–50 | 994 | 32.0786581 | 32.9979879 | 328 |
| 50–100 | 187 | 69.8848739 | 70.0534759 | 131 |

## [Partial 2026](extension.json)

### Extension 1 day revised

355 issues · 46,289,160 cell forecasts · 1,971 events · 1,649 occupied · 4 quarters

In the eligible set, 69 cell-issues were occupied. Two-part Makoto expected 56.84 and the selected correction expected 55.99.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -13703.591 | 1931.35 | -0.000000 | +0.000000 | +0.000 | +0.000 | +0.000 | 129 |
| Earlier ridge | +0.016577 | -13670.917 | 1905.54 | +0.000816 | +0.015761 | +3.975 | +2.892 | +25.807 | 127 |
| Earlier CART | +0.016397 | -13671.272 | 1900.61 | +0.000614 | +0.015783 | +0.102 | +1.484 | +30.733 | 130 |
| Two-part ridge | +0.013386 | -13677.206 | 1921.64 | -0.001639 | +0.015025 | +10.197 | +6.484 | +9.703 | 129 |
| Two-part CART | +0.010992 | -13681.925 | 1925.09 | -0.001322 | +0.012314 | +11.159 | +4.255 | +6.252 | 129 |
| Two-part Makoto | +0.012375 | -13679.200 | 1921.45 | -0.001638 | +0.014013 | +10.794 | +3.697 | +9.901 | 129 |
| State ridge | +0.014435 | -13675.139 | 1904.84 | -0.000865 | +0.015300 | -0.266 | +2.213 | +26.504 | 128 |
| State CART | +0.013970 | -13676.057 | 1903.10 | -0.000729 | +0.014698 | -1.327 | +0.616 | +28.245 | 126 |
| State Makoto | +0.014089 | -13675.821 | 1904.13 | -0.000754 | +0.014843 | -0.850 | +1.407 | +27.213 | 128 |
| Half · masked | +0.012751 | -13678.459 | 1919.63 | -0.001593 | +0.014344 | +10.269 | +3.150 | +11.713 | 129 |
| Half · ridge | +0.013836 | -13676.319 | 1919.07 | -0.001518 | +0.015355 | +12.451 | +2.547 | +12.274 | 128 |
| Half · CART | +0.014428 | -13675.153 | 1919.80 | -0.001555 | +0.015983 | +13.406 | +3.484 | +11.548 | 128 |
| **Half · Makoto** | +0.014577 | -13674.859 | 1919.91 | -0.001509 | +0.016086 | +13.366 | +3.931 | +11.434 | 128 |
| Half · 28-day shift | +0.012085 | -13679.772 | 1921.10 | -0.001667 | +0.013752 | +10.205 | +3.370 | +10.244 | 129 |
| Half · on Soon | +0.002113 | -13699.426 | 1929.99 | +0.000113 | +0.002000 | +2.573 | +0.235 | +1.358 | 128 |
| Full · masked | +0.013035 | -13677.899 | 1918.00 | -0.001564 | +0.014599 | +9.745 | +2.604 | +13.343 | 129 |
| Full · ridge | +0.014550 | -13674.912 | 1918.17 | -0.001426 | +0.015976 | +14.108 | +1.398 | +13.174 | 128 |
| Full · CART | +0.015581 | -13672.881 | 1919.93 | -0.001469 | +0.017050 | +16.018 | +3.272 | +11.420 | 128 |
| Full · Makoto | +0.015929 | -13672.194 | 1920.05 | -0.001401 | +0.017330 | +15.939 | +4.166 | +11.292 | 128 |
| Full · 28-day shift | +0.011025 | -13681.861 | 1922.28 | -0.001686 | +0.012711 | +9.616 | +3.044 | +9.070 | 130 |
| Full · on Soon | +0.003370 | -13696.948 | 1930.32 | +0.000210 | +0.003160 | +5.145 | +0.469 | +1.028 | 127 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.014577 | [+0.005169, +0.025265] | — | 1 | 4 | +0.016927 | +0.021839 |
| Earlier ridge | -0.002000 | [-0.008334, +0.004493] | — | 0 | 2 | -0.000946 | +0.003129 |
| Earlier CART | -0.001820 | [-0.009855, +0.006035] | — | 0 | 3 | -0.000739 | +0.003063 |
| Two-part ridge | +0.001191 | [-0.004095, +0.005955] | — | 1 | 3 | +0.001089 | +0.003121 |
| Two-part CART | +0.003585 | [-0.000647, +0.007900] | — | 1 | 4 | +0.003733 | +0.005413 |
| Two-part Makoto | +0.002202 | [+0.000115, +0.004904] | — | 1 | 3 | +0.002297 | +0.002994 |
| State ridge | +0.000142 | [-0.003629, +0.004331] | — | 1 | 3 | +0.000561 | +0.002807 |
| State CART | +0.000608 | [-0.004268, +0.005708] | — | 1 | 3 | +0.001937 | +0.003071 |
| State Makoto | +0.000488 | [-0.003694, +0.005147] | — | 1 | 3 | +0.001597 | +0.003095 |
| Half · masked | +0.001826 | [-0.000064, +0.004210] | — | 1 | 3 | +0.001905 | +0.002624 |
| Half · ridge | +0.000741 | [-0.000416, +0.002290] | — | 1 | 2 | +0.000773 | +0.001076 |
| Half · CART | +0.000149 | [-0.001405, +0.001973] | — | 1 | 1 | +0.000156 | +0.000279 |
| Half · 28-day shift | +0.002493 | [+0.000330, +0.005325] | — | 1 | 3 | +0.002599 | +0.003422 |
| Half · on Soon | +0.012464 | [+0.003456, +0.022617] | — | 1 | 4 | +0.014723 | +0.018983 |
| Full · masked | +0.001543 | [-0.000398, +0.003741] | — | 1 | 3 | +0.001609 | +0.002363 |
| Full · ridge | +0.000027 | [-0.002426, +0.002297] | — | 1 | 2 | +0.000028 | +0.000154 |
| Full · CART | -0.001004 | [-0.004478, +0.001750] | — | 0 | 2 | -0.001047 | -0.001252 |
| Full · Makoto | -0.001352 | [-0.003833, +0.000662] | — | 0 | 1 | -0.001410 | -0.001934 |
| Full · 28-day shift | +0.003553 | [+0.001143, +0.006766] | — | 1 | 3 | +0.003705 | +0.004859 |
| Full · on Soon | +0.011207 | [+0.001938, +0.021359] | — | 1 | 3 | +0.013412 | +0.017200 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 1538.78 | -12375.277 | 34.972651 | 13.719% | 124 |
| Earlier ridge | 1595.14 | -12332.945 | 34.799622 | 6.558% | 124 |
| Earlier CART | 1593.60 | -12332.566 | 34.801543 | 6.498% | 126 |
| Two-part ridge | 1596.65 | -12330.632 | 34.802539 | 6.158% | 126 |
| Two-part CART | 1603.62 | -12333.956 | 34.803610 | 7.016% | 126 |
| Two-part Makoto | 1601.00 | -12332.288 | 34.817684 | 6.672% | 126 |
| State ridge | 1557.41 | -12330.894 | 34.811357 | 7.828% | 125 |
| State CART | 1559.19 | -12333.669 | 34.828611 | 8.775% | 123 |
| State Makoto | 1554.27 | -12332.889 | 34.827272 | 8.658% | 125 |
| Half · masked | 1600.10 | -12331.736 | 34.815038 | 6.620% | 126 |
| Half · ridge | 1599.95 | -12329.326 | 34.813420 | 6.722% | 125 |
| Half · CART | 1600.17 | -12328.689 | 34.815037 | 6.631% | 125 |
| **Half · Makoto** | 1600.15 | -12328.720 | 34.813638 | 6.616% | 125 |
| Half · 28-day shift | 1601.00 | -12332.813 | 34.816804 | 6.689% | 126 |
| Half · on Soon | 1537.91 | -12371.564 | 34.967117 | 13.807% | 123 |
| Full · masked | 1599.29 | -12331.298 | 34.812955 | 6.477% | 126 |
| Full · ridge | 1600.01 | -12327.556 | 34.810796 | 6.371% | 125 |
| Full · CART | 1600.80 | -12326.600 | 34.813397 | 6.496% | 125 |
| Full · Makoto | 1600.65 | -12326.570 | 34.811175 | 6.279% | 125 |
| Full · 28-day shift | 1602.28 | -12334.655 | 34.816370 | 6.727% | 127 |
| Full · on Soon | 1538.35 | -12369.257 | 34.963352 | 13.652% | 122 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.159012 | [+0.100733, +0.229896] | +0.028233 | [+0.024596, +0.034029] |
| Earlier ridge | -0.014017 | [-0.031324, +0.001695] | +0.002563 | [+0.000392, +0.005675] |
| Earlier CART | -0.012095 | [-0.026994, +0.001908] | +0.002332 | [+0.000116, +0.004286] |
| Two-part ridge | -0.011099 | [-0.020120, -0.002621] | +0.001159 | [-0.001417, +0.003362] |
| Two-part CART | -0.010029 | [-0.024130, +0.003224] | +0.003176 | [+0.000235, +0.005689] |
| Two-part Makoto | +0.004045 | [+0.000521, +0.011448] | +0.002164 | [+0.000597, +0.003619] |
| State ridge | -0.002281 | [-0.013225, +0.011110] | +0.001318 | [-0.000974, +0.003278] |
| State CART | +0.014972 | [+0.000588, +0.033728] | +0.003001 | [+0.000106, +0.004941] |
| State Makoto | +0.013634 | [+0.007053, +0.024954] | +0.002528 | [+0.001383, +0.003455] |
| Half · masked | +0.001400 | [-0.001581, +0.005504] | +0.001829 | [+0.000377, +0.003021] |
| Half · ridge | -0.000218 | [-0.003204, +0.002158] | +0.000368 | [-0.000398, +0.000947] |
| Half · CART | +0.001399 | [-0.004055, +0.006706] | -0.000019 | [-0.000772, +0.000908] |
| Half · 28-day shift | +0.003165 | [-0.001266, +0.011461] | +0.002482 | [+0.001551, +0.003332] |
| Half · on Soon | +0.153479 | [+0.099499, +0.214612] | +0.025982 | [+0.022435, +0.031402] |
| Full · masked | -0.000684 | [-0.003594, +0.001434] | +0.001563 | [-0.000078, +0.002748] |
| Full · ridge | -0.002843 | [-0.008528, +0.002501] | -0.000706 | [-0.002346, +0.001005] |
| Full · CART | -0.000241 | [-0.008760, +0.006569] | -0.001285 | [-0.003035, +0.000761] |
| Full · Makoto | -0.002464 | [-0.009324, +0.001671] | -0.001304 | [-0.002768, +0.000272] |
| Full · 28-day shift | +0.002732 | [-0.002367, +0.011794] | +0.003600 | [+0.003001, +0.004111] |
| Full · on Soon | +0.149713 | [+0.100116, +0.202676] | +0.024583 | [+0.019914, +0.029657] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2026 | 1971 | +0.014577 | +0.002202 | +0.000488 | +0.000741 | +0.000149 | +0.004045 | +0.002164 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 373 | +0.005120 | +0.004918 | +0.002363 | -0.000038 | -0.002539 |
| -90° to 0° | 322 | +0.026810 | +0.003239 | +0.001001 | -0.000039 | -0.000759 |
| 0° to 90° | 138 | +0.106090 | -0.000266 | +0.007832 | +0.000050 | -0.000111 |
| 90° to 180° | 1138 | +0.003118 | +0.001318 | -0.001162 | +0.001301 | +0.001319 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 36,162,998 | 0.0000208 | 0.0000249 | 9 |
| 0.0001–0.001 | 5,262,821 | 0.0003310 | 0.0004180 | 22 |
| 0.001–0.01 | 2,832,793 | 0.0037369 | 0.0040949 | 116 |
| 0.01–0.1 | 1,756,703 | 0.0318429 | 0.0352934 | 620 |
| 0.1–1 | 263,837 | 0.2199134 | 0.2186956 | 577 |
| 1–5 | 8,711 | 1.8386740 | 1.7678797 | 154 |
| 5–10 | 716 | 6.8079190 | 5.3072626 | 38 |
| 10–25 | 444 | 15.0064273 | 13.5135135 | 60 |
| 25–50 | 105 | 33.1782032 | 35.2380952 | 37 |
| 50–100 | 32 | 60.5259092 | 50.0000000 | 16 |

### Extension 1 day delayed

355 issues · 46,289,160 cell forecasts · 1,971 events · 1,649 occupied · 4 quarters

In the eligible set, 64 cell-issues were occupied. Two-part Makoto expected 53.85 and the selected correction expected 52.80.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -13703.591 | 1931.35 | -0.000000 | +0.000000 | +0.000 | +0.000 | +0.000 | 129 |
| Earlier ridge | +0.019148 | -13665.851 | 1894.31 | +0.000784 | +0.018364 | +6.843 | -6.141 | +37.038 | 126 |
| Earlier CART | +0.018471 | -13667.185 | 1890.83 | +0.000802 | +0.017669 | +3.713 | -7.828 | +40.521 | 130 |
| Two-part ridge | +0.016444 | -13671.179 | 1909.31 | -0.001192 | +0.017637 | +12.772 | -2.397 | +22.037 | 129 |
| Two-part CART | +0.014016 | -13675.965 | 1913.01 | -0.000911 | +0.014928 | +13.794 | -4.507 | +18.340 | 129 |
| Two-part Makoto | +0.015243 | -13673.547 | 1909.25 | -0.001295 | +0.016538 | +13.177 | -5.232 | +22.099 | 128 |
| State ridge | +0.016924 | -13670.234 | 1893.54 | -0.000761 | +0.017684 | +2.312 | -6.758 | +37.803 | 128 |
| State CART | +0.016344 | -13671.376 | 1892.03 | -0.000715 | +0.017060 | +1.251 | -8.355 | +39.319 | 126 |
| State Makoto | +0.016605 | -13670.863 | 1892.78 | -0.000658 | +0.017263 | +1.727 | -7.564 | +38.565 | 129 |
| Half · masked | +0.015483 | -13673.073 | 1907.60 | -0.001211 | +0.016694 | +12.612 | -5.843 | +23.749 | 128 |
| Half · ridge | +0.016639 | -13670.795 | 1906.65 | -0.001180 | +0.017819 | +14.034 | -5.932 | +24.694 | 127 |
| Half · CART | +0.017200 | -13669.690 | 1905.32 | -0.001096 | +0.018296 | +13.583 | -5.708 | +26.027 | 127 |
| **Half · Makoto** | +0.017181 | -13669.727 | 1907.42 | -0.001215 | +0.018396 | +15.548 | -5.608 | +23.924 | 127 |
| Half · 28-day shift | +0.015070 | -13673.887 | 1908.62 | -0.001327 | +0.016397 | +12.540 | -5.558 | +22.722 | 128 |
| Half · on Soon | +0.001866 | -13699.914 | 1929.66 | +0.000061 | +0.001804 | +2.371 | -0.377 | +1.683 | 128 |
| Full · masked | +0.015639 | -13672.767 | 1906.11 | -0.001143 | +0.016782 | +12.047 | -6.455 | +25.232 | 128 |
| Full · ridge | +0.017472 | -13669.154 | 1905.17 | -0.001090 | +0.018561 | +14.891 | -6.633 | +26.179 | 127 |
| Full · CART | +0.018403 | -13667.319 | 1902.88 | -0.000963 | +0.019366 | +13.988 | -6.185 | +28.469 | 127 |
| Full · Makoto | +0.018349 | -13667.424 | 1907.11 | -0.001175 | +0.019525 | +17.919 | -5.985 | +24.233 | 128 |
| Full · 28-day shift | +0.014264 | -13675.477 | 1909.25 | -0.001347 | +0.015611 | +11.903 | -5.884 | +22.095 | 129 |
| Full · on Soon | +0.002964 | -13697.749 | 1929.49 | +0.000083 | +0.002881 | +4.742 | -0.753 | +1.853 | 128 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.017181 | [+0.006565, +0.029748] | — | 1 | 4 | +0.020438 | +0.025477 |
| Earlier ridge | -0.001966 | [-0.007970, +0.004145] | — | 0 | 2 | -0.000883 | +0.002696 |
| Earlier CART | -0.001290 | [-0.008303, +0.005420] | — | 0 | 3 | +0.000123 | +0.002331 |
| Two-part ridge | +0.000737 | [-0.004305, +0.005024] | — | 1 | 3 | +0.000687 | +0.002730 |
| Two-part CART | +0.003165 | [-0.000981, +0.006909] | — | 1 | 4 | +0.003332 | +0.004862 |
| Two-part Makoto | +0.001938 | [+0.000357, +0.003831] | — | 1 | 3 | +0.002021 | +0.002583 |
| State ridge | +0.000257 | [-0.003214, +0.003961] | — | 1 | 2 | +0.000646 | +0.002531 |
| State CART | +0.000837 | [-0.003757, +0.005468] | — | 1 | 3 | +0.002167 | +0.002797 |
| State Makoto | +0.000576 | [-0.003384, +0.004752] | — | 1 | 3 | +0.001689 | +0.002802 |
| Half · masked | +0.001698 | [+0.000184, +0.003449] | — | 1 | 3 | +0.001771 | +0.002353 |
| Half · ridge | +0.000542 | [-0.000387, +0.001721] | — | 1 | 3 | +0.000565 | +0.000745 |
| Half · CART | -0.000019 | [-0.001183, +0.001311] | — | 0 | 1 | -0.000020 | -0.000013 |
| Half · 28-day shift | +0.002111 | [+0.000607, +0.004101] | — | 1 | 3 | +0.002201 | +0.002858 |
| Half · on Soon | +0.015316 | [+0.004986, +0.027564] | — | 1 | 4 | +0.018492 | +0.022978 |
| Full · masked | +0.001542 | [-0.000115, +0.003385] | — | 1 | 3 | +0.001609 | +0.002228 |
| Full · ridge | -0.000290 | [-0.002406, +0.001851] | — | 0 | 2 | -0.000303 | -0.000341 |
| Full · CART | -0.001222 | [-0.004249, +0.001534] | — | 0 | 2 | -0.001274 | -0.001610 |
| Full · Makoto | -0.001168 | [-0.002863, +0.000283] | — | 0 | 1 | -0.001218 | -0.001618 |
| Full · 28-day shift | +0.002918 | [+0.001123, +0.005309] | — | 1 | 3 | +0.003043 | +0.003963 |
| Full · on Soon | +0.014217 | [+0.003891, +0.026291] | — | 1 | 3 | +0.017347 | +0.021437 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 1538.78 | -12375.277 | 34.972651 | 13.719% | 124 |
| Earlier ridge | 1595.13 | -12330.610 | 34.797009 | 5.921% | 123 |
| Earlier CART | 1593.15 | -12330.212 | 34.797202 | 5.921% | 126 |
| Two-part ridge | 1597.01 | -12328.684 | 34.800596 | 6.263% | 126 |
| Two-part CART | 1603.99 | -12332.024 | 34.801636 | 6.765% | 126 |
| Two-part Makoto | 1601.34 | -12330.308 | 34.815194 | 6.508% | 125 |
| State ridge | 1560.62 | -12327.634 | 34.802676 | 6.888% | 125 |
| State CART | 1561.94 | -12329.753 | 34.815557 | 7.506% | 123 |
| State Makoto | 1557.82 | -12329.836 | 34.816549 | 7.777% | 126 |
| Half · masked | 1600.50 | -12329.855 | 34.812563 | 6.340% | 125 |
| Half · ridge | 1599.92 | -12327.786 | 34.810845 | 6.379% | 124 |
| Half · CART | 1598.95 | -12327.188 | 34.808757 | 6.325% | 124 |
| **Half · Makoto** | 1600.29 | -12326.691 | 34.809445 | 6.350% | 124 |
| Half · 28-day shift | 1601.08 | -12330.617 | 34.814200 | 6.414% | 125 |
| Half · on Soon | 1537.69 | -12371.491 | 34.965679 | 13.735% | 123 |
| Full · masked | 1599.73 | -12329.509 | 34.810445 | 6.140% | 125 |
| Full · ridge | 1599.32 | -12326.160 | 34.808043 | 6.131% | 124 |
| Full · CART | 1597.59 | -12325.230 | 34.804909 | 6.155% | 124 |
| Full · Makoto | 1600.41 | -12324.328 | 34.805238 | 6.278% | 125 |
| Full · 28-day shift | 1601.87 | -12331.996 | 34.813624 | 6.581% | 126 |
| Full · on Soon | 1537.74 | -12368.958 | 34.960518 | 13.628% | 123 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.163206 | [+0.094827, +0.239329] | +0.029464 | [+0.024218, +0.035292] |
| Earlier ridge | -0.012436 | [-0.028395, +0.002389] | +0.002377 | [+0.000346, +0.006003] |
| Earlier CART | -0.012244 | [-0.024783, +0.002102] | +0.002136 | [-0.000906, +0.005134] |
| Two-part ridge | -0.008849 | [-0.016889, -0.001115] | +0.001209 | [-0.001514, +0.003537] |
| Two-part CART | -0.007809 | [-0.020839, +0.004438] | +0.003234 | [+0.000155, +0.005867] |
| Two-part Makoto | +0.005749 | [+0.000593, +0.014585] | +0.002194 | [+0.000380, +0.003732] |
| State ridge | -0.006770 | [-0.022288, +0.008810] | +0.000572 | [-0.002150, +0.002899] |
| State CART | +0.006111 | [-0.006167, +0.015554] | +0.001857 | [-0.001092, +0.004289] |
| State Makoto | +0.007104 | [-0.001833, +0.015426] | +0.001908 | [+0.000736, +0.002909] |
| Half · masked | +0.003117 | [-0.001053, +0.008545] | +0.001919 | [-0.000058, +0.003218] |
| Half · ridge | +0.001400 | [-0.001693, +0.004653] | +0.000664 | [-0.000407, +0.001400] |
| Half · CART | -0.000689 | [-0.004108, +0.003474] | +0.000302 | [-0.000298, +0.001231] |
| Half · 28-day shift | +0.004754 | [-0.001018, +0.014915] | +0.002381 | [+0.000955, +0.003168] |
| Half · on Soon | +0.156234 | [+0.092634, +0.223902] | +0.027168 | [+0.023628, +0.031782] |
| Full · masked | +0.000999 | [-0.002605, +0.004791] | +0.001709 | [-0.000456, +0.002795] |
| Full · ridge | -0.001402 | [-0.006463, +0.003806] | -0.000321 | [-0.001531, +0.001330] |
| Full · CART | -0.004536 | [-0.013295, +0.003696] | -0.000886 | [-0.003195, +0.001601] |
| Full · Makoto | -0.004207 | [-0.011738, +0.000529] | -0.001433 | [-0.002947, +0.000319] |
| Full · 28-day shift | +0.004179 | [-0.003159, +0.015812] | +0.003218 | [+0.002354, +0.004093] |
| Full · on Soon | +0.151073 | [+0.091984, +0.213941] | +0.025632 | [+0.022035, +0.029592] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2026 | 1971 | +0.017181 | +0.001938 | +0.000576 | +0.000542 | -0.000019 | +0.005749 | +0.002194 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 373 | +0.008266 | +0.004273 | +0.001939 | +0.000421 | -0.001395 |
| -90° to 0° | 322 | +0.034106 | +0.002105 | +0.000407 | -0.000600 | -0.000503 |
| 0° to 90° | 138 | +0.124484 | -0.000189 | +0.007899 | +0.000044 | -0.000095 |
| 90° to 180° | 1138 | +0.002302 | +0.001384 | -0.000710 | +0.000965 | +0.000578 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 36,185,925 | 0.0000208 | 0.0000249 | 9 |
| 0.0001–0.001 | 5,248,251 | 0.0003312 | 0.0004192 | 22 |
| 0.001–0.01 | 2,828,489 | 0.0037360 | 0.0041718 | 118 |
| 0.01–0.1 | 1,750,101 | 0.0317799 | 0.0350265 | 613 |
| 0.1–1 | 266,315 | 0.2206209 | 0.2181627 | 581 |
| 1–5 | 8,816 | 1.8318473 | 1.7468240 | 154 |
| 5–10 | 711 | 6.8481600 | 6.0478200 | 43 |
| 10–25 | 419 | 14.9675906 | 13.8424821 | 58 |
| 25–50 | 101 | 33.2058153 | 34.6534653 | 35 |
| 50–100 | 32 | 61.1054777 | 50.0000000 | 16 |

### Extension 7 days revised

50 issues · 6,519,600 cell forecasts · 1,949 events · 1,494 occupied · 4 quarters

In the eligible set, 63 cell-issues were occupied. Two-part Makoto expected 47.72 and the selected correction expected 46.48.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -10605.595 | 1965.23 | +0.000000 | -0.000000 | +0.000 | +0.000 | +0.000 | 155 |
| Earlier ridge | -0.000268 | -10606.117 | 1956.41 | -0.001249 | +0.000981 | -6.916 | -2.425 | +8.820 | 145 |
| Earlier CART | -0.000831 | -10607.216 | 1947.34 | -0.001118 | +0.000286 | -17.282 | -2.231 | +17.893 | 151 |
| Two-part ridge | +0.004491 | -10596.841 | 1969.41 | -0.000933 | +0.005424 | +1.248 | +11.680 | -4.174 | 136 |
| Two-part CART | +0.001601 | -10602.475 | 1971.34 | -0.000876 | +0.002477 | +2.333 | +6.893 | -6.106 | 146 |
| Two-part Makoto | +0.004919 | -10596.009 | 1963.32 | -0.000688 | +0.005606 | -0.332 | +8.006 | +1.912 | 135 |
| State ridge | +0.003812 | -10598.166 | 1951.53 | -0.000869 | +0.004680 | -9.319 | +3.050 | +13.697 | 135 |
| State CART | +0.003600 | -10598.578 | 1950.75 | -0.000739 | +0.004339 | -9.161 | +1.697 | +14.481 | 133 |
| State Makoto | +0.004617 | -10596.598 | 1950.87 | -0.000884 | +0.005501 | -8.471 | +3.106 | +14.362 | 131 |
| Half · masked | +0.004940 | -10595.968 | 1961.46 | -0.000711 | +0.005651 | -1.337 | +7.192 | +3.772 | 135 |
| Half · ridge | +0.005211 | -10595.439 | 1960.88 | -0.000605 | +0.005816 | -1.228 | +7.036 | +4.347 | 134 |
| Half · CART | +0.006236 | -10593.441 | 1961.70 | -0.000550 | +0.006786 | -0.019 | +8.641 | +3.532 | 135 |
| **Half · Makoto** | +0.005690 | -10594.505 | 1961.96 | -0.000393 | +0.006084 | -0.616 | +8.436 | +3.270 | 134 |
| Half · 28-day shift | +0.005734 | -10594.419 | 1962.15 | -0.000678 | +0.006413 | -0.456 | +8.545 | +3.086 | 137 |
| Half · on Soon | +0.000728 | -10604.176 | 1963.96 | +0.000272 | +0.000456 | -0.285 | +0.430 | +1.274 | 157 |
| Full · masked | +0.004899 | -10596.047 | 1959.72 | -0.000735 | +0.005634 | -2.342 | +6.378 | +5.511 | 135 |
| Full · ridge | +0.005143 | -10595.571 | 1959.15 | -0.000546 | +0.005689 | -2.125 | +6.067 | +6.082 | 134 |
| Full · CART | +0.007102 | -10591.753 | 1960.96 | -0.000426 | +0.007528 | +0.294 | +9.276 | +4.273 | 134 |
| Full · Makoto | +0.005827 | -10594.237 | 1961.84 | -0.000076 | +0.005903 | -0.901 | +8.866 | +3.393 | 135 |
| Full · 28-day shift | +0.006055 | -10593.794 | 1961.94 | -0.000681 | +0.006736 | -0.580 | +9.085 | +3.296 | 137 |
| Full · on Soon | +0.000826 | -10603.985 | 1963.91 | +0.000566 | +0.000260 | -0.569 | +0.860 | +1.319 | 155 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.005690 | [-0.001133, +0.014193] | — | 1 | 3 | +0.006145 | +0.009533 |
| Earlier ridge | +0.005958 | [+0.000156, +0.011990] | — | 1 | 3 | +0.004396 | +0.004069 |
| Earlier CART | +0.006522 | [-0.002382, +0.015986] | — | 1 | 3 | +0.008030 | +0.005758 |
| Two-part ridge | +0.001199 | [-0.003601, +0.005323] | — | 1 | 3 | +0.002951 | +0.002646 |
| Two-part CART | +0.004089 | [+0.001041, +0.007388] | — | 1 | 4 | +0.004464 | +0.003670 |
| Two-part Makoto | +0.000772 | [-0.000467, +0.002285] | — | 1 | 1 | +0.000804 | +0.001263 |
| State ridge | +0.001879 | [-0.001110, +0.005249] | — | 1 | 3 | +0.001216 | +0.001368 |
| State CART | +0.002090 | [-0.003403, +0.007644] | — | 1 | 4 | +0.000608 | +0.001731 |
| State Makoto | +0.001074 | [-0.004283, +0.006374] | — | 1 | 2 | -0.000099 | +0.000763 |
| Half · masked | +0.000751 | [-0.000704, +0.002578] | — | 1 | 1 | +0.000782 | +0.001302 |
| Half · ridge | +0.000479 | [-0.000573, +0.001865] | — | 1 | 2 | +0.000499 | +0.000891 |
| Half · CART | -0.000546 | [-0.001513, +0.000335] | — | 0 | 0 | -0.000569 | -0.000467 |
| Half · 28-day shift | -0.000044 | [-0.001404, +0.001247] | — | 0 | 1 | -0.000046 | +0.000063 |
| Half · on Soon | +0.004962 | [-0.001710, +0.012915] | — | 1 | 3 | +0.005386 | +0.008378 |
| Full · masked | +0.000791 | [-0.000948, +0.003153] | — | 1 | 2 | +0.000824 | +0.001409 |
| Full · ridge | +0.000547 | [-0.001086, +0.002402] | — | 1 | 3 | +0.000570 | +0.001000 |
| Full · CART | -0.001412 | [-0.003832, +0.000208] | — | 0 | 0 | -0.001471 | -0.001628 |
| Full · Makoto | -0.000137 | [-0.001565, +0.001166] | — | 0 | 3 | -0.000143 | -0.000582 |
| Full · 28-day shift | -0.000365 | [-0.002911, +0.002041] | — | 0 | 1 | -0.000380 | -0.000507 |
| Full · on Soon | +0.004864 | [-0.002062, +0.012463] | — | 1 | 3 | +0.005284 | +0.007910 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 1459.90 | -8958.028 | 222.499978 | 5.287% | 126 |
| Earlier ridge | 1525.21 | -8950.764 | 222.246332 | 2.797% | 124 |
| Earlier CART | 1513.58 | -8952.101 | 222.265630 | 2.962% | 123 |
| Two-part ridge | 1528.26 | -8942.778 | 222.226798 | 4.193% | 124 |
| Two-part CART | 1534.52 | -8945.719 | 222.253185 | 3.976% | 125 |
| Two-part Makoto | 1531.15 | -8941.180 | 222.229929 | 3.712% | 123 |
| State ridge | 1500.74 | -8940.113 | 222.124685 | 3.667% | 123 |
| State CART | 1495.01 | -8940.897 | 222.103458 | 3.607% | 122 |
| State Makoto | 1497.03 | -8940.309 | 222.177206 | 3.059% | 121 |
| Half · masked | 1530.19 | -8941.162 | 222.242737 | 3.515% | 123 |
| Half · ridge | 1529.84 | -8940.714 | 222.252696 | 3.311% | 122 |
| Half · CART | 1530.05 | -8939.774 | 222.241143 | 3.351% | 123 |
| **Half · Makoto** | 1529.91 | -8940.356 | 222.255370 | 3.316% | 122 |
| Half · 28-day shift | 1530.22 | -8940.339 | 222.214150 | 3.760% | 125 |
| Half · on Soon | 1458.71 | -8957.404 | 222.527415 | 5.329% | 128 |
| Full · masked | 1529.28 | -8941.206 | 222.257227 | 3.193% | 123 |
| Full · ridge | 1528.98 | -8940.730 | 222.278098 | 3.341% | 122 |
| Full · CART | 1529.57 | -8939.024 | 222.257054 | 3.409% | 122 |
| Full · Makoto | 1529.44 | -8940.398 | 222.289966 | 3.372% | 123 |
| Full · 28-day shift | 1530.01 | -8940.255 | 222.202172 | 3.704% | 125 |
| Full · on Soon | 1458.24 | -8957.676 | 222.562541 | 5.584% | 126 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.244608 | [+0.134735, +0.379566] | +0.011829 | [+0.007188, +0.017224] |
| Earlier ridge | -0.009037 | [-0.052591, +0.038009] | +0.006966 | [+0.004419, +0.010873] |
| Earlier CART | +0.010260 | [-0.101082, +0.118035] | +0.007862 | [+0.005222, +0.012592] |
| Two-part ridge | -0.028572 | [-0.077167, +0.004453] | +0.001621 | [+0.000018, +0.003087] |
| Two-part CART | -0.002185 | [-0.099743, +0.053863] | +0.003590 | [+0.001786, +0.005005] |
| Two-part Makoto | -0.025441 | [-0.051954, -0.002856] | +0.000552 | [-0.000310, +0.001466] |
| State ridge | -0.130684 | [-0.266829, +0.045954] | -0.000163 | [-0.002258, +0.001925] |
| State CART | -0.151912 | [-0.269018, -0.051461] | +0.000362 | [-0.002990, +0.003698] |
| State Makoto | -0.078164 | [-0.285705, +0.051026] | -0.000031 | [-0.003702, +0.003010] |
| Half · masked | -0.012633 | [-0.031611, +0.003534] | +0.000539 | [-0.000235, +0.001361] |
| Half · ridge | -0.002674 | [-0.041911, +0.024657] | +0.000240 | [-0.000299, +0.000665] |
| Half · CART | -0.014227 | [-0.021850, -0.005272] | -0.000390 | [-0.000697, -0.000064] |
| Half · 28-day shift | -0.041219 | [-0.068841, -0.010918] | -0.000012 | [-0.001466, +0.000897] |
| Half · on Soon | +0.272045 | [+0.157658, +0.395078] | +0.011411 | [+0.006286, +0.016678] |
| Full · masked | +0.001857 | [-0.008417, +0.017507] | +0.000569 | [-0.000232, +0.001346] |
| Full · ridge | +0.022728 | [-0.028804, +0.078555] | +0.000250 | [-0.000540, +0.001611] |
| Full · CART | +0.001684 | [-0.008533, +0.013679] | -0.000892 | [-0.001309, -0.000611] |
| Full · Makoto | +0.034596 | [+0.008922, +0.064736] | +0.000028 | [-0.000879, +0.000883] |
| Full · 28-day shift | -0.053198 | [-0.092879, -0.005648] | -0.000068 | [-0.002497, +0.002123] |
| Full · on Soon | +0.307171 | [+0.189293, +0.415982] | +0.011593 | [+0.005910, +0.016633] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2026 | 1949 | +0.005690 | +0.000772 | +0.001074 | +0.000479 | -0.000546 | -0.025441 | +0.000552 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 368 | +0.010389 | +0.004513 | +0.005303 | +0.003042 | -0.001433 |
| -90° to 0° | 316 | +0.011140 | -0.000093 | -0.002131 | -0.000714 | -0.000633 |
| 0° to 90° | 135 | +0.042805 | -0.000456 | +0.011082 | -0.000221 | -0.000400 |
| 90° to 180° | 1130 | -0.001798 | -0.000058 | -0.000603 | +0.000062 | -0.000250 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 621,214 | 0.0000959 | 0.0001610 | 1 |
| 0.0001–0.001 | 4,483,568 | 0.0002403 | 0.0001784 | 8 |
| 0.001–0.01 | 773,848 | 0.0032997 | 0.0038767 | 30 |
| 0.01–0.1 | 389,593 | 0.0371267 | 0.0369616 | 144 |
| 0.1–1 | 224,164 | 0.3077049 | 0.3037954 | 681 |
| 1–5 | 25,444 | 1.8583760 | 1.7528690 | 446 |
| 5–10 | 1,274 | 6.7545327 | 6.9073783 | 88 |
| 10–25 | 380 | 14.5952287 | 14.2105263 | 54 |
| 25–50 | 96 | 33.8353769 | 33.3333333 | 32 |
| 50–100 | 19 | 61.8873139 | 52.6315789 | 10 |

### Extension 7 days delayed

50 issues · 6,519,600 cell forecasts · 1,949 events · 1,494 occupied · 4 quarters

In the eligible set, 59 cell-issues were occupied. Two-part Makoto expected 46.22 and the selected correction expected 45.17.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -10605.595 | 1965.23 | +0.000000 | -0.000000 | +0.000 | +0.000 | +0.000 | 155 |
| Earlier ridge | -0.000559 | -10606.684 | 1953.89 | -0.000696 | +0.000137 | -1.226 | -11.207 | +11.344 | 145 |
| Earlier CART | -0.001308 | -10608.144 | 1942.40 | -0.000535 | -0.000773 | -12.530 | -12.851 | +22.832 | 151 |
| Two-part ridge | +0.004397 | -10597.025 | 1967.71 | -0.000679 | +0.005076 | +2.014 | +9.035 | -2.479 | 136 |
| Two-part CART | +0.001537 | -10602.600 | 1969.68 | -0.000634 | +0.002171 | +3.089 | +4.349 | -4.443 | 146 |
| Two-part Makoto | +0.004813 | -10596.215 | 1961.65 | -0.000473 | +0.005286 | +0.376 | +5.421 | +3.583 | 135 |
| State ridge | +0.003617 | -10598.545 | 1949.55 | -0.000491 | +0.004109 | -6.618 | -2.013 | +15.682 | 135 |
| State CART | +0.003328 | -10599.108 | 1948.92 | -0.000395 | +0.003724 | -6.460 | -3.367 | +16.314 | 132 |
| State Makoto | +0.004421 | -10596.979 | 1948.89 | -0.000511 | +0.004932 | -5.770 | -1.958 | +16.343 | 132 |
| Half · masked | +0.004804 | -10596.232 | 1959.80 | -0.000491 | +0.005295 | -0.673 | +4.607 | +5.428 | 135 |
| Half · ridge | +0.004970 | -10595.908 | 1959.17 | -0.000378 | +0.005349 | -0.871 | +4.492 | +6.066 | 135 |
| Half · CART | +0.005722 | -10594.444 | 1958.36 | -0.000313 | +0.006034 | -1.052 | +5.334 | +6.869 | 135 |
| **Half · Makoto** | +0.005670 | -10594.543 | 1960.52 | -0.000199 | +0.005870 | +0.210 | +6.130 | +4.711 | 135 |
| Half · 28-day shift | +0.005494 | -10594.887 | 1960.69 | -0.000464 | +0.005958 | +0.201 | +5.961 | +4.547 | 136 |
| Half · on Soon | +0.000816 | -10604.005 | 1964.19 | +0.000256 | +0.000559 | -0.166 | +0.709 | +1.047 | 157 |
| Full · masked | +0.004734 | -10596.368 | 1958.08 | -0.000511 | +0.005245 | -1.721 | +3.794 | +7.154 | 135 |
| Full · ridge | +0.004803 | -10596.234 | 1957.32 | -0.000310 | +0.005113 | -2.118 | +3.564 | +7.915 | 135 |
| Full · CART | +0.006153 | -10593.603 | 1956.01 | -0.000195 | +0.006348 | -2.481 | +5.247 | +9.225 | 135 |
| Full · Makoto | +0.005868 | -10594.158 | 1960.68 | +0.000086 | +0.005782 | +0.044 | +6.839 | +4.554 | 136 |
| Full · 28-day shift | +0.005671 | -10594.543 | 1960.71 | -0.000460 | +0.006131 | +0.026 | +6.500 | +4.527 | 137 |
| Full · on Soon | +0.000982 | -10603.682 | 1964.41 | +0.000525 | +0.000457 | -0.332 | +1.418 | +0.827 | 157 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.005670 | [-0.001252, +0.014142] | — | 1 | 3 | +0.006282 | +0.009745 |
| Earlier ridge | +0.006229 | [-0.000161, +0.012685] | — | 1 | 3 | +0.004328 | +0.002999 |
| Earlier CART | +0.006978 | [-0.001041, +0.015315] | — | 1 | 3 | +0.007023 | +0.004797 |
| Two-part ridge | +0.001273 | [-0.003576, +0.005515] | — | 1 | 3 | +0.003011 | +0.002803 |
| Two-part CART | +0.004134 | [+0.001015, +0.007522] | — | 1 | 4 | +0.004519 | +0.003770 |
| Two-part Makoto | +0.000857 | [-0.000443, +0.002383] | — | 1 | 3 | +0.000893 | +0.001362 |
| State ridge | +0.002053 | [-0.001082, +0.005611] | — | 1 | 3 | +0.001256 | +0.001082 |
| State CART | +0.002342 | [-0.003137, +0.008058] | — | 1 | 4 | +0.000720 | +0.001435 |
| State Makoto | +0.001250 | [-0.004188, +0.006714] | — | 1 | 3 | -0.000059 | +0.000468 |
| Half · masked | +0.000866 | [-0.000694, +0.002773] | — | 1 | 2 | +0.000903 | +0.001440 |
| Half · ridge | +0.000700 | [-0.000608, +0.002440] | — | 1 | 2 | +0.000729 | +0.001170 |
| Half · CART | -0.000051 | [-0.001294, +0.001472] | — | 0 | 1 | -0.000053 | +0.000188 |
| Half · 28-day shift | +0.000176 | [-0.001152, +0.001431] | — | 1 | 2 | +0.000183 | +0.000344 |
| Half · on Soon | +0.004855 | [-0.001924, +0.012893] | — | 1 | 3 | +0.005433 | +0.008472 |
| Full · masked | +0.000936 | [-0.000928, +0.003384] | — | 1 | 2 | +0.000975 | +0.001585 |
| Full · ridge | +0.000868 | [-0.001009, +0.003169] | — | 1 | 3 | +0.000904 | +0.001413 |
| Full · CART | -0.000482 | [-0.002920, +0.001955] | — | 0 | 1 | -0.000502 | -0.000382 |
| Full · Makoto | -0.000198 | [-0.001563, +0.001158] | — | 0 | 2 | -0.000206 | -0.000644 |
| Full · 28-day shift | -0.000000 | [-0.002581, +0.002366] | — | 0 | 1 | -0.000000 | -0.000028 |
| Full · on Soon | +0.004689 | [-0.002033, +0.012341] | — | 1 | 3 | +0.005260 | +0.007912 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 1459.90 | -8958.028 | 222.499978 | 5.287% | 126 |
| Earlier ridge | 1525.36 | -8949.429 | 222.246959 | 3.287% | 124 |
| Earlier CART | 1515.43 | -8951.625 | 222.268084 | 4.025% | 123 |
| Two-part ridge | 1523.84 | -8942.569 | 222.231739 | 4.372% | 124 |
| Two-part CART | 1530.07 | -8945.492 | 222.259187 | 3.796% | 125 |
| Two-part Makoto | 1526.73 | -8940.941 | 222.234202 | 3.801% | 123 |
| State ridge | 1504.27 | -8939.888 | 222.128587 | 4.401% | 123 |
| State CART | 1498.32 | -8940.778 | 222.114209 | 4.091% | 121 |
| State Makoto | 1500.96 | -8939.809 | 222.181895 | 3.742% | 121 |
| Half · masked | 1525.77 | -8940.954 | 222.245934 | 3.611% | 123 |
| Half · ridge | 1525.38 | -8940.767 | 222.251863 | 3.452% | 123 |
| Half · CART | 1524.83 | -8940.402 | 222.258566 | 3.394% | 123 |
| **Half · Makoto** | 1525.68 | -8940.166 | 222.238075 | 3.440% | 123 |
| Half · 28-day shift | 1525.93 | -8940.319 | 222.225677 | 3.703% | 124 |
| Half · on Soon | 1458.89 | -8957.413 | 222.503466 | 5.345% | 128 |
| Full · masked | 1524.85 | -8941.029 | 222.259478 | 3.409% | 123 |
| Full · ridge | 1524.42 | -8941.015 | 222.273590 | 3.428% | 123 |
| Full · CART | 1523.47 | -8940.469 | 222.291011 | 3.483% | 123 |
| Full · Makoto | 1525.41 | -8940.275 | 222.251049 | 3.524% | 124 |
| Full · 28-day shift | 1525.88 | -8940.465 | 222.223151 | 3.791% | 125 |
| Full · on Soon | 1458.62 | -8957.711 | 222.514446 | 5.597% | 128 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.261904 | [+0.183985, +0.350764] | +0.011956 | [+0.006604, +0.016820] |
| Earlier ridge | +0.008884 | [-0.046283, +0.098768] | +0.006201 | [+0.003225, +0.009365] |
| Earlier CART | +0.030009 | [-0.131884, +0.177355] | +0.007670 | [+0.004174, +0.011212] |
| Two-part ridge | -0.006336 | [-0.062317, +0.053635] | +0.001609 | [-0.000499, +0.003264] |
| Two-part CART | +0.021113 | [-0.083409, +0.096430] | +0.003565 | [+0.001208, +0.005415] |
| Two-part Makoto | -0.003873 | [-0.048456, +0.043659] | +0.000519 | [-0.000309, +0.001008] |
| State ridge | -0.109488 | [-0.267562, +0.099155] | -0.000186 | [-0.003358, +0.002784] |
| State CART | -0.123865 | [-0.268661, -0.000521] | +0.000410 | [-0.003799, +0.004293] |
| State Makoto | -0.056179 | [-0.300296, +0.062589] | -0.000239 | [-0.004792, +0.003487] |
| Half · masked | +0.007860 | [-0.029862, +0.059119] | +0.000528 | [-0.000555, +0.001192] |
| Half · ridge | +0.013789 | [-0.048264, +0.075089] | +0.000402 | [-0.000645, +0.001493] |
| Half · CART | +0.020491 | [-0.015361, +0.069747] | +0.000158 | [-0.000439, +0.001014] |
| Half · 28-day shift | -0.012398 | [-0.055818, +0.024589] | +0.000102 | [-0.001808, +0.001912] |
| Half · on Soon | +0.265391 | [+0.155946, +0.366418] | +0.011544 | [+0.006034, +0.016858] |
| Full · masked | +0.021403 | [-0.013418, +0.070241] | +0.000578 | [-0.000772, +0.001494] |
| Full · ridge | +0.035515 | [-0.038859, +0.110638] | +0.000569 | [-0.000739, +0.002293] |
| Full · CART | +0.052936 | [+0.006146, +0.101796] | +0.000203 | [-0.000840, +0.001593] |
| Full · Makoto | +0.012974 | [-0.038409, +0.063294] | +0.000073 | [-0.000373, +0.000879] |
| Full · 28-day shift | -0.014924 | [-0.055602, +0.019728] | +0.000200 | [-0.002720, +0.003316] |
| Full · on Soon | +0.276372 | [+0.134818, +0.407037] | +0.011744 | [+0.006193, +0.017379] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2026 | 1949 | +0.005670 | +0.000857 | +0.001250 | +0.000700 | -0.000051 | -0.003873 | +0.000519 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 368 | +0.008637 | +0.002492 | +0.002916 | +0.002237 | -0.000908 |
| -90° to 0° | 316 | +0.011516 | +0.000115 | -0.001929 | -0.000659 | -0.000636 |
| 0° to 90° | 135 | +0.042997 | -0.000425 | +0.009444 | -0.000215 | -0.000384 |
| 90° to 180° | 1130 | -0.001390 | +0.000686 | +0.000617 | +0.000689 | +0.000431 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 715,423 | 0.0000957 | 0.0001398 | 1 |
| 0.0001–0.001 | 4,394,402 | 0.0002423 | 0.0001820 | 8 |
| 0.001–0.01 | 770,445 | 0.0033025 | 0.0038939 | 30 |
| 0.01–0.1 | 389,163 | 0.0371416 | 0.0372595 | 145 |
| 0.1–1 | 223,117 | 0.3075059 | 0.3056692 | 682 |
| 1–5 | 25,283 | 1.8604378 | 1.7521655 | 443 |
| 5–10 | 1,266 | 6.7516631 | 7.1090047 | 90 |
| 10–25 | 386 | 14.6955060 | 13.7305699 | 53 |
| 25–50 | 93 | 34.3213498 | 33.3333333 | 31 |
| 50–100 | 22 | 62.6152571 | 50.0000000 | 11 |

### Extension 30 days revised

11 issues · 1,434,312 cell forecasts · 1,839 events · 1,305 occupied · 4 quarters

In the eligible set, 41 cell-issues were occupied. Two-part Makoto expected 40.45 and the selected correction expected 39.05.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -7901.247 | 1940.82 | -0.000000 | +0.000000 | +0.000 | +0.000 | +0.000 | 143 |
| Earlier ridge | +0.004368 | -7893.214 | 1923.46 | +0.000621 | +0.003747 | -5.785 | -3.539 | +17.357 | 141 |
| Earlier CART | +0.003802 | -7894.254 | 1926.35 | +0.000595 | +0.003208 | -2.450 | -5.027 | +14.470 | 144 |
| Two-part ridge | +0.002034 | -7897.506 | 1942.63 | -0.000180 | +0.002214 | -5.806 | +11.354 | -1.808 | 142 |
| Two-part CART | +0.000357 | -7900.590 | 1942.62 | +0.000090 | +0.000267 | -5.616 | +8.077 | -1.804 | 142 |
| Two-part Makoto | +0.001007 | -7899.394 | 1935.19 | +0.000216 | +0.000791 | -10.451 | +6.673 | +5.631 | 141 |
| State ridge | +0.004009 | -7893.873 | 1922.62 | +0.000580 | +0.003430 | -13.852 | +3.031 | +18.194 | 141 |
| State CART | +0.003600 | -7894.626 | 1922.74 | +0.000700 | +0.002900 | -14.181 | +2.721 | +18.081 | 141 |
| State Makoto | +0.004941 | -7892.160 | 1921.51 | +0.000670 | +0.004271 | -13.376 | +3.157 | +19.305 | 143 |
| Half · masked | +0.001161 | -7899.112 | 1933.10 | +0.000283 | +0.000878 | -11.480 | +5.899 | +7.716 | 141 |
| Half · ridge | +0.001707 | -7898.107 | 1933.12 | +0.000266 | +0.001441 | -11.654 | +7.091 | +7.702 | 141 |
| Half · CART | +0.002128 | -7897.333 | 1932.29 | +0.000326 | +0.001802 | -12.357 | +7.740 | +8.530 | 141 |
| **Half · Makoto** | +0.001908 | -7897.737 | 1932.63 | +0.000305 | +0.001603 | -12.292 | +7.612 | +8.190 | 141 |
| Half · 28-day shift | -0.000412 | -7902.004 | 1932.60 | +0.000276 | -0.000688 | -13.668 | +4.690 | +8.220 | 141 |
| Half · on Soon | +0.000871 | -7899.645 | 1938.31 | +0.000093 | +0.000778 | -1.841 | +0.939 | +2.504 | 142 |
| Full · masked | +0.001258 | -7898.933 | 1931.12 | +0.000344 | +0.000914 | -12.510 | +5.126 | +9.697 | 141 |
| Full · ridge | +0.002247 | -7897.114 | 1931.34 | +0.000307 | +0.001941 | -12.856 | +7.509 | +9.480 | 141 |
| Full · CART | +0.002802 | -7896.093 | 1930.21 | +0.000396 | +0.002406 | -14.263 | +8.807 | +10.610 | 141 |
| Full · Makoto | +0.002342 | -7896.940 | 1930.93 | +0.000363 | +0.001978 | -14.133 | +8.551 | +9.889 | 142 |
| Full · 28-day shift | -0.002204 | -7905.300 | 1930.69 | +0.000310 | -0.002514 | -16.884 | +2.707 | +10.124 | 142 |
| Full · on Soon | +0.001277 | -7898.897 | 1936.66 | +0.000153 | +0.001124 | -3.682 | +1.879 | +4.153 | 143 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.001908 | [-0.008015, +0.012191] | — | 1 | 3 | +0.004378 | +0.004791 |
| Earlier ridge | -0.002460 | [-0.012575, +0.008353] | — | 0 | 2 | -0.000415 | -0.003907 |
| Earlier CART | -0.001894 | [-0.014087, +0.010335] | — | 0 | 2 | +0.001232 | -0.006965 |
| Two-part ridge | -0.000126 | [-0.006730, +0.006141] | — | 0 | 3 | -0.000089 | +0.003331 |
| Two-part CART | +0.001551 | [-0.004398, +0.007650] | — | 1 | 3 | +0.001830 | +0.004581 |
| Two-part Makoto | +0.000901 | [-0.000703, +0.003504] | — | 1 | 4 | +0.000943 | +0.001090 |
| State ridge | -0.002101 | [-0.007507, +0.004068] | — | 0 | 2 | -0.001443 | -0.003451 |
| State CART | -0.001692 | [-0.009608, +0.006869] | — | 0 | 2 | +0.000782 | -0.003687 |
| State Makoto | -0.003033 | [-0.010099, +0.005032] | — | 0 | 2 | -0.000596 | -0.003745 |
| Half · masked | +0.000747 | [-0.001000, +0.003584] | — | 1 | 3 | +0.000782 | +0.000909 |
| Half · ridge | +0.000201 | [-0.000881, +0.001780] | — | 1 | 2 | +0.000211 | +0.000178 |
| Half · CART | -0.000220 | [-0.000772, +0.000246] | — | 0 | 2 | -0.000230 | -0.000302 |
| Half · 28-day shift | +0.002320 | [-0.000256, +0.007045] | — | 1 | 4 | +0.002429 | +0.002765 |
| Half · on Soon | +0.001037 | [-0.008634, +0.010751] | — | 1 | 3 | +0.003467 | +0.003798 |
| Full · masked | +0.000650 | [-0.001290, +0.003775] | — | 1 | 3 | +0.000681 | +0.000788 |
| Full · ridge | -0.000339 | [-0.001124, +0.000413] | — | 0 | 1 | -0.000355 | -0.000524 |
| Full · CART | -0.000894 | [-0.003802, +0.001026] | — | 0 | 1 | -0.000936 | -0.001179 |
| Full · Makoto | -0.000433 | [-0.002946, +0.001187] | — | 0 | 1 | -0.000454 | -0.000531 |
| Full · 28-day shift | +0.004112 | [+0.000310, +0.011073] | — | 1 | 4 | +0.004304 | +0.004927 |
| Full · on Soon | +0.000631 | [-0.009031, +0.010647] | — | 1 | 3 | +0.003041 | +0.003353 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 1326.88 | -6216.354 | 853.914599 | 5.313% | 113 |
| Earlier ridge | 1381.94 | -6210.402 | 853.148755 | 6.177% | 112 |
| Earlier CART | 1379.27 | -6205.767 | 853.116306 | 6.039% | 114 |
| Two-part ridge | 1321.21 | -6208.026 | 853.057270 | 4.309% | 113 |
| Two-part CART | 1326.55 | -6210.545 | 853.101176 | 4.434% | 113 |
| Two-part Makoto | 1323.81 | -6206.714 | 852.918088 | 5.387% | 112 |
| State ridge | 1341.15 | -6205.061 | 852.940922 | 4.579% | 112 |
| State CART | 1348.23 | -6210.036 | 853.335859 | 6.122% | 112 |
| State Makoto | 1346.38 | -6202.627 | 852.561770 | 5.954% | 114 |
| Half · masked | 1322.69 | -6206.489 | 852.876046 | 5.434% | 112 |
| Half · ridge | 1322.46 | -6206.514 | 852.875907 | 5.496% | 112 |
| Half · CART | 1322.28 | -6206.908 | 852.898670 | 5.437% | 112 |
| **Half · Makoto** | 1322.41 | -6207.003 | 852.870721 | 5.509% | 112 |
| Half · 28-day shift | 1322.20 | -6208.272 | 852.959666 | 5.412% | 112 |
| Half · on Soon | 1325.46 | -6216.642 | 853.878154 | 5.443% | 112 |
| Full · masked | 1321.62 | -6206.321 | 852.843228 | 5.451% | 112 |
| Full · ridge | 1321.30 | -6206.512 | 852.843373 | 5.490% | 112 |
| Full · CART | 1321.16 | -6207.624 | 852.942150 | 5.426% | 112 |
| Full · Makoto | 1321.46 | -6207.833 | 852.874233 | 5.539% | 113 |
| Full · 28-day shift | 1321.04 | -6210.298 | 853.023406 | 5.445% | 113 |
| Full · on Soon | 1324.50 | -6217.485 | 853.894243 | 5.452% | 113 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | +1.043878 | [+0.421879, +2.132378] | +0.007165 | [+0.005530, +0.008326] |
| Earlier ridge | +0.278034 | [-0.330398, +1.236947] | +0.002605 | [-0.001347, +0.009265] |
| Earlier CART | +0.245585 | [-0.338909, +1.673343] | -0.000947 | [-0.005580, +0.006862] |
| Two-part ridge | +0.186549 | [-0.041297, +0.787155] | +0.000784 | [-0.000565, +0.004158] |
| Two-part CART | +0.230455 | [+0.048707, +0.547348] | +0.002714 | [+0.001664, +0.004947] |
| Two-part Makoto | +0.047367 | [-0.064027, +0.203271] | -0.000221 | [-0.001740, +0.001609] |
| State ridge | +0.070201 | [-1.116016, +0.936446] | -0.001488 | [-0.004029, +0.001901] |
| State CART | +0.465138 | [-0.398080, +1.168140] | +0.002324 | [+0.000409, +0.003809] |
| State Makoto | -0.308951 | [-0.983701, +0.243292] | -0.003353 | [-0.006460, -0.001783] |
| Half · masked | +0.005325 | [-0.060332, +0.112038] | -0.000394 | [-0.001650, +0.001140] |
| Half · ridge | +0.005186 | [-0.040223, +0.074916] | -0.000374 | [-0.001053, +0.000632] |
| Half · CART | +0.027949 | [-0.057907, +0.103871] | -0.000073 | [-0.000883, +0.000401] |
| Half · 28-day shift | +0.088945 | [-0.065243, +0.291627] | +0.000973 | [-0.001366, +0.002891] |
| Half · on Soon | +1.007433 | [+0.464138, +1.944085] | +0.007386 | [+0.005248, +0.009814] |
| Full · masked | -0.027493 | [-0.077217, +0.034607] | -0.000522 | [-0.001516, +0.000720] |
| Full · ridge | -0.027348 | [-0.086606, +0.034115] | -0.000376 | [-0.001609, +0.000631] |
| Full · CART | +0.071429 | [-0.139994, +0.325137] | +0.000476 | [-0.001529, +0.002652] |
| Full · Makoto | +0.003512 | [-0.138372, +0.115681] | +0.000637 | [-0.001229, +0.002221] |
| Full · 28-day shift | +0.152685 | [-0.041884, +0.400200] | +0.002526 | [-0.000927, +0.005412] |
| Full · on Soon | +1.023522 | [+0.472718, +1.819694] | +0.008032 | [+0.004733, +0.011788] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2026 | 1839 | +0.001908 | +0.000901 | -0.003033 | +0.000201 | -0.000220 | +0.047367 | -0.000221 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 347 | +0.008359 | +0.003597 | +0.002984 | +0.001167 | -0.001131 |
| -90° to 0° | 303 | +0.008349 | +0.000416 | -0.000300 | -0.000190 | +0.000019 |
| 0° to 90° | 130 | +0.032695 | +0.000051 | +0.004866 | +0.000474 | +0.000567 |
| 90° to 180° | 1059 | -0.005828 | +0.000261 | -0.006755 | -0.000037 | -0.000086 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 0 | — | — | 0 |
| 0.0001–0.001 | 856,856 | 0.0004945 | 0.0003501 | 3 |
| 0.001–0.01 | 347,361 | 0.0031178 | 0.0034546 | 12 |
| 0.01–0.1 | 123,308 | 0.0344114 | 0.0348720 | 43 |
| 0.1–1 | 76,808 | 0.3650061 | 0.3541298 | 272 |
| 1–5 | 25,577 | 2.0609892 | 2.0839035 | 533 |
| 5–10 | 3,032 | 6.9708221 | 7.6187335 | 231 |
| 10–25 | 1,178 | 14.1871676 | 11.7996604 | 139 |
| 25–50 | 150 | 33.1642215 | 32.0000000 | 48 |
| 50–100 | 42 | 69.4981756 | 57.1428571 | 24 |

### Extension 30 days delayed

11 issues · 1,434,312 cell forecasts · 1,839 events · 1,305 occupied · 4 quarters

In the eligible set, 41 cell-issues were occupied. Two-part Makoto expected 38.44 and the selected correction expected 37.20.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -7901.247 | 1940.82 | -0.000000 | +0.000000 | +0.000 | +0.000 | +0.000 | 143 |
| Earlier ridge | +0.002667 | -7896.342 | 1922.38 | +0.000495 | +0.002172 | -5.334 | -8.202 | +18.441 | 141 |
| Earlier CART | -0.000077 | -7901.388 | 1925.34 | +0.000373 | -0.000450 | -3.235 | -12.382 | +15.476 | 144 |
| Two-part ridge | +0.001750 | -7898.028 | 1942.05 | -0.000205 | +0.001955 | -5.703 | +10.156 | -1.233 | 142 |
| Two-part CART | +0.000078 | -7901.104 | 1942.03 | +0.000057 | +0.000021 | -5.518 | +6.878 | -1.217 | 142 |
| Two-part Makoto | +0.000743 | -7899.879 | 1934.58 | +0.000183 | +0.000560 | -10.349 | +5.483 | +6.233 | 141 |
| State ridge | +0.003227 | -7895.311 | 1921.72 | +0.000503 | +0.002725 | -13.611 | +0.452 | +19.094 | 141 |
| State CART | +0.002797 | -7896.104 | 1921.88 | +0.000613 | +0.002184 | -13.939 | +0.142 | +18.940 | 141 |
| State Makoto | +0.004130 | -7893.651 | 1920.67 | +0.000591 | +0.003539 | -13.134 | +0.578 | +20.151 | 143 |
| Half · masked | +0.000839 | -7899.704 | 1932.61 | +0.000244 | +0.000595 | -11.379 | +4.710 | +8.211 | 141 |
| Half · ridge | +0.001432 | -7898.613 | 1932.63 | +0.000225 | +0.001207 | -11.459 | +5.901 | +8.192 | 141 |
| Half · CART | +0.001973 | -7897.618 | 1931.79 | +0.000257 | +0.001716 | -11.945 | +6.551 | +9.023 | 141 |
| **Half · Makoto** | +0.001525 | -7898.443 | 1932.29 | +0.000280 | +0.001245 | -12.146 | +6.423 | +8.527 | 141 |
| Half · 28-day shift | -0.000853 | -7902.815 | 1932.19 | +0.000213 | -0.001066 | -13.762 | +3.563 | +8.631 | 141 |
| Half · on Soon | +0.000770 | -7899.830 | 1938.54 | +0.000099 | +0.000671 | -1.796 | +0.939 | +2.273 | 142 |
| Full · masked | +0.000880 | -7899.627 | 1930.73 | +0.000300 | +0.000580 | -12.408 | +3.937 | +10.090 | 141 |
| Full · ridge | +0.001972 | -7897.620 | 1930.94 | +0.000259 | +0.001713 | -12.569 | +6.319 | +9.875 | 141 |
| Full · CART | +0.002882 | -7895.946 | 1929.59 | +0.000303 | +0.002579 | -13.541 | +7.618 | +11.224 | 141 |
| Full · Makoto | +0.001831 | -7897.880 | 1930.87 | +0.000354 | +0.001477 | -13.942 | +7.362 | +9.947 | 142 |
| Full · 28-day shift | -0.002815 | -7906.423 | 1930.46 | +0.000216 | -0.003031 | -17.175 | +1.643 | +10.356 | 142 |
| Full · on Soon | +0.001071 | -7899.277 | 1937.13 | +0.000173 | +0.000899 | -3.593 | +1.879 | +3.684 | 143 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.001525 | [-0.008378, +0.011733] | — | 1 | 3 | +0.004031 | +0.004840 |
| Earlier ridge | -0.001142 | [-0.011753, +0.009830] | — | 0 | 2 | +0.000816 | -0.003828 |
| Earlier CART | +0.001602 | [-0.011322, +0.014244] | — | 1 | 3 | +0.004656 | -0.003247 |
| Two-part ridge | -0.000226 | [-0.006792, +0.005927] | — | 0 | 3 | -0.000195 | +0.003193 |
| Two-part CART | +0.001447 | [-0.004495, +0.007532] | — | 1 | 3 | +0.001725 | +0.004454 |
| Two-part Makoto | +0.000781 | [-0.000907, +0.003400] | — | 1 | 4 | +0.000818 | +0.000940 |
| State ridge | -0.001703 | [-0.007404, +0.004617] | — | 0 | 2 | -0.001091 | -0.003592 |
| State CART | -0.001272 | [-0.009238, +0.007302] | — | 0 | 2 | +0.001158 | -0.003804 |
| State Makoto | -0.002605 | [-0.009946, +0.005550] | — | 0 | 2 | -0.000215 | -0.003846 |
| Half · masked | +0.000686 | [-0.001164, +0.003575] | — | 1 | 3 | +0.000718 | +0.000831 |
| Half · ridge | +0.000092 | [-0.001095, +0.001677] | — | 1 | 2 | +0.000097 | +0.000043 |
| Half · CART | -0.000448 | [-0.001030, +0.000031] | — | 0 | 1 | -0.000469 | -0.000613 |
| Half · 28-day shift | +0.002378 | [-0.000103, +0.007003] | — | 1 | 4 | +0.002489 | +0.002854 |
| Half · on Soon | +0.000755 | [-0.009033, +0.010463] | — | 1 | 3 | +0.003225 | +0.003984 |
| Full · masked | +0.000644 | [-0.001438, +0.003839] | — | 1 | 2 | +0.000674 | +0.000779 |
| Full · ridge | -0.000447 | [-0.001350, +0.000366] | — | 0 | 1 | -0.000468 | -0.000656 |
| Full · CART | -0.001358 | [-0.004555, +0.000449] | — | 0 | 1 | -0.001421 | -0.001819 |
| Full · Makoto | -0.000306 | [-0.002852, +0.001478] | — | 0 | 1 | -0.000320 | -0.000368 |
| Full · 28-day shift | +0.004340 | [+0.000677, +0.011074] | — | 1 | 4 | +0.004542 | +0.005247 |
| Full · on Soon | +0.000454 | [-0.009338, +0.010250] | — | 1 | 3 | +0.002910 | +0.003681 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 1326.88 | -6216.354 | 853.914599 | 5.313% | 113 |
| Earlier ridge | 1380.98 | -6211.966 | 853.516371 | 6.606% | 112 |
| Earlier CART | 1376.95 | -6210.242 | 853.817106 | 5.731% | 114 |
| Two-part ridge | 1321.89 | -6208.343 | 853.140953 | 3.975% | 113 |
| Two-part CART | 1327.23 | -6210.857 | 853.184109 | 4.591% | 113 |
| Two-part Makoto | 1324.49 | -6207.023 | 852.999295 | 5.369% | 112 |
| State ridge | 1343.40 | -6205.948 | 853.152445 | 4.487% | 112 |
| State CART | 1350.22 | -6211.168 | 853.568108 | 5.849% | 112 |
| State Makoto | 1348.60 | -6203.468 | 852.773309 | 6.377% | 114 |
| Half · masked | 1323.43 | -6206.863 | 852.964213 | 5.408% | 112 |
| Half · ridge | 1323.22 | -6206.808 | 852.953486 | 5.446% | 112 |
| Half · CART | 1323.02 | -6206.956 | 852.947126 | 5.418% | 112 |
| **Half · Makoto** | 1323.24 | -6207.438 | 852.969118 | 5.487% | 112 |
| Half · 28-day shift | 1322.99 | -6208.911 | 853.074915 | 5.386% | 112 |
| Half · on Soon | 1325.62 | -6216.766 | 853.892424 | 5.451% | 112 |
| Full · masked | 1322.41 | -6206.758 | 852.937797 | 5.436% | 112 |
| Full · ridge | 1322.12 | -6206.778 | 852.918228 | 5.492% | 112 |
| Full · CART | 1321.84 | -6207.258 | 852.937110 | 5.383% | 112 |
| Full · Makoto | 1322.45 | -6208.404 | 852.998658 | 5.494% | 113 |
| Full · 28-day shift | 1321.92 | -6211.256 | 853.177086 | 5.268% | 113 |
| Full · on Soon | 1324.82 | -6217.737 | 853.931198 | 5.448% | 113 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.945481 | [+0.016716, +2.309321] | +0.006831 | [+0.004375, +0.008470] |
| Earlier ridge | +0.547253 | [+0.242972, +1.371327] | +0.003469 | [+0.000646, +0.008227] |
| Earlier CART | +0.847988 | [+0.222476, +2.074340] | +0.002148 | [-0.002092, +0.011795] |
| Two-part ridge | +0.171835 | [-0.068152, +0.731513] | +0.000693 | [-0.000509, +0.004138] |
| Two-part CART | +0.214991 | [+0.051542, +0.549224] | +0.002619 | [+0.001682, +0.004853] |
| Two-part Makoto | +0.030177 | [-0.076391, +0.216672] | -0.000318 | [-0.001855, +0.001677] |
| State ridge | +0.183327 | [-0.979613, +1.028060] | -0.001142 | [-0.003426, +0.001711] |
| State CART | +0.598990 | [-0.287504, +1.277044] | +0.002858 | [+0.000833, +0.003913] |
| State Makoto | -0.195809 | [-1.005593, +0.370180] | -0.003043 | [-0.005990, -0.002160] |
| Half · masked | -0.004906 | [-0.102505, +0.136708] | -0.000441 | [-0.001738, +0.001269] |
| Half · ridge | -0.015633 | [-0.097173, +0.076022] | -0.000483 | [-0.001351, +0.000654] |
| Half · CART | -0.021992 | [-0.099275, +0.034431] | -0.000370 | [-0.001010, +0.000260] |
| Half · 28-day shift | +0.105797 | [-0.045806, +0.291981] | +0.001128 | [-0.000952, +0.003218] |
| Half · on Soon | +0.923306 | [+0.081938, +2.101217] | +0.007147 | [+0.004644, +0.009393] |
| Full · masked | -0.031321 | [-0.123720, +0.069741] | -0.000522 | [-0.001578, +0.000907] |
| Full · ridge | -0.050891 | [-0.146830, +0.032553] | -0.000506 | [-0.001844, +0.000539] |
| Full · CART | -0.032008 | [-0.209142, +0.171503] | -0.000138 | [-0.001600, +0.001495] |
| Full · Makoto | +0.029540 | [-0.154191, +0.134529] | +0.000740 | [-0.001325, +0.002340] |
| Full · 28-day shift | +0.207968 | [-0.009708, +0.417756] | +0.002926 | [-0.000002, +0.005267] |
| Full · on Soon | +0.962080 | [+0.203305, +1.954583] | +0.007892 | [+0.005074, +0.011384] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2026 | 1839 | +0.001525 | +0.000781 | -0.002605 | +0.000092 | -0.000448 | +0.030177 | -0.000318 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 347 | +0.008534 | +0.003409 | +0.002532 | +0.001092 | -0.001323 |
| -90° to 0° | 303 | +0.009171 | +0.000636 | -0.000623 | -0.000054 | -0.000534 |
| 0° to 90° | 130 | +0.032423 | +0.000049 | +0.005219 | +0.000472 | +0.000567 |
| 90° to 180° | 1059 | -0.006753 | +0.000052 | -0.005817 | -0.000240 | -0.000262 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 0 | — | — | 0 |
| 0.0001–0.001 | 856,856 | 0.0004945 | 0.0003501 | 3 |
| 0.001–0.01 | 347,375 | 0.0031178 | 0.0034545 | 12 |
| 0.01–0.1 | 123,301 | 0.0344117 | 0.0348740 | 43 |
| 0.1–1 | 76,780 | 0.3650059 | 0.3542589 | 272 |
| 1–5 | 25,582 | 2.0600273 | 2.0834962 | 533 |
| 5–10 | 3,043 | 6.9687517 | 7.5911929 | 231 |
| 10–25 | 1,185 | 14.1989051 | 11.7299578 | 139 |
| 25–50 | 148 | 33.1990952 | 32.4324324 | 48 |
| 50–100 | 42 | 69.1564944 | 57.1428571 | 24 |

## [Development 2010–13](dev.json)

### Dev 1 day revised

1,461 issues · 190,502,712 cell forecasts · 8,406 events · 6,838 occupied · 16 quarters

In the eligible set, 176 cell-issues were occupied. Two-part Makoto expected 185.13 and the selected correction expected 175.01.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -58392.990 | 8952.90 | +0.000000 | -0.000000 | +0.000 | +0.000 | +0.000 | 675 |
| Earlier ridge | -0.002439 | -58413.493 | 9120.98 | -0.000541 | -0.001898 | +160.873 | -13.292 | -168.083 | 671 |
| Earlier CART | -0.003261 | -58420.403 | 9115.50 | +0.000418 | -0.003679 | +148.988 | -13.792 | -162.609 | 680 |
| Two-part ridge | -0.003758 | -58424.583 | 8946.65 | +0.001983 | -0.005742 | +11.867 | -49.703 | +6.244 | 674 |
| Two-part CART | -0.005037 | -58435.331 | 8965.70 | +0.001738 | -0.006775 | +27.263 | -56.802 | -12.802 | 665 |
| Two-part Makoto | -0.005130 | -58436.112 | 8920.64 | +0.002290 | -0.007420 | -11.520 | -63.858 | +32.255 | 671 |
| State ridge | -0.003613 | -58423.360 | 8794.33 | +0.002653 | -0.006266 | -95.578 | -93.358 | +158.566 | 663 |
| State CART | -0.005964 | -58443.124 | 8773.59 | +0.003342 | -0.009306 | -119.667 | -109.776 | +179.309 | 665 |
| State Makoto | -0.005683 | -58440.762 | 8774.52 | +0.002791 | -0.008474 | -121.215 | -104.930 | +178.373 | 664 |
| Half · masked | -0.005374 | -58438.165 | 8914.16 | +0.002246 | -0.007620 | -15.597 | -68.312 | +38.734 | 672 |
| Half · ridge | -0.005375 | -58438.176 | 8912.53 | +0.002336 | -0.007712 | -15.345 | -70.204 | +40.363 | 672 |
| Half · CART | -0.005076 | -58435.658 | 8909.22 | +0.002374 | -0.007450 | -18.358 | -67.985 | +43.675 | 672 |
| **Half · Makoto** | -0.004966 | -58434.737 | 8904.61 | +0.002437 | -0.007404 | -20.187 | -69.842 | +48.282 | 672 |
| Half · 28-day shift | -0.005362 | -58438.061 | 8913.66 | +0.002323 | -0.007685 | -17.879 | -66.424 | +39.232 | 669 |
| Half · on Soon | +0.000439 | -58389.300 | 8934.55 | +0.000217 | +0.000221 | -8.667 | -5.984 | +18.341 | 676 |
| Full · masked | -0.005742 | -58441.257 | 8908.72 | +0.002192 | -0.007934 | -19.675 | -72.767 | +44.175 | 668 |
| Full · ridge | -0.006204 | -58445.144 | 8909.33 | +0.002328 | -0.008533 | -19.171 | -76.550 | +43.566 | 670 |
| Full · CART | -0.006008 | -58443.494 | 8906.09 | +0.002382 | -0.008390 | -25.197 | -72.112 | +46.805 | 670 |
| Full · Makoto | -0.005658 | -58440.550 | 8895.78 | +0.002502 | -0.008160 | -28.854 | -75.825 | +57.120 | 672 |
| Full · 28-day shift | -0.006369 | -58446.526 | 8913.20 | +0.002284 | -0.008653 | -24.237 | -68.991 | +39.692 | 670 |
| Full · on Soon | -0.000096 | -58393.798 | 8924.40 | +0.000325 | -0.000421 | -17.334 | -11.968 | +28.494 | 675 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | -0.004966 | [-0.014578, +0.004018] | [-0.009405, +0.001874] | 2 | 2 | -0.002474 | +0.001981 |
| Earlier ridge | -0.002527 | [-0.008864, +0.003423] | [-0.007056, +0.004452] | 2 | 2 | -0.000372 | +0.003752 |
| Earlier CART | -0.001705 | [-0.008852, +0.004895] | [-0.005234, +0.003733] | 2 | 2 | +0.000352 | +0.004678 |
| Two-part ridge | -0.001208 | [-0.003276, +0.000843] | [-0.001319, -0.001136] | 1 | 3 | -0.000357 | -0.000283 |
| Two-part CART | +0.000071 | [-0.002599, +0.002564] | [-0.000113, +0.000353] | 2 | 3 | +0.001171 | +0.001026 |
| Two-part Makoto | +0.000164 | [-0.000590, +0.000942] | [-0.000254, +0.000435] | 3 | 3 | +0.000171 | +0.000109 |
| State ridge | -0.001353 | [-0.003196, +0.000449] | [-0.001927, -0.000469] | 1 | 0 | -0.001192 | -0.002632 |
| State CART | +0.000998 | [-0.002303, +0.004133] | [+0.000216, +0.002202] | 2 | 2 | +0.000556 | -0.002073 |
| State Makoto | +0.000717 | [-0.002159, +0.003655] | [+0.000451, +0.001126] | 2 | 2 | +0.000731 | -0.001953 |
| Half · masked | +0.000408 | [-0.000203, +0.001059] | [+0.000304, +0.000475] | 4 | 4 | +0.000427 | +0.000256 |
| Half · ridge | +0.000409 | [+0.000004, +0.000845] | [+0.000340, +0.000515] | 4 | 3 | +0.000428 | +0.000504 |
| Half · CART | +0.000110 | [-0.000464, +0.000688] | [+0.000093, +0.000136] | 2 | 3 | +0.000115 | +0.000190 |
| Half · 28-day shift | +0.000395 | [-0.000556, +0.001356] | [+0.000113, +0.000579] | 3 | 4 | +0.000414 | +0.000317 |
| Half · on Soon | -0.005405 | [-0.015159, +0.003494] | [-0.010319, +0.002167] | 2 | 2 | -0.002934 | +0.001633 |
| Full · masked | +0.000776 | [+0.000053, +0.001585] | [+0.000669, +0.000941] | 4 | 4 | +0.000812 | +0.000517 |
| Full · ridge | +0.001238 | [+0.000292, +0.002387] | [+0.000814, +0.001892] | 4 | 3 | +0.001296 | +0.001584 |
| Full · CART | +0.001042 | [+0.000083, +0.002161] | [+0.000670, +0.001614] | 3 | 4 | +0.001090 | +0.001398 |
| Full · Makoto | +0.000692 | [-0.000031, +0.001526] | [+0.000478, +0.001021] | 4 | 2 | +0.000724 | +0.000849 |
| Full · 28-day shift | +0.001402 | [+0.000030, +0.002901] | [+0.001161, +0.001559] | 4 | 4 | +0.001468 | +0.001470 |
| Full · on Soon | -0.004870 | [-0.014693, +0.004163] | [-0.010162, +0.003285] | 2 | 2 | -0.002374 | +0.002371 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 7276.54 | -50844.306 | 34.851988 | 6.502% | 571 |
| Earlier ridge | 7426.11 | -50836.077 | 34.840255 | 9.562% | 565 |
| Earlier CART | 7415.68 | -50841.096 | 34.844633 | 9.233% | 572 |
| Two-part ridge | 7214.96 | -50824.149 | 34.850824 | 7.240% | 567 |
| Two-part CART | 7270.72 | -50824.621 | 34.849087 | 7.992% | 558 |
| Two-part Makoto | 7223.99 | -50826.154 | 34.851930 | 7.536% | 564 |
| State ridge | 7368.42 | -50839.928 | 34.828470 | 8.245% | 557 |
| State CART | 7352.51 | -50844.093 | 34.836586 | 8.112% | 559 |
| State Makoto | 7390.64 | -50837.665 | 34.836310 | 8.371% | 558 |
| Half · masked | 7220.75 | -50826.585 | 34.853151 | 7.493% | 565 |
| Half · ridge | 7219.96 | -50825.372 | 34.852006 | 7.593% | 565 |
| Half · CART | 7216.81 | -50825.262 | 34.851750 | 7.517% | 565 |
| **Half · Makoto** | 7213.87 | -50823.978 | 34.851791 | 7.455% | 565 |
| Half · 28-day shift | 7219.26 | -50827.592 | 34.852559 | 7.502% | 563 |
| Half · on Soon | 7264.49 | -50838.465 | 34.847504 | 6.286% | 571 |
| Full · masked | 7218.03 | -50827.670 | 34.854896 | 7.528% | 563 |
| Full · ridge | 7219.42 | -50828.316 | 34.853084 | 7.636% | 563 |
| Full · CART | 7216.01 | -50830.979 | 34.852815 | 7.639% | 563 |
| Full · Makoto | 7208.87 | -50827.303 | 34.853387 | 7.533% | 565 |
| Full · 28-day shift | 7219.75 | -50834.345 | 34.853762 | 7.535% | 564 |
| Full · on Soon | 7258.14 | -50839.313 | 34.845819 | 6.211% | 570 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.000197 | [-0.028086, +0.028772] | +0.002973 | [-0.003335, +0.009945] |
| Earlier ridge | -0.011535 | [-0.026182, +0.001804] | +0.001769 | [-0.002215, +0.005746] |
| Earlier CART | -0.007158 | [-0.019628, +0.002973] | +0.002503 | [-0.001624, +0.006314] |
| Two-part ridge | -0.000966 | [-0.005689, +0.004892] | +0.000025 | [-0.001435, +0.001580] |
| Two-part CART | -0.002704 | [-0.008463, +0.004019] | +0.000094 | [-0.001084, +0.001453] |
| Two-part Makoto | +0.000139 | [-0.003632, +0.004302] | +0.000318 | [-0.000283, +0.000920] |
| State ridge | -0.023321 | [-0.047003, -0.000438] | +0.002333 | [-0.000096, +0.005124] |
| State CART | -0.015205 | [-0.038815, +0.008427] | +0.002942 | [+0.000267, +0.006081] |
| State Makoto | -0.015481 | [-0.037204, +0.006217] | +0.002002 | [-0.000400, +0.004849] |
| Half · masked | +0.001360 | [-0.001209, +0.004041] | +0.000381 | [-0.000239, +0.000983] |
| Half · ridge | +0.000215 | [-0.001343, +0.001610] | +0.000204 | [-0.000312, +0.000702] |
| Half · CART | -0.000041 | [-0.001548, +0.001472] | +0.000188 | [-0.000242, +0.000652] |
| Half · 28-day shift | +0.000769 | [-0.001870, +0.003810] | +0.000529 | [+0.000006, +0.001056] |
| Half · on Soon | -0.004287 | [-0.031584, +0.023160] | +0.002119 | [-0.003878, +0.008736] |
| Full · masked | +0.003106 | [+0.000459, +0.006678] | +0.000540 | [-0.000149, +0.001258] |
| Full · ridge | +0.001293 | [-0.001175, +0.003954] | +0.000635 | [-0.000089, +0.001344] |
| Full · CART | +0.001024 | [-0.001144, +0.004151] | +0.001024 | [+0.000162, +0.001922] |
| Full · Makoto | +0.001597 | [-0.001671, +0.004990] | +0.000486 | [-0.000059, +0.001037] |
| Full · 28-day shift | +0.001971 | [-0.001045, +0.005284] | +0.001516 | [+0.000667, +0.002334] |
| Full · on Soon | -0.005972 | [-0.033247, +0.020248] | +0.002243 | [-0.003583, +0.008756] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2010 | 2397 | -0.015684 | +0.000823 | +0.002797 | +0.000493 | +0.000521 | +0.000407 | +0.000510 |
| 2011 | 2701 | -0.004511 | +0.000132 | -0.001671 | +0.000194 | -0.000290 | -0.001145 | +0.000261 |
| 2012 | 1698 | +0.003559 | +0.000228 | -0.001081 | +0.000139 | +0.000334 | +0.000052 | +0.000365 |
| 2013 | 1610 | +0.001236 | -0.000833 | +0.003522 | +0.000930 | -0.000069 | +0.001244 | +0.000072 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 1580 | +0.009828 | -0.000749 | -0.001276 | +0.001523 | -0.000005 |
| -90° to 0° | 1478 | -0.022988 | +0.000520 | +0.001335 | -0.000068 | +0.000097 |
| 0° to 90° | 643 | +0.002136 | +0.000999 | -0.003799 | +0.000886 | +0.000667 |
| 90° to 180° | 4705 | -0.005244 | +0.000244 | +0.001809 | +0.000120 | +0.000076 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 143,355,798 | 0.0000259 | 0.0000181 | 26 |
| 0.0001–0.001 | 24,705,714 | 0.0003336 | 0.0003521 | 87 |
| 0.001–0.01 | 13,224,763 | 0.0035955 | 0.0036371 | 481 |
| 0.01–0.1 | 7,839,901 | 0.0331856 | 0.0286738 | 2248 |
| 0.1–1 | 1,341,599 | 0.2118440 | 0.2078863 | 2789 |
| 1–5 | 30,264 | 1.8499802 | 1.7677769 | 535 |
| 5–10 | 2,647 | 6.8705380 | 7.1023801 | 188 |
| 10–25 | 1,495 | 15.2386357 | 16.2541806 | 243 |
| 25–50 | 435 | 33.9123186 | 37.9310345 | 165 |
| 50–100 | 96 | 60.3547671 | 79.1666667 | 76 |

### Dev 1 day delayed

1,461 issues · 190,502,712 cell forecasts · 8,406 events · 6,838 occupied · 16 quarters

In the eligible set, 163 cell-issues were occupied. Two-part Makoto expected 174.12 and the selected correction expected 162.62.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -58392.990 | 8952.90 | +0.000000 | -0.000000 | +0.000 | +0.000 | +0.000 | 675 |
| Earlier ridge | -0.005300 | -58437.546 | 9117.48 | -0.000934 | -0.004366 | +161.962 | -41.935 | -164.583 | 671 |
| Earlier CART | -0.005322 | -58437.729 | 9121.24 | +0.000633 | -0.005955 | +159.463 | -35.861 | -168.341 | 679 |
| Two-part ridge | -0.006452 | -58447.223 | 8940.45 | +0.001594 | -0.008045 | +12.182 | -78.857 | +12.442 | 674 |
| Two-part CART | -0.007785 | -58458.429 | 8960.42 | +0.001308 | -0.009093 | +27.584 | -85.495 | -7.528 | 667 |
| Two-part Makoto | -0.007827 | -58458.787 | 8914.53 | +0.001845 | -0.009673 | -11.350 | -92.808 | +38.361 | 673 |
| State ridge | -0.006572 | -58448.232 | 8790.91 | +0.002144 | -0.008716 | -95.041 | -122.185 | +161.983 | 664 |
| State CART | -0.008999 | -58468.636 | 8770.81 | +0.002787 | -0.011786 | -119.130 | -138.603 | +182.087 | 665 |
| State Makoto | -0.008688 | -58466.024 | 8771.50 | +0.002244 | -0.010933 | -120.677 | -133.757 | +181.400 | 664 |
| Half · masked | -0.008073 | -58460.852 | 8908.66 | +0.001796 | -0.009869 | -15.029 | -97.073 | +44.240 | 673 |
| Half · ridge | -0.007925 | -58459.611 | 8906.24 | +0.001875 | -0.009800 | -15.410 | -97.869 | +46.659 | 673 |
| Half · CART | -0.007803 | -58458.579 | 8900.75 | +0.001916 | -0.009719 | -19.745 | -97.993 | +52.149 | 672 |
| **Half · Makoto** | -0.007759 | -58458.215 | 8898.13 | +0.001941 | -0.009700 | -21.499 | -98.490 | +54.764 | 672 |
| Half · 28-day shift | -0.008134 | -58461.368 | 8905.24 | +0.001893 | -0.010027 | -20.156 | -95.883 | +47.660 | 672 |
| Half · on Soon | +0.000373 | -58389.851 | 8933.93 | +0.000140 | +0.000233 | -10.149 | -5.683 | +18.970 | 676 |
| Full · masked | -0.008431 | -58463.857 | 8903.72 | +0.001740 | -0.010171 | -18.709 | -101.338 | +49.180 | 669 |
| Full · ridge | -0.008436 | -58463.899 | 8901.40 | +0.001872 | -0.010307 | -19.470 | -102.931 | +51.492 | 671 |
| Full · CART | -0.008566 | -58464.996 | 8893.58 | +0.001931 | -0.010497 | -28.140 | -103.178 | +59.312 | 670 |
| Full · Makoto | -0.008342 | -58463.115 | 8887.20 | +0.001990 | -0.010332 | -31.648 | -104.173 | +65.695 | 672 |
| Full · 28-day shift | -0.009003 | -58468.669 | 8900.66 | +0.001886 | -0.010889 | -28.961 | -98.957 | +52.239 | 672 |
| Full · on Soon | +0.000003 | -58392.969 | 8921.21 | +0.000217 | -0.000215 | -20.298 | -11.365 | +31.684 | 675 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | -0.007759 | [-0.017244, +0.001364] | [-0.011172, -0.002500] | 1 | 2 | -0.005047 | +0.000580 |
| Earlier ridge | -0.002459 | [-0.008791, +0.003409] | [-0.007183, +0.004822] | 2 | 2 | -0.000268 | +0.003834 |
| Earlier CART | -0.002437 | [-0.009555, +0.004335] | [-0.006400, +0.003670] | 2 | 2 | -0.000147 | +0.004117 |
| Two-part ridge | -0.001308 | [-0.003407, +0.000740] | [-0.001396, -0.001172] | 1 | 2 | -0.000439 | -0.000404 |
| Two-part CART | +0.000025 | [-0.002638, +0.002493] | [-0.000304, +0.000534] | 3 | 2 | +0.001116 | +0.000936 |
| Two-part Makoto | +0.000068 | [-0.000665, +0.000708] | [-0.000108, +0.000183] | 3 | 3 | +0.000071 | -0.000031 |
| State ridge | -0.001188 | [-0.003044, +0.000638] | [-0.001911, -0.000073] | 1 | 1 | -0.001054 | -0.002665 |
| State CART | +0.001240 | [-0.002123, +0.004460] | [+0.000281, +0.002718] | 2 | 3 | +0.000753 | -0.002062 |
| State Makoto | +0.000929 | [-0.002059, +0.003952] | [+0.000541, +0.001526] | 2 | 2 | +0.000905 | -0.001994 |
| Half · masked | +0.000314 | [-0.000294, +0.000963] | [+0.000251, +0.000410] | 3 | 3 | +0.000328 | +0.000105 |
| Half · ridge | +0.000166 | [-0.000282, +0.000631] | [+0.000131, +0.000189] | 4 | 3 | +0.000174 | +0.000172 |
| Half · CART | +0.000043 | [-0.000486, +0.000598] | [+0.000021, +0.000058] | 2 | 3 | +0.000045 | +0.000053 |
| Half · 28-day shift | +0.000375 | [-0.000504, +0.001223] | [+0.000124, +0.000538] | 3 | 3 | +0.000393 | +0.000268 |
| Half · on Soon | -0.008133 | [-0.017920, +0.001095] | [-0.011855, -0.002397] | 1 | 2 | -0.005438 | +0.000352 |
| Full · masked | +0.000671 | [-0.000069, +0.001533] | [+0.000457, +0.001001] | 4 | 4 | +0.000702 | +0.000343 |
| Full · ridge | +0.000676 | [-0.000061, +0.001548] | [+0.000618, +0.000766] | 4 | 3 | +0.000708 | +0.000852 |
| Full · CART | +0.000807 | [-0.000208, +0.001950] | [+0.000711, +0.000954] | 4 | 4 | +0.000844 | +0.001024 |
| Full · Makoto | +0.000583 | [-0.000075, +0.001433] | [+0.000501, +0.000709] | 3 | 2 | +0.000610 | +0.000748 |
| Full · 28-day shift | +0.001244 | [+0.000078, +0.002560] | [+0.000863, +0.001490] | 4 | 4 | +0.001302 | +0.001252 |
| Full · on Soon | -0.007762 | [-0.017929, +0.001549] | [-0.011730, -0.001646] | 1 | 1 | -0.005050 | +0.000934 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 7276.54 | -50844.306 | 34.851988 | 6.502% | 571 |
| Earlier ridge | 7430.36 | -50840.633 | 34.841514 | 9.654% | 565 |
| Earlier CART | 7429.39 | -50841.237 | 34.840742 | 9.382% | 572 |
| Two-part ridge | 7219.16 | -50828.731 | 34.852540 | 7.568% | 567 |
| Two-part CART | 7275.00 | -50829.249 | 34.850697 | 8.364% | 560 |
| Two-part Makoto | 7228.09 | -50830.613 | 34.853789 | 7.711% | 566 |
| State ridge | 7386.83 | -50845.475 | 34.832992 | 8.727% | 558 |
| State CART | 7370.43 | -50849.023 | 34.839646 | 8.476% | 559 |
| State Makoto | 7401.61 | -50844.895 | 34.838837 | 8.560% | 558 |
| Half · masked | 7225.01 | -50830.834 | 34.854934 | 7.741% | 566 |
| Half · ridge | 7223.06 | -50829.263 | 34.854208 | 7.755% | 566 |
| Half · CART | 7218.67 | -50829.201 | 34.855068 | 7.696% | 565 |
| **Half · Makoto** | 7216.59 | -50828.838 | 34.854756 | 7.654% | 565 |
| Half · 28-day shift | 7221.31 | -50832.442 | 34.854278 | 7.645% | 565 |
| Half · on Soon | 7262.84 | -50839.357 | 34.849170 | 6.261% | 571 |
| Full · masked | 7222.42 | -50831.665 | 34.856554 | 7.764% | 564 |
| Full · ridge | 7220.51 | -50830.550 | 34.855438 | 7.722% | 564 |
| Full · CART | 7214.24 | -50832.971 | 34.857397 | 7.751% | 563 |
| Full · Makoto | 7209.12 | -50831.306 | 34.856919 | 7.623% | 565 |
| Full · 28-day shift | 7218.24 | -50838.076 | 34.855244 | 7.660% | 565 |
| Full · on Soon | 7253.69 | -50839.475 | 34.849003 | 6.145% | 570 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | -0.002768 | [-0.030800, +0.026318] | +0.002262 | [-0.004050, +0.009518] |
| Earlier ridge | -0.013242 | [-0.026920, -0.001343] | +0.001725 | [-0.002170, +0.005516] |
| Earlier CART | -0.014014 | [-0.029570, -0.000629] | +0.001813 | [-0.002263, +0.005855] |
| Two-part ridge | -0.002216 | [-0.005967, +0.001689] | -0.000016 | [-0.001421, +0.001435] |
| Two-part CART | -0.004059 | [-0.008556, +0.000609] | +0.000060 | [-0.001051, +0.001240] |
| Two-part Makoto | -0.000967 | [-0.003672, +0.001265] | +0.000260 | [-0.000304, +0.000844] |
| State ridge | -0.021764 | [-0.042589, -0.002193] | +0.002433 | [+0.000013, +0.005278] |
| State CART | -0.015110 | [-0.036334, +0.005132] | +0.002952 | [+0.000147, +0.006269] |
| State Makoto | -0.015919 | [-0.035065, +0.003121] | +0.002348 | [-0.000129, +0.005235] |
| Half · masked | +0.000178 | [-0.002092, +0.002338] | +0.000292 | [-0.000361, +0.000987] |
| Half · ridge | -0.000548 | [-0.001784, +0.000756] | +0.000062 | [-0.000430, +0.000593] |
| Half · CART | +0.000312 | [-0.000894, +0.001792] | +0.000053 | [-0.000422, +0.000533] |
| Half · 28-day shift | -0.000478 | [-0.001891, +0.000659] | +0.000527 | [+0.000125, +0.001014] |
| Half · on Soon | -0.005586 | [-0.034604, +0.023645] | +0.001538 | [-0.004791, +0.008625] |
| Full · masked | +0.001798 | [-0.001402, +0.005773] | +0.000413 | [-0.000398, +0.001274] |
| Full · ridge | +0.000682 | [-0.001569, +0.003301] | +0.000250 | [-0.000440, +0.000963] |
| Full · CART | +0.002641 | [-0.000696, +0.007014] | +0.000604 | [-0.000311, +0.001521] |
| Full · Makoto | +0.002163 | [+0.000019, +0.004892] | +0.000361 | [-0.000207, +0.000916] |
| Full · 28-day shift | +0.000488 | [-0.001746, +0.003101] | +0.001351 | [+0.000823, +0.001968] |
| Full · on Soon | -0.005753 | [-0.035708, +0.023844] | +0.001556 | [-0.004969, +0.008672] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2010 | 2397 | -0.017151 | +0.000390 | +0.002641 | +0.000317 | +0.000361 | -0.003003 | +0.000291 |
| 2011 | 2701 | -0.006388 | +0.000016 | -0.001382 | +0.000079 | -0.000209 | -0.000904 | +0.000041 |
| 2012 | 1698 | +0.001556 | +0.000559 | -0.000555 | +0.000163 | +0.000248 | +0.000077 | +0.000690 |
| 2013 | 1610 | -0.005903 | -0.000842 | +0.003821 | +0.000092 | -0.000223 | -0.000039 | +0.000082 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 1580 | +0.005612 | -0.001215 | -0.001616 | +0.000448 | -0.000243 |
| -90° to 0° | 1478 | -0.026727 | +0.000736 | +0.001731 | -0.000185 | +0.000039 |
| 0° to 90° | 643 | +0.001272 | +0.000860 | -0.003796 | +0.000698 | +0.000479 |
| 90° to 180° | 4705 | -0.007526 | +0.000181 | +0.002178 | +0.000109 | +0.000081 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 143,431,306 | 0.0000258 | 0.0000181 | 26 |
| 0.0001–0.001 | 24,656,282 | 0.0003337 | 0.0003529 | 87 |
| 0.001–0.01 | 13,210,022 | 0.0035950 | 0.0036336 | 480 |
| 0.01–0.1 | 7,830,622 | 0.0332304 | 0.0287461 | 2251 |
| 0.1–1 | 1,339,142 | 0.2126479 | 0.2086411 | 2794 |
| 1–5 | 30,708 | 1.8467700 | 1.7324476 | 532 |
| 5–10 | 2,685 | 6.8899164 | 7.2998138 | 196 |
| 10–25 | 1,424 | 15.2734968 | 16.5028090 | 235 |
| 25–50 | 420 | 33.6388951 | 37.1428571 | 156 |
| 50–100 | 101 | 61.0501831 | 80.1980198 | 81 |

### Dev 7 days revised

208 issues · 27,121,536 cell forecasts · 8,377 events · 6,232 occupied · 16 quarters

In the eligible set, 145 cell-issues were occupied. Two-part Makoto expected 154.76 and the selected correction expected 147.99.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -46242.754 | 8968.72 | +0.000000 | -0.000000 | +0.000 | +0.000 | +0.000 | 760 |
| Earlier ridge | -0.012775 | -46349.768 | 9124.19 | -0.001790 | -0.010985 | +80.937 | -32.479 | -155.473 | 765 |
| Earlier CART | -0.010289 | -46328.942 | 9168.18 | -0.001030 | -0.009259 | +92.289 | +20.987 | -199.465 | 781 |
| Two-part ridge | -0.008627 | -46315.025 | 8961.58 | +0.002235 | -0.010862 | -24.300 | -55.113 | +7.142 | 760 |
| Two-part CART | -0.009887 | -46325.576 | 8957.56 | +0.002264 | -0.012151 | -22.007 | -71.972 | +11.156 | 757 |
| Two-part Makoto | -0.009840 | -46325.185 | 8921.47 | +0.002804 | -0.012644 | -55.191 | -74.492 | +47.251 | 762 |
| State ridge | -0.010577 | -46331.353 | 8818.23 | +0.002824 | -0.013401 | -121.464 | -117.619 | +150.483 | 755 |
| State CART | -0.013158 | -46352.981 | 8810.93 | +0.003683 | -0.016841 | -129.659 | -138.355 | +157.786 | 754 |
| State Makoto | -0.012814 | -46350.096 | 8805.11 | +0.003121 | -0.015935 | -136.266 | -134.689 | +163.612 | 757 |
| Half · masked | -0.009666 | -46323.725 | 8916.16 | +0.002929 | -0.012595 | -56.532 | -76.994 | +52.555 | 761 |
| Half · ridge | -0.009465 | -46322.046 | 8914.16 | +0.002931 | -0.012396 | -55.746 | -78.105 | +54.559 | 760 |
| Half · CART | -0.009467 | -46322.056 | 8905.47 | +0.002995 | -0.012461 | -64.661 | -77.890 | +63.250 | 764 |
| **Half · Makoto** | -0.009272 | -46320.428 | 8906.60 | +0.003077 | -0.012349 | -60.695 | -79.099 | +62.120 | 762 |
| Half · 28-day shift | -0.009859 | -46325.338 | 8914.76 | +0.002855 | -0.012714 | -59.607 | -76.932 | +53.955 | 762 |
| Half · on Soon | +0.000636 | -46237.427 | 8953.28 | +0.000296 | +0.000339 | -5.505 | -4.607 | +15.438 | 759 |
| Full · masked | -0.009572 | -46322.940 | 8911.53 | +0.003037 | -0.012609 | -57.874 | -79.496 | +57.184 | 760 |
| Full · ridge | -0.009389 | -46321.403 | 8909.35 | +0.003018 | -0.012406 | -56.302 | -81.718 | +59.370 | 760 |
| Full · CART | -0.009775 | -46324.641 | 8895.18 | +0.003125 | -0.012900 | -74.131 | -81.289 | +73.533 | 764 |
| Full · Makoto | -0.009319 | -46320.819 | 8896.88 | +0.003260 | -0.012580 | -66.200 | -83.707 | +71.841 | 766 |
| Full · 28-day shift | -0.010318 | -46329.191 | 8911.76 | +0.002862 | -0.013180 | -64.024 | -79.372 | +56.958 | 763 |
| Full · on Soon | +0.000627 | -46237.502 | 8943.24 | +0.000501 | +0.000126 | -11.009 | -9.214 | +25.475 | 762 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | -0.009272 | [-0.025129, +0.004614] | [-0.018705, +0.005290] | 2 | 2 | -0.004869 | +0.003711 |
| Earlier ridge | +0.003502 | [-0.003797, +0.009852] | [+0.000664, +0.007884] | 3 | 3 | +0.004486 | +0.008827 |
| Earlier CART | +0.001016 | [-0.007752, +0.009600] | [-0.000891, +0.002252] | 3 | 2 | +0.001343 | +0.008858 |
| Two-part ridge | -0.000645 | [-0.003237, +0.001805] | [-0.000914, -0.000471] | 2 | 3 | +0.000454 | +0.000764 |
| Two-part CART | +0.000615 | [-0.002881, +0.004179] | [-0.000196, +0.001865] | 2 | 3 | +0.001879 | +0.001400 |
| Two-part Makoto | +0.000568 | [-0.000061, +0.001311] | [+0.000093, +0.000876] | 4 | 4 | +0.000595 | +0.000525 |
| State ridge | +0.001304 | [-0.001358, +0.003929] | [+0.001131, +0.001571] | 3 | 3 | +0.000813 | -0.001338 |
| State CART | +0.003886 | [-0.000233, +0.007671] | [+0.003576, +0.004365] | 4 | 3 | +0.002656 | -0.000600 |
| State Makoto | +0.003542 | [-0.000329, +0.007241] | [+0.002948, +0.003926] | 4 | 3 | +0.002911 | -0.000748 |
| Half · masked | +0.000394 | [-0.000170, +0.001042] | [+0.000212, +0.000511] | 4 | 4 | +0.000412 | +0.000385 |
| Half · ridge | +0.000193 | [-0.000260, +0.000757] | [+0.000144, +0.000225] | 4 | 4 | +0.000202 | +0.000218 |
| Half · CART | +0.000194 | [-0.000386, +0.000807] | [-0.000066, +0.000363] | 2 | 4 | +0.000204 | +0.000199 |
| Half · 28-day shift | +0.000586 | [-0.000069, +0.001355] | [+0.000393, +0.000711] | 4 | 4 | +0.000614 | +0.000559 |
| Half · on Soon | -0.009908 | [-0.025823, +0.003883] | [-0.019818, +0.005391] | 2 | 2 | -0.005536 | +0.003185 |
| Full · masked | +0.000300 | [-0.000337, +0.000996] | [+0.000237, +0.000397] | 3 | 4 | +0.000314 | +0.000311 |
| Full · ridge | +0.000116 | [-0.000673, +0.001139] | [-0.000151, +0.000529] | 2 | 1 | +0.000122 | +0.000255 |
| Full · CART | +0.000503 | [-0.000591, +0.001704] | [+0.000453, +0.000580] | 2 | 3 | +0.000527 | +0.000634 |
| Full · Makoto | +0.000047 | [-0.000643, +0.000714] | [-0.000247, +0.000501] | 3 | 2 | +0.000049 | +0.000107 |
| Full · 28-day shift | +0.001046 | [+0.000045, +0.002259] | [+0.001029, +0.001072] | 3 | 4 | +0.001096 | +0.001131 |
| Full · on Soon | -0.009899 | [-0.025990, +0.003842] | [-0.020242, +0.006068] | 2 | 2 | -0.005526 | +0.003313 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 6644.70 | -37522.673 | 222.707815 | 6.840% | 589 |
| Earlier ridge | 6876.63 | -37559.273 | 222.608388 | 10.661% | 586 |
| Earlier CART | 6883.57 | -37569.565 | 222.614478 | 10.907% | 594 |
| Two-part ridge | 6671.81 | -37500.826 | 222.533226 | 7.900% | 585 |
| Two-part CART | 6719.45 | -37500.256 | 222.517233 | 8.650% | 583 |
| Two-part Makoto | 6679.63 | -37500.394 | 222.528207 | 7.800% | 587 |
| State ridge | 6854.67 | -37550.277 | 222.642029 | 9.992% | 582 |
| State CART | 6856.43 | -37545.133 | 222.730138 | 10.020% | 581 |
| State Makoto | 6769.14 | -37544.758 | 222.754303 | 8.779% | 582 |
| Half · masked | 6678.16 | -37499.826 | 222.524554 | 7.857% | 586 |
| Half · ridge | 6676.98 | -37497.841 | 222.523212 | 7.813% | 585 |
| Half · CART | 6670.77 | -37500.503 | 222.530789 | 7.741% | 589 |
| **Half · Makoto** | 6672.86 | -37498.510 | 222.532454 | 7.777% | 587 |
| Half · 28-day shift | 6675.49 | -37500.469 | 222.527814 | 7.757% | 587 |
| Half · on Soon | 6636.90 | -37518.190 | 222.678839 | 6.731% | 588 |
| Full · masked | 6676.90 | -37499.570 | 222.524039 | 7.845% | 585 |
| Full · ridge | 6675.67 | -37496.793 | 222.524659 | 7.860% | 585 |
| Full · CART | 6665.51 | -37504.482 | 222.543582 | 7.690% | 589 |
| Full · Makoto | 6668.78 | -37499.675 | 222.548359 | 7.756% | 590 |
| Full · 28-day shift | 6673.87 | -37503.200 | 222.533555 | 7.763% | 588 |
| Full · on Soon | 6631.89 | -37517.362 | 222.668121 | 6.568% | 591 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.175361 | [-0.097392, +0.434340] | +0.003877 | [-0.001857, +0.009420] |
| Earlier ridge | +0.075934 | [-0.038925, +0.191456] | +0.009750 | [+0.004484, +0.014061] |
| Earlier CART | +0.082024 | [-0.072301, +0.234814] | +0.011402 | [+0.006309, +0.015864] |
| Two-part ridge | +0.000772 | [-0.029624, +0.030036] | +0.000372 | [-0.000886, +0.001794] |
| Two-part CART | -0.015221 | [-0.047588, +0.017924] | +0.000280 | [-0.000571, +0.001273] |
| Two-part Makoto | -0.004248 | [-0.025853, +0.015368] | +0.000302 | [-0.000174, +0.000760] |
| State ridge | +0.109575 | [-0.123476, +0.320741] | +0.008307 | [+0.004315, +0.012479] |
| State CART | +0.197684 | [-0.086960, +0.460033] | +0.007481 | [+0.004186, +0.011196] |
| State Makoto | +0.221849 | [-0.075431, +0.488621] | +0.007421 | [+0.003316, +0.011471] |
| Half · masked | -0.007900 | [-0.027474, +0.008170] | +0.000211 | [-0.000238, +0.000681] |
| Half · ridge | -0.009242 | [-0.029764, +0.007467] | -0.000107 | [-0.000688, +0.000439] |
| Half · CART | -0.001666 | [-0.013069, +0.008183] | +0.000320 | [-0.000078, +0.000745] |
| Half · 28-day shift | -0.004640 | [-0.031247, +0.021860] | +0.000314 | [-0.000259, +0.000949] |
| Half · on Soon | +0.146384 | [-0.120032, +0.400975] | +0.003158 | [-0.002428, +0.008431] |
| Full · masked | -0.008415 | [-0.030091, +0.007449] | +0.000170 | [-0.000308, +0.000664] |
| Full · ridge | -0.007795 | [-0.033440, +0.013250] | -0.000276 | [-0.001137, +0.000551] |
| Full · CART | +0.011127 | [-0.007555, +0.029836] | +0.000958 | [+0.000111, +0.001803] |
| Full · Makoto | +0.015904 | [-0.005649, +0.042482] | +0.000187 | [-0.000305, +0.000689] |
| Full · 28-day shift | +0.001101 | [-0.034822, +0.039767] | +0.000753 | [-0.000113, +0.001752] |
| Full · on Soon | +0.135666 | [-0.125594, +0.381008] | +0.003025 | [-0.002392, +0.008008] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2010 | 2423 | -0.021081 | +0.000968 | +0.003520 | +0.000177 | +0.000852 | -0.005177 | +0.000095 |
| 2011 | 2661 | -0.018002 | +0.000839 | +0.004356 | +0.000273 | -0.000056 | +0.012649 | +0.000519 |
| 2012 | 1712 | +0.003936 | +0.000072 | +0.001064 | +0.000184 | -0.000579 | +0.000971 | +0.000258 |
| 2013 | 1581 | +0.009216 | +0.000036 | +0.004887 | +0.000094 | +0.000445 | -0.025602 | +0.000330 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 1571 | +0.011644 | +0.000546 | +0.001653 | +0.000386 | +0.000143 |
| -90° to 0° | 1475 | -0.037818 | +0.000794 | +0.006059 | +0.000241 | +0.000657 |
| 0° to 90° | 642 | +0.009158 | +0.001104 | -0.003398 | +0.000183 | +0.000595 |
| 90° to 180° | 4689 | -0.009824 | +0.000431 | +0.004332 | +0.000115 | +0.000011 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 5,235,082 | 0.0000869 | 0.0000191 | 1 |
| 0.0001–0.001 | 15,732,077 | 0.0002538 | 0.0001970 | 31 |
| 0.001–0.01 | 3,243,904 | 0.0034963 | 0.0034218 | 111 |
| 0.01–0.1 | 1,798,997 | 0.0358954 | 0.0354642 | 638 |
| 0.1–1 | 992,898 | 0.3159750 | 0.2765642 | 2746 |
| 1–5 | 111,858 | 1.8232957 | 1.8013910 | 2015 |
| 5–10 | 4,899 | 6.6199961 | 6.1236987 | 300 |
| 10–25 | 1,409 | 14.8042469 | 15.0461320 | 212 |
| 25–50 | 341 | 34.4109519 | 36.9501466 | 126 |
| 50–100 | 71 | 59.3702448 | 73.2394366 | 52 |

### Dev 7 days delayed

208 issues · 27,121,536 cell forecasts · 8,377 events · 6,232 occupied · 16 quarters

In the eligible set, 131 cell-issues were occupied. Two-part Makoto expected 144.08 and the selected correction expected 136.70.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -46242.754 | 8968.72 | +0.000000 | -0.000000 | +0.000 | +0.000 | +0.000 | 760 |
| Earlier ridge | -0.013234 | -46353.611 | 9127.96 | -0.001747 | -0.011487 | +102.005 | -53.618 | -159.244 | 767 |
| Earlier CART | -0.013805 | -46358.401 | 9151.75 | +0.000082 | -0.013888 | +108.169 | -40.783 | -183.034 | 782 |
| Two-part ridge | -0.008706 | -46315.680 | 8963.26 | +0.002234 | -0.010939 | -18.583 | -59.805 | +5.462 | 761 |
| Two-part CART | -0.010008 | -46326.591 | 8959.09 | +0.002240 | -0.012248 | -16.868 | -76.601 | +9.631 | 758 |
| Two-part Makoto | -0.009936 | -46325.986 | 8922.39 | +0.002791 | -0.012727 | -50.270 | -79.291 | +46.328 | 761 |
| State ridge | -0.011005 | -46334.944 | 8821.87 | +0.002790 | -0.013795 | -110.084 | -128.954 | +146.847 | 756 |
| State CART | -0.013654 | -46357.131 | 8815.13 | +0.003610 | -0.017264 | -118.279 | -149.690 | +153.591 | 754 |
| State Makoto | -0.013288 | -46354.066 | 8809.12 | +0.003067 | -0.016355 | -124.886 | -146.024 | +159.598 | 758 |
| Half · masked | -0.009765 | -46324.558 | 8917.36 | +0.002906 | -0.012672 | -51.504 | -81.659 | +51.359 | 761 |
| Half · ridge | -0.009708 | -46324.080 | 8915.01 | +0.002916 | -0.012624 | -51.959 | -83.072 | +53.704 | 761 |
| Half · CART | -0.009751 | -46324.440 | 8905.31 | +0.003009 | -0.012761 | -60.933 | -84.161 | +63.407 | 765 |
| **Half · Makoto** | -0.009669 | -46323.748 | 8907.28 | +0.003029 | -0.012698 | -57.284 | -85.146 | +61.435 | 763 |
| Half · 28-day shift | -0.009962 | -46326.208 | 8914.88 | +0.002843 | -0.012806 | -55.755 | -81.538 | +53.839 | 762 |
| Half · on Soon | +0.000344 | -46239.876 | 8952.97 | +0.000261 | +0.000082 | -7.014 | -5.855 | +15.747 | 759 |
| Full · masked | -0.009671 | -46323.767 | 8912.97 | +0.003005 | -0.012676 | -52.739 | -84.027 | +55.752 | 761 |
| Full · ridge | -0.009733 | -46324.287 | 8909.75 | +0.003006 | -0.012739 | -53.649 | -86.852 | +58.968 | 760 |
| Full · CART | -0.010211 | -46328.288 | 8893.63 | +0.003166 | -0.013376 | -71.596 | -89.031 | +75.092 | 766 |
| Full · Makoto | -0.009944 | -46326.058 | 8896.72 | +0.003188 | -0.013132 | -64.298 | -91.001 | +71.994 | 767 |
| Full · 28-day shift | -0.010370 | -46329.622 | 8910.56 | +0.002857 | -0.013227 | -61.241 | -83.785 | +58.158 | 762 |
| Full · on Soon | +0.000118 | -46241.761 | 8941.99 | +0.000441 | -0.000323 | -14.029 | -11.710 | +26.731 | 762 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | -0.009669 | [-0.025256, +0.003807] | [-0.018271, +0.003612] | 2 | 2 | -0.005433 | +0.002918 |
| Earlier ridge | +0.003565 | [-0.004298, +0.010231] | [-0.001285, +0.011053] | 3 | 3 | +0.005054 | +0.009610 |
| Earlier CART | +0.004137 | [-0.002625, +0.011182] | [+0.001608, +0.008041] | 2 | 2 | +0.005106 | +0.010589 |
| Two-part ridge | -0.000963 | [-0.003556, +0.001479] | [-0.001214, -0.000801] | 2 | 3 | +0.000138 | +0.000413 |
| Two-part CART | +0.000339 | [-0.003066, +0.003888] | [-0.000462, +0.001576] | 2 | 3 | +0.001589 | +0.001058 |
| Two-part Makoto | +0.000267 | [-0.000244, +0.000839] | [-0.000181, +0.000558] | 3 | 4 | +0.000280 | +0.000167 |
| State ridge | +0.001336 | [-0.001181, +0.003733] | [+0.000390, +0.002798] | 3 | 2 | +0.001014 | -0.001167 |
| State CART | +0.003985 | [+0.000045, +0.007672] | [+0.002896, +0.005667] | 4 | 3 | +0.002914 | -0.000401 |
| State Makoto | +0.003619 | [-0.000216, +0.007189] | [+0.003239, +0.004206] | 4 | 3 | +0.003154 | -0.000565 |
| Half · masked | +0.000097 | [-0.000384, +0.000599] | [-0.000082, +0.000212] | 3 | 3 | +0.000101 | +0.000020 |
| Half · ridge | +0.000040 | [-0.000397, +0.000542] | [+0.000032, +0.000052] | 3 | 3 | +0.000042 | +0.000030 |
| Half · CART | +0.000083 | [-0.000475, +0.000639] | [-0.000251, +0.000299] | 2 | 3 | +0.000087 | +0.000039 |
| Half · 28-day shift | +0.000294 | [-0.000321, +0.000953] | [+0.000010, +0.000477] | 2 | 4 | +0.000308 | +0.000211 |
| Half · on Soon | -0.010012 | [-0.025640, +0.003391] | [-0.019071, +0.003973] | 2 | 2 | -0.005793 | +0.002731 |
| Full · masked | +0.000002 | [-0.000546, +0.000564] | [-0.000047, +0.000079] | 1 | 3 | +0.000002 | -0.000064 |
| Full · ridge | +0.000064 | [-0.000667, +0.001026] | [-0.000243, +0.000539] | 2 | 3 | +0.000067 | +0.000183 |
| Full · CART | +0.000542 | [-0.000456, +0.001546] | [+0.000426, +0.000617] | 2 | 4 | +0.000568 | +0.000616 |
| Full · Makoto | +0.000276 | [-0.000263, +0.000852] | [-0.000004, +0.000708] | 3 | 2 | +0.000289 | +0.000403 |
| Full · 28-day shift | +0.000701 | [-0.000209, +0.001758] | [+0.000529, +0.000812] | 3 | 4 | +0.000735 | +0.000718 |
| Full · on Soon | -0.009787 | [-0.025452, +0.003776] | [-0.019264, +0.004844] | 2 | 2 | -0.005557 | +0.003133 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 6644.70 | -37522.673 | 222.707815 | 6.840% | 589 |
| Earlier ridge | 6865.36 | -37554.029 | 222.598160 | 10.557% | 588 |
| Earlier CART | 6871.08 | -37565.203 | 222.616366 | 10.552% | 595 |
| Two-part ridge | 6640.78 | -37495.114 | 222.504012 | 7.096% | 586 |
| Two-part CART | 6688.17 | -37494.360 | 222.489178 | 7.743% | 584 |
| Two-part Makoto | 6648.48 | -37494.520 | 222.497950 | 7.128% | 586 |
| State ridge | 6876.51 | -37552.566 | 222.648652 | 10.342% | 583 |
| State CART | 6877.79 | -37546.122 | 222.725712 | 10.367% | 581 |
| State Makoto | 6788.52 | -37544.835 | 222.737816 | 9.172% | 583 |
| Half · masked | 6647.03 | -37493.830 | 222.492483 | 7.147% | 586 |
| Half · ridge | 6645.44 | -37492.667 | 222.489887 | 7.145% | 586 |
| Half · CART | 6639.16 | -37495.277 | 222.502520 | 7.051% | 590 |
| **Half · Makoto** | 6641.10 | -37493.438 | 222.494550 | 7.059% | 588 |
| Half · 28-day shift | 6643.62 | -37494.948 | 222.497731 | 7.053% | 587 |
| Half · on Soon | 6636.35 | -37519.265 | 222.676385 | 6.722% | 588 |
| Full · masked | 6645.78 | -37493.440 | 222.490170 | 7.171% | 586 |
| Full · ridge | 6643.50 | -37492.090 | 222.488770 | 7.141% | 585 |
| Full · CART | 6633.03 | -37499.542 | 222.518352 | 6.982% | 591 |
| Full · Makoto | 6636.06 | -37495.085 | 222.504199 | 6.988% | 591 |
| Full · 28-day shift | 6640.91 | -37497.648 | 222.503201 | 7.055% | 587 |
| Full · on Soon | 6630.46 | -37519.110 | 222.662491 | 6.576% | 591 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | +0.213264 | [-0.027536, +0.455099] | +0.004691 | [-0.001040, +0.010248] |
| Earlier ridge | +0.103609 | [+0.004681, +0.205808] | +0.009723 | [+0.004897, +0.013805] |
| Earlier CART | +0.121815 | [+0.005313, +0.241696] | +0.011516 | [+0.007081, +0.015559] |
| Two-part ridge | +0.009462 | [-0.018963, +0.038812] | +0.000269 | [-0.000909, +0.001586] |
| Two-part CART | -0.005372 | [-0.036155, +0.027560] | +0.000148 | [-0.000780, +0.001179] |
| Two-part Makoto | +0.003399 | [-0.015175, +0.021952] | +0.000174 | [-0.000302, +0.000648] |
| State ridge | +0.154101 | [-0.021695, +0.311290] | +0.009488 | [+0.006056, +0.013291] |
| State CART | +0.231161 | [+0.014866, +0.433773] | +0.008454 | [+0.005506, +0.011834] |
| State Makoto | +0.243266 | [+0.008434, +0.456048] | +0.008247 | [+0.004811, +0.012093] |
| Half · masked | -0.002067 | [-0.018199, +0.011389] | +0.000063 | [-0.000455, +0.000560] |
| Half · ridge | -0.004664 | [-0.019508, +0.008390] | -0.000124 | [-0.000655, +0.000428] |
| Half · CART | +0.007969 | [-0.000363, +0.018873] | +0.000295 | [-0.000184, +0.000795] |
| Half · 28-day shift | +0.003181 | [-0.020693, +0.029394] | +0.000242 | [-0.000377, +0.000913] |
| Half · on Soon | +0.181835 | [-0.053073, +0.409279] | +0.004144 | [-0.001358, +0.009419] |
| Full · masked | -0.004380 | [-0.024139, +0.010573] | +0.000000 | [-0.000559, +0.000553] |
| Full · ridge | -0.005780 | [-0.025594, +0.010014] | -0.000216 | [-0.000998, +0.000567] |
| Full · CART | +0.023802 | [-0.001348, +0.056648] | +0.000979 | [+0.000055, +0.001870] |
| Full · Makoto | +0.009648 | [-0.008465, +0.032165] | +0.000264 | [-0.000227, +0.000767] |
| Full · 28-day shift | +0.008651 | [-0.026021, +0.049561] | +0.000675 | [-0.000266, +0.001700] |
| Full · on Soon | +0.167940 | [-0.059762, +0.391968] | +0.004119 | [-0.001282, +0.009088] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2010 | 2423 | -0.019937 | +0.000834 | +0.002654 | +0.000131 | +0.000671 | +0.022428 | +0.000347 |
| 2011 | 2661 | -0.018087 | +0.000351 | +0.003713 | -0.000060 | -0.000007 | +0.011576 | +0.000336 |
| 2012 | 1712 | +0.001689 | +0.000041 | +0.003508 | +0.000071 | -0.001010 | +0.001274 | +0.000176 |
| 2013 | 1581 | +0.007938 | -0.000497 | +0.005061 | +0.000034 | +0.000514 | -0.022344 | -0.000340 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 1571 | +0.009203 | +0.000212 | +0.003518 | +0.000048 | -0.000565 |
| -90° to 0° | 1475 | -0.037148 | +0.000563 | +0.004898 | +0.000211 | +0.000618 |
| 0° to 90° | 642 | +0.008204 | +0.000445 | -0.003324 | +0.000545 | +0.000736 |
| 90° to 180° | 4689 | -0.009794 | +0.000168 | +0.004201 | -0.000086 | +0.000042 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 5,295,702 | 0.0000862 | 0.0000189 | 1 |
| 0.0001–0.001 | 15,691,285 | 0.0002527 | 0.0001976 | 31 |
| 0.001–0.01 | 3,234,488 | 0.0034958 | 0.0034318 | 111 |
| 0.01–0.1 | 1,795,078 | 0.0359042 | 0.0358759 | 644 |
| 0.1–1 | 987,429 | 0.3155042 | 0.2790074 | 2755 |
| 1–5 | 110,808 | 1.8230940 | 1.8004115 | 1995 |
| 5–10 | 4,914 | 6.6177895 | 6.1253561 | 301 |
| 10–25 | 1,401 | 14.8138214 | 14.8465382 | 208 |
| 25–50 | 339 | 34.1674455 | 36.2831858 | 123 |
| 50–100 | 92 | 60.0205342 | 68.4782609 | 63 |

### Dev 30 days revised

48 issues · 6,258,816 cell forecasts · 8,315 events · 5,751 occupied · 16 quarters

In the eligible set, 112 cell-issues were occupied. Two-part Makoto expected 131.11 and the selected correction expected 125.68.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -36248.770 | 9013.72 | -0.000000 | +0.000000 | +0.000 | +0.000 | +0.000 | 829 |
| Earlier ridge | -0.001203 | -36258.776 | 9159.82 | -0.000544 | -0.000659 | +126.075 | +10.021 | -146.101 | 836 |
| Earlier CART | -0.004942 | -36289.861 | 9280.20 | -0.001637 | -0.003305 | +184.272 | +41.114 | -266.478 | 849 |
| Two-part ridge | +0.002389 | -36228.909 | 8885.65 | +0.001443 | +0.000946 | -77.152 | -31.057 | +128.070 | 836 |
| Two-part CART | +0.001503 | -36236.270 | 8861.71 | +0.001920 | -0.000416 | -87.482 | -52.025 | +152.007 | 816 |
| Two-part Makoto | +0.001300 | -36237.959 | 8825.82 | +0.001959 | -0.000659 | -116.524 | -60.561 | +187.896 | 837 |
| State ridge | +0.004595 | -36210.566 | 8770.60 | +0.002988 | +0.001607 | -122.191 | -82.723 | +243.118 | 833 |
| State CART | +0.003110 | -36222.910 | 8766.79 | +0.003465 | -0.000355 | -124.549 | -96.520 | +246.929 | 818 |
| State Makoto | +0.003361 | -36220.827 | 8756.53 | +0.003181 | +0.000180 | -131.392 | -97.854 | +257.190 | 834 |
| Half · masked | +0.001510 | -36236.211 | 8820.04 | +0.001952 | -0.000441 | -117.757 | -63.362 | +193.678 | 837 |
| Half · ridge | +0.001572 | -36235.696 | 8817.95 | +0.001902 | -0.000330 | -118.806 | -63.893 | +195.773 | 836 |
| Half · CART | +0.002061 | -36231.629 | 8813.43 | +0.001973 | +0.000089 | -120.442 | -62.707 | +200.291 | 836 |
| **Half · Makoto** | +0.001662 | -36234.955 | 8809.66 | +0.002005 | -0.000343 | -123.098 | -67.150 | +204.064 | 836 |
| Half · 28-day shift | +0.000904 | -36241.255 | 8818.19 | +0.002017 | -0.001114 | -123.469 | -64.547 | +195.531 | 837 |
| Half · on Soon | +0.000507 | -36244.553 | 8996.34 | +0.000084 | +0.000424 | -6.574 | -6.589 | +17.381 | 827 |
| Full · masked | +0.001633 | -36235.195 | 8814.99 | +0.001937 | -0.000305 | -118.990 | -66.164 | +198.729 | 837 |
| Full · ridge | +0.001636 | -36235.167 | 8811.80 | +0.001838 | -0.000202 | -121.088 | -67.225 | +201.916 | 836 |
| Full · CART | +0.002161 | -36230.799 | 8806.53 | +0.001960 | +0.000201 | -124.361 | -64.853 | +207.185 | 836 |
| Full · Makoto | +0.001471 | -36236.536 | 8798.07 | +0.002016 | -0.000545 | -129.672 | -73.739 | +215.646 | 835 |
| Full · 28-day shift | +0.000157 | -36247.467 | 8813.47 | +0.002053 | -0.001896 | -130.414 | -68.533 | +200.249 | 839 |
| Full · on Soon | +0.000422 | -36245.263 | 8983.89 | +0.000120 | +0.000302 | -13.147 | -13.179 | +29.834 | 827 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.001662 | [-0.008638, +0.011278] | [-0.003709, +0.009973] | 2 | 2 | +0.005723 | +0.009518 |
| Earlier ridge | +0.002865 | [-0.005949, +0.011899] | [-0.003481, +0.012684] | 2 | 3 | +0.005812 | +0.012961 |
| Earlier CART | +0.006603 | [-0.003172, +0.016656] | [+0.000889, +0.015446] | 3 | 4 | +0.010294 | +0.015327 |
| Two-part ridge | -0.000727 | [-0.003729, +0.002152] | [-0.001188, -0.000429] | 2 | 2 | +0.000507 | +0.000616 |
| Two-part CART | +0.000158 | [-0.003320, +0.003670] | [-0.000617, +0.001359] | 3 | 3 | +0.001540 | +0.001150 |
| Two-part Makoto | +0.000361 | [-0.000405, +0.001438] | [-0.000116, +0.000670] | 2 | 2 | +0.000380 | -0.000113 |
| State ridge | -0.002933 | [-0.006565, +0.000537] | [-0.004218, -0.000945] | 1 | 0 | -0.002660 | -0.002471 |
| State CART | -0.001449 | [-0.005010, +0.001936] | [-0.002764, +0.000586] | 1 | 1 | -0.001959 | -0.002211 |
| State Makoto | -0.001699 | [-0.006135, +0.002730] | [-0.001818, -0.001515] | 2 | 1 | -0.001701 | -0.002587 |
| Half · masked | +0.000151 | [-0.000338, +0.000720] | [+0.000137, +0.000160] | 2 | 1 | +0.000159 | -0.000047 |
| Half · ridge | +0.000089 | [-0.000384, +0.000557] | [+0.000033, +0.000126] | 2 | 2 | +0.000094 | -0.000087 |
| Half · CART | -0.000400 | [-0.001105, +0.000157] | [-0.000459, -0.000309] | 0 | 1 | -0.000421 | -0.000534 |
| Half · 28-day shift | +0.000758 | [-0.000191, +0.002065] | [+0.000145, +0.001154] | 2 | 3 | +0.000797 | +0.000378 |
| Half · on Soon | +0.001154 | [-0.009078, +0.010652] | [-0.004632, +0.010108] | 2 | 2 | +0.005189 | +0.009537 |
| Full · masked | +0.000029 | [-0.000427, +0.000465] | [-0.000223, +0.000419] | 2 | 1 | +0.000030 | +0.000051 |
| Full · ridge | +0.000026 | [-0.000505, +0.000571] | [-0.000135, +0.000274] | 3 | 2 | +0.000027 | +0.000094 |
| Full · CART | -0.000500 | [-0.001686, +0.000529] | [-0.000859, +0.000056] | 1 | 1 | -0.000526 | -0.000367 |
| Full · Makoto | +0.000190 | [-0.000514, +0.000815] | [+0.000047, +0.000411] | 3 | 3 | +0.000200 | +0.000537 |
| Full · 28-day shift | +0.001505 | [+0.000099, +0.003287] | [+0.000726, +0.002008] | 4 | 4 | +0.001583 | +0.001302 |
| Full · on Soon | +0.001240 | [-0.009105, +0.010762] | [-0.004777, +0.010550] | 2 | 2 | +0.005279 | +0.010010 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 6041.58 | -27706.057 | 865.189583 | 5.672% | 601 |
| Earlier ridge | 6433.70 | -27727.088 | 863.860255 | 12.848% | 599 |
| Earlier CART | 6450.63 | -27732.402 | 864.233676 | 12.681% | 605 |
| Two-part ridge | 5893.60 | -27648.933 | 864.083955 | 3.195% | 599 |
| Two-part CART | 5931.26 | -27644.960 | 864.040611 | 3.927% | 595 |
| Two-part Makoto | 5899.00 | -27645.884 | 864.152470 | 3.410% | 598 |
| State ridge | 6187.29 | -27694.208 | 864.187265 | 8.691% | 595 |
| State CART | 6170.41 | -27684.446 | 864.117579 | 8.087% | 592 |
| State Makoto | 6219.66 | -27691.923 | 864.240386 | 9.103% | 596 |
| Half · masked | 5898.20 | -27645.338 | 864.133141 | 3.396% | 598 |
| Half · ridge | 5897.21 | -27645.153 | 864.134348 | 3.378% | 597 |
| Half · CART | 5896.01 | -27645.082 | 864.131346 | 3.357% | 597 |
| **Half · Makoto** | 5893.56 | -27645.162 | 864.149401 | 3.347% | 597 |
| Half · 28-day shift | 5894.87 | -27647.941 | 864.149019 | 3.336% | 598 |
| Half · on Soon | 6035.61 | -27704.327 | 865.148618 | 5.545% | 599 |
| Full · masked | 5897.48 | -27644.984 | 864.119023 | 3.384% | 598 |
| Full · ridge | 5895.91 | -27645.186 | 864.126396 | 3.352% | 597 |
| Full · CART | 5895.17 | -27646.993 | 864.158188 | 3.306% | 597 |
| Full · Makoto | 5889.62 | -27646.538 | 864.197255 | 3.241% | 596 |
| Full · 28-day shift | 5892.27 | -27651.890 | 864.186535 | 3.290% | 600 |
| Full · on Soon | 6031.25 | -27704.949 | 865.169729 | 5.476% | 599 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | +1.040182 | [+0.465612, +1.615852] | +0.010589 | [+0.007731, +0.013354] |
| Earlier ridge | -0.289146 | [-1.150282, +0.604361] | +0.014246 | [+0.007680, +0.021879] |
| Earlier CART | +0.084275 | [-0.711267, +0.955121] | +0.015170 | [+0.008348, +0.023125] |
| Two-part ridge | -0.065446 | [-0.198003, +0.070523] | +0.000656 | [-0.000724, +0.002102] |
| Two-part CART | -0.108790 | [-0.295158, +0.064495] | -0.000035 | [-0.001447, +0.001454] |
| Two-part Makoto | +0.003069 | [-0.060522, +0.069939] | +0.000126 | [-0.000146, +0.000433] |
| State ridge | +0.037864 | [-0.717449, +0.824720] | +0.008528 | [+0.003705, +0.014534] |
| State CART | -0.031822 | [-0.717911, +0.567967] | +0.006831 | [+0.001979, +0.012501] |
| State Makoto | +0.090984 | [-0.450077, +0.623931] | +0.008131 | [+0.003315, +0.014243] |
| Half · masked | -0.016260 | [-0.059121, +0.025181] | +0.000031 | [-0.000263, +0.000351] |
| Half · ridge | -0.015053 | [-0.071532, +0.031147] | -0.000001 | [-0.000280, +0.000295] |
| Half · CART | -0.018056 | [-0.053857, +0.020111] | -0.000014 | [-0.000345, +0.000356] |
| Half · 28-day shift | -0.000382 | [-0.056230, +0.067794] | +0.000483 | [+0.000009, +0.001093] |
| Half · on Soon | +0.999216 | [+0.456299, +1.550389] | +0.010288 | [+0.007473, +0.013027] |
| Full · masked | -0.030378 | [-0.067746, +0.001774] | -0.000031 | [-0.000381, +0.000345] |
| Full · ridge | -0.023005 | [-0.120968, +0.067805] | +0.000004 | [-0.000320, +0.000335] |
| Full · CART | +0.008786 | [-0.096385, +0.114008] | +0.000318 | [-0.000435, +0.001142] |
| Full · Makoto | +0.047854 | [-0.019748, +0.125041] | +0.000239 | [-0.000056, +0.000510] |
| Full · 28-day shift | +0.037134 | [-0.088502, +0.198986] | +0.001170 | [+0.000392, +0.002171] |
| Full · on Soon | +1.020328 | [+0.503050, +1.567839] | +0.010396 | [+0.007590, +0.013094] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2010 | 2564 | -0.000862 | +0.001383 | +0.000265 | +0.000261 | -0.000388 | +0.004574 | +0.000344 |
| 2011 | 2487 | -0.007529 | -0.000015 | -0.003985 | -0.000008 | -0.000542 | +0.021524 | -0.000020 |
| 2012 | 1778 | +0.010412 | +0.000070 | +0.000657 | +0.000204 | -0.000011 | -0.016337 | +0.000104 |
| 2013 | 1486 | +0.010928 | -0.000424 | -0.004081 | -0.000181 | -0.000649 | +0.005769 | +0.000000 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 1560 | +0.015859 | -0.000148 | -0.000688 | -0.000115 | -0.001110 |
| -90° to 0° | 1468 | -0.009502 | +0.000094 | +0.003290 | +0.000127 | -0.000250 |
| 0° to 90° | 635 | +0.020682 | -0.000143 | -0.005786 | -0.000167 | +0.000091 |
| 90° to 180° | 4652 | -0.002173 | +0.000685 | -0.003055 | +0.000181 | -0.000276 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 0 | — | — | 0 |
| 0.0001–0.001 | 3,562,284 | 0.0006386 | 0.0001684 | 6 |
| 0.001–0.01 | 1,627,092 | 0.0028864 | 0.0030115 | 49 |
| 0.01–0.1 | 585,385 | 0.0352024 | 0.0391196 | 229 |
| 0.1–1 | 349,795 | 0.3604916 | 0.3584957 | 1254 |
| 1–5 | 114,751 | 2.0868281 | 2.0296119 | 2329 |
| 5–10 | 14,001 | 6.8302782 | 6.7780873 | 949 |
| 10–25 | 4,722 | 14.1417071 | 13.9559509 | 659 |
| 25–50 | 581 | 32.8442370 | 26.3339071 | 153 |
| 50–100 | 205 | 71.8236177 | 60.0000000 | 123 |

### Dev 30 days delayed

48 issues · 6,258,816 cell forecasts · 8,315 events · 5,751 occupied · 16 quarters

In the eligible set, 108 cell-issues were occupied. Two-part Makoto expected 124.50 and the selected correction expected 118.84.

| Forecast | Gain | Raw score | Expected | Rate | Placement | First | Extra | Exposure | Misses |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.000000 | -36248.770 | 9013.72 | -0.000000 | +0.000000 | +0.000 | +0.000 | +0.000 | 829 |
| Earlier ridge | -0.000290 | -36251.184 | 9156.48 | +0.000336 | -0.000626 | +141.641 | -1.292 | -142.762 | 838 |
| Earlier CART | -0.003786 | -36280.251 | 9286.83 | -0.001171 | -0.002615 | +212.496 | +29.129 | -273.107 | 849 |
| Two-part ridge | +0.002874 | -36224.871 | 8882.64 | +0.001732 | +0.001142 | -73.303 | -33.875 | +131.078 | 834 |
| Two-part CART | +0.001958 | -36232.492 | 8859.13 | +0.002192 | -0.000235 | -83.602 | -54.712 | +154.592 | 817 |
| Two-part Makoto | +0.001758 | -36234.152 | 8823.17 | +0.002231 | -0.000473 | -112.657 | -63.274 | +190.550 | 837 |
| State ridge | +0.005215 | -36205.410 | 8767.84 | +0.003477 | +0.001738 | -113.644 | -88.876 | +245.880 | 833 |
| State CART | +0.003687 | -36218.110 | 8764.38 | +0.003927 | -0.000239 | -116.002 | -102.673 | +249.336 | 819 |
| State Makoto | +0.003920 | -36216.179 | 8754.28 | +0.003649 | +0.000270 | -122.845 | -104.008 | +259.444 | 834 |
| Half · masked | +0.001946 | -36232.593 | 8817.64 | +0.002218 | -0.000272 | -113.824 | -66.076 | +196.077 | 837 |
| Half · ridge | +0.002023 | -36231.953 | 8815.66 | +0.002174 | -0.000151 | -114.875 | -66.369 | +198.061 | 837 |
| Half · CART | +0.002489 | -36228.076 | 8810.98 | +0.002233 | +0.000256 | -116.589 | -65.458 | +202.741 | 837 |
| **Half · Makoto** | +0.002199 | -36230.485 | 8807.10 | +0.002287 | -0.000088 | -119.486 | -68.852 | +206.622 | 836 |
| Half · 28-day shift | +0.001464 | -36236.600 | 8814.71 | +0.002303 | -0.000839 | -119.533 | -67.306 | +199.010 | 837 |
| Half · on Soon | +0.000619 | -36243.623 | 8996.17 | +0.000101 | +0.000518 | -6.828 | -5.578 | +17.554 | 828 |
| Full · masked | +0.002049 | -36231.733 | 8812.81 | +0.002197 | -0.000148 | -114.991 | -68.877 | +200.906 | 837 |
| Full · ridge | +0.002096 | -36231.343 | 8809.74 | +0.002110 | -0.000014 | -117.093 | -69.463 | +203.984 | 837 |
| Full · CART | +0.002609 | -36227.079 | 8803.87 | +0.002216 | +0.000392 | -120.520 | -67.642 | +209.853 | 837 |
| Full · Makoto | +0.002115 | -36231.183 | 8795.39 | +0.002312 | -0.000197 | -126.314 | -74.429 | +218.331 | 836 |
| Full · 28-day shift | +0.000846 | -36241.734 | 8808.93 | +0.002352 | -0.001506 | -126.409 | -71.338 | +204.785 | 838 |
| Full · on Soon | +0.000667 | -36243.222 | 8983.36 | +0.000156 | +0.000511 | -13.656 | -11.155 | +30.360 | 828 |

| Reference | Selected − reference | Region-quarter | Whole window | Years won | Sectors won | Omit one | Omit ten |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Soon | +0.002199 | [-0.007917, +0.011707] | [-0.003199, +0.010553] | 2 | 2 | +0.006038 | +0.009407 |
| Earlier ridge | +0.002489 | [-0.007321, +0.012865] | [-0.003620, +0.011943] | 3 | 3 | +0.006209 | +0.014604 |
| Earlier CART | +0.005985 | [-0.004739, +0.017633] | [-0.000440, +0.015928] | 3 | 4 | +0.010336 | +0.018208 |
| Two-part ridge | -0.000675 | [-0.003706, +0.002175] | [-0.001153, -0.000367] | 2 | 2 | +0.000573 | +0.000756 |
| Two-part CART | +0.000241 | [-0.003275, +0.003699] | [-0.000497, +0.001384] | 3 | 3 | +0.001634 | +0.001297 |
| Two-part Makoto | +0.000441 | [-0.000314, +0.001469] | [-0.000095, +0.000787] | 2 | 2 | +0.000464 | +0.000019 |
| State ridge | -0.003016 | [-0.007104, +0.000920] | [-0.004090, -0.001353] | 1 | 0 | -0.002468 | -0.001880 |
| State CART | -0.001488 | [-0.005269, +0.002397] | [-0.002574, +0.000192] | 1 | 2 | -0.001740 | -0.001592 |
| State Makoto | -0.001721 | [-0.006590, +0.003300] | [-0.001949, -0.001573] | 2 | 2 | -0.001456 | -0.002002 |
| Half · masked | +0.000253 | [-0.000231, +0.000802] | [+0.000171, +0.000307] | 2 | 2 | +0.000267 | +0.000093 |
| Half · ridge | +0.000177 | [-0.000294, +0.000643] | [+0.000043, +0.000263] | 2 | 2 | +0.000186 | +0.000030 |
| Half · CART | -0.000290 | [-0.000982, +0.000283] | [-0.000484, -0.000164] | 1 | 1 | -0.000305 | -0.000396 |
| Half · 28-day shift | +0.000735 | [-0.000276, +0.002015] | [+0.000043, +0.001183] | 2 | 3 | +0.000774 | +0.000383 |
| Half · on Soon | +0.001580 | [-0.008516, +0.010968] | [-0.004278, +0.010645] | 2 | 2 | +0.005387 | +0.009287 |
| Full · masked | +0.000150 | [-0.000303, +0.000627] | [-0.000051, +0.000461] | 3 | 2 | +0.000158 | +0.000198 |
| Full · ridge | +0.000103 | [-0.000380, +0.000606] | [+0.000003, +0.000259] | 3 | 2 | +0.000108 | +0.000180 |
| Full · CART | -0.000410 | [-0.001559, +0.000620] | [-0.000432, -0.000376] | 1 | 2 | -0.000431 | -0.000279 |
| Full · Makoto | +0.000084 | [-0.000586, +0.000681] | [-0.000104, +0.000374] | 3 | 3 | +0.000088 | +0.000381 |
| Full · 28-day shift | +0.001353 | [-0.000061, +0.003056] | [+0.000474, +0.001921] | 3 | 3 | +0.001423 | +0.001147 |
| Full · on Soon | +0.001532 | [-0.008787, +0.010936] | [-0.004605, +0.011029] | 2 | 2 | +0.005336 | +0.009596 |

| Forecast | Expected occupied | Binary score | Brier × 10⁶ | Band error | Occupied misses |
| --- | ---: | ---: | ---: | ---: | ---: |
| Soon | 6041.58 | -27706.057 | 865.189583 | 5.672% | 601 |
| Earlier ridge | 6426.80 | -27724.298 | 863.908242 | 12.675% | 600 |
| Earlier CART | 6449.45 | -27728.860 | 864.157284 | 12.552% | 606 |
| Two-part ridge | 5897.93 | -27647.631 | 864.029850 | 3.269% | 597 |
| Two-part CART | 5935.65 | -27643.700 | 863.986235 | 4.004% | 596 |
| Two-part Makoto | 5903.33 | -27644.586 | 864.098401 | 3.485% | 598 |
| State ridge | 6203.69 | -27694.171 | 864.190655 | 8.945% | 595 |
| State CART | 6186.59 | -27684.079 | 864.083887 | 8.370% | 593 |
| State Makoto | 6239.38 | -27692.439 | 864.239168 | 9.448% | 596 |
| Half · masked | 5902.53 | -27643.997 | 864.076068 | 3.471% | 598 |
| Half · ridge | 5901.66 | -27643.941 | 864.080053 | 3.455% | 598 |
| Half · CART | 5900.31 | -27643.846 | 864.089044 | 3.432% | 598 |
| **Half · Makoto** | 5897.66 | -27643.894 | 864.079435 | 3.419% | 597 |
| Half · 28-day shift | 5898.62 | -27645.932 | 864.071259 | 3.402% | 598 |
| Half · on Soon | 6035.37 | -27704.340 | 865.132933 | 5.541% | 600 |
| Full · masked | 5901.82 | -27643.595 | 864.058655 | 3.459% | 598 |
| Full · ridge | 5900.41 | -27643.986 | 864.070913 | 3.397% | 598 |
| Full · CART | 5899.23 | -27645.564 | 864.122035 | 3.377% | 598 |
| Full · Makoto | 5893.42 | -27645.218 | 864.112422 | 3.343% | 597 |
| Full · 28-day shift | 5895.31 | -27649.049 | 864.085932 | 3.343% | 599 |
| Full · on Soon | 6030.69 | -27704.880 | 865.138365 | 5.458% | 600 |

| Reference | Brier saved | Brier quarter range | Binary gain | Binary quarter range |
| --- | ---: | ---: | ---: | ---: |
| Soon | +1.110148 | [+0.532805, +1.704662] | +0.010809 | [+0.007980, +0.013504] |
| Earlier ridge | -0.171193 | [-0.947414, +0.667365] | +0.013981 | [+0.007541, +0.021521] |
| Earlier CART | +0.077849 | [-0.690380, +0.874236] | +0.014774 | [+0.008293, +0.022522] |
| Two-part ridge | -0.049585 | [-0.189646, +0.086039] | +0.000650 | [-0.000757, +0.002128] |
| Two-part CART | -0.093200 | [-0.277665, +0.076641] | -0.000034 | [-0.001472, +0.001455] |
| Two-part Makoto | +0.018966 | [-0.045024, +0.089670] | +0.000120 | [-0.000161, +0.000444] |
| State ridge | +0.111220 | [-0.702927, +0.893555] | +0.008742 | [+0.003789, +0.014808] |
| State CART | +0.004452 | [-0.726959, +0.627409] | +0.006988 | [+0.002115, +0.012794] |
| State Makoto | +0.159733 | [-0.381457, +0.697734] | +0.008441 | [+0.003493, +0.014384] |
| Half · masked | -0.003367 | [-0.056079, +0.045546] | +0.000018 | [-0.000284, +0.000355] |
| Half · ridge | +0.000618 | [-0.057421, +0.048845] | +0.000008 | [-0.000281, +0.000301] |
| Half · CART | +0.009609 | [-0.035625, +0.053526] | -0.000008 | [-0.000343, +0.000313] |
| Half · 28-day shift | -0.008176 | [-0.086649, +0.072639] | +0.000354 | [-0.000096, +0.000940] |
| Half · on Soon | +1.053497 | [+0.488892, +1.637065] | +0.010511 | [+0.007727, +0.013202] |
| Full · masked | -0.020780 | [-0.072057, +0.034125] | -0.000052 | [-0.000399, +0.000340] |
| Full · ridge | -0.008522 | [-0.104874, +0.076334] | +0.000016 | [-0.000352, +0.000397] |
| Full · CART | +0.042600 | [-0.086265, +0.166128] | +0.000290 | [-0.000447, +0.001024] |
| Full · Makoto | +0.032987 | [-0.031802, +0.103846] | +0.000230 | [-0.000041, +0.000483] |
| Full · 28-day shift | +0.006497 | [-0.094054, +0.139394] | +0.000896 | [+0.000212, +0.001780] |
| Full · on Soon | +1.058929 | [+0.493694, +1.653544] | +0.010604 | [+0.007775, +0.013260] |

| Issue year | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART | Brier saved vs base | Binary gain vs base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 2010 | 2564 | -0.001505 | +0.001811 | +0.002796 | +0.000661 | +0.000063 | +0.075929 | +0.000580 |
| 2011 | 2487 | -0.005835 | -0.000211 | -0.006053 | -0.000133 | -0.000378 | -0.012368 | -0.000397 |
| 2012 | 1778 | +0.010865 | +0.000191 | +0.000576 | +0.000311 | -0.000062 | -0.005315 | +0.000189 |
| 2013 | 1486 | +0.011667 | -0.000531 | -0.005010 | -0.000303 | -0.001025 | +0.011674 | +0.000022 |

| Longitude | Events | vs Soon | vs two-part Makoto | vs state Makoto | vs matched ridge | vs matched CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| -180° to -90° | 1560 | +0.016391 | +0.000563 | +0.000474 | +0.000545 | -0.000393 |
| -90° to 0° | 1468 | -0.010154 | -0.000072 | +0.004574 | -0.000034 | -0.000400 |
| 0° to 90° | 635 | +0.021117 | -0.000136 | -0.006212 | -0.000169 | +0.000088 |
| 90° to 180° | 4652 | -0.001244 | +0.000641 | -0.003830 | +0.000167 | -0.000272 |

| Selected chance (%) | Forecasts | Mean (%) | Observed (%) | Occupied |
| --- | ---: | ---: | ---: | ---: |
| 0–0.0001 | 0 | — | — | 0 |
| 0.0001–0.001 | 3,562,285 | 0.0006386 | 0.0001684 | 6 |
| 0.001–0.01 | 1,627,116 | 0.0028864 | 0.0030115 | 49 |
| 0.01–0.1 | 585,379 | 0.0352013 | 0.0391200 | 229 |
| 0.1–1 | 349,701 | 0.3604769 | 0.3583061 | 1253 |
| 1–5 | 114,806 | 2.0869832 | 2.0303817 | 2331 |
| 5–10 | 14,010 | 6.8366522 | 6.7166310 | 941 |
| 10–25 | 4,733 | 14.1597361 | 14.0291570 | 664 |
| 25–50 | 582 | 32.8773444 | 26.8041237 | 156 |
| 50–100 | 204 | 71.5565279 | 59.8039216 | 122 |
