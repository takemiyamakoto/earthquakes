# What happens if we leave the most active cells alone?

[Hashed plan](PLAN.md) · [Development](dev.json) · [Main](replay.json) · [Separate 2026](extension.json) · [Decision](verdict.json)

The [older results](../references/README.md) suggested that corrections
often helped in cells outside Soon's highest 5% but lost in the most
active portion of the map. We used those older results to define this
supplement before reading new comparative scores. Keep Soon unchanged
in its top 6,520 cells at every issue. Elsewhere use each indicated
forecast's full adjustment. Break ties by ascending cell index. This
uses the issue's unmodified Soon rates and includes the exposure
penalty from every cell. No model or probability curve is refitted.

## Gains over Soon per M5+ event

| Window | Reports | Horizon | All cells corrected | Only lower 95% corrected |
| --- | --- | ---: | ---: | ---: |
| 2008–13 | Revised | 7 | −0.004530 | +0.001114 |
| 2008–13 | Delayed | 7 | −0.004330 | +0.001121 |
| 2008–13 | Revised | 30 | +0.003931 | +0.001594 |
| 2008–13 | Delayed | 30 | +0.004510 | +0.001590 |
| 2014–25 | Revised | 7 | +0.006742 | +0.001471 |
| 2014–25 | Delayed | 7 | +0.007343 | +0.001441 |
| 2014–25 | Revised | 30 | +0.007707 | +0.000858 |
| 2014–25 | Delayed | 30 | +0.007423 | +0.000868 |
| 2026 | Revised | 7 | +0.004919 | +0.004085 |
| 2026 | Delayed | 7 | +0.004813 | +0.004103 |
| 2026 | Revised | 30 | +0.001007 | +0.001263 |
| 2026 | Delayed | 30 | +0.000743 | +0.001279 |

Leaving Soon's top area unchanged looked attractive on development
weeks. It removed most of the new model's weekly and monthly gains
in 2014–25. The partial 2026 monthly forecast benefited slightly.
The stricter reliability comparison failed. The main choice stands.

[Code](guarded.py) checks the selection against a stable full sort on
each block's first issue. It computes each method's gain inside the
unchanged set and subtracts this from the independent full-grid scores
by region and quarter. The [earlier study comparison](../references/area.json)
also checks the inside gain of the three published models. Positive
paired differences in the JSON favor the guarded two-part Makoto model.
Rates can change the ordering of cells after the correction. We did
not impose an ordering constraint. See [commands](../RUN.md).
