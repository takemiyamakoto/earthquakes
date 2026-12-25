# Live forecast

The website's **Forecast** page shows where earthquakes of magnitude 5 and above are
most likely in the next 24 hours, 7 days and 30 days, from live USGS data. It starts from
the standard aftershock model (ETAS). We asked whether makoto-learn can improve it
by finding structure in a higher-dimensional description of each place and moment.

> **These are odds, not warnings.** Nobody can name the time, place and size of the next
> earthquake. Follow your local authorities for safety.

*Everything here is exploratory.* See [how we got here](#what-we-changed-after-looking).

## What we found

Mean gain per event in two-year windows from 2000 to December 2026, each forecast from
earlier years only. Brackets are 95% block resampling ranges, in nats.

| Comparison | 24 hours | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Events scored | 48,427 | 48,271 | 47,701 |
| ETAS over a steady rate | +0.826 [0.762, 0.900] | +0.421 [0.378, 0.464] | +0.228 [0.203, 0.256] |
| **Folded surface over ETAS** | **+0.064 [0.055, 0.075]** | **+0.035 [0.028, 0.042]** | **+0.031 [0.026, 0.036]** |
| Folds alone, over a flat surface | +0.023 [0.018, 0.027] | +0.005 [0.000, 0.009] | +0.007 [0.005, 0.010] |
| Adding sheets and direction | −0.002 [−0.006, 0.001] | +0.002 [−0.002, 0.006] | +0.001 [−0.002, 0.004] |

- **The higher-dimensional surface helps, a little.** At 24 hours it gives 7% more
  probability to what happened. ETAS does most of the work. The surface gained in 14 of
  14 windows at 24 hours and in 13 of 14 at the longer times.
- **Folds matter most at short times.** They supply about a third of the gain at 24
  hours. At 7 days their range barely clears zero, and in 2014–2025 alone it does not.
- **Sheet geometry adds nothing we can measure.** This agrees with the
  [timing study](findings.md#geometry-does-not-improve-timing). The live forecast leaves
  it out.
- **Size stays unpredictable.** Letting the surface favor larger or smaller earthquakes
  gained 0.008 nats per event [0.007, 0.009], under 1%. The page uses one distribution
  for the whole Earth.

The surface may be repairing simple faults in our ETAS, such as one aftershock law for
the whole globe, instead of finding new physics. A regional ETAS could close the gap.

### 2026, replayed through the website's code

| | 24 hours | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Gain over ETAS | +0.083 | +0.064 | +0.058 |
| M5+ expected, recorded | 1,893, 1,971 | 1,824, 1,949 | 1,774, 1,839 |
| M6+ expected, recorded | 144, 137 | 139, 136 | 135, 131 |
| Chance of M6+ anywhere: stated, came true | 33%, 31% | 93%, 90% | 100%, 100% |
| Chance of M7+ anywhere: stated, came true | 4%, 4% | 24%, 24% | 71%, 64% |

For the eight circles of 300 km listed each day, a stated chance near 34% came true 31%
of the time, and one near 44% came true 42%. Higher chances are rare, so they are poorly
tested: 14 circles near 55% came true 43% of the time.

Of the 137 earthquakes of M6 and above, 106 struck where the odds that day stood below
twice their usual level. A quiet map is no sign of safety.

## Method

### The reference

The globe is divided into 130,392 equal-area cells about 63 km across. ETAS, the
standard aftershock model, sets the expected number of earthquakes at place *x* over the
*h* days after an issue time *T*, averaged over each cell:

```text
n(x) = h·μ·u(x) + Σ K·exp(α(mᵢ−5)) · k(|x−xᵢ|; mᵢ) · [G(T+h−tᵢ) − G(T−tᵢ)]
```

The sum covers earthquakes of M5 and above in the ten years before *T*. `u` is
smoothed declustered history, `k` a power law in distance whose width grows with
magnitude, and `G` the cumulative Omori law. Issues never overlap. Nothing after
*T* is used, so a forecast misses aftershocks of earthquakes that strike inside
its own window. The fit uses the same windows and absorbs their average effect.

Scores use whole cells, because that is what the website shows. This is a harder task than the [timing study](methods.md#when-triggered-sequences),
which updates its rate after every event. Gains over a steady rate are therefore
smaller here and cannot be compared with that study.

### The higher-dimensional space

Each cell and issue time is one point. Eleven coordinates describe history:

| Coordinates | Read from |
| --- | --- |
| Triggered share, reach | The ETAS sum: its size against the background, and how far its sources lie |
| Past month, past year | Weighted counts within 200 km |
| Quiet time, largest recent | Days since the last M5+ within 100 km, and the largest in three years |
| Background, history, broad history | Long-run rate at three smoothing widths |
| Depth, clustering | Typical depth nearby, and the share of events that follow others |

Five more describe shape: the trend of past epicenters, and the number, curvature,
crossings and strike of the fitted sheets. We test them as a group.

### The surface

The surface gives the log ratio of the true rate to the ETAS rate at each point. It
is a hyperplane plus creases, where the slope changes across a line in this space:

```text
ln r(z) = b + w·z + Σ vⱼ·max(0, aⱼ·z − tⱼ)
```

1. Draw four simulated points from ETAS for each real earthquake. The two sets
   differ only where ETAS is wrong.
2. makoto-learn searches for creases that separate them, in four independent draws
   of 4,096 points.
3. A penalized Poisson likelihood on every point adds up to eight creases, one at a
   time. The last two-year block of the training years decides how many stay.
4. Refit the weights on all training years. The ratio stays within e³ either way.

A *flat* surface has no creases. Comparing it with the folded one shows what
the creases add. ETAS, the maps, the creases and the weights for each two-year window
come only from earlier years. The first two windows, 1996–1999, serve as training
only, and scoring starts in 2000.

### Size

Magnitudes follow one distribution for the whole Earth: the shares of M5+ earthquakes
that reached each size in the past ten years. Older catalogs list fewer small events, so
a longer memory overstates large ones. We tested
whether the same space can tell where or when large earthquakes are more likely, by
letting a surface change the rate at which magnitudes thin out.

### What the website does

[src/outlook.ts](../src/outlook.ts) repeats the calculation in the browser from two
files: [outlook-model.json](../public/data/outlook-model.json) holds the weights and
[outlook-maps.bin](../public/data/outlook-maps.bin) the fixed maps, at one byte per
cell. The page asks USGS for recent earthquakes, joins them to the bundled catalog
and computes a new forecast every five minutes. Depth is discarded on
arrival, because the [2027 test](methods.md#the-2027-protocol) scores depths that
nobody here should see early. If USGS does not answer, the page
says so and shows the date of the forecast it falls back on.

The calculation runs in a [worker](../src/ahead.worker.ts), so the page keeps moving
meanwhile. The Explorer uses the same one. It marks up to five of the page's 24-hour
circles where at least 1.5 times as many M5+ events are expected as in the quiet part of
the forecast, in order of how many extra events that means. We picked 1.5 to keep the
list short, and have not tested it as an alarm. A raised chance is often still small,
such as 7%, up from 1.8% when quiet. The Explorer marks nothing when USGS does not
answer.

Flickers on the Forecast globe are random draws from the forecast. They show how
chances are spread and are not predictions of single earthquakes.

A switch on the page offers the newer [first-week design](soon.md#on-the-website) as an
experiment. This forecast stays the default.

### The notice on the main page

The Explorer names a place when its chance of an M5+ within 300 km in the next 7 days
is at least 80%. It uses the same model, data and circles as the Forecast page.
We forecast every week from 2000 to December 21, 2026, each with a model fitted to
earlier years only, and looked at what followed
([notice.json](../public/data/notice.json)).

| Weekly forecasts, 2000–2026 | |
| --- | ---: |
| Weeks in which some place was named | 306 of 1,402 |
| Places named | 362 |
| Average stated chance | 92% |
| **Had an M5+ within the week** | **324, or 90% [85, 93]** |
| The same since 2014 | 158 of 185, or 85% |
| Had an M6+ nearby in the month before | 340 |
| M7+ earthquakes that struck elsewhere | 377 of 400 |

- **It mostly marks aftershock zones.** High odds nearly always follow a large
  earthquake. They rarely come before one.
- **Silence is no sign of safety.** The notice would have missed 94% of M7+ earthquakes.
- **It covers M5+ only.** For M6+, chances stated above 50% came true less often than
  stated: 43 of 93 times, against an average stated chance of 67%.

This is exploratory. We chose the 80% limit after seeing these numbers, and the size of
a bunch was set on 2024–2025. The brackets resample whole quarters. The test used later,
corrected records, so live odds are somewhat worse right after a large earthquake.

The browser works the odds out again every five minutes, and within a minute or so of USGS
listing a new M5+. It never shows odds more than three hours old. `node scripts/notice.mjs`
repeats the measurement.

### From counts to chances

Ten expected aftershocks are not ten separate chances to see one, because they come in
bunches. A chance is `1 − exp(−a)`, where the number of separate arrivals is

```text
a = s · [q + (n − q) / (1 + (b − 1)·s)]
```

`n` is the expected count of M5+ events, `q` its quiet part, `s` the share large enough
to count, and `b` the size of a bunch. We set `b` for each time window on the circles
listed in 2024–2025, forecast by a model fitted through 2023. [replay.mjs](../scripts/replay.mjs)
then tests it on 2026 with a model fitted through 2025.

## What we changed after looking

A first version scored exact points instead of cells. Replaying 2026 showed that the
website, which works in cells, kept only part of the gain, and that high chances came
true too seldom. We then

- trained and scored on the cells the website uses,
- added bunching, set on 2024–2025, and
- took size shares from the past ten years instead of all years since 1990. On windows
  before 2026, shorter memories also predicted the share of M6+ events better.

So 2026 shaped this version and does not test it independently. Only earthquakes that
have not happened yet can do that, so [2027](#the-2027-test) will.

## The 2027 test

A [written protocol](../research/protocol-outlook-2027.json) asks whether the folded
surface forecasts M5+ earthquakes in 2027 better than ETAS alone. The project owner
approved it and it was frozen in December 2026.
[Its lock](../research/protocol-outlook-2027.lock.json) records when, with a digest of
every file the result depends on.

| Claim: the 95% range lies above zero | Typical gain in one year | Past years that would pass | Expected |
| --- | ---: | ---: | --- |
| **F1, primary: folded surface over ETAS, 24 hours** | **0.060** | **27 of 27** | **pass** |
| F2: the same, 7 days | 0.043 | 19 of 27 | pass |
| F3: the same, 30 days | 0.030 | 17 of 27 | pass |
| F4: folds over a flat surface, 24 hours | 0.022 | 16 of 27 | fail |
| F5, control: ETAS over a steady rate, 24 hours | 0.774 | 27 of 27 | pass |

F1 decides the answer. The others give context and cannot rescue it. Each year from 2000
through 2026 was scored alone, with a model fitted to earlier years only
([outlook-years.json](../public/data/outlook-years.json)).

**The chance of passing** is about 85% for F1, which is a judgment. All 27 past years
would have passed, but they also shaped the design. If the true gain is half of what
2014–2025 showed, the chance is about even. With no lasting gain, a year could still
pass by luck about 1 time in 10, because past years differed from one another about 1.5
times as much as their ranges allow.

- **The forecast is fixed.** The run uses the published model and the website's own code,
  and refits nothing. A flat surface was fitted to the same rows for F4. The command that
  exports it stops unless it also reproduces the published model byte for byte.
- **Ranges resample blocks** about 1,100 km across by quarter. Each block holds the gain
  at its earthquakes minus the difference in expected counts, so expecting too much
  somewhere quiet also counts against a forecast. Smaller blocks gave narrower ranges in
  past years, and larger ones gave the same.
- **It runs once**, in March 2028 or later. Depth is dropped before anything is
  saved or printed, because the [depth test](methods.md#the-2027-protocol) may not have
  run yet.
- **Rehearsed on 2026.** The scorer reproduces the replay above: +0.083 [0.054, 0.113] at
  24 hours, +0.064 [0.033, 0.095] at 7 days and +0.058 [0.036, 0.079] at 30 days. This
  checks the code. It is not evidence, because 2026 shaped the model.

We also report expected and recorded counts of M5+ and M6+, and stated chances against
what came true.

**If F1 fails**, we say so and return the Forecast page to plain ETAS. If it passes, the
surface may still only be repairing simple faults in our ETAS.

The test has limits. It scores the records USGS holds in 2028, after corrections,
while live forecasts work from first reports. The Forecast page shows 2027
earthquakes during the year, but nobody may use them to change the test.

```sh
npm run confirm:check
# Rebuild the models that stood before each past window, then score every year.
cargo run --release --locked --manifest-path research/outlook/Cargo.toml -- past
node scripts/score_outlook.mjs past
```

## Limits

- Forecasts cover M5 and above. Smaller earthquakes that people feel are left out.
- First reports from USGS can be missing, or change in size and place within hours. The
  tests used later, corrected records, so live forecasts are somewhat worse right after a
  large earthquake.
- A forecast cannot see aftershocks of earthquakes that strike after it was issued. The
  page issues a new one every five minutes.
- The kernel for distance is round. Real aftershock zones stretch along faults.
- The model stands as fitted on December 22, 2026. Only the list of recent earthquakes
  updates by itself.

## Reproduce it

```sh
npm run outlook
```

This writes [outlook.json](../public/data/outlook.json), the live model and
[outlook-replay.json](../public/data/outlook-replay.json).
