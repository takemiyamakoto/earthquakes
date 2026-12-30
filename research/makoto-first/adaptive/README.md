# Learning when to follow a forecast disagreement

[Plan](PLAN.md) · [Development lock](results/choice.json) ·
[Methods and rerun](METHODS.md) · [2014–25](results/corrected/replay.json) ·
[Partial 2026](results/corrected/extension.json) · [Verdict](results/corrected/decision.json)

**Makoto improved the 30-day forecast over a matched ridge adjustment
in both reporting scenarios.** It did so again in partial 2026. The
advantage over matched CART remained uncertain. Daily adjustments
hurt the earlier model during 2014–25. No horizon met all requirements
for reliability. This is exploratory evidence on previously inspected
periods. Keep the operational forecast unchanged.

The starting forecast is the earlier [two-part Makoto model](../../makoto-horizons/README.md).
The new model learns when to act on four differences between forecasts.
For example, would moving further toward the two-part estimate wherever
it exceeds a direct count estimate improve the score? The learner can
also reverse direction. The selected policy reallocates expected
counts **within a region** at each issue, leaving its total unchanged.
All three new methods share the starting forecast and the same inputs.
The differences between the final three columns measure the extra
value of Makoto's nonlinear functions compared with ridge and CART.

## Count score gains over Soon

Nats per recorded M5+ event, with all 130,392 cells scored, including
zeros. The last three columns are matched adjustments. The 2026
extension uses complete windows through December 21.

| Years | Reports | Days | Events | Two-part | Ridge | CART | Makoto |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2014–25 | Revised | 1 | 20,821 | +0.009368 | +0.008929 | +0.008892 | +0.008695 |
| 2014–25 | Delayed | 1 | 20,821 | +0.009459 | +0.008990 | +0.008998 | +0.008742 |
| 2014–25 | Revised | 7 | 20,761 | +0.006742 | +0.006734 | +0.007174 | +0.007031 |
| 2014–25 | Delayed | 7 | 20,761 | +0.007343 | +0.007225 | +0.007534 | +0.007495 |
| 2014–25 | Revised | 30 | 20,550 | +0.007707 | +0.007892 | +0.008270 | **+0.008398** |
| 2014–25 | Delayed | 30 | 20,550 | +0.007423 | +0.007837 | +0.008172 | **+0.008330** |
| 2026 | Revised | 1 | 1,971 | +0.012375 | +0.013389 | +0.013410 | +0.013622 |
| 2026 | Delayed | 1 | 1,971 | +0.015243 | +0.016183 | +0.016308 | +0.016526 |
| 2026 | Revised | 7 | 1,949 | +0.004919 | +0.005877 | +0.006022 | +0.006513 |
| 2026 | Delayed | 7 | 1,949 | +0.004813 | +0.005636 | +0.005710 | +0.006150 |
| 2026 | Revised | 30 | 1,839 | +0.001007 | +0.002619 | +0.003013 | +0.003117 |
| 2026 | Delayed | 30 | 1,839 | +0.000743 | +0.002383 | +0.002739 | +0.002935 |

Weekly and 30-day Makoto gains over Soon were positive in every
main replay year under both scenarios. Weekly matched CART had a
small overall edge. The 2026 point comparisons favor Makoto in this
table. Earlier standalone ridge still leads at 30 days with revised
reports (+0.004368), based on only 11 complete issues.

## How much did nonlinear search add at 30 days?

Paired 95% resampling ranges on 2014–25, nats per event.

| Reports | Compared with | Gain | Region and quarter | Two-year periods | Years won |
| --- | --- | ---: | --- | --- | ---: |
| Revised | Matched ridge | +0.000506 | +0.000066 to +0.001083 | +0.000138 to +0.000921 | 7/12 |
| Delayed | Matched ridge | +0.000493 | +0.000081 to +0.001036 | +0.000093 to +0.000908 | 8/12 |
| Revised | Matched CART | +0.000127 | −0.000364 to +0.000538 | −0.000690 to +0.000810 | 9/12 |
| Delayed | Matched CART | +0.000158 | −0.000351 to +0.000568 | −0.000706 to +0.000888 | 8/12 |

The gains over unmodified two-part Makoto were +0.000691 and
+0.000907. Both sets of intervals included zero. With revised
reports, 13.82 of the additional 14.20 nats came from the first
event in each occupied cell-window. With delays it was 14.55 of 18.64.

The [fixed-parameter attribution](ATTRIBUTION.md) assigns +0.000781
and +0.000790 to disagreement between two-part and direct-count
Makoto. Other terms offset part of this with revised reports.
In 2026 the contrast with steady activity contributed most
(+0.001492 and +0.001511). These are [additive score assignments](results/attribution.json)
for correlated inputs. They cannot establish causal effects.

Removing the time contrast and refitting **helped** the daily model
by +0.000336 revised and +0.000343 delayed in 2014–25. At longer
horizons it was unclear whether that contrast helped. No scenario
passed the predefined temporal test.

## A weekly lead for future tests

The unselected direct policy lets regional totals change. At seven
days it gained +0.008001 revised and +0.008330 delayed over Soon.
Both paired ranges cleared zero against Soon and its own matched
ridge and CART in both scenarios. Point advantages recurred in
partial 2026. Against the two-part starting forecast the delayed
region-quarter range extended below zero (−0.000141 to +0.002066).
This is a secondary observation. Switching policies now would select
on replay results.

## Audit and reporting correction

The plan was hashed before fitting. The first rolling history was
2008–09. After 2010–13 development, the code and choice were sealed
at 15:40 UTC on December 29, 2026. A development consistency check
during replay found overlapping names for the earlier direct-count
ablation and the new unconstrained branch. Its original paired
comparisons used the earlier ablation. [The correction](LABELS.md)
was hashed before the main summary existed. **Use only the corrected
summaries.** All original files remain intact.

The [corrected development minimum](results/corrected/selection.json)
for the direct policy is −0.004917, replacing −0.001101. The local
policy still wins at −0.000344. Its results and verdict are identical
throughout. All 19 labels are now unique. The [independent checks](correct.py)
matched the first-event, repeat and expected-count changes for both
policies. Full opening-issue totals agreed within 6 × 10⁻¹¹.
Run `python3 -B research/makoto-first/adaptive/verify.py` from the project
root for a read-only check of this package without the caches.
