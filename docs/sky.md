# The Sun, the Moon and the Earth's motion

**In short:** none of them improves the forecast. Sunspots, magnetic storms, the solar wind,
tides, the Earth's rotation and orbit and the planets were each tried two ways on 2000–2013.
All 36 scores fell below the best design so far, and real skies did no better than false
ones. A tidal effect of 10% would have shown. One of 2%, or a slow effect of the sunspot
cycle, could not have. Waiting does not help either: 1,803 pairs of a signal and a
[delay](#specific-delays) did no better than under false skies. They include magnetic storms
where they are felt, and the Earth's own magnetic field and its drift. A delayed effect of 10%
would very likely have shown, but not one of 5%.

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

**The Moon's timing has little left to give.** The same skies show how large a rhythm could be
and still have measured so little. The most is the effect that would have come out this weak
in only 5% of cases. Its worth is what a forecast would gain that knew it exactly.

| Rhythm, all earthquakes | Measured | Most | Worth at most, in nats |
| --- | ---: | ---: | ---: |
| Solid-Earth tide at the epicentre | 2.7% | 4.5% | +0.0005 |
| New and full moon | 5.4% | 9.8% | +0.0024 |
| The same for an evenly moving Moon | 3.5% | 7.3% | +0.0013 |
| Closest approach of the Moon | 2.0% | 5.4% | +0.0007 |

The [first-week design](soon.md) gained +0.095 at 24 hours, about forty times the largest of
these. For M6 and above the largest is +0.0057, also for new and full moon. This was worked out on
2026-12-30, after the scores. It holds for one rhythm at a time that peaks at the same phase
everywhere. A rhythm that favours one phase in some places and the opposite phase in others
would cancel here.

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

## Specific delays

Would a signal help if the forecast waited for it? The study above read the latest day and
averages that end there. An average blurs an effect that comes ten days later, and nothing
looked back more than two years. This scan tries each delay by itself.

### Rules set before scoring

Written on 2026-12-24, after the results above and before any score below. **Exploratory:**
2000–2013 has now been used many times. The years from 2014 are not opened again.

A delay of `d` days uses the value measured `d` days before the forecast begins. The rule for
measurements above allows 2 days or more. Delays of 0 and 1 are reported, and cannot pass.

| Group | Signals | Delays |
| --- | --- | --- |
| Days | One day of sunspots, radio flux, ap, highest Kp, Dst, length of day, and the wind's speed, density, pressure and field | 2 to 60 days, one by one |
| Months | 27-day means of the same, without Kp | 2 days to 9.5 years, in steps of 27 days. The wind only to 11 months, because its record has gaps before 1995 |
| Positions | Distance of the Moon and its spring phase. Distance of the Sun, and the five signals of the planets | 0 to 28 days for the Moon, 0 to 360 days in steps of 10 for the others |
| Tides | Swing of the solid-Earth tide at each cell | 0 to 28 days |

Each signal at each delay is a tilt with one coefficient, fitted and scored as above. Two
questions follow, for each group.

1. **Does any delay stand out?** The best gain over all signals and delays of a group is
   compared with the best gain that the same search finds under false skies. That charges the
   search for every delay it tried. Four groups at three time windows make 12 comparisons, so
   one stands out if at most 0.4% of false skies do as well.
2. **Would a forecaster have gained?** Nobody knows the best delay beforehand. Before each
   window, take the signal and delay with the highest likelihood in earlier windows, and
   forecast with it. This passes if it beats the finished design at 24 hours and at 7 days,
   with a 95% range above zero at one of them or more, costs at most 0.005 nats at 30 days,
   and, wherever its range lies above zero, beats 95% of the false skies that choose in the
   same way.

**False skies.** Measured records are moved by a random number of days, at least 400, and
wrapped around: 999 times, all signals together. A moved rhythm is only another delay, so
positions and tides run at a wrong speed instead, 0.6 to 0.9 or 1.1 to 1.4 times the true
one: 499 times for positions and 249 for tides.

The tide's swing is tabulated for bands of latitude 2° wide, the same north and south and at
every longitude, because over a whole day it hardly depends on longitude.

A record moved by years meets another part of the solar cycle, which for the longest delays
is again another delay. The scan of months can therefore miss a true effect of the cycle.

### Storms where they are felt: rules

Written on 2026-12-25, when Days had been scored at 24 hours and 7 days, and Months and
Positions at 7 days, and before any score of this group. ap, Kp and Dst describe the whole
Earth. A magnetic storm is felt most in two belts: near the magnetic equator, below the ring
current that Dst measures, and near 65° of magnetic latitude, below the aurora. So a fifth
group gives each cell its own share.

| Signal | At a cell of magnetic latitude λ |
| --- | --- |
| Level | Dst times cos λ, the northward field of the ring current at the ground |
| Change | Size of the change of Dst since the day before, times cos λ. Changing fields drive currents in the ground |
| Aurora | ap times a bell of width 10° centred on 65° |

Each index is taken less its mean over the 365 days that end on the same day, so that no
signal is a map of latitude. Latitudes follow the dipole of 2000, in bands of 10°, north and
south together. Delays, false skies and both questions are those of Days. This makes 15
comparisons, so here a delay stands out if at most 0.3% of false skies do as well.

### The Earth's own field: rules

Written on 2026-12-25, after all scores of the five groups above and before any score of this
one. Storms ride on a field that the Earth makes itself, hundreds of times stronger, which
differs from place to place and drifts over years. A sixth group reads it from the
International Geomagnetic Reference Field, 14th generation, which gives the field every five
years since 1900.

| Signal | At each cell, at the surface |
| --- | --- |
| Strength | Size of the field |
| Change | Change of that size over the last five years of the model |
| Drift | Size of the change of the field as an arrow, over the same years |
| Turn | That change of size, less the one of the five years before. Sudden turns are called geomagnetic jerks |
| Turn of drift | Size of the change of the arrow's drift |

- **What a forecast may read.** The model at the last year divisible by five, and those before
  it. An issue in 2003 reads 2000, 1995 and 1990. The values are as revised later.
- **Delays** are 0, 5, 10, 15 and 20 years. The years that hold the issue itself, such as 2000 to
  2005 in 2003, are reported as a delay of −5 and cannot pass, because they end after it.
- **False fields.** These signals are maps, and a smooth map can match where earthquakes are
  by accident, or make up for a flaw of the forecast in some region. So the false field is the
  true one turned about the Earth's axis by 30° to 330°, and taken from 0 to 65 years earlier.
  It keeps the smoothness and the pattern by latitude. There are 999.
- Both questions are those of Days. This makes 18 comparisons, so a delay stands out here if
  at most 0.27% of false fields do as well.
- **What it could have seen** is fixed beforehand this time. Effects of 5, 10, 15 and 20% of
  Change are planted along false fields. An effect is called very unlikely if it leaves more
  than the best gain found in 95% of 400 worlds, at 24 hours.

Fields are computed at the centres of boxes of 2° by 2°. The maps change only twice between
2000 and 2013, so this is mostly a test of places and hardly one of times.

### What the scan found

**No delay helps.** 1,803 pairs of a signal and a delay were scored at each time window. None
stands out, and no group passes. The best gain of each search, beside the best that the same
search finds under a typical false sky:

| Group | Window | Best signal and delay | Gain | Typical false sky | False skies as good |
| --- | --- | --- | ---: | ---: | ---: |
| Days | 24 hours | ap, 10 days | +0.0011 | +0.0008 | 24% |
| Days | 7 days | wind speed, 6 days | +0.0013 | +0.0021 | 90% |
| Days | 30 days | wind pressure, 21 days | +0.0050 | +0.0030 | 10% |
| Months | 24 hours | length of day, 27-day mean, 1,298 days | +0.0012 | +0.0013 | 79% |
| Months | 7 days | length of day, 27-day mean, 1,298 days | +0.0017 | +0.0024 | 86% |
| Months | 30 days | ap, 27-day mean, 1,730 days | +0.0021 | +0.0032 | 97% |
| Positions | 24 hours | the Sun's distance, 160 days | +0.0002 | +0.0006 | 99% |
| Positions | 7 days | planets in line, 150 days | +0.0007 | +0.0012 | 94% |
| Positions | 30 days | the Sun's distance, 160 days | +0.0012 | +0.0017 | 87% |
| Tides | 24 hours | tidal swing, 28 days | +0.0000 | +0.0001 | 73% |
| Tides | 7 days | tidal swing, 12 days | +0.0004 | +0.0005 | 65% |
| Tides | 30 days | tidal swing, 22 days | +0.0004 | −0.0001 | 20% |
| Storms | 24 hours | level, 9 days | +0.0011 | +0.0006 | 7% |
| Storms | 7 days | level, 7 days | +0.0014 | +0.0013 | 46% |
| Storms | 30 days | change, 20 days | +0.0043 | +0.0021 | 7% |
| Field | 24 hours | turn of drift, 15 years | +0.0002 | +0.0005 | 81% |
| Field | 7 days | turn of drift, 15 years | +0.0003 | +0.0007 | 79% |
| Field | 30 days | turn of drift, 15 years | +0.0001 | +0.0008 | 88% |

To stand out took 0.4% or less, 0.3% for Storms and 0.27% for Field.

What a forecaster would have gained who chose the signal and delay from the past alone:

| Group | 24 hours | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Days | −0.0016 [−0.0034, +0.0000] | −0.0027 [−0.0062, +0.0004] | −0.0016 [−0.0089, +0.0055] |
| Months | −0.0016 [−0.0034, +0.0001] | −0.0044 [−0.0089, −0.0003] | −0.0018 [−0.0072, +0.0034] |
| Positions | −0.0005 [−0.0015, +0.0005] | −0.0006 [−0.0024, +0.0011] | −0.0002 [−0.0029, +0.0024] |
| Tides | −0.0013 [−0.0023, −0.0004] | −0.0021 [−0.0044, +0.0000] | +0.0001 [−0.0015, +0.0016] |
| Storms | −0.0006 [−0.0025, +0.0012] | −0.0020 [−0.0043, +0.0006] | −0.0015 [−0.0074, +0.0040] |
| Field | −0.0031 [−0.0057, −0.0007] | −0.0035 [−0.0076, +0.0001] | −0.0060 [−0.0113, −0.0009] |

- **Every group lost at 24 hours and at 7 days**, so none passes the second question. The
  choice kept moving. For Days at 24 hours it went from the wind to the radio flux and then to
  the length of day, at seven different delays.
- **Signals did no better one by one.** Each signal's best delay was also compared with its
  own false records. Of 108 such comparisons 3 fell at or below 5%, where chance gives about 5.

### Looked at after the scores

- **Wind pressure 21 days before, at 30 days.** Against its own false records alone none of
  999 did as well, but 10% of the full searches did. The earthquakes it speaks for come 21 to
  50 days later, and at 7 days the link has the opposite sign at 23 of those 30 delays. A
  forecast for 30 days reads the pressure of one day in thirty, so few days decide it. We take
  it for chance.
- **ap and Dst 8 to 10 days before, at 24 hours and 7 days.** More earthquakes followed
  magnetic storms than usual, by 7% for each unit of spread of ap at 10 days. That falls to 4%
  without the aftershocks of two earthquakes, New Ireland in 2000 and Tohoku in 2011. A
  quarter of the false skies do as well.

### What the scan could have seen

Earthquakes were thinned at random, as above, to plant an effect at one delay of a moved
record. Its size is for each unit of spread of the signal. Gain that the effect leaves at its
own delay at 24 hours, in 400 worlds:

| Planted effect | 5%: middle, and more than this in 95% | 10% | 20% |
| --- | ---: | ---: | ---: |
| ap after 10 days | +0.0006, −0.0004 | +0.0040, +0.0018 | +0.0193, +0.0125 |
| Wind density after 3 days | +0.0009, −0.0002 | +0.0044, +0.0020 | +0.0181, +0.0125 |
| Spring phase after 5 days | +0.0010, −0.0002 | +0.0043, +0.0018 | +0.0164, +0.0113 |
| Sunspots, 27-day mean after 2 years | −0.0006, −0.0019 | +0.0000, −0.0016 | +0.0027, −0.0001 |

- **A delayed effect of 10% is very unlikely** for signals that change from day to day. It
  would have left more than +0.0018 in 95% of worlds. The best of all Days was +0.0011, and
  of all Positions +0.0002.
- **One of 5% could hide.** It leaves no more than chance does.
- **A slow effect of sunspots cannot be seen**, even at 20%, as before.
- **The Earth's own field shows nothing at 10% either.** By the rule set beforehand, an effect
  of 10% of Change would have left more than +0.0005 in 95% of worlds, and the best of all
  Field was +0.0002. One of 5% could hide, since it often leaves no gain at all. Reading
  ahead, to the end of the years that hold the issue, gained at most +0.0004.
- **Standing out was too much to ask.** With 10% planted at 24 hours, only 5 and 7 of 20 worlds
  passed the rule of 0.4%, for ap and wind density. So the gains above are the better evidence,
  and not that nothing stood out. Those in the table were computed after the scores were known.

## Checks

- **The harness repeats the finished design.** From the cached cells it gives +0.130, +0.096
  and +0.062 over the live ETAS, as in [next.md](next.md). Forests fitted again match the
  cached ones in 20 of 21 windows to the last digit. In the other, one count of 28,749 moved.
- **Positions match known events.** Four new and full moons of 2024 fall within a minute
  of published times, the 2016 perigee within 3 km, and eclipses of 2017 and 2018 within
  0.05°.
- **No measured signal reads ahead.** Changing every value after the last readable day
  changes no signal, for the real record and each placebo.
- **The Earth's field matches known points.** At both magnetic poles of 2020 a needle hangs
  within 2 nT of straight down, of 57,000 and 67,000. The weakest spot is 22,224 nT, over South
  America.
- **The scan of delays repeats the study.** Its faster fit gives 45 earlier scores again to
  within 1e-8 nats, at a delay of 2 days. Tidal swings by band of latitude correlate at
  0.99 with exact ones. The Earth's own field scores the same on every row as on sums over
  years.
- **The lunar phase result was recomputed apart from the study's code.** A few lines from
  the catalog alone give 0.0176 at +137° for new and full moon, against 0.0174 at +136°.

## Limits

- **Solid-Earth tides only.** Near coasts the ocean's load is larger, and it peaks at other
  hours. The signals are also blind to the direction of each fault, so a place where tides
  help and one where they hinder cancel.
- **The solar wind is read too soon.** Its source publishes weeks late, and the rule assumed
  one day. A real-time feed exists but was not used.
- **Values are as revised today**, not as first published.
- **The Earth's own field is smooth and slow here.** The model has one map every five years, down
  to features of about 3,000 km, and none of the magnetism of rocks in the crust.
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
python3 research/sky/ceiling.py                      # the most a lunar rhythm could add
research/sky/target/release/sky planted
research/sky/target/release/sky final 1 orbit:tilt   # the held-back years
research/sky/target/release/sky moons 2024           # to look at the positions
research/sky/target/release/sky lags check 1         # the fast way against the results of dev
research/sky/target/release/sky lags planted 1       # what a delayed effect would look like
research/sky/target/release/sky lags least 1         # the least gain that it would leave
research/sky/target/release/sky lags 1               # every delay on 2000-2013
research/sky/target/release/sky lags 1 storms        # storms where they are felt
research/sky/target/release/sky lags 1 field         # the field of the Earth itself
research/sky/target/release/sky lags least 1 field   # the least gain that it would leave
```

Replace 1 by 7 or 30 for the other time windows. Scores are in
[research/sky/results](../research/sky/results). Signals and forests are kept in
`.cache/sky`. Delete it after changing how a signal is made.

## What to try next

1. Nothing more on the Moon's timing worldwide. Even known exactly it is worth
   [at most +0.0024](#the-tide-at-the-moment-of-rupture), so one tidal signal alone, registered
   before scoring, would not change the forecast.
2. Tides with the ocean's load, on shallow thrust faults and ocean ridges only, where
   published work finds the effect. Fault directions come from mechanisms, which this
   project has so far kept for comparison.
3. Slow solar effects need a century of large earthquakes and a design without the yearly
   level correction. This catalog cannot answer.
