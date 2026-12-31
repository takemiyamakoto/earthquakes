# The first week

**In short:** letting earthquakes down to M4.0 trigger, and putting earthquakes since 1973
behind the background maps, adds +0.095 nats per earthquake at 24 hours and +0.057 at
7 days to the design in [Toward a better forecast](next.md), on years held back while
designing it. That is 10% and 6% more probability for what happened, and about twice that
design's edge over the live forecast. A [test on 2027](#the-2027-test), frozen
in December 2026, compares the two.

Experiments that try to beat the design in [Toward a better forecast](next.md) at 24 hours
and 7 days. *Everything here is exploratory.* The 2027 tests use frozen models, and nothing
on this page changes them.

> **These are odds, not warnings.** Nobody can name the time, place and size of the next
> earthquake.

## Rules set before scoring

Written on 2026-12-23, before any idea below had a score.

- Every choice is made on 2000–2013. The years 2014–2025 are scored once, for one
  finished design. 2026 is reported apart.
- The model to beat is the finished design in [next.md](next.md): its physics, four forests
  and level correction, on the same cells.
- An idea is kept if the whole pipeline with it beats that design at both 24 hours and
  7 days on 2000–2013, with a 95% range above zero at one of them or more, and costs no
  more than 0.005 nats at 30 days.
- Ideas that pass are combined. The combination must pass the same rule against the best
  single idea, or the best single idea is the design.
- Each two-year window is forecast by models fitted to earlier windows only, and nothing
  after an issue time enters its forecast.
- Ranges resample areas 1,100 km across by quarter, and count expected events as well as
  recorded ones.

The held-back years are not untouched. The live model was designed with them in view, and
[next.md](next.md) has already scored one design there. They are not used to choose
anything below.

## More data

The catalog in `data/` starts at M4.8 in 1990. Two tables were added for this study, both
from ANSS ComCat through [scripts/small.py](../scripts/small.py), which records their
digests in `data/sources.json`. Neither is committed under `data/`. The forecast saved for
[the 2027 test](#the-2027-test) carries a copy of both, because USGS revises its
records and a later download would differ.

| Table | Earthquakes | Used for |
| --- | ---: | --- |
| M4.0 to M4.7, 1990 to 2026-12-21 | 343,414 | Triggers, sequence learning, a background map |
| M4.8 and above, 1973 to 1989 | 41,202 | Background maps only |

Small earthquakes are recorded unevenly. M4.5 to M4.7 is close to complete worldwide from
1995. Of M4.0 to M4.4 only 20 to 70% is on record, and that share moves by a factor of
three between years. They are also missing right after large earthquakes, for about an
hour after M7, half a day after M7.5 and a day after M8.

## What we tried, 2000–2013

Gain of the whole pipeline over the design in [next.md](next.md), in nats per M5+
earthquake. There are 25,635 earthquakes at 24 hours, 25,561 at 7 days and 25,312 at 30.
Both sides have the same number of forests, grown from the same seeds.

| Idea, each alone | 24 hours | 7 days | 30 days | Verdict |
| --- | ---: | ---: | ---: | --- |
| Aftershocks of earthquakes inside the window | +0.000 | −0.000 | −0.002 | No help |
| Sequences that inherit and forget | +0.006 [0.002, 0.010] | +0.003 [−0.002, 0.007] | −0.006 [−0.014, 0.002] | Costs too much at 30 days |
| A last stage trained on all three windows | +0.002 [−0.000, 0.004] | +0.002 [−0.001, 0.004] | +0.006 [0.002, 0.009] | No range above zero in the first week |
| **Triggers down to M4.0** | **+0.085 [0.070, 0.102]** | **+0.056 [0.040, 0.072]** | **+0.053 [0.042, 0.066]** | **Keep** |

- **Aftershocks inside the window.** The count holds only direct aftershocks of known
  earthquakes. Adding what earthquakes inside the window trigger improves the physics by
  0.001 to 0.003. The forests already had that gain.
- **Triggers down to M4.0** is three changes that work together. Earthquakes from M4.0
  trigger. Each sequence is compared with what the record should hold, given how much is
  missing in that region, in that year and in the hours after a large earthquake. And a
  fourth background map is drawn from small epicenters. The law for the hours after a
  large earthquake was measured on 1992–1999.

Then, on top of small triggers:

| Step | 24 hours | 7 days | 30 days | Verdict |
| --- | ---: | ---: | ---: | --- |
| Earthquakes of 1973–1989 behind the background maps | +0.016 [0.012, 0.020] | +0.019 [0.015, 0.023] | +0.018 [0.014, 0.023] | **Keep** |
| The same, averaged with a forecast whose sequences inherit and forget | +0.004 [0.002, 0.006] | +0.004 [0.002, 0.006] | +0.003 [0.000, 0.006] | **Keep** |
| The same, half of the forests trained on all three windows | not scored | not scored | +0.005 [0.002, 0.009] | **Keep at 30 days** |

Each row is scored against the row above it.

- **The older record** adds 41,202 epicenters to all four maps. They sharpen the map inside
  each region. Only earthquakes since 1990 decide how much a region gets, because the
  early record is uneven. They never trigger, and no parameter is fitted to them.
- **Inherit and forget.** In [next.md](next.md) each earthquake learns its productivity
  alone, from totals since it struck. Here it also reads its own past 30 days and its
  sequence's past 7, so a strong aftershock starts with what its sequence has shown, and a
  sequence that has died stops looking active. Small aftershocks count for less in this
  record, by a fitted weight of 0.11 to 0.34 at 24 hours. This failed alone on the old
  design. On small triggers it passes as half of an average.
- **The 30-day row is outside the rule**, which is about the first week. Its test was
  written down before it was scored on this base: a range above zero on both sets of
  cells. It was ahead in all seven windows.

## How far to trust one-day scores

Each earthquake is scored against six cells where none struck. Those six are a random draw,
and at 24 hours the draw matters more than expected.

- **Ten new draws** moved the 24-hour gain of small triggers over a range of 0.009, and
  steps between designs by 0.004 to 0.007. At 7 days the range is 0.001.
- **The first headline sat on a lucky draw.** On 60 new cells per earthquake, drawn from the
  new physics, small triggers gain +0.080 [0.066, 0.094] at 24 hours, not +0.085.
- **So every step in the second table was scored twice**, on the cells of
  [next.md](next.md) and on 60 new cells per earthquake. It holds on both. On the new cells
  the older record gains +0.017, +0.019 and +0.017, the average +0.005, +0.004 and +0.003,
  and the 30-day stage +0.005.

## Checks

A separate review tried to break the small-trigger result before anything was built on it.

- **Nothing from the future enters.** Every earthquake after an issue was deleted from the
  real catalog and the forecast made again, at 17 issues that include the days after
  2004-12-26, 2010-02-27 and 2011-03-11. All 50 stages agree to the last digit, but for one
  rounding. Fits made again from a cut catalog agree too.
- **A planted leak shows.** With small earthquakes moved one day earlier, so that each
  forecast sees a day ahead, the 24-hour gain of the physics jumps from +0.084 to +1.016.
- **The newest small earthquakes carry about half of it.** With the small table moved one
  day later the physics keeps +0.044 at 24 hours, and +0.026 with a week's delay.
- **It was recomputed from an empty cache**, and a separate script recounted the scores
  from the saved counts.
- **Whole years.** Resampling years instead of areas, small triggers lead in 14 of 14 years
  at 24 hours and 30 days, and 13 of 14 at 7 days.
- **The combined design** passed the same deletion test around the 2011 Tohoku mainshock,
  with maps, fits, counts and features unchanged to rounding.
- **A rounding flaw was found and fixed before the run.** The new cells were first read
  through 32-bit numbers, while the forests had learned from 64-bit ones, so a few
  features fell on the wrong side of a cut. Read in full, scores on the new cells moved
  by up to 0.003. Scores on the cells of [next.md](next.md) were never affected.

## One more idea, not kept

The pace and the forests learn from six cells per earthquake where none struck. Training
them on 20 cells per earthquake, drawn from the design's own physics, gains at 24 hours
and loses at 7 days, so it fails the rule. It was tried on small triggers with the average,
before the older record.

| Denser training cells, 60 new cells | 24 hours | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Over the same design as trained now | +0.006 [0.004, 0.008] | −0.004 [−0.006, −0.001] | −0.000 [−0.003, 0.003] |

Using it at 24 hours alone would be a choice made after seeing the scores, so it is left
out.

## The design, fixed before opening 2014–2026

- **Physics.** ETAS with triggers from M4.0, productivity by typical local depth, and
  sequence and zone learning as in [next.md](next.md), with counts compared against what
  the record should hold. Four background maps, sharpened by epicenters since 1973.
- **24 hours and 7 days.** The plain average of two forecasts. In one of them sequences
  also read their recent past. Each has sixteen forests on 26 features. One level
  correction follows, from the past 365 days with a prior of 300 events.
- **30 days.** The same, with half of each part's forests trained on the rows of all three
  time windows.

In the code these are `m40 old quiet recent weigh + m40 old quiet`, and the same with
`joint` in both parts. Fixed at 2026-12-24T00:33:15Z with code digest
`ba6643be4a385249e1e8436ff908710a83b38adf548d390faf1adba70252ccf2`, from
`cat Cargo.toml Cargo.lock src/*.rs | shasum -a 256` in research/soon. The crate has since
gained the two steps of [the 2027 test](#the-2027-test), so its digest has changed.
They change no score: `soon dry 7` still writes the same file, byte for byte.

Written before the run:

- **It runs once**, at each time window, on every window through 2026. Nothing from 2014 on
  had been fitted, drawn or scored when this was written.
- **Two sets of cells.** The cells of [next.md](next.md) are the headline, because the rule
  names them and that page's scores use them. The 60 new cells per earthquake are shown
  beside them as the steadier estimate.
- **Three opponents**, all on the same cells: the design in [next.md](next.md) with its own
  four forests, the live folded surface and the live ETAS.
- **Expect less than on 2000–2013.** The gain over [next.md](next.md) was smaller in
  2008–2013 than before: +0.092 at 24 hours, +0.057 at 7 days and +0.061 at 30. About that
  much or less is the guess for the held-back years.

| The design on 2000–2013, used to choose it | 24 hours | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Over the design in next.md | +0.105 [0.091, 0.121] | +0.080 [0.063, 0.097] | +0.080 [0.068, 0.093] |
| The same, 60 new cells | +0.102 [0.089, 0.117] | +0.080 [0.063, 0.098] | +0.079 [0.067, 0.092] |
| Over the live folded surface | +0.176 [0.153, 0.200] | +0.142 [0.116, 0.171] | +0.116 [0.092, 0.144] |
| Over the live ETAS | +0.235 [0.213, 0.260] | +0.176 [0.152, 0.204] | +0.142 [0.118, 0.172] |

## Results

It ran once, on 2026-12-24. Gain in nats per event over all cells. Ranges in brackets are
95%.

| Held-back years, 2014–2025 | 24 hours | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Events scored | 20,821 | 20,761 | 20,550 |
| Design in next.md over live ETAS, as published there | +0.157 [0.132, 0.185] | +0.082 [0.065, 0.100] | +0.047 [0.032, 0.065] |
| New physics alone over live ETAS | +0.209 [0.185, 0.236] | +0.106 [0.081, 0.129] | +0.070 [0.052, 0.095] |
| New design over live ETAS | +0.253 [0.226, 0.282] | +0.138 [0.117, 0.159] | +0.105 [0.085, 0.130] |
| New design over live folded surface | +0.182 [0.161, 0.202] | +0.106 [0.088, 0.125] | +0.071 [0.055, 0.088] |
| **New design over the design in next.md** | **+0.095 [0.082, 0.108]** | **+0.057 [0.044, 0.068]** | **+0.059 [0.049, 0.069]** |
| The same, 60 new cells | +0.086 [0.074, 0.098] | +0.063 [0.055, 0.072] | +0.060 [0.050, 0.071] |
| The same, M6 and above | +0.036 [0.012, 0.060] | +0.041 [0.018, 0.063] | +0.046 [0.027, 0.068] |
| Recorded, and expected by the new design | 20,821, 20,434 | 20,761, 20,238 | 20,550, 19,945 |

| New design over the design in next.md | 24 hours | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| 2000–2013, used to choose it | +0.105 | +0.080 | +0.080 |
| 2026 | +0.088 [0.053, 0.126] | +0.056 [0.030, 0.083] | +0.024 [−0.000, 0.048] |
| 2026, 60 new cells | +0.047 [0.010, 0.082] | +0.050 [0.026, 0.076] | +0.019 [−0.002, 0.039] |
| 2026, every cell, from [the rehearsal below](#the-2027-test) | +0.051 [0.015, 0.088] | +0.050 [0.028, 0.076] | +0.020 [0.000, 0.042] |
| Years ahead, of 27 | 27 | 27 | 27 |
| Years whose range lies above zero | 26 | 24 | 25 |
| The same among the 12 held back | 12 | 10 | 12 |

- **The gain held.** The guess written beforehand was +0.092, +0.057 and +0.061 or less.
  The held-back years gave +0.095, +0.057 and +0.059.
- **In plain terms**, at 24 hours the new design gives 10% more probability to what
  happened than the design in [next.md](next.md), and 20% more than the live forecast. At
  7 days it is 6% and 11%.
- **The edge over the live forecast doubles.** The design in [next.md](next.md) led the
  live folded surface by +0.087, +0.050 and +0.013. This one leads it by +0.182, +0.106
  and +0.071.
- **Nearly all of the step is data and physics.** Before any forest, the new physics leads
  the old by +0.097, +0.052 and +0.047. Forests and the level correction then add +0.044,
  +0.033 and +0.035, against +0.045, +0.029 and +0.024 in the old design.
- **The steadier number at 24 hours is the lower one.** On 60 new cells per earthquake the
  gain is +0.086, and +0.047 in 2026 alone. The two sets of cells estimate the same thing,
  and their ranges overlap. Counting every cell, which was done later and only for 2026,
  gives +0.051 there. So +0.086 is the better guide to the held-back years than +0.095.
- **The largest earthquakes gain less**: about +0.04 for M6 and above at every time window.
- **It is still only odds.** The size of the next earthquake stays unpredictable, and
  nothing here tests a named place and time.

The earlier design scores here exactly as on its own page, at all three time windows,
which checks that it was read correctly. The run's own scores for 2000–2013 equal the
dry run made before it to the last digit.

## The 2027 test

A [written protocol](../research/protocol-soon-2027.json) asks whether this design forecasts
M5+ earthquakes in 2027 better than the design in [next.md](next.md). The project owner
approved it and it was frozen in December 2026. [Its lock](../research/protocol-soon-2027.lock.json)
records when, with a digest of every file the result depends on.

| Claim: the 95% range lies above zero | Typical gain in one year | Past years that would pass | Expected |
| --- | ---: | ---: | --- |
| **W1, primary: new design over the design in next.md, at 24 hours and at 7 days** | **0.090 and 0.073** | **25 of 27** | **pass** |
| W2: the same, 24 hours alone | 0.090 | 27 of 27 | pass |
| W3: the same, 7 days alone | 0.073 | 25 of 27 | pass |
| W4: the same, 30 days | 0.062 | 25 of 27 | pass |
| W5: new design over the live forecast, 24 hours | 0.169 | 27 of 27 | pass |
| W6: the same, 7 days | 0.106 | 26 of 27 | pass |
| W7, control: new design over ETAS, 24 hours | 0.226 | 27 of 27 | pass |

Past years are counted on 60 new cells per earthquake, the steadier of the two counts
above. W1 decides the answer. It needs both ranges above zero, because the rule set before
scoring asked for both time windows.

**The chance of passing** is about 80% for W1, which is a judgment. All 12 held-back years
would have passed. If the true gain is half of what they showed, 9 would have. With no
lasting gain, a year could still pass by luck about 1 time in 12.

- **The forecast is fixed.** [research/soon/2027](../research/soon/2027) holds its fits,
  forests and maps, fitted through December 21, 2026, and the two tables of smaller and
  older earthquakes, 24 MB in all. It still learns from each sequence and corrects its level
  during the year, as designed, from earthquakes before each issue time.
- **Both opponents are already frozen.** The design in [next.md](next.md) is issued from
  [research/next/2027](../research/next/2027), and the live forecast by the website's own
  code. Blocks and resampling come from [the live forecast's test](outlook.md#the-2027-test).
  All three tests score the same earthquakes, so their answers are not independent.
- **It runs once**, in March 2028 or later, on M4.0 and above downloaded in monthly
  parts. Depth is dropped before anything is saved or printed, and the design needs none.
- **The saved forecast is the one studied.** Read back from its files and run over the whole
  globe, it repeats the study's counts within one part in a million at all 80,052 cells and
  times drawn from 2025 and 2026.
- **It reads nothing ahead.** With every earthquake after a date deleted from the tables,
  forecasts issued up to that date come out the same byte for byte, and all later ones
  change.

Every step was rehearsed on 2026, with all three forecasts fitted through 2025 and every
cell counted:

| 2026 | 24 hours | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| W2 to W4: new design over the design in next.md | +0.051 [0.015, 0.088] | +0.050 [0.028, 0.076] | +0.020 [0.000, 0.042] |
| W5, W6: new design over the live forecast | +0.094 [0.050, 0.141] | +0.081 [0.037, 0.131] | +0.016 [−0.011, 0.043] |
| W7: new design over ETAS | +0.177 [0.124, 0.228] | +0.146 [0.089, 0.207] | +0.073 [0.035, 0.112] |
| Design in next.md over the live forecast | +0.043 [0.018, 0.071] | +0.031 [−0.007, 0.075] | −0.005 [−0.029, 0.019] |

All seven claims would have passed, W4 by a hair. The last row repeats the earlier design's own
rehearsal, which checks that it was issued and scored correctly. None of this is evidence,
because 2026 had already been scored. It does show which count of the study to trust at
24 hours: every cell gives +0.051, the 60 new cells gave +0.047 and the six scored cells
+0.088.

**If W1 passes**, this design is the better of the two within a week, on corrected
records. Moving the Forecast page to it would still need a feed of smaller earthquakes and
a check against what the feed held at each issue time. **If it fails**, we say so.

```sh
python3 scripts/confirm_soon_2027.py check
python3 scripts/confirm_soon_2027.py rehearse   # 40 minutes. Needs .cache/soon/2026 from `soon freeze`
```

`soon freeze <days>` fitted and saved the forecast. It refuses to run now that the lock
exists.

On the day of the run, the frozen script will not catch everything:

- **Run it from the commit that added the lock**, in a fresh worktree, with
  `CARGO_TARGET_DIR` unset.
- **Read the number of events it prints before the result.** The years 2014–2026 hold 13,100
  to 18,300 earthquakes of M4.0 and above each. Far fewer, an empty month or many dropped
  rows mean that the download is broken, and the script does not stop on them.
- **Commit `data/confirm-soon-2027.csv` and the updated lock** as soon as they are written. If
  that table were lost, the script would download another in its place without saying so.
- **Check that no gain, range or expected count in the result is `null`.** The scorer does not
  stop on a forecast that is zero or not a number, and a verdict resting on one would mean
  nothing.

## Limits

- **The held-back years were already known to this project.** The live model was designed
  on them, and [next.md](next.md) scored one design there. Only earthquakes that have not
  happened yet can confirm the gain.
- **Scores use today's corrected catalog.** The newest small earthquakes carry about half
  of the 24-hour gain, and a live feed reports them late and revises them. With every small
  earthquake held back for 1 hour the gain keeps 91%, and with 6 hours 72%, on 2000–2013.
  In 2026 many came far later than that: 67% of M4.0–4.4 and 45% of M4.5–4.7 were listed over
  a day late. Issued from only the reports that USGS had listed by then, the design led the one in
  [next.md](next.md) by +0.009 [−0.041, 0.058] at 24 hours, not +0.051, so that lead is not
  shown in live use. 7 and 30 days were not tested. See
  [the study of report times](../research/makoto-arrivals/README.md).
- **Small earthquakes are recorded unevenly**, and more of them are on record from 2014 on.
  The design allows for that by region and by year, from past data only.
- **We tried about 160 designs and settings on 2000–2013**, so gains there are flattered.
  Choosing the best of 38 on earlier windows and scoring it on the next gave the same
  gain, which suggests the flattery is small.
- **The gain comes from a minority of earthquakes.** With small triggers 48% of
  earthquakes do better at 24 hours. The rest lose a little, and those with small
  earthquakes nearby in the hours before gain a lot.
- **The weakest spot is the week before a great earthquake.** The two weekly forecasts
  issued just before the M8.8 of 2010 and the M9.1 of 2011 lower the 7-day gain of their
  window from +0.043 to +0.016.
- **The gap law was fitted once**, on 1992–1999, and its constants are written in
  `gap.rs`. A second fit to the same years moves the score by 0.0002.
- **A few earthquakes are in neither table**: 216 of M4+ from 1990–2013. Of them 193 have
  a reported depth outside 0–700 km, and 22 a magnitude of 4.75 to 4.79. Four are M5+
  since 2000, which no design here is scored on.
- **The website offers it only as an experiment**, next to the live forecast, for the
  reasons [below](#on-the-website).
- **One slip.** A check in a scratch copy linked the fits of the frozen 2027 forecast of
  [next.md](next.md) into its cache folder. No score read them, a few parameter values were
  printed while tracing the fault and used for nothing, and the links were removed.

## On the website

The Forecast page has a switch from **Live forecast** to **First-week design**. The live
forecast stays the default, and the Explorer reads only that, because the gain here rests on
corrected records and the 2027 test has not run. The page says so beside the switch.

- **It is the frozen forecast.** [research/first-week](../research/first-week) fits
  nothing. It reads `research/soon/2027` and writes the maps, forests, fits and the state
  of past sequences for the browser, about 6 MB that load only when someone chooses it.
- **It learns from what USGS reports.** The page asks for M4.0+ earthquakes since the
  record ends, and asks again for the last 31 days at each update, since USGS revises them.
  It drops their depth on arrival. If USGS does not answer, it says so.
- **It matches the frozen code.** `scripts/check-first-week.mjs` compares every cell with
  forecasts issued by the frozen Rust code: seven from December 2025 and January 2026, and
  three from the end of the record. Expected counts agree within 0.03%. At most 0.07% of a
  forecast lies in different cells. A small sample of these counts is in the tests.
- **It differs in two ways, on purpose.** The level correction stays as it was when the
  record ended, because the page keeps no ledger of its own forecasts. And offspring count
  for every earthquake. The frozen code cuts the past into whole time windows, so the few
  days between the last of them and the first new forecast give their parents no credit.
- **It keeps its gain on the page.** `scripts/replay-first-week.mjs` runs 2026 through the
  page's own code, with both forecasts as they stood before that year. 2026 was already
  known, and its records are today's corrected ones, so this checks the code and is not
  new evidence.

| 2026 through the page's code | 24 hours | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Forecasts, and earthquakes of M5+ | 71, 376 | 50, 1,949 | 11, 1,839 |
| Gain over the live forecast, nats per event | +0.088 | +0.083 | +0.014 |
| The same in [the rehearsal](#the-2027-test), on every day | +0.094 | +0.081 | +0.016 |
| Earthquakes expected by the first-week design | 366 | 2,000 | 1,978 |
| Listed places: average chance, and how often M5+ came | 15%, 14% | 58%, 58% | 94%, 93% |
| The same for the live forecast | 15%, 15% | 52%, 56% | 92%, 94% |

Chances for listed places use the bunch size that was set for the live forecast. The 24-hour
column takes every fifth day. At 30 days the design expected 8% too many on the page, and 6%
in the rehearsal, where the level correction kept moving.

```sh
cargo build --release --locked --manifest-path research/first-week/Cargo.toml
F=research/first-week/target/release/first-week
$F research/soon/2027 2026-11-15 public/data                    # what the website reads
$F .cache/soon/2026 2025-11-15 /tmp/first 2026-01-06 /tmp/check # 2026, with frozen forecasts
node scripts/check-first-week.mjs /tmp/first /tmp/check         # compare cell by cell
node scripts/replay-first-week.mjs /tmp/first 1 5               # every fifth day of 2026
```

The first command for each forecast takes several minutes, and later ones reuse the maps
kept in `.cache/first-week`.

## Reproduce it

Needs the models that `outlook past` leaves in `.cache/outlook/windows`, and the cells and
forests that `next dev` and `next final` leave in `.cache/next`. The download is about
55 MB.

```sh
python3 scripts/small.py                              # fetch and derive both tables
cargo build --release --locked --manifest-path research/soon/Cargo.toml
research/soon/target/release/soon dev 1 "m40 early" "m40 old quiet"   # physics on 2000-2013
research/soon/target/release/soon mix 1 dense         # the design against each step
research/soon/target/release/soon cut 1 "m40 old quiet"               # delete the future
research/soon/target/release/soon dry 1               # the final sheet, 2000-2013 only
research/soon/target/release/soon final 1             # every window. It ran once
```

Replace 1 by 7 or 30 for the other time windows, and run 30 last. Scores are in
[research/soon/results](../research/soon/results), and `final` refuses to write over
them. Slow steps are kept in `.cache/soon`. The notes of each experiment, with the
mathematics and every variant tried, are in [research/soon/notes](../research/soon/notes).
The ideas that were not kept ran in scratch copies of this crate. Seven of them are kept
beside it, as `research/soon-small` and so on, and are not part of it. The crate holds
what the design, each step of the second table and the checks need.

## What to try next

1. [The 2027 test](#the-2027-test), in March 2028 or later. It scores every cell, not a
   sample.
2. Training on reports as they were listed, or allowing for those not listed yet. On complete
   records the design takes missing small reports for quiet.
3. Why denser training cells help at 24 hours and hurt at 7 days.
4. A forecast for the week before the largest earthquakes, where every design here is weak.
