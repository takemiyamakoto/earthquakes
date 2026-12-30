# How much did timestamp rounding matter?

**Makoto's delayed placement model still trailed sequence at all three
horizons in 2014–25.** Rounding changed the provisional magnitude or
visibility of at least one report on about a quarter of the daily and
weekly issue dates. Aligning that one input to the Rust arithmetic moved
the main count score by at most 0.00002238 nats per event. The study's
threshold for material improvement was 0.002.

This diagnostic uses the [original fits](../results/fits) unchanged.
We altered only the sign of the provisional ±0.2 magnitude shift when
issuing forecasts. The exercise cannot tell us how training with a
different rule would affect the results. The main experiment remains
as scored and the historical reporting delays remain simulated.

## Count gain over the unchanged sequence model

Positive values favor Makoto placement. The denominators include every
recorded event across each period. Changes that round to zero appear
as zero. The three horizons share observations within each period.

| Period | Days | Affected issues | Original | Aligned | Change |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2014–25 | 1 | 1,102 / 4,383 | −0.00070845 | −0.00068607 | +0.00002238 |
| 2014–25 | 7 | 156 / 624 | −0.00010524 | −0.00009123 | +0.00001401 |
| 2014–25 | 30 | 32 / 144 | −0.00103478 | −0.00105462 | −0.00001984 |
| Partial 2026 | 1 | 11 / 355 | +0.00038809 | +0.00038809 | 0 |
| Partial 2026 | 7 | 2 / 50 | +0.00132684 | +0.00132884 | +0.00000200 |
| Partial 2026 | 30 | 1 / 11 | −0.00069128 | −0.00069128 | 0 |

## Captures and chances

At 1,304 or 6,520 cells per issue, the number of events and occupied
cells captured by Makoto placement stayed identical on every issue.
At 130 cells, alignment added one event and one occupied cell on the
daily issue of 26 October 2014 UTC. It cost one event and one occupied
cell on the weekly issue of 6 May 2015 UTC. All other totals held.
Equal totals do not imply identical selected locations.

Brier reduction per million cell forecasts and binary log gain per
occupied cell also kept their original signs in every comparison
against sequence. The largest Brier movement was at 30 days in
2014–25. The reduction went from −0.040854 to −0.043683 per million.
The largest change in binary log gain was at one day in 2014–25,
from −0.000240 to −0.000213 nats per occupied cell.

## Audit

All 1,304 affected horizon and issue combinations reproduced the
original archived scores exactly before the alternate calculation.
The [effects](effects.json) include every changed issue and summary
values for each of the six placement variants. See the
[diagnostic plan](PLAN.md), [method and reproduction](METHODS.md) and
[independent timestamp check](../verification/README.md).
