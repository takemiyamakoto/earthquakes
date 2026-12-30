# Why more count skill found few additional events

[Diagnostic plan](PLAN.md) · [Results](results.json) ·
[Issue partitions](flows.json) · [Occupied ranks](ranks.json)

**At the 5% budget, the sequence correction changed the selected
cells in fewer than 0.14% of the available slots.** In the revised
replay none of those changes affected a recorded event. The
intersection of the two selected sets contributed 94.7% of the count
gain over the earlier activity forecast, rising to 96.1% under delays.
This diagnostic uses the [sixth study](../../makoto-local/sequence/README.md)
and its 50 disjoint weekly forecasts from January 1 through December 10,
2026. Both scenarios score the same 1,949 M5+ events in 1,494 occupied
cell-weeks. Their last interval ends December 17 at 00 UTC, excluded.

## What crossed the line?

Each week take the 6,520 highest means of 130,392 equal-area cells,
with smaller cell ID first on ties. The two models each have 326,000
slots over the 50 weeks. Measure entry and exit from activity Makoto
to sequence Makoto. Gains include the exposure penalty on empty cells.

| Reports | Selection | Cell-weeks | Eligible for correction | Events | Count gain, nats |
| --- | --- | ---: | ---: | ---: | ---: |
| Revised | Both | 325,548 | 85,881 | 1,818 | +5.08889 |
| Revised | Entered | 452 | 22 | 0 | −0.00063 |
| Revised | Exited | 452 | 452 | 0 | +0.02941 |
| Revised | Neither | 6,193,148 | 13,198 | 131 | +0.25680 |
| Delayed | Both | 325,595 | 82,348 | 1,816 | +6.32012 |
| Delayed | Entered | 405 | 14 | 0 | −0.00051 |
| Delayed | Exited | 405 | 405 | 1 | +0.00879 |
| Delayed | Neither | 6,193,195 | 11,532 | 132 | +0.24724 |

Only 22 revised entrants were eligible for an adjustment. Another
430 entered with **unchanged** means because other cells fell below
them. The 452 revised entrants together had an expected count of only
0.330 after adjustment. Under delayed reporting the sole lost event
was in cell 109519, centered at 43.0306° N, 127.3077° W. Its rank in
the June 25 issue moved from 6,485 to 6,523. These are grid centers
and weekly issue dates. They do not specify event coordinates or times.

## Why a count gain can coexist with unchanged capture

With y observed events, base mean b and new mean m, the change is
y log(m/b) + b − m. Allocate one log term to each occupied cell and
the rest to repeated events. Keep the penalty separate. The first
term alone does not measure binary calibration.

| Reports | First log terms | Repeat log terms | Penalty change | Total nats | Weeks ahead |
| --- | ---: | ---: | ---: | ---: | ---: |
| Revised | −12.279 | +6.630 | +11.023 | +5.374 | 30 / 50 |
| Delayed | −14.297 | +3.636 | +17.236 | +6.576 | 33 / 50 |

The reduction in total expected count contributed more than the net
gain. Expected counts moved from 1,950.87 to 1,939.85 with revised
reports and from 1,948.89 to 1,931.65 with delays. In both scenarios
the new mean total was farther from 1,949. Better spatial count score
can coexist with worse calibration of a pooled total.

The revised gain of +0.002758 nats per event over activity had a
paired weekly 95% range of −0.001578 to +0.007404. Under delays the
gain was +0.003374 and the range −0.000423 to +0.007500. Each
advantage survived omitting any one issue. Omitting the five most
favorable weekly score changes left −0.001307 and −0.000133.
This is a sensitivity analysis on already examined results. Earlier
sequences may persist across weeks. The reporting delays are
simulated, and the upstream Soon forecast stays fixed.

## Why the comparison with Soon is different

Sequence Makoto captured 24 additional events over Soon in the
revised 5% comparison. Entrants contained 27 events in eight occupied
cell-weeks. Exits lost three events in three occupied cell-weeks.
**One week accounts for 18 of the 24 additional events.** Both
models built on top of Soon had already captured the two contributing
cells in the October 8 forecast. The table gives revised ranks.

| Cell | Center | Events | Soon | Activity | Sequence |
| --- | --- | ---: | ---: | ---: | ---: |
| 73667 | 7.5933° N, 81.4826° W | 10 | 6,592 | 6,397 | 6,388 |
| 73669 | 7.5933° N, 80.3470° W | 8 | 6,609 | 6,144 | 6,141 |

With delays, the same two cells contributed 18 of 22 net additional
events. The upstream activity correction accounts for the change
in membership in both cases.

## Captured events out of 1,949

The relative ranking also depends on the area. Each number counts
all events including repeats. The fixed budgets were declared before
computing the new curves. No budget is an operational threshold.

| Cells per week | Soon | Activity | Sequence | Activity delayed | Sequence delayed |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 90 | 91 | 91 | 93 | 92 |
| 10 | 214 | 215 | 213 | 215 | 215 |
| 100 | 468 | 466 | 465 | 466 | 466 |
| 652 | 926 | 941 | 942 | 940 | 939 |
| 1,304 | 1,227 | 1,217 | 1,213 | 1,217 | 1,214 |
| 2,608 | 1,509 | 1,510 | 1,508 | 1,510 | 1,508 |
| 3,912 | 1,645 | 1,645 | 1,645 | 1,646 | 1,645 |
| 6,520 | 1,794 | 1,818 | 1,818 | 1,817 | 1,816 |
| 13,039 | 1,910 | 1,911 | 1,911 | 1,911 | 1,911 |
| 32,598 | 1,941 | 1,941 | 1,941 | 1,941 | 1,941 |
| 65,196 | 1,947 | 1,946 | 1,946 | 1,946 | 1,946 |
| 130,392 | 1,949 | 1,949 | 1,949 | 1,949 | 1,949 |

## Verification

From this directory run `python3 -B review.py` and
`shasum -a 256 -c SHA256SUMS`. The standard-library check recomputes
the summaries from saved ranks and partitions. It tests the archived
totals, accounting identities, rank changes and intervals. It cannot
independently reconstruct the means without the earlier archives.

The results include each issue's scores and net capture, plus changes
per recorded event after dropping the largest gain, the five largest
gains and the busiest issue. The capture changes after omission are
fractions of the retained events. The 2,000 bootstrap draws sample
whole weeks jointly for each comparison with Python's random.Random
and seed 3. Ranges use interpolated 2.5th and 97.5th percentiles.

For a numerical reconstruction from the repository root use the
[sixth study's archived inputs](../../makoto-local/RUN.md), including its
2026 sequence example rows. Use a clean Python path and one math thread.

```sh
unset PYTHONPATH
export OPENBLAS_NUM_THREADS=1 VECLIB_MAXIMUM_THREADS=1 MKL_NUM_THREADS=1
export OMP_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1
p=.cache/loading/py/bin/python
w=research/makoto-placement/threshold
"$p" research/makoto-local/sequence/verify.py
"$p" -m unittest discover -s "$w"
"$p" "$w/crossing.py"
"$p" "$w/review.py"
```

The grid pass rechecks the lock and file digests, compares full
scores and expected totals against archived values and reproduces
the occupied ranks and partitions byte for byte. The first run
took 14.67 seconds with a maximum resident set of 951,189,504 bytes.
The original rank file lists each occupied cell as [zero-based cell
ID, event count, Soon rank, activity rank, sequence rank]. Sum the
counts whose one-based rank is at most any requested budget to recover
the entire event curve. Counting qualifying rows gives the occupied
curve. No later observation, data download or new fit was needed.
