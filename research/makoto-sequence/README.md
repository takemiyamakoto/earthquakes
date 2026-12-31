# What can be said with confidence after a large earthquake?

**After an M6+ earthquake, a forecast that watches the sequence can say "at least 90%
sure" and be right 95% of the time.** It says so in 36% of forecasts. Mostly it says that
no M5+ aftershock will come in the next seven days. It says one will come in 135 forecasts,
113 of them after M7+, and was right in 129.

It cannot say when or where a new sequence will start.

![Stated chances against what happened, and what counting and place add](figure.svg)

[Plan](PLAN.md) · [Journal](JOURNAL.md) · [Reproduce](RUN.md) · [Frozen 2027 test](PROSPECTIVE.md)

> **These are odds, not warnings.** "No" means a chance of 10% or less, never safety.
> Aftershocks below M5 can do harm and are not counted here. Every year here had been studied
> before, so all scores are exploratory. The website and frozen forecasts did not change.

## What was done

Each M6+ main shock gets four forecasts, 1 hour, 6 hours, 1 day and 3 days after it. Each
gives the chance of at least one M5+ in the next seven days, within 30 km plus the rupture
length. It reads only M5+ reports at least an hour old, and tables up to the day before the
main shock. It speaks at 90% or more ("yes") and at 10% or less ("no"). Settings were chosen
on 1998–2013 and locked. Then 2014–26 was scored once: 5,305 forecasts for 1,351 main shocks.

## Is it reliable? Yes

| Statements at 90% | Made | Right | 95% range |
| --- | ---: | ---: | --- |
| **All** | 1,906 | **95.2%** | 93.9 to 96.5% |
| "Yes, an M5+ will come" | 135 | 95.6% | 92.0 to 98.5% |
| "No M5+ will come" | 1,771 | 95.2% | 93.8 to 96.6% |
| 2026, with the reports USGS really had | 154 | 91.6% | 84.3 to 97.1% |

The recorded count fell inside the 80% range 80.6% of the time. All five checks passed.
Without any forecast, "no" would be right 75% of the time.

It speaks more often as time passes, and least where people most need it, early after shallow shocks:

| Time after the main shock | Speaks, all depths | Right | Speaks, above 70 km | Right |
| --- | ---: | ---: | ---: | ---: |
| 1 hour | 15% | 94.7% | 2% | 79% (19 of 24) |
| 6 hours | 27% | 95.2% | 14% | 93.5% |
| 1 day | 42% | 94.0% | 29% | 91.1% |
| 3 days | 60% | 96.2% | 50% | 94.8% |

## Is it useful? Yes, but most of that is simple

It speaks 2.36 times as often as a law that knows only size and time [2.16, 2.57], and gains
0.047 nats per forecast over one that also counts aftershocks [0.031, 0.063]. Both rules passed.

A check made afterwards limits this. A law that knows only **size, depth, time and the count so
far** speaks almost as often (1,864 statements, 94.6% right). The rest of the model sharpens the odds, by
0.032 nats [0.013, 0.053], but adds few statements (1.02 times as many [0.99, 1.06]).

## Is Makoto Learn needed? Not shown

| Makoto Learn over | Nats per forecast | 95% range | Blocks ahead |
| --- | ---: | --- | ---: |
| The law with place and count | +0.0079 | −0.0025 to 0.0170 | 5 of 7 |
| CART | +0.0038 | −0.0042 to 0.0109 | 4 of 7 |
| Straight lines | −0.0000 | −0.0092 to 0.0076 | 4 of 7 |

The plan asked for 0.005 over both, with ranges above zero. Makoto made the most statements
and tied with straight lines on score. Its folds helped in the first six hours
(+0.010 and +0.004 over lines) and hurt after a day (−0.010 and −0.005).

## What it says about earthquakes

* **Place matters first, then the count takes over.** On top of counting, knowing the place adds
  0.098 nats at 1 hour, 0.037 at 6 hours, 0.017 at 1 day, and nothing clear at 3 days (0.004
  [−0.004, 0.011]). Within days a sequence shows its own productivity. At 1 hour nothing can have
  been counted yet, because reports are read an hour late.
* **Some of "place" is depth, but not most.** Depth alone gives 0.037 of the 0.098 at 1 hour. Places
  dealt out at random give nothing (−0.001).
* **Below 70 km, quiet is normal.** About 94% of forecasts there saw no M5+ follow, against 68% above it.
* **Deep quiet can still break badly.** A "no" was followed by an M6+ in 11 of 1,771 cases, from five
  sequences. Seven came from two shocks below 500 km, between Vanuatu and Fiji in 2021 and in Argentina in 2023.

## Limits

* The four forecasts for one shock overlap. The 135 "yes" statements come from 59 main shocks,
  47 of them M7+. Ranges resample 20° regions by year to allow for this.
* **Ranges for large counts are off.** Where at least five were expected, the 80% range held 94% of
  counts at 1 hour, so too wide, and 60% at 3 days (25 cases), so too narrow.
* The chance of an M6+ was close to what happened up to 50%. Above that there are only 72 cases,
  and it was somewhat too high.
* Magnitudes and places are today's revised ones. With both shifted by 0.2 and 10 km, 94.3% of
  statements were right. The main shock itself is assumed known within the hour.
* 2017 fell just short on its own, at 89.8%.

[Scores](results/scores.json) · [Every check](results/verdict.json) · [Other reports](results/other-reports.json)
· [Groups and misses](results/look.json) · [Later checks](results/checks.json)
