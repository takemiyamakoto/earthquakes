# How movement changed probability but kept the same 2,265 hits

The [gated study](gate.md) caught exactly the same 2,265 locations
with the new patch movement enabled and disabled. Movement replaced
16,842 of 2,680,577 selected cell-days (0.63%). The other four
movement controls also caught the identical set. The net gain of four hits
over the earlier support model came from recalibrating the base map.
Both versions retain information from fitted geometry.

This audit uses the locked midnight maps for all 731 days of 2024–25.
Each forecast selects 3,667 of 73,336 cells after removing cells with
an M4.8+ event on earlier days of the UTC month. We score the first
M4.8+ event per cell-month, then exclude reports at exactly 10 km.
A discarded first event never promotes a repeat. The 2,348 targets
are the same for every comparison. No 2024–25 depths enter a forecast.

## Four missed opportunities near the cutoff

Only 129 event ranks changed. Movement raised 77 and lowered 52.
Six hits lay in the last 100 selected positions on the movement-off
map. All six stayed in. **All four misses in the next 100 positions
received negative local adjustments**, even though the window gave
each of them full weight. Changing just the event cell never switched
an outcome. Changing just its competitors would have added two hits.

| Date and location | Movement off | Only competitors move | Only event cell moves | Full update |
|---|---:|---:|---:|---:|
| 2024-01-19 · Salcha, Alaska | 3,703 | 3,694 | 3,705 | 3,695 |
| 2024-04-17 · Offshore Port McNeill, Canada | 3,673 | **3,661** | 3,760 | 3,741 |
| 2024-08-22 · South of Kokopo, Papua New Guinea | 3,761 | 3,745 | 3,834 | 3,824 |
| 2025-11-10 · Near Chos Malal, Argentina | 3,671 | **3,657** | 3,688 | 3,678 |

These are per-event rerankings. Each comparison replaces one
intensity or all its competitors, using a common scale before
normalization. A margin is the natural log of the ratio between
the event cell's probability and the last selected cell's probability.
Its change equals the local log adjustment minus the change in
the log cutoff. Ties favor the lower cell ID.

The M4.9 near Chos Malal (37.595° S, 69.999° W) remained the
closest miss. Its local score fell 0.01762, more than the 0.01247
decline in the cutoff. The resulting margin was −0.00742, leaving
it 11 places short. At Port McNeill, the offset component alone
contributed −0.05483 of the −0.05843 local change. The cutoff fell
by 0.01013, far too little to compensate.

## How movement reaches a cell

The [map code](../src/gate-maps.ts) sets the movement weight from
the earlier support map with movement off. Let d be the absolute log
ratio of that map's cell probability to its last selected probability.
The weight is one through d = 0.45, falls linearly to zero at d = 1,
then stays zero. The new level correction still applies everywhere.
The [fitted rule](../public/data/gate-model.json) sets all twelve
receiver multipliers to one. Patch weights vary by component,
agreement and time horizon.

This window gave zero weight to 2,241 of the 2,348 targets, partial
weight to 63 and full weight to 44. Of the 107 targets in reach, eight
had no local change. Movement lifted 49 local scores and lowered 50.
Among all 83 misses, 12 received local increases and 19 decreases.
The remainder could still move in rank as competing cells changed.

For each scored day the audit separately projects the displayed patch
movement through the fitted depth-weighted field. Applying local
support and the window gives contributions from offset, slope and
curvature. The script checks their sum against the local score change
at each event. It also checks the weighted average across all eligible
cells, including empty cells.

## Why mean log changed sign

All changes below are mean log probability in nats per event. Historical
is the historical shift alone relative to movement off. Weekly is the
additional change from enabling weekly shifts. The other columns compare
the specified arm directly with movement off.

| Period | Historical | Weekly | Full model | No taper | Taper with unit patch weights |
|---|---:|---:|---:|---:|---:|
| 2024 | +0.000166 | +0.000354 | +0.000520 | −0.001187 | +0.000552 |
| 2025 | −0.000141 | −0.000118 | −0.000259 | −0.000783 | −0.000317 |
| Pooled | +0.000015 | +0.000122 | +0.000137 | −0.000988 | +0.000125 |

Both historical and weekly changes went from helping in 2024 to
hurting in 2025. The sign reversal persisted with every patch weight
set to one. Applying the learned patch weights everywhere cost log
score in both years, even though it changed only three selected
cell-days compared with the tapered map. The pooled gain over
movement off had a 95% paired month range of −0.000221 to +0.000525
across 2,000 resamples. It includes zero.

The positive pooled difference came from normalization. The average
local adjustment was −0.000207, offset by +0.000345 when all cells
were rescaled to sum to one. The rescaling term barely changed between
years (+0.000339 then +0.000351). The local term turned negative
(+0.000182 then −0.000610). Already captured locations gained
0.000325 nats per event overall. Misses lost 0.004984.

To separate contributions, we subtract the average adjustment expected
under the movement-off map from the adjustment at the observed cell,
independently for each component. This centers each day's adjustments
on the same reference distribution. Their sum minus the [KL divergence
from the movement-off map to the moving map](motion-audit.md#accounting-for-probability-across-the-globe)
gives the log change exactly. Each day contributes once per qualifying
event.

| Period | Offset | Slope | Curvature | KL cost | Mean log change |
|---|---:|---:|---:|---:|---:|
| 2024 | +0.000235 | +0.000231 | +0.000084 | 0.000030 | +0.000520 |
| 2025 | +0.000039 | −0.000101 | −0.000167 | 0.000031 | −0.000259 |
| Pooled | +0.000139 | +0.000068 | −0.000039 | 0.000030 | +0.000137 |

The offset contribution weakened while slope and curvature changed
sign. These contributions share one normalization cost. They describe
the fitted model and do not estimate the result of retraining each
component separately.

In 2025 the 33 misses cost 0.34442 nats in total, outweighing 0.04533
gained on the hits. The M6.2 southwest of Bluff, New Zealand on
29 April fell from rank 4,082 to 4,346 and cost 0.18280 nats.
It accounted for 61% of that year's net loss. Dropping any one UTC
month still leaves the 2024 gain and 2025 loss with their original signs.

## Reproduce

With Node 24, from the project root, run

```sh
node scripts/gate-audit.mjs --check
node --test tests/gate-audit.test.mjs
```

The [script](../scripts/gate-audit.mjs) verifies the [original lock](../public/data/gate-lock.json)
and uses the same [forecast engine](../scripts/score-gate.mjs).
It reproduces all six scores, all five area comparisons and all paired
calendar-month ranges in the [published results](../public/data/gate-score.json).
It checks the [audit file](../public/data/gate-audit.json) byte for byte.
No weights are fitted. This retrospective analysis of inspected years
cannot establish physical motion or performance in new years.
