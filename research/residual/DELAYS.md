# How much of the daily gain survives slower reports?

**Deep retained a small lead over both matched controls in 2014–25.**
With slower, less precise reports, its daily gain over Soon fell by 33%
to +0.004826 nats per event. This falls just below the main study's
+0.005 target. In the separate 2026 extension Deep trailed CART under
both reporting assumptions.

This is a **post hoc sensitivity check**. The [original study](PLAN.md)
applied its delay scenario to Deep. Here the same perturbation is also
applied to ridge and CART. We reused the fitted coefficients in every
window, with no new training, tuning or selection. All years were
previously examined.

## Gains over Soon

All entries are nats per recorded M5+ event on the same daily grid.
The last two columns compare Deep directly with the other learners.

| Period and reports | Events | Deep | Ridge | CART | Deep − ridge | Deep − CART |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 2014–25, revised | 20,821 | +0.007231 | +0.006519 | +0.006533 | +0.000712 | +0.000698 |
| 2014–25, delayed | 20,821 | +0.004826 | +0.004078 | +0.003938 | +0.000748 | +0.000888 |
| 2026, revised | 1,971 | +0.013395 | +0.013298 | +0.014065 | +0.000098 | −0.000670 |
| 2026, delayed | 1,971 | +0.005599 | +0.005412 | +0.005981 | +0.000187 | −0.000382 |

The extension ends on 21 December. In both periods and both scenarios,
Deep's gains agree with the [main Rust replay](results/scores-replay-1.json)
and [extension](results/scores-extension-1.json) to within 5.4 × 10⁻¹⁷ nats
per event.

## Where Deep gained with the original reports

The recent group comprises cells with an M4+ report within 100 km over the
preceding seven days. The outside group includes all other cells. Each
component in the next table divides its own total gain by **all events in
that period**, so the two entries add to the overall contrast. Differences
in the last digit reflect rounding.

| Period | Control | Recent | Outside | Deep − control |
| --- | --- | ---: | ---: | ---: |
| 2014–25 | Ridge | +0.000357 | +0.000355 | +0.000712 |
| 2014–25 | CART | +0.000116 | +0.000582 | +0.000698 |
| 2026 | Ridge | +0.000108 | −0.000011 | +0.000098 |
| 2026 | CART | −0.000707 | +0.000037 | −0.000670 |

In 2014–25 the advantage over ridge was almost evenly divided. Outside
cells supplied 83% of Deep's gain over CART. The recent group contained
9,946 events and the outside group 10,875. In 2026 the counts were 997
and 974. The extension's loss against CART arose in the recent group.

## Differences across complete fit windows

| Window | Events | Revised Deep − ridge | Revised Deep − CART | Delayed Deep − ridge | Delayed Deep − CART |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2014–15 | 3,320 | +0.002362 | +0.000985 | +0.001538 | +0.000562 |
| 2016–17 | 3,272 | −0.000694 | +0.000730 | −0.000220 | +0.001389 |
| 2018–19 | 3,413 | +0.000243 | +0.001882 | +0.000794 | +0.001612 |
| 2020–21 | 3,676 | +0.000870 | +0.000162 | +0.000449 | +0.000251 |
| 2022–23 | 3,505 | +0.000341 | +0.000099 | +0.000354 | +0.000080 |
| 2024–25 | 3,635 | +0.001110 | +0.000413 | +0.001535 | +0.001479 |

Each entry compares Deep with the named control under the same reporting
assumptions. With either input, Deep won five of six windows against ridge
and all six against CART. Removing any single window left all four pooled
contrasts positive.

For a stress test of time dependence, enumerate all 46,656 ordered
resamples of six complete two-year windows with replacement. Keep each
forecast pair together and divide summed differences by summed event counts.
The central 95% ranges with revised reports were **−0.000002 to +0.001442**
against ridge and +0.000272 to +0.001243 against CART. With delayed reports
they were +0.000262 to +0.001230 and +0.000396 to +0.001362. The result
against ridge with revised reports depends on how uncertainty is measured.
The original paired geographic and quarterly range was entirely positive.
There are only six time blocks, the rolling fits share training data and
this diagnostic was chosen after the primary comparison. None of these
ranges establishes prospective performance. A single partial year cannot
support this resampling in 2026.

## Reproduction and limits

For the most recent two days, [the perturbation](TRIGGERS.md) shifts
latitude by ±10 km and magnitude by ±0.2. It withholds smaller reports
through one day and provisional M5+ reports through one hour. It then
rebuilds the recent group and its inputs. In 2014–25 that removed 712,929
cell-issues and added 52,000, reducing the number of target events in
the recent group to 9,112. In 2026 it removed 56,416 and added 4,201,
leaving 929 events in the recent group. All outcomes remain in the score.

For an outside log adjustment b in one cell, its total gain across
multiple issues depends only on aggregate counts and exposure through
Σy × b − Σμ × (exp(b) − 1). Start with the saved outside aggregates,
add the original recent rows evaluated with b, subtract the delayed
recent rows evaluated with b and add those rows back at their own
delayed recent adjustments. This covers every cell, including the empty
ones. The [script](delays.py) checks the masks, common labels and rates,
nonnegative remaining exposure, the original scores by component and
the independently computed Deep totals.

This exercise holds the historical Soon and Next forecasts and the
outside inputs fixed. The revised catalog cannot supply actual historical
report vintages. The exercise tests the sensitivity of the additional
corrections. Measuring operational performance would require as-of
records for every upstream model.

After the [main run](RUN.md), compare the saved [numerical results](results/delays.json)
from the repository root using Python 3.11+ and NumPy 1.26 or newer.

```sh
.cache/loading/py/bin/python -B research/residual/delays.py
```

The script uses three workers with one numerical library thread each.
The original run used `--record` to create the report once.
