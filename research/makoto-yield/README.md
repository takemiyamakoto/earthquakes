# A regional aftershock yield in the hourly forecast

**Places do differ in how many aftershocks follow within the day, and a forecast can
use it. But the best hourly forecast already knew most of it.** Giving each report its
own yield improved the simple hourly forecast in all 12 years scored. On top of the
best one, the gain fell below what was asked for in advance.

![Aftershocks recorded and forecast in five groups, and what regional yields add](figure.svg)

[Plan](PLAN.md) · [Journal](JOURNAL.md) · Amendments [1](AMENDMENT.md), [2](AMENDMENT-2.md)
and [3](AMENDMENT-3.md) · [Reproduce](RUN.md)

> **These are odds, not warnings.** Every year here had been studied before, so all
> scores are exploratory. The website and the frozen forecasts did not change.

## What was done

The [hourly study](../makoto-refresh/README.md) adds the expected aftershocks of every
report since midnight. It gave all reports of one size the same yield, in Tonga or in
Türkiye, at 10 km or at 600 km. Here Makoto Learn sets the yield from eight inputs known when
the report arrives: size, two depths, slab, crust thickness, the local share of larger
earthquakes, and the record of earlier sequences within 300 km and from 300 to 2,500 km.
The record is the finding of the [aftershock study](../makoto-aftershocks/README.md) put to use.

## Scores

Nats per M5+ earthquake, over all 130,392 cells and 24 hours. Each two-year block used
earlier blocks only. Brackets hold 95% of region-quarter resamples.

| Comparison | Reports since midnight | 2014–25, 20,821 events | Years ahead | 2026, 1,971 events |
| --- | --- | ---: | ---: | ---: |
| **Makoto yields over one law** | one hour late, M5+ | **+0.0130** [0.0095, 0.0167] | 12 of 12 | +0.0160 [0.0057, 0.0272] |
| | all M4+ at once | **+0.0238** [0.0192, 0.0286] | 12 of 12 | +0.0264 [0.0094, 0.0433] |
| **Best forecast with new yields over without** | one hour late, M5+ | +0.0037 [0.0013, 0.0062] | 10 of 12 | −0.0010 [−0.0067, 0.0043] |
| | all M4+ at once | +0.0022 [−0.0009, 0.0053] | 7 of 12 | +0.0021 [−0.0082, 0.0121] |
| Makoto yields over straight lines | one hour late, M5+ | +0.0025 [0.0004, 0.0046] | 9 of 12 | −0.0017 [−0.0063, 0.0034] |
| | all M4+ at once | +0.0029 [0.0008, 0.0050] | 9 of 12 | +0.0016 [−0.0062, 0.0096] |
| Makoto yields over CART | one hour late, M5+ | +0.0012 [−0.0002, 0.0026] | 9 of 12 | −0.0068 [−0.0125, −0.0016] |
| | all M4+ at once | +0.0026 [0.0007, 0.0046] | 11 of 12 | −0.0018 [−0.0054, 0.0021] |

In total the best forecast now gains +0.3078 over midnight with late reports, against
+0.3041 before, and +0.6195 against +0.6174 with all of them.

### The questions set in advance

Each needed at least 0.005 in both scenarios, ranges above zero and a gain in 2026.

1. **Do regional yields help? Yes.** All eight checks passed.
2. **Is the whole forecast better? Not shown.** Five of eight checks failed. The
   mixed stack added before the lock, straight-line yields under Makoto's correction,
   failed too (+0.0018 and +0.0012), though it was ahead in 2026 (+0.0045 and +0.0047).
3. **Is Makoto needed? Not shown.** It led ridge and CART over 2014–25, by less than
   0.005, and trailed both in 2026 with late reports. In development ridge had led.

[Every check](results/verdict.json) · [All comparisons](results/replay.json) · [2026](results/extension.json)

## What it says about earthquakes

* **Depth is the clearest part.** For 21 reports of M7.5 and above, 70 km or deeper, in 2014–26,
  one law expected 60 aftershocks of M5+ later that UTC day. Makoto's yields expected 13,
  and 15 were recorded. That deep earthquakes have few aftershocks is well known. The
  simple hourly forecast had not used it.
* **Yields differ by about nine times** between the lowest and the highest fifth of
  reports: 0.16 against 1.44 times one law.
* **The wider region says more than the neighborhood.** In the straight-line law, the
  record from 300 to 2,500 km has more than twice the weight of the record within 300 km
  in every fit. The closer record rests on fewer sequences, so noise may explain part of it.
* **The record is not just running sequences.** Built only from sequences over a year old,
  it keeps nearly all of the gain (+0.0119 against +0.0130 for Makoto, +0.0102 against
  +0.0105 for ridge). This is the check that sank "active zones are more productive" in
  the aftershock study.
* **But Makoto can do without it.** Dropping both records costs ridge 0.0046 (Holm
  p 0.0025) and Makoto 0.0016 [−0.0007, 0.0040]. Its folds in depth, crust and place
  seem to stand in for the record. With Makoto only crust thickness passes Holm's
  correction (+0.0024, p 0.04): thicker crust, fewer aftershocks.
  [All groups](results/groups.json)

## Why the best forecast gains so little

The hourly study's corrections already read the depth of the main source and how each
region did in earlier blocks, and they watch whether a sequence runs ahead of its decay.
Those inputs carry much of the same news. This explanation fits the numbers, but was not
tested on its own.

## Hits and misses

Expected and recorded aftershocks of M5+ later the same UTC day, with late reports.
[All M7.5+ reports](results/look.json)

| Earthquake | One law | Makoto | Recorded |
| --- | ---: | ---: | ---: |
| Peru, 26 May 2019, M8.0, 123 km deep | 4.3 | 0.8 | 0 |
| Loyalty Islands, 19 May 2023, M7.7 | 6.0 | 13.8 | 15.5 |
| South Sandwich Islands, 12 August 2021, M8.1 | 5.6 | 11.6 | 17.0 |
| **Miss:** Fiji, 19 August 2018, M8.2, 600 km deep | 6.1 | 0.8 | 6.6 |
| **Miss:** Alaska, 29 July 2021, M8.2 | 10.6 | 10.8 | 1.9 |

Later events are shared among the reports that could explain them, so counts are not
whole numbers.

## Limits

* **The highest yields are too high.** The top fifth was expected to have 785
  aftershocks and had 549. The shares are computed with the one law, which pulls the recorded
  numbers toward it, so the true excess may be smaller.
* **Only the same day.** At midnight the Soon forecast takes over. It has no regional
  yield of this kind, and none was tried there.
* Folds and splits were given a second penalty after ridge led in development. They
  chose the strongest one offered, so a stronger one might have done as well.
* Slab2 and CRUST1.0 are recent products, and past catalogs are the revised ones. A live
  forecast would read first reports.

## Checks

Nine tests pass. A yield of one reproduces the hourly study's rates, exposures and rows.
Deleting every earthquake after three moments, one on the day of Tohoku, changes no
earlier input. Inputs dealt to the wrong reports gained almost nothing (−0.0003 with
late reports and +0.0009 with all, where size was left in place). Planted folds are found, and noise gains nothing. Parents and
their counts match the aftershock study's table for all 3,165 main shocks.
