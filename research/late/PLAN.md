# A forecast that knows which reports are still on their way

31 December 2026 JST, written before any forecast here was made or scored.

## Why

The [first-week design](../../docs/soon.md), called Soon here, reads earthquakes down to M4.0.
It was designed and scored on the finished catalog. The [arrival study](../makoto-arrivals/PLAN.md)
asked USGS when each report of 2026 was first listed. Within a day it had listed 33% of
M4.0-4.4, 56% of M4.5-4.7, 86% of M4.8-4.9 and 95% of M5 and above. Most of the others took two
to six weeks. That study measures what this costs Soon. This one tries to win it back.

Soon compares the aftershocks on record with the number that should be there, and already
allows for those that are never recorded. It does not know that recent ones may not be listed yet.
So it should take a missing report for a missing earthquake and rate active sequences too low.

## Data

* The catalog tables of Soon, unchanged, to 21 December 2026. No 2027 earthquake is
  requested or read, and no depth of one.
* **Real delays**: the 2026 histories of the arrival study, read only. A new random sample of
  earlier years from the same USGS service tests whether delays are stable, one request at a time,
  at most one a second.
* **Drawn delays** for every other report since 1990, from real ones of the same size class and
  region. Whether a report is slow may also depend on a recent large earthquake nearby, if the
  real ones show that. A draw never looks at what happened later. The same draw serves every arm.
* A report exists from the moment it was listed, with its true origin time and revised place
  and size. Revisions are not tested here. The arrival study found them small.

## Arms

All forecast M5+ per cell for the next 24 hours, issued at midnight UTC. Seven days is secondary.

1. **Complete**: Soon on the finished catalog. An upper limit that nobody could have issued.
2. **Unchanged**: Soon as it is, reading only what had been listed.
3. **Large only**: the [earlier design](../../docs/next.md), which reads M4.8+, on what had been listed.
4. **Aware**: Soon on what had been listed, with the number of aftershocks that should be on
   record multiplied by the share expected to be listed at their age, by size class and region.
   Nothing is refitted.
5. **Retrained**: *aware*, with the pace and the forests trained on listed records of earlier windows.
6. **Informed**: *retrained*, with features that say how much of the recent record is still due.

Triggering laws and maps keep Soon's fits. Windows, scored cells, seeds and numbers of trees are Soon's.

## Choice and rules

Choose between 4, 5 and 6 on 2000-2013: the simplest one that no other beats by 0.002 nats or more
at 24 hours. Then lock the code, tables and choice, and score 2014-2025 and 2026 **once**. In 2026 the
delays are real wherever a history is known. The shares it uses come from earlier years, if their
sample is usable, and otherwise that is reported as a limit.

Scores are nats per M5+ event, with 95% ranges from resampling regions by quarter, as in Soon.

1. **Does it help?** Chosen against *unchanged*: at least +0.005 in 2014-2025, a range above zero,
   and ahead in 2026.
2. **Are small earthquakes worth reading in real use?** Chosen against *large only*: a range above
   zero in 2014-2025, and ahead in 2026.
3. **How much is won back?** (chosen - unchanged) / (complete - unchanged), with no pass mark.

## Checks before the lock

* With no delays, *unchanged*, *aware* and Soon agree to the last digit.
* Deleting every report listed after an issue changes nothing in that issue's forecast.
* Delays shifted a day too early must raise the score, and a wrong share table must not help.
* A second draw of the delays gives the same choice and a similar gain.
* Expected and recorded counts agree within 10% in each block.

## Limits known now

2014-2026 have been used many times, so the result is exploratory. Delays before the sampled years
are drawn and not known. No frozen forecast, protocol, lock or earlier study is edited, and the
website does not change.
