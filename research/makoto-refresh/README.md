# What a fresher forecast is worth

**Updating every hour is the largest gain in this research program.** It gave
32% more probability to the M5+ earthquakes of 2014–25 than the same forecast
issued once at midnight, even with reports arriving an hour late. Seven
earlier studies of learned daily corrections gained about 1%. Nearly all of
the new gain is aftershocks. Updating cannot see the first earthquake of a
sequence.

[Open the offline replay](index.html) · [Plan](PLAN.md) · [Journal](JOURNAL.md) ·
[Reproduce](RUN.md) · [Proposed future test](PROSPECTIVE.md)

> **These are odds, not warnings.** Nobody can name the time, place and size
> of the next earthquake. All years here had been studied before, so every
> score is exploratory. No published forecast changed.

## Scores

Gain in nats per M5+ event over every one of 130,392 cells and 24 hours a day,
empty ones included. Each block was forecast by fits to earlier blocks only.
Brackets hold 95% ranges from resampling regions by quarter.

| Comparison | Reports since midnight | 2014–25, 20,821 events | Years ahead | 2026, 1,971 events |
| --- | --- | ---: | ---: | ---: |
| **Hourly physics over midnight** | one hour late, M5+ | **+0.277** [0.229, 0.328] | 12 of 12 | +0.260 [0.157, 0.377] |
| | all M4+ at once | **+0.566** [0.500, 0.637] | 12 of 12 | +0.615 [0.394, 0.852] |
| **Makoto over hourly physics** | one hour late, M5+ | **+0.0270** [0.0221, 0.0322] | 12 of 12 | +0.0362 [0.0223, 0.0509] |
| | all M4+ at once | **+0.0516** [0.0452, 0.0584] | 12 of 12 | +0.0563 [0.0399, 0.0737] |
| Makoto over ridge | one hour late, M5+ | +0.0044 [0.0026, 0.0061] | 11 of 12 | +0.0036 [−0.0027, 0.0098] |
| | all M4+ at once | +0.0119 [0.0093, 0.0146] | 12 of 12 | +0.0102 [0.0005, 0.0193] |
| Makoto over CART | one hour late, M5+ | +0.0017 [0.0000, 0.0033] | 7 of 12 | +0.0005 [−0.0052, 0.0064] |
| | all M4+ at once | +0.0054 [0.0032, 0.0079] | 10 of 12 | −0.0012 [−0.0091, 0.0059] |

"One hour late" is the main scenario. The other is an upper bound, because no
network reports every M4+ at once. Resampling whole two-year blocks gives the
same signs for 2014–25.

### The two questions set in advance

* **Is updating worth it? Yes.** All eight checks passed.
* **Does Makoto add enough to beat simpler learners? Not by the rule.** It beat
  hourly physics, ridge and CART in 2014–25 with every lower bound above zero.
  But with late reports its lead over ridge and CART is under the 0.005 set as
  the least that matters, and CART was slightly ahead in 2026 with all reports. Most of what is there to learn, a
  line or a few splits also find. [All checks](results/verdict.json)

## How often to update

| Every | One hour late, M5+ | All M4+ at once |
| --- | ---: | ---: |
| 12 hours | +0.064 | +0.107 |
| 6 hours | +0.141 | +0.236 |
| 3 hours | +0.203 | +0.370 |
| 1 hour | +0.277 | +0.566 |

2014–25, with a separate fit for each interval. Nothing under an hour was tested.
The website's Forecast page already reissues every five minutes, and its First
Week option reads M4.0+. So its readers have had a benefit like this one, which
the project's midnight scores do not count.

**Soon itself does better still.** Run by its own code every six hours in 2026, on
all M4+ reports, Soon gained **+0.289** [0.156, 0.481] over its midnight issue. The
simple updates gained +0.256 at that interval, so Soon leads by +0.033
[0.012, 0.052]. It also keeps its rate where no report came nearby (+0.005 in log
rate for 1,622 events), where the simple updates lose 0.089. It expected 2,081
events against 1,971 recorded, so its rates run about 6% high. Soon was not run
hourly. The [numbers](results/reissued.json) say that the gain comes from fresh
reports and not from the simple formula.

That run let Soon read every M4+ report at once. On the times when USGS really listed them, it
gained +0.174 [0.117, 0.225] over its own midnight issue ([ninth study](../makoto-arrivals/README.md)).

## Where the gain comes from

* **Follow-ups.** For 1,852 of 20,821 events a report nearby since midnight
  supplied at least a fifth of the rate. Hourly physics gave them 55 times the
  midnight probability (+4.00 nats each), and Makoto 78 times (+4.35).
* **First shocks lose a little** under these simple updates. 18,140 events had no such report. Their rate is
  about 9% lower than at midnight, because the update moves expected
  aftershocks from everywhere to where a sequence is under way. That
  includes 1,475 of the 1,633 events of M6 and above.
* **Few days matter.** The best day of 4,383 gained 314 nats, the middle day
  lost 0.05 and the worst lost 6.7. Without the busiest region-quarter the
  gain is still +0.276.
* **Places.** In each event's own hour, the top 0.1% of cells held 7,521 of 20,821
  events, up from 6,694. The top 5% held 19,403, up from 19,321. Updating
  sharpens a map that already knew the active regions.
* **Counts.** Midnight expected 20,512 events, hourly physics 20,364 and Makoto
  20,453, against 20,821 recorded.

## How it works

1. **Midnight.** Soon's archived daily count for each cell. A fitted share of it
   decays through the day like the past week's sequences.
2. **Hourly physics.** Every report available since midnight adds its direct
   aftershocks, by magnitude, age and distance. Eight numbers are fitted to
   earlier years. The decay exponent settles near 1.2 and the magnitude
   exponent near 1.7.
3. **Makoto Learn.** Where those reports supply at least a fifth of the rate, a
   correction of up to a factor of e reads twelve inputs, such as the size,
   age and depth of the main source and whether its sequence runs ahead of its
   decay. Makoto proposes hinges and folds in four inputs at a time. A
   count likelihood sets their weights. Ridge and CART get the same inputs, rows,
   searches and penalties.

An hour may only use reports that were available strictly before it began.

## Checks

* **No leaks.** Deleting every report after a moment changes no earlier rate and no
  earlier input, tested on 2010–11 with cuts that include the day of the 2011 Tohoku
  earthquake. A report stamped on the hour cannot inform that hour.
* **Three calculations agree.** Event rates from sparse sums, from full grids and
  from the page's own data match to one part in a million. Daily counts match
  the earlier studies in every cell.
* **A bug was caught before any later year was scored.** A brute-force test found
  the wrong report's width in the exposure sum, a 2% error. Fixing it moved
  the development gain from +0.4665 to +0.4673.
* **Fits repeat exactly**, and the [lock](results/choice.json) covers the plan, code,
  inputs and development choices. Strengths were chosen on 2008–13.

## Limits

* **Arrival times are simulated here.** The hour of delay and the shifts in place
  and size are assumptions. The plan says that real times are unavailable, which
  is wrong: USGS keeps earlier versions of each report with the time it was indexed.
  The [ninth study](../makoto-arrivals/README.md) uses them for 2026.
* **The midnight grid reads revised reports** in both scenarios, up to the
  minute before midnight.
* **Direct aftershocks only.** The physics does not add what the hour itself will
  trigger, and uses one productivity law worldwide.
* **Not combined with the earlier corrections.** Their gains of about 0.01 were
  not added to these.
* **No cause is established.** The model is statistical, and says nothing about
  which fault moves next.

## Where eight studies leave the program

| Study | Best verified result over Soon, 2014–25 | Verdict |
| --- | --- | --- |
| [1 Showcase](../showcase/README.md) to [5 First events](../makoto-first/README.md) | up to about +0.010 daily | No candidate passed its rule |
| [6 Sequence memory](../makoto-local/README.md) | +0.0085 weekly, ahead of ridge and CART | Not clearly better than earlier Makoto |
| [7 Placement](../makoto-placement/README.md) | +0.0083 weekly, behind sequence | Failed |
| **8 Hourly updates** | **+0.277 with late reports, +0.304 with Makoto** | **Updating passed. Makoto's edge over simple learners did not.** |

The daily forecast is close to what these catalogs and methods can give. How
recent the data are matters far more than which learner reads them. The
[ninth study](../makoto-arrivals/README.md) tested that on the times when USGS really listed
each report in 2026. Hourly updates held up, with +0.365 nats per event, and Makoto again did
no better than ridge or CART. Small earthquakes were often listed weeks late, so the scores above
that read all M4+ at once cannot be had in live use. A longer search for daily
corrections on the same years would mostly fit noise.
