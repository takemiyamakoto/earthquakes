# What changed at 127° E?

**The apparent tidal pattern did not generalize.** Conditioning on the location, mechanism and month of an earthquake, adding the continuous tidal interaction cost **0.0120 nats per target** relative to the local M4 history alone. The model improved on only two of 14 other slab grids. This is a retrospective timing comparison. It gives no estimate of future event counts, hazard or physical causation.

[Explore the two cells offline](viewer.html) · [Analysis plan](PLAN.md) · [Methods](METHODS.md) · [Research journal](JOURNAL.md) · [Decision](results/verdict.json)

![The northern contrast changes from +0.71 to −0.12 as the boundary exclusion grows. Every north minus south year range includes zero.](sensitivity.svg)

## Two cases determine the northern answer

We reproduced the five archived studies byte for byte. From 8 January 1990 through December 2025 there were 272 eligible Global CMT centroids in eleven one-degree cells. The 80 at 127° E split into 45 around 2° N and 35 around 6° N. Each had Mw ≥5, depth greater than 70 through 150 km, and no prior Mw ≥5.5 within seven days and 200 km. These are previously examined sites and years.

We compared the cosine of modeled lunar M2 stress phase, from −1 at its minimum to +1 at its maximum. The contrast is the change from 1990–99 to 2014–25 when the M2 and S2 stress phases reinforce one another, less the change when their separation exceeds 90°. The intervening years remain descriptive.

| Exclusion around 90° | 2° N | 6° N | North minus south | Paired 95% year range | Supported / 1,999 |
| --- | ---: | ---: | ---: | ---: | ---: |
| None | −0.278 | +0.714 | +0.993 | −0.650 to +2.409 | 1,723 |
| ±5° | −0.236 | +0.785 | +1.021 | −0.623 to +2.469 | 1,723 |
| ±10° | −0.433 | +0.059 | +0.491 | −0.733 to +1.844 | 1,224 |
| ±15° | −0.154 | −0.116 | +0.038 | −1.123 to +1.169 | 1,041 |

At 6° N the **8 October 1993** earthquake had cosine −0.565 at 146.92° separation. Omitting it gives +1.440. The **20 April 1995** earthquake had cosine +0.887 at 99.09°. Omitting it gives −0.012. The ±10° exclusion loses that event and other events close to the boundary. Omitting a whole sequence instead can remove several targets, including a reinforcing event tied to the 1995 case.

At both cells together the opposing mean rotated just **14.09 minutes**, with angular errors over year draws ranging from −2.58 to +4.53 **hours**. The resultant length rose from 0.193 to 0.470, with a change range from −0.373 to +0.596. Of the −0.276 change in mean cosine, −0.264 came from strength and −0.012 from direction by midpoint decomposition. Neither quantity is precise. Two peaks in the early smoothed distribution, near −175° and +37°, caution against interpreting a mean phase as one delay. No first-to-last rotation passed the [directional support rule](PLAN.md).

Original pooling gives +0.068, fixed common cell weights give +0.087 and equal changes give +0.218. Omitting the five selected local cases gives −0.112, −0.112 and approximately zero, respectively. Omitting 2016 gives −0.073, −0.039 and +0.099. Omitting one entire sequence at a time gives pooled values from −0.110 to +0.207. Across all eleven cells the original +0.198 falls to +0.112 without the seven and +0.100 without all 23 with small neighbors. Only seven cells support both halves in both endpoint eras. See [counts, effective sizes, support, magnitudes in Pa and every cell's angles](results/circular.json).

## The trough and the exposure

The seven late opposing cases followed a ComCat M4.0–4.7 neighbor within 50 km and 25 km depth in the previous week. Five were in the two local cells. All seven occurred during the negative half of the modeled M2 cycle. **Only 13 of 27** geographically separated counterparts did.

| 2014–25, opposing with neighbor | Observed | Expected cases under uniform eligible clocks | Observed cosine | Other qualifying clocks | Other days at same solar hour |
| --- | ---: | ---: | ---: | ---: | ---: |
| Two cells | 5 | 2.53 | −0.828 | +0.033 | −0.653 |
| Eleven cells | 7 | 10.38 | −0.811 | +0.028 | −0.583 |
| Other slabs | 27 | 29.58 | +0.075 | −0.016 | +0.099¹ |

¹ Only 25 of 27 had other same-hour clocks satisfying both conditions. Their observed mean was +0.048. The expected counts cover all receivers in each row's geography and era. The cosine controls condition further on the case group and leave out the event clock. The groups overlap. The estimates condition on each observed receiver and month, so they cannot show an absolute excess of earthquakes. [Eligible clocks and matching](results/exposure.json) include times with no earthquake and recompute the quiet and small-neighbor screens.

Matching without replacement on physical, station and sequence attributes gave a mean +0.245 in seven external analogues. Only two had the same mechanism class as their counterpart. Forcing class agreement gave +0.184 and tighter joint limits left only three matches. Comparing 27 external cases to 27 same-grid controls without neighbors gave a paired cosine difference of +0.249 (−0.522 to +0.910 across case years and grids). See the [post hoc support audit](results/overlap.json) and [detection study](../detection/).

## Search and generalization

The strongest selected pattern was the seven-event trough. With whole-month calendar shifts that preserve solar hour and the recorded neighbor labels, the fixed comparison's tail fraction was 0.0035. Repeating the declared 336 comparisons on every shift raised it to **0.1245**. Independent synthetic event clocks gave 0.013. That simulation rejected 39 of 499 null catalogs, above its nominal 5% rate. Separating the estimation of each statistic's scale from calibration of the maximum gave 103 of 1,999 independent null rejections and adjusted tails of 0.130 and 0.0165. This discrepancy matters. Independent synthetic clocks lose within-month reporting and sequence structure. Neither correction covers the earlier search that chose these places and periods. [Selection and power](results/selection.json) · [Independent recalibration](results/recalibration.json)

Across 1,630 external targets the continuous interaction lost against the neighbor-only model in 25 of 36 years. The paired 95% ranges were −0.0190 to −0.0056 by year, −0.0219 to −0.0026 by grid and year, and −0.0178 to −0.0060 by sequence. The solar/lunar main effects, the 90° split, and both placebo frequencies also lost. Removing the most represented grid from the scores left a loss of 0.0134 nats per target. Ten possible ComCat self-matches affected 442 of 388,491 eligible external slots and no case receivers. Excluding those links left a loss of 0.0121. [Slab folds](results/external.json) · [Year folds](results/original.json) · [Contamination check](results/quality.json)

A repeatable change in timing across independent receivers with high-quality station records, an independently validated ocean response and a predeclared forecast test could overturn this conclusion. The present analysis does not warrant adding a local tidal trigger to the live forecast.

## Reproduce offline

From the repository root, first prepare the original archived inputs following [the previous replication](../../../docs/downdip.md#reproduction) and [127° E study](../../../docs/east.md#reproduction), including the [coastline](../../../research/loading/coast.json). Use the pinned loading Python environment with NumPy 2.2.6, SciPy 1.15.3 and the archived finite-rupture dependencies.

```sh
sh research/showcase/tides/replay.sh test
sh research/showcase/tides/replay.sh originals
sh research/showcase/tides/replay.sh quick
```

`full` (default) combines the last two commands. `quick` skips the five earlier studies and still rebuilds every new comparison from the source exports into a fresh directory under `.cache/showcase/v1/tides`. It checks bytes against [the results](results/), [interactive page](viewer.html) and [plot](sensitivity.svg). Numerical differences across platforms can require inspection. To regenerate just the figures, run `python3 research/showcase/tides/view.py`. Local files suffice to open the interactive page. Neither the inputs nor the new computations are needed by the production site.
