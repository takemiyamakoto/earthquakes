# The Sun, the Moon and the Earth's motion

**In short:** none of them improves the forecast. Sunspots, magnetic storms, the solar wind,
tides, the Earth's rotation and orbit and the planets were each tried two ways on 2000–2013.
All 36 scores fell below the best design so far, and real skies did no better than false
ones. A tidal effect of 10% would have shown. One of 2%, or a slow effect of the sunspot
cycle, could not have.

Do the Sun's activity, the magnetic field, tides or the Earth's rotation and orbit improve
the forecast? This page builds on the design in [Toward a better forecast](next.md).
*Everything here is exploratory.* The 2027 tests use frozen models, and nothing on this page
changes them.

> **These are odds, not warnings.** Nobody can name the time, place and size of the next
> earthquake.

## What is already known

Tides stress faults by a few kilopascals, about a thousandth of what an earthquake releases.
Published studies find a small tidal effect on shallow thrust faults and mid-ocean ridges,
and little for the world as a whole. Studies of sunspots, magnetic storms and the solar
wind disagree, and the most careful ones find nothing. A link with the length of the day has
been claimed for the largest earthquakes. None of this has been tested as a forecast issued
ahead of time against a model that already knows about aftershocks. A real effect would be
small.

## Rules set before scoring

Written on 2026-12-24, before any signal below had a score.

- Every choice is made on 2000–2013. The years 2014–2025 are scored once, for one
  finished design. 2026 is reported apart.
- The model to beat is the finished design in [next.md](next.md): its physics, four forests
  and level correction, on the same cells.
- **Nothing from after an issue enters its forecast, except positions of the Sun, Moon and
  planets**, which are computed years ahead. Measured series are read up to the UTC day that
  ended one day before the issue, to stand in for the delay before they are published.
- No signal reads an earthquake's depth, and none is fitted to earthquakes.
- Each two-year window is forecast by models fitted to earlier windows only.
- Ranges resample areas 1,100 km across by quarter, and count expected events as well as
  recorded ones. Most of these signals are the same everywhere at one time, so a second
  range resamples whole quarters of the whole Earth. The rule below uses the wider of the
  two.

Signals enter in two ways, after the forests and before the level correction.

- **A tilt** multiplies each count by `exp(β · z)`, where `z` holds a family's signals scaled
  to unit spread over the training cells. `β` maximizes the Poisson likelihood of every
  earlier window from 1996 against the physics counts, with a free level and a normal prior
  of spread 0.1 on each entry. Only `β` is carried forward.
- **Forests** are fitted again with the family's signals beside the 20 known features, on
  the same windows and with the same seeds as the finished design.

**An idea is a family entered one way. It is kept only if it passes both tests.**

1. On 2000–2013 the whole pipeline with it beats the finished design at 24 hours and at
   7 days, with a 95% range above zero at one of them or more, and costs no more than
   0.005 nats at 30 days.
2. At each of those time windows where its range lies above zero, it gains more than every
   one of its six placebos.

Ideas that pass are combined. The combination must pass the same rule against the best
single idea, or the best single idea is the design. If nothing passes, the design is
unchanged. The idea with the best mean gain over 24 hours and 7 days is then still scored
once on 2014–2025, to show what following it would have cost.

When the held-back years are opened, each signal's own tilt is scored there too, with `β`
fitted to earlier windows only. Nothing is chosen from that table.

### Placebos

A slow signal can stand in for the calendar. Sunspots were high in 2001 and low in 2009, so
a forest that reads them can learn what those years were like, which says nothing about the
Sun. Each family is therefore compared with six false copies of itself, built before
scoring.

- **A sky that runs at the wrong speed**, for families computed from positions. Time since
  1992 is multiplied by 0.70, 0.78, 0.86, 1.14, 1.22 or 1.30, so months and years have the
  wrong length and drift out of step with real ones.
- **Another year's record**, for measured series. The record of 1992–2026 is moved by 5, 8,
  11, 16, 22 or 27 years and wrapped around. Moves of 11 and 22 years keep the solar cycle
  roughly in step and change only the days.

## Signals under test

| Family | Signals | Why it might matter |
| --- | --- | --- |
| Sun and magnetic field | Sunspot number, radio flux at 10.7 cm, the Kp and ap indices, Dst. Latest day, past 3 days, 27 days and a year, and days since the last strong storm | Claimed links with solar activity and with magnetic storms |
| Solar wind | Speed, proton density, pressure and magnetic field of the wind reaching the Earth | A 2020 study tied proton density to large earthquakes a day later |
| Earth's rotation | Length of day against its recent average, and the stress from the wobble of the pole at each cell | Claimed for the largest earthquakes, and for small ones in Japan |
| Tides | Swing of the solid-Earth tidal strain at each cell during the window and the day before, its largest shear and its mean, each against the usual value at that latitude, and the Moon's phase and distance | The best-supported effect. Whole days average out the phase, so the swing is what can matter |
| Earth's orbit | Distance from the Sun and the season at each cell | Rain, snow and groundwater load the crust each year |
| Other planets | Tide raised by Venus, Jupiter and the rest, their distances and alignment, and the Sun's distance from the centre of mass of the Solar System | **No known mechanism.** Their tide is about a hundred-thousandth of the Moon's. A control |

### Choices made on seeing the signals, before any score

The signals were built and checked first, with no earthquake in sight. Five choices followed.

- **Tidal strain is measured against the usual value at each latitude**, averaged over the
  Moon's 18.6-year cycle. Raw strain is mostly a map of latitude, and a model could gain
  from that alone.
- **The Moon's height above the equator is left out.** Over a month its largest value only
  follows the 18.6-year cycle, which is the slow kind of signal that stands in for the
  calendar. It still acts through the strain.
- **A tilt clips each signal** to the range between the 1st and 99th percentiles of its
  training cells before scaling. One magnetic storm reaches 27 times the average ap index
  and would otherwise decide a coefficient alone.
- **Radio flux is cut off at 400.** A single noon reading can catch a flare, and one day
  reads 924.
- **A missing value becomes the mean of the training cells.** Solar wind records hold only
  a third of the hours of 1992–1994, so its placebos wrap around inside 1995–2026 instead.
  Otherwise they would carry those gaps into the scored years.

Three things are reported but cannot pass the rule, because they are not forecasts.

- Each signal's tilt alone on 2000–2013, with its placebos.
- Whether earthquakes favour a phase of the tide at the moment they strike, against skies
  that run at the wrong speed. Daily forecasts cannot use it. Hourly ones could.
- Forests refitted with other seeds and no new signal, to show how much a refit moves the
  score by itself.

## The design, fixed before opening 2014–2026

Nothing passed on 2000–2013, so the design is unchanged. By the rule above, the idea with
the best mean gain over 24 hours and 7 days is scored once on the held-back years: the
Earth's orbit as a tilt, at −0.0010. Fixed at 2026-12-23T17:10:31Z with digest
`253a87488943f0e154a421ec86b103e7b7994ecf5ff9131eb6bfa9105048b8aa` of the code and both
tables.

## Results on 2000–2013

Gain over the finished design in nats per event, for 25,635 earthquakes at 24 hours.
Brackets hold the wider of the two 95% ranges.

| Idea | 24 hours | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Sun and magnetic field, tilt | −0.0048 [−0.0090, −0.0013] | −0.0087 [−0.0155, −0.0029] | −0.0103 |
| Solar wind, tilt | −0.0040 [−0.0082, −0.0006] | −0.0074 [−0.0150, −0.0016] | −0.0076 |
| Earth's rotation, tilt | −0.0038 [−0.0063, −0.0013] | −0.0037 [−0.0073, −0.0000] | −0.0079 |
| Tides, tilt | −0.0027 [−0.0043, −0.0013] | −0.0062 [−0.0102, −0.0032] | −0.0074 |
| **Earth's orbit, tilt** | **−0.0010 [−0.0025, 0.0005]** | **−0.0010 [−0.0036, 0.0017]** | **−0.0015** |
| Other planets, tilt | −0.0012 [−0.0029, 0.0004] | −0.0014 [−0.0040, 0.0012] | −0.0025 |
| Sun and magnetic field, forests | −0.0082 [−0.0153, −0.0023] | −0.0196 [−0.0300, −0.0101] | −0.0267 |
| Solar wind, forests | −0.0095 [−0.0144, −0.0040] | −0.0173 [−0.0266, −0.0095] | −0.0067 |
| Earth's rotation, forests | −0.0049 [−0.0089, −0.0014] | −0.0112 [−0.0206, −0.0043] | −0.0076 |
| Tides, forests | −0.0062 [−0.0089, −0.0039] | −0.0111 [−0.0212, −0.0041] | −0.0157 |
| Earth's orbit, forests | −0.0047 [−0.0085, −0.0016] | −0.0088 [−0.0174, −0.0027] | −0.0065 |
| Other planets, forests | −0.0072 [−0.0157, −0.0000] | −0.0130 [−0.0273, −0.0025] | −0.0016 |

- **Every idea fails the first test.** None gains at 24 hours or at 7 days, so no placebo
  decided anything and nothing was combined.
- **Real skies did no better than false ones.** Among its six placebos, the real sky ranked
  5.2 of 7 on average over these ideas at 24 hours and 7 days. Chance gives 4.
- **Planets did about as well as anything**, and they are the control with no mechanism.
- **Forests lose more than tilts.** They have more freedom to fit what is not there.
- **A refit alone moves the score by up to 0.0014.** Forests refitted with other seeds and no
  new signal scored between −0.0005 and +0.0014 against the finished design. One of those
  nine had both ranges above zero.

### Each signal alone

A tilt on one signal has a single coefficient to get wrong, so it loses less.

| | 24 hours | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Real signals that gain, of 47 | 7 | 10 | 10 |
| False signals that gain, of 282 | 39 | 41 | 41 |
| Real signals that beat all six of their placebos (chance gives 6.7) | 5 | 8 | 10 |
| Best real signal | +0.0002 | +0.0005 | +0.0012 |
| Best false signal | +0.0009 | +0.0023 | +0.0018 |
| Ranges above zero, real or false | 0 | 0 | 0 |

The best real signals at 30 days were the day's solar wind pressure and the time of year.
The tidal swing lost 0.0001, 0.0005 and 0.0010. The yearly sunspot mean lost 0.0006, 0.0010
and 0.0012.

### The tide at the moment of rupture

For 25,635 earthquakes, and for the 2,241 of M6 and above. The usual test assumes
independent earthquakes and aftershocks are not, so the chance that counts is how many of
1,000 skies running at the wrong speed line up as well.

| Rhythm | Share of skies as strong, all | M6 and above |
| --- | ---: | ---: |
| Solid-Earth tide at the epicentre, about twice a day | 10% | 60% |
| New and full moon | 26% | 20% |
| The same for an evenly moving Moon | 55% | 28% |
| Closest approach of the Moon | 90% | 69% |

Nothing stands out. For new and full moon the usual test gives a chance of one in a hundred
million. A quarter of the false skies do as well, which shows how far clustering misleads it.

### What this could have seen

Earthquakes were thinned at random to plant an effect of known size, 20 times for each
size. This keeps their clustering. Gain of the planted signal's own tilt at 24 hours:

| Planted effect of the tidal swing, for each unit of spread | Gain if known exactly | Gain found | Range above zero |
| --- | ---: | ---: | ---: |
| None | 0 | −0.0001 | 0 of 20 |
| 2% | +0.0001 | 0.0000 | 0 of 20 |
| 5% | +0.0010 | +0.0009 | 0 of 20 |
| 10% | +0.0039 | +0.0038 | 19 of 20 |

- **A tidal effect of 10% is very unlikely.** It would have gained 0.0038. The real signal
  lost 0.0001.
- **One of 5% is disfavoured.** The coefficient fitted to real earthquakes was −0.008. A 5%
  effect expects +0.049, and the six placebos scatter by 0.023.
- **One of 2% cannot be tested here.** Even known exactly it is worth 0.0001 nats.
- **The rule for families was too strict.** With seven tidal signals in one tilt, a planted
  10% passed 0 of 20 times. The other six coefficients cost more than the signal earned,
  because clustered earthquakes make each one far less certain than the fit assumes. The
  single-signal table above is the better evidence.
- **A slow effect of sunspots cannot be seen at all.** The finished design already corrects
  its level from the past year, which follows any slow change. A planted 10% was worth at
  most 0.0004 even when known exactly, and 30 years hold under three solar cycles.

## Held-back years

The Earth's orbit as a tilt, over the finished design. It was scored once.

| | 24 hours | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| 2000–2013, used to choose it | −0.0010 | −0.0010 | −0.0015 |
| **2014–2025** (20,821 earthquakes at 24 hours) | **+0.0002 [−0.0010, 0.0013]** | **−0.0002 [−0.0028, 0.0020]** | **−0.0012 [−0.0044, 0.0014]** |
| 2026 | −0.0003 [−0.0032, 0.0017] | −0.0017 [−0.0048, 0.0015] | −0.0022 [−0.0070, 0.0022] |

Following it would have changed nothing that can be measured. The design stays as it is.

Each signal's own tilt on 2014–2025, from which nothing is chosen:

| | 24 hours | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Signals that gain, of 47 | 12 | 12 | 10 |
| Wider range above zero | 0 | 0 | 0 |
| Best | +0.0004 | +0.0007 | +0.0013 [−0.0003, 0.0031] |

The best at all three was the 27-day mean of the radio flux, with fewer earthquakes when the
Sun is active. The same signal lost at all three on 2000–2013. One such signal among 47 is
what chance gives.

## Checks

- **The harness repeats the finished design.** From the cached cells it gives +0.130, +0.096
  and +0.062 over the live ETAS, as in [next.md](next.md). Forests fitted again match the
  cached ones in 20 of 21 windows to the last digit. In the other, one count of 28,749 moved.
- **Positions match known events.** Four new and full moons of 2024 fall within a minute
  of published times, the 2016 perigee within 3 km, and eclipses of 2017 and 2018 within
  0.05°.
- **No measured signal reads ahead.** Changing every value after the last readable day
  changes no signal, for the real record and each placebo.
- **The lunar phase result was recomputed apart from the study's code.** A few lines from
  the catalog alone give 0.0176 at +137° for new and full moon, against 0.0174 at +136°.

## Limits

- **Solid-Earth tides only.** Near coasts the ocean's load is larger, and it peaks at other
  hours. The signals are also blind to the direction of each fault, so a place where tides
  help and one where they hinder cancel.
- **The solar wind is read too soon.** Its source publishes weeks late, and the rule assumed
  one day. A real-time feed exists but was not used.
- **Values are as revised today**, not as first published.
- **Rotation starts in 1973**, from the U.S. Naval Observatory's series. Its daily value
  still holds the tides in the length of day.
- **Twelve ideas and 47 signals were tried.** Any single gain here would need new
  earthquakes to confirm.
- The held-back years were already known to this project. Rows, physics and forests come
  from research/next. If that design changes, rerun this.

## Reproduce it

Needs the files that `next dev` and `next final` leave in `.cache/next`, and the full table
of measurements. [data/sky.csv](../data/sky.csv) leaves out the sunspot number and Dst,
whose providers do not allow commercial use. The first command fetches them into the ignored
`.cache/sources/sky/sky.csv`.

```sh
python3 scripts/sky.py
cargo build --release --locked --manifest-path research/sky/Cargo.toml
research/sky/target/release/sky check 1              # repeats the finished design
research/sky/target/release/sky dev 1                # every idea on 2000-2013
research/sky/target/release/sky rule                 # verdicts, after dev 1, 7 and 30
research/sky/target/release/sky phase
research/sky/target/release/sky planted
research/sky/target/release/sky final 1 orbit:tilt   # the held-back years
research/sky/target/release/sky moons 2024           # to look at the positions
```

Replace 1 by 7 or 30 for the other time windows. Scores are in
[research/sky/results](../research/sky/results). Signals and forests are kept in
`.cache/sky`. Delete it after changing how a signal is made.

## What to try next

1. One tidal signal alone, registered before scoring, with a tilt that counts each sequence
   once. That is where this study had power, and its rule did not use it.
2. Tides with the ocean's load, on shallow thrust faults and ocean ridges only, where
   published work finds the effect. Fault directions come from mechanisms, which this
   project has so far kept for comparison.
3. Slow solar effects need a century of large earthquakes and a design without the yearly
   level correction. This catalog cannot answer.
