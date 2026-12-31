# What makes one large earthquake more productive than another?

**Allowing for size, some groups of large earthquakes set off about fifty times more aftershocks
than others, and a forecast can tell them apart in advance.** A law found with Makoto Learn read only what was known when
each earthquake struck. In 2014–26, years it was not tuned on, the fifth it ranked
lowest had 0.06 times the aftershocks that size alone predicts, and the highest fifth had 2.9 times.

![Recorded aftershocks against size alone for five groups ranked by the forecast, and the worth of each kind of input](figure.svg)

[Plan](PLAN.md) · [Journal](JOURNAL.md) · [Run it](#run-it) · [Every score](results/)

> **These are odds for aftershocks, not warnings.** Nothing here says when or where a
> large earthquake will strike. The question is new to this project, but the years have been
> used before, so the results are exploratory. No published forecast has changed.

## Scores

Each of 1,351 earthquakes of M6 and above in 2014–26 gets a forecast of how many M4.8+
follow within a week, close by. The gain is in nats per large earthquake. Brackets hold 95%
of resamples over 20° regions and years.

| Makoto against | Gain | Years ahead |
| --- | ---: | ---: |
| Size only | **+0.167** [0.143, 0.192] | 6 of 6 blocks |
| Size, depth and earlier sequences nearby | **+0.049** [0.032, 0.068] | 6 of 6 |
| Boosted trees, same inputs | **+0.016** [0.004, 0.029] | 5 of 6 |
| Ridge, same inputs | +0.007 [−0.001, 0.015] | 5 of 6 |
| Trees on top of ridge (added control) | +0.004 [−0.006, 0.011] | 4 of 6 |

* **Is productivity predictable? Yes**, and more so than from depth and region.
* **Is Makoto needed? Not shown.** It has the best score of every model tried, but the rule set in
  advance asked for a clear lead over ridge, and that range touches zero.
* **The chances hold.** Where it gave a 9%, 32% and 75% chance of at least one aftershock, 12%, 37%
  and 88% came true. The Brier score fell from 0.233 with size alone to 0.185.
* **Depth is not the whole story.** Among the 949 shallower than 70 km, the lowest and highest
  fifths still had 0.31 and 3.1 times the count that size predicts.

| Earthquake | Size alone | Makoto | Recorded |
| --- | ---: | ---: | ---: |
| 2025 M8.8 Kamchatka | 31 | **154** | 151 |
| 2021 M8.1 Kermadec Islands | 25 | 166 | 120 |
| 2023 M7.8 Türkiye | 14 | 15 | 14 |
| 2024 M7.5 Noto, Japan | 8 | 23 | 10 |
| 2019 M7.1 Ridgecrest, California | 5 | 18 | 2 |
| 2026 M7.8 Flores, Indonesia | 14 | 5 | 44 |
| All 160 of M7 and above | 1,352 | 1,698 | 1,736 |

The figure leaves out 14 that a larger earthquake overtook before counting began. The first five here were picked because readers know them, and Flores because it is among the four worst losses.

## What it says about earthquakes

Each kind of input was removed in turn and the law refitted. The rule for a finding, set in advance,
was a Holm-corrected p below 0.05 over twelve kinds, with the same sign in development, for
M5.0+ counts and in regions left out of the fit. Two passed, in bold in the figure:
recent and usual activity (+0.033, p 0.006) and the record of earlier sequences nearby
(+0.019, p 0.003). Only the second survived a further check.

### Productivity lasts, and it is shared across whole subduction systems

How strongly earlier large earthquakes nearby set off aftershocks predicts the next one,
even after depth, slab position and crust. To measure how far this reaches, we took
the variation the law leaves unexplained when it cannot see that record, and asked how much of it
two earthquakes at least a year apart have in common.

| Distance apart | Shared | | Years apart, within 300 km | Shared |
| --- | ---: | --- | --- | ---: |
| 0 to 100 km | **+0.21** [0.07, 0.36] | | 1 to 5 | +0.14 [0.04, 0.23] |
| 100 to 600 km | +0.10 to +0.13 | | 5 to 10 | +0.09 [−0.03, 0.23] |
| 600 to 2,500 km | +0.07 to +0.09 | | 10 to 20 | +0.15 [0.06, 0.25] |
| 2,500 to 5,000 km | +0.05 [0.01, 0.08] | | 20 to 40 | +0.14 [−0.08, 0.42] |
| 5,000 to 20,000 km (control) | −0.02 to +0.01 | | | |

Vertical separation is under 100 km throughout. It shows no sign of fading over 20 years, so it looks like a property of the plates there rather than of a
passing state. **The evidence is good, not settled.** On zones silent for a year the record is still worth +0.016 [0.004, 0.028].
But when mechanisms are added, for 2014–20, removing it costs Makoto's law only +0.007 [−0.006, 0.023], and nothing in
unseen regions (−0.001). Ridge on the same earthquakes still needs it (+0.015 [0.008, 0.024]). Makoto's three folds
there change from fit to fit, which blurs such comparisons.

That regions differ almost tenfold is [known](https://pubs.usgs.gov/publication/70177935). A short search
found no published measurement of how far and how long this lasts, which is not proof
that none exists.

### What did not hold up

* **The mechanism adds nothing.** Fault type, alignment with the slab, slow rupture, an odd-shaped source
  and high-frequency energy each failed. On the same 740 earthquakes of 2014–20, a law that knows
  them scores −0.002 [−0.016, 0.013] against one that does not. So nothing measurable is lost
  by forecasting from the first report. Earlier work did find
  [dip and plate age](https://digitalcommons.memphis.edu/facpubs/1249) useful. Plate age was not tested here.
* **"Active zones are more productive" was an artefact.** In the planned test, recent
  activity was worth the most of any input. On zones without an M4.8+ in the year before, it is worth
  nothing (+0.0005 [−0.003, 0.004]). The counts had included older sequences still running.
  It still helps a forecast of what comes next, but it does not say that a large earthquake there sets off more.
* **Long-quiet faults are no different.** Years since an equal earthquake in the same zone add
  nothing (+0.0004). Nor does the local share of larger earthquakes (+0.0003).
* **Crust thickness is unproven.** A straight line gains nothing from it. Makoto's fold, which
  lets the effect turn over, gained +0.012 in later years. But it gained little in development
  and nothing in silent zones.

These tests would miss small effects. A planted effect of 0.2 per standard unit was found in three
of six trial worlds, and one of 0.1 in none.

## What Makoto does here

1. Fit a straight-line law to thirteen inputs with a count likelihood.
2. Give Makoto's rectified search 4,096 earthquakes at a time and the errors that remain. It proposes
   folds, places where the effect of one or two inputs changes.
3. Keep the folds that earn their place on earlier years. One did, on slab position plus
   crust thickness.

The search found that same fold in the fit through 2013 and in the fit to every year, at nearly the same
weight (−0.53 and −0.55). The whole law is short and [can be read](results/law-first.json).

## Limits

* **Revised catalogs.** Sizes, depths and mechanisms are the final ones, not the first reports.
* **Any M4.8+ nearby counts** as an aftershock, above a long-run background.
* **The first hour is left out**, and up to a day after M8, because catalogs miss events then.
* **The silent-zone and memory tests were added after the scores.** They are the best leads here, and need
  a test on new data.
* **No cause is shown.** Stress, fluids and fault structure could all produce a lasting regional difference.

## Run it

It needs the project's caches and takes a few minutes on a quiet machine. Nothing is downloaded.

```sh
sh scripts/setup-makoto.sh
cd research/makoto-aftershocks
cargo test --release --locked
cargo build --release --locked
target/release/aftershocks final first
target/release/aftershocks groups first
target/release/aftershocks quiet
target/release/aftershocks memory
python3 figure.py
```

`dev`, `final`, `groups`, `export` and `check` take `first` or `mechanism`. `dev` repeats the search for
settings. `results/choice.json` holds the locked ones, with digests.
