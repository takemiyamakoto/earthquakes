# Weekly chances of at least one M5+ earthquake

**Keep the earlier probabilities.** Across 624 weekly issues from
2014 through 2025, the new Makoto forecast captured 33 more
occupied cells than earlier two-part Makoto at the same budget
of 652 cells per issue. Simulated reporting delays raised
that difference to 45. Most of the ranking improvement came from
combining earlier forecasts. The new learned correction reduced
accuracy on both proper scores relative to that combination.

The [plan](PLAN.md) preceded fitting. The [lock](lock.json) followed
training on 2012–13 and preceded the new 2014–25 comparisons.
All dates have been studied before. This is an exploratory replay.
Revised and delayed inputs share the same outcomes and the same
upstream Soon forecast. Neither condition tests live reporting.

## A small shift in ranking

A cell is occupied if at least one M5+ earthquake appeared there
during the week. Each forecast ranks 130,392 cells including empty
ones. Across 81,364,608 forecasts, 20,761 events occupied 16,357
cell-weeks. In the table below each column uses the top 652 cells
per issue, about 0.5% of the grid. Hits count occupied cells.

| Forecast | Revised hits | Delayed hits |
| --- | ---: | ---: |
| Earlier two-part Makoto | 7,268 | 7,261 |
| Fixed combination with count ceiling | 7,299 | 7,299 |
| New Makoto correction | 7,301 | 7,306 |

In the revised replay this moves coverage from 44.43% to 44.64%
over the earlier two-part model. The earlier direct binary Makoto
model already found 7,301. At the tighter limit of 65 cells the new
method found 2,472 compared with the two-part model's 2,484.
The [full tables](tables.md) include captured events, alternative
budgets, 29 earlier controls and both reporting conditions.

## What the model adds

A higher count can reflect repeat events. Translating the sequence
forecast into chances with a Poisson assumption implied 19,284
occupied cells in the revised replay. The fixed combination of
earlier binary and two-part Makoto probabilities, adjusted by the
count change and capped at the count mean, implied 15,728.
A linear adjustment plus Makoto Learn's nonlinear residuals raised
that to 15,855, 3.1% short of observed occupancy. At chances of
at least 50% the direction reversed. The new model expected 126
of 204 cases and observed 117. Under delay it expected 138 of 222
and observed 118. Overall agreement can hide overconfidence.

Gains below compare the new Makoto method with earlier two-part
Makoto. Positive values favor the new method. Brier reduction is per
million cell forecasts. Log gain is in nats per occupied cell, with
empty cells included in scoring.

| Period and input | Brier reduction | Log gain |
| --- | ---: | ---: |
| 2014–25 revised | −0.018066 | +0.000483 |
| 2014–25 delayed | −0.010851 | +0.000667 |
| Partial 2026 revised | +0.026140 | +0.000579 |
| Partial 2026 delayed | +0.016481 | +0.000884 |

All four main changes have paired 95% resampling ranges spanning
zero with either one-year or two-year blocks. Brier improved in only
three of twelve revised years and five delayed years. The refit
using activity in place of the sequence mean did better on Brier
in both main replays. Compared with matching ridge, Makoto's
nonlinear terms added 0.000043 nats per occupied cell in both
and worsened Brier in both. Only the comparison against the simple
Poisson conversion passed the required interval and extension checks.

The separate partial 2026 replay covers 50 issues, 6,519,600
cell forecasts, 1,494 occupied cells and 1,949 events. The point
gains over earlier two-part Makoto reversed the Brier result, but the
fixed combination still beat the new learned adjustment on both
scores. The [adoption criteria](decision.json) failed. These
historical estimates establish no operational use.

## Check the findings

Run `python3 -B review.py` from this directory for a portable
audit of the [main](replay.json) and [extension](extension.json)
tables. [Methods and reproduction](METHODS.md) describe the numerical
replay and [single-cell inspector](inspect_cell.py). Four regenerated
controls matched earlier weekly scores to within 6 × 10⁻¹⁴.
Independent full-grid calculations on the opening issues of all
seven scoring blocks matched the compiled scorer to within 1.1 × 10⁻¹⁰.
