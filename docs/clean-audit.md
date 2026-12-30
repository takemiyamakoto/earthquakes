# Why the joint field lost ground on first events

This [audit](../public/data/clean-audit.json) compares the
[previous joint fit](novel.md) with the identical forecast after
switching off only the shape changes. The model was trained through
2023. This is a retrospective analysis of the 2024–25 outcomes.

**Geometry changed log score and hit count in different ways.** The
joint update put more probability on cells already occupied that
month. It improved mean log score for repeats but cost 0.000810 nats
per first event. Reports at exactly 10 km accounted for 98.9% of
the net first-event log loss and all four net first-event hits gained.

## Where the log score went

The last three columns are changes from switching on movement. Log
changes are means in nats per event, with higher values better.
Displayed values are independently rounded.

| Sample | Events | Fixed hits | Moving hits | Gained / lost | Mean log change | Total nats |
|---|---:|---:|---:|---:|---:|---:|
| All | 6,382 | 5,888 | 5,893 | 7 / 2 | +0.000457 | +2.9144 |
| Repeats | 2,207 | 2,151 | 2,152 | 1 / 0 | +0.002853 | +6.2965 |
| First events | 4,175 | 3,737 | 3,741 | 6 / 2 | −0.000810 | −3.3821 |
| First, exactly 10 km | 1,827 | 1,543 | 1,547 | 4 / 0 | −0.001831 | −3.3459 |
| First, other depths | 2,348 | 2,194 | 2,194 | 2 / 2 | −0.000015 | −0.0362 |
| All at other depths | 3,406 | 3,243 | 3,243 | 2 / 2 | −0.000036 | −0.1228 |

We split each first-event log change into two terms. Eligible cells
have no M4.8+ report on a previous UTC day of the same month.

| First events | Allocation within eligible cells | Log of mass on eligible cells | Sum |
|---|---:|---:|---:|
| All depths | +0.000385 | −0.001195 | −0.000810 |
| Exactly 10 km | −0.000600 | −0.001232 | −0.001831 |
| Other depths | +0.001151 | −0.001166 | −0.000015 |

The eligible mass term was negative in **23 of 24 months**, weighted
by first events. Moving the patches improved how probability was
divided within eligible cells for first events away from 10 km.
Transferring mass to cells that had already reported activity canceled
that gain. For the 10 km first events, both terms fell. With all
depths included, first events gained 0.084 total nats in 2024 and
lost 3.466 in 2025. With the 10 km group removed they gained 0.845
and lost 0.881, respectively.

## Why the hits tied away from 10 km

The earlier fixed forecast had 15 first-event misses within 100 places
below the cutoff. Eight were at exactly 10 km, leaving seven among
the 2,348 other first events. Only four events at other depths
changed hit status. The table shows all eight first-event switches.
The two columns between the fixed and moving ranks change one side
of the ranking at a time.

| UTC day and place | Exactly 10 km | Fixed rank | Change event cell alone | Change other cells alone | Moving rank |
|---|:---:|---:|---:|---:|---:|
| 12 May 2024 · off Colombia | yes | 3,729 | 3,652 | 3,717 | 3,639 |
| 20 May 2024 · Peru | no | 3,613 | 4,187 | 3,605 | 4,178 |
| 30 Aug 2024 · Reykjanes Ridge | yes | 3,668 | 3,668 | 3,657 | 3,657 |
| 20 Jan 2025 · north of Saipan | no | 3,648 | 3,671 | 3,646 | 3,668 |
| 1 Apr 2025 · south of Fiji | no | 3,704 | 3,643 | 3,685 | 3,642 |
| 2 Aug 2025 · Mexico | no | 3,669 | 3,633 | 3,657 | 3,620 |
| 18 Sep 2025 · Scotia Sea | yes | 3,685 | 3,658 | 3,669 | 3,641 |
| 21 Sep 2025 · Arctic | yes | 3,669 | 3,669 | 3,654 | 3,654 |

Ranks up to 3,667 count. At Reykjanes Ridge and in the Arctic the
event cells would have stayed outside if the other cells had kept
their original scores. One more Arctic earthquake on the same day in
the same cell supplied the fifth 10 km gain when scoring repeats too.

At other depths, Fiji and Mexico moved in while Peru and Saipan
moved out. The local changes alone suffice for all four switches.
Mexico would also have gained from changes elsewhere alone. The
four switches cost 0.2363 nats in total. The M5.1 event near Azángaro,
Peru, lost 0.2773 by itself. The 2,344 events whose hit status stayed
the same gained about 0.2001 nats in total.

On the 2,348 first events away from 10 km the moving map scored
−7.832801 against −7.832785. The 95% range from 2,000 paired calendar
month resamples for the log difference was −0.001262 to +0.001305.
Reranking the eligible cells tied hits again at 2,198 each, with
a mean log difference of +0.001151 and range −0.000061 to +0.002488.
These comparisons are descriptive. They cannot show that a reported
depth caused the score change or that the shifts imply fault motion.

## How the two effects were separated

The daily issue ranks all 73,336 cells. Its 3,667 highest scores count
as hits, with ties settled in favor of the lower cell index. We label
the first M4.8+ report in each cell per UTC calendar month before
removing reports at exactly 10 km. A repeat therefore cannot become a
first event when a 10 km report is excluded. This filter reduces
clustering but can still include events from a sequence that spans
several cells or months. A depth of exactly 10 km identifies a catalog
value. It does not by itself reveal how USGS obtained the depth.

At the start of a UTC day, let E be the cells with no M4.8+ report on
earlier days that month. Every first event is in E. If p is a daily
map and i is such a cell, then

    log p(i) = log [p(i) / p(E)] + log p(E).

Subtracting the fixed forecast from the moving one splits the change
in log score between the allocation **within eligible cells** and the
**total mass** assigned to those cells. We weight both terms by the
number of first events on each day in the specified group. No outcome from that day defines E. The
separate hit comparison after reranking selects 3,667 cells within E
using the same rule for both maps.

We also separate the raw score change at a cell from changes at other
cells. In a cell with zero projected patch mass all shape coefficients
have zero effect on its raw score. Its probability ratio recovers the
ratio of the two normalizing constants. The script verifies this over
every such cell on each event day. Dividing the moving probabilities
by that common ratio puts them on the fixed forecast's intensity
scale. We can then rank the moving score for one event cell against
all its **fixed** competitors, and separately rank the fixed score
against **moving** competitors. These two checks ask which change
alone would suffice. They need not produce complementary answers.

## Reproduction

The [script](../scripts/clean-audit.mjs) replays the locked browser
model and checks the entire paired score report against the
[original attribution](../public/data/novel-paired.json). It needs
Node 24 and the published data files. It fits nothing, downloads
nothing and leaves all earlier forecasts untouched.

```sh
node scripts/clean-audit.mjs --check
node --test tests/clean-audit.test.mjs
```
