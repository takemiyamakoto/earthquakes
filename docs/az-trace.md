# Why the adaptive map missed Qaraçala

The [first-event replay](clean.md) lost one hit to its fixed-shape refit.
**The change in level weights alone moved this cell outside the selected
area.** Both the historical adjustment and the rolling update pushed it
farther out. The largest rolling penalty came through shared fitted sheets
from other cells.

This is a retrospective explanation of a known disagreement. It tests
the archived calculation for one place and day. It cannot establish a
geological cause or select a new forecasting rule.

## One issue, four rankings

The 19 January 2024 map used reports strictly before 00:00 UTC. The
M4.8 event `us6000m4sd` near Qaraçala, Azerbaijan, arrived at 18:05 UTC.
Its epicenter (39.8359° N, 48.8025° E) falls in cell 60347, centered at
40.1220° N, 49.0463° E. It was the cell's first M4.8+ report that UTC
month. Its catalog depth of 50.837 km passes the scoring filter. The
reconstruction joins the event to the maps by epicenter after issuance
and uses no reported 2024 depths.

Each map selected 3,667 of 73,336 equal-area cells. The margin is the
natural log of the assigned cell probability divided by the probability
at rank 3,667. A negative value here means a miss.

| Adjustment to the common activity map | Rank | Log margin | Change in local log intensity from preceding row |
|---|---:|---:|---:|
| Separate fixed-shape refit | 3,633 | +0.02565 | — |
| Adaptive level weights with movement disabled | 3,679 | −0.00576 | −0.04220 |
| Add historical movement | 3,714 | −0.03029 | −0.02331 |
| Add rolling movement | 3,776 | −0.05217 | −0.03922 |

The fixed-shape refit and adaptive model use different weights for
the same 12 level features. The largest negative changes were

- **−0.01796** from putting more weight on the region's below-average
  fraction of smaller first reports with depths other than 10 km.
- **−0.01743** from giving less weight to the fitted sheets' support
  in this cell.
- **−0.01408** from giving less weight to the positive fitted depth
  contrast here.

The other nine changes netted +0.00728. These terms describe the
catalog's reporting patterns and the pre-2024 fit. The fitted depth
contrast is a smoothed, depth-weighted mass ratio.

Across all three changes the local log intensity fell by 0.10472.
Renormalization added 0.01179, leaving a log probability change of
−0.09293. The cutoff fell by 0.01510 on the same log scale. Applying
only the local change against the fixed refit's competitors yields
rank **3,797**. Changing only the competitors yields **3,580**.
The competitors' changes helped.

## Which prior observations mattered

No M4+ report in the input catalog fell in this cell during the 365 days
before issuance. Seven fell within 155 km of its center, none in the
preceding week. Three contributed to its 90-day activity estimate.
The November 8 pair and December 7 event were 112–130 km away. Their
combined contribution was 4.31% of raw intensity before calibration.

The geometry uses separate residuals for M4.8+ and M4.0 to below M4.8.
An occupied month counts once per cell and magnitude band. Historical
geometry counts months with an unpinned depth in 2012–23. The rolling
step counts reports regardless of depth. Its most recent update covered 15 January 2023 through
14 January 2024 UTC. Expected counts allocate each band's global
occupancy in proportion to the background map.

| Source of the adjustment | Occupied months | Expected | Offset | Slope | Curvature | Net log intensity |
|---|---:|---:|---:|---:|---:|---:|
| Historical M4.8+ | 2 | 0.353 | +0.00201 | +0.00261 | −0.01285 | −0.00822 |
| Historical smaller | 1 | 1.304 | −0.00631 | +0.00148 | −0.01025 | −0.01509 |
| Rolling M4.8+ | 0 | 0.045 | −0.03090 | −0.00143 | −0.00372 | −0.03605 |
| Rolling smaller | 0 | 0.166 | −0.00171 | −0.00193 | +0.00048 | −0.00317 |

The biggest term was the rolling M4.8+ offset along fitted sheet
normals. To locate its source, we recomputed the directions with the
target cell's past residual set to zero, holding all expected counts
fixed. The combined rolling adjustment remained **−0.04097**. Keeping
only the target cell's residual instead gave **+0.00291**. The
negative contribution required information from other cells.

We also zeroed the residuals of each occupied neighbor within 155 km
one at a time. The largest nearby effect was from cell 59978,
94.85 km away center to center. It had two occupied M4.8+ months and
one smaller-event month. Setting its two rolling residuals to zero
reduced the combined penalty to **−0.00560**. The same neighborhood
can raise the short-term activity estimate and push the fitted shape
adjustment down. Each patch direction is normalized, so the effects
of these separate probes do not add. They explain model sensitivity
at this cell, without attributing physical movement to a particular event.

## Reproduce

With Node 24 from the repository root, run

```sh
node scripts/az-trace.mjs --check
node --test tests/az-trace.test.mjs
```

The [trace](../public/data/az-trace.json) includes probabilities,
cutoffs, individual coefficients, trigger distances and neighbor
probes. The [script](../scripts/az-trace.mjs) checks the sealed inputs
and reconciles the calculation with the [switch audit](../public/data/clean-switches.json).
It only creates a new output when the file is absent. No fitting,
network access or private training cache is required.
