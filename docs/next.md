# Toward a better forecast

**In short:** a redesigned forecast more than doubles the live model's edge over ETAS at 24
hours and 7 days, on years held back while designing it. At 30 days it is barely better.

Experiments that try to beat the [live forecast](outlook.md). *Everything here is
exploratory.* The frozen 2027 test of the live forecast stays as it is. A
[second test](#the-2027-test), also frozen, compares the new design with it.

> **These are odds, not warnings.** Nobody can name the time, place and size of the next
> earthquake.

## Rules set before scoring

- Every choice is made on 2000–2013. The years 2014–2025 are scored once, for one
  finished design. 2026 is reported apart.
- The candidate with the best average gain over the three time windows on 2000–2013 wins.
- Each two-year window is forecast by models fitted to earlier windows only.
- Ranges resample areas 1,100 km across by quarter, and count expected events as well as
  recorded ones.

The held-back years are not untouched. The live model was designed with them in view, and
its results there are published. They were not used to choose anything below.

## What was wrong

Recorded M5+ earthquakes for each one expected by the live ETAS at 24 hours, 2000–2013:

| Where | Recorded / expected |
| --- | ---: |
| Typical depth above 20 km | 1.10 |
| Typical depth below 150 km | 0.76 |
| Cells above 100 times their usual rate | 1.36 |
| Cells near their usual rate | 1.15 |

It expects too many aftershocks from deep earthquakes, and too few in the most active
places. It also ignores earthquakes just below M5, and gives every sequence of one size
the same number of aftershocks however it unfolds.

## What we tried, 24 hours, 2000–2013

Gain over the live ETAS in nats per event, for 25,635 earthquakes. The live folded surface
gains +0.060 [0.048, 0.072] on the same cells.

| Step | Gain over live ETAS | Verdict |
| --- | ---: | --- |
| Fit on the scored cells, ten years instead of four | −0.002 [−0.006, 0.002] | No help |
| Let M4.8 and M4.9 earthquakes trigger too | +0.029 [0.018, 0.039] | **Keep** |
| Mix in broader background maps | +0.028 [0.017, 0.038] | No help |
| Let decay depend on magnitude | +0.028 [0.018, 0.038] | No help |
| Let productivity depend on typical local depth | +0.033 [0.021, 0.043] | **Keep** |
| Let productivity depend on the region's record | +0.032 [0.020, 0.042] | No help |
| Learn each sequence's productivity as it unfolds | +0.073 [0.060, 0.088] | **Keep** |
| Learn where its aftershocks fall as well | +0.076 [0.064, 0.089] | **Keep** |
| Read each earthquake's own depth | +0.078 [0.066, 0.091] | Too small to need live depths |
| **Keep only what helped** | **+0.075 [0.064, 0.088]** | **Chosen** |

Steps build on the ones above, except the last two.

A last stage corrects these counts from features of each cell, trained on earlier windows
only. Gain over the live ETAS, 2000–2013:

| Correction | 24 hours | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Live folded surface, for comparison | +0.060 | +0.034 | +0.026 |
| New physics alone | +0.075 | +0.045 | +0.025 |
| Folds, the live 11 features | +0.102 | +0.064 | +0.045 |
| Folds, 20 features | +0.099 | +0.064 | +0.020 |
| Boosted trees, the live 11 features | +0.113 | +0.076 | +0.047 |
| Boosted trees, 20 features | +0.119 | +0.084 | +0.044 |
| Average of four tree fits, 20 features | +0.122 | +0.085 | +0.046 |
| **The same, with its level corrected from the past year** | **+0.130** | **+0.096** | **+0.062** |

The level correction compares what past forecasts expected with what was recorded, over
the whole Earth. Doing the same by region lowered the score at every setting tried, by up to 0.18 nats.

## The design, fixed before opening 2014–2026

ETAS with M4.8+ triggers, productivity by typical local depth, sequence learning, an
average of four forests on 20 features, and a global level from the past 365 days with a
prior of 300 events. Fixed at 2026-12-23T12:26:30Z with code digest
`2820088608beb584490cb643c46805139e378c49172ba3a37264fa0250817da6`. Tests and the code for
the 2027 test were added later. They change no score by more than rounding.

## Results

Gain in nats per event over all cells. Ranges in brackets are 95%.

| Held-back years, 2014–2025 | 24 hours | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Events scored | 20,821 | 20,761 | 20,550 |
| Live folded surface over live ETAS | +0.070 [0.056, 0.086] | +0.032 [0.018, 0.047] | +0.034 [0.023, 0.046] |
| New physics alone over live ETAS | +0.112 [0.092, 0.134] | +0.053 [0.038, 0.069] | +0.023 [0.013, 0.037] |
| **New design over live ETAS** | **+0.157 [0.132, 0.185]** | **+0.082 [0.065, 0.100]** | **+0.047 [0.032, 0.065]** |
| **New design over live folded surface** | **+0.087 [0.071, 0.105]** | **+0.050 [0.036, 0.064]** | **+0.013 [0.001, 0.024]** |
| The same, M6 and above | +0.065 [0.042, 0.088] | +0.038 [0.020, 0.058] | +0.014 [−0.004, 0.033] |
| Recorded, and expected by the new design | 20,821, 20,448 | 20,761, 20,313 | 20,550, 19,865 |

| New design over live folded surface | 24 hours | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| 2000–2013, used to choose it | +0.070 | +0.062 | +0.036 |
| 2026 | +0.050 [0.019, 0.083] | +0.024 [−0.018, 0.073] | −0.008 [−0.033, 0.017] |
| Years ahead, of 27 | 27 | 27 | 19 |
| Years whose range lies above zero | 25 | 14 | 12 |

- **Most of the gain is physics, not machine learning.** At 24 hours, sequence learning and
  smaller triggers alone beat the live folded surface. Trees and
  the level correction add another 0.046.
- **The gain fades with time.** Learning from a sequence helps most while it is active. At
  30 days the new design did worse in 8 of 27 years, 2026 among them.
- **It is still only odds.** At 24 hours the new design gives 9% more probability to what
  happened than the live one. The size of the next earthquake stays unpredictable, and
  nothing here tests a named place and time.
- **Sheets play no part.** Nothing in this design reads the fitted geometry.

## Checks

- Deleting every earthquake after an issue changes no forecast, tested around the 2011
  Tohoku mainshock.
- Expected totals come from sampled cells. Summed over all 130,392 cells for 2012–2013 at 30
  days, the exact total differs by less than 0.2%.
- The live model scores the same here as in its own study: +0.065 and +0.064 at 24 hours.

## The 2027 test

A [written protocol](../research/protocol-next-2027.json) asks whether the new design
forecasts M5+ earthquakes in 2027 better than the live forecast. The project owner approved
it and it was frozen in December 2026. [Its lock](../research/protocol-next-2027.lock.json)
records when, with a digest of every file the result depends on.

| Claim: the 95% range lies above zero | Typical gain in one year | Past years that would pass | Expected |
| --- | ---: | ---: | --- |
| **N1, primary: new design over live forecast, 24 hours** | **0.072** | **25 of 27** | **pass** |
| N2: the same, 7 days | 0.035 | 14 of 27 | fail |
| N3: the same, 30 days | 0.023 | 12 of 27 | fail |
| N4, control: new design over ETAS, 24 hours | 0.128 | 27 of 27 | pass |
| N5: trees and level correction over the new physics alone, 24 hours | 0.053 | 25 of 27 | pass |

N1 decides the answer. "Fail" for N2 and N3 means that one year is probably too short to
show gains that small, not that we expect a loss.

**The chance of passing** is about 80% for N1, which is a judgment. All 12 held-back years
would have passed. If the true gain is half of what they showed, only 3 would have. With no
lasting gain, a year could still pass by luck about 1 time in 10.

- **The forecast is fixed.** [research/next/2027](../research/next/2027) holds its weights,
  trees and maps, fitted through December 21, 2026. It still learns from each sequence and
  corrects its level during the year, as designed, from earthquakes before each issue time.
- **The opponent is the website's own forecast**, run by the website's own code. Blocks and
  resampling come from [its own 2027 test](outlook.md#the-2027-test). Both tests score the
  same earthquakes, so their answers are not independent.
- **It runs once**, in March 2028 or later. Depth is dropped before anything is saved or
  printed, and the new design needs none.
- **The saved forecast is the one studied.** Read back from its files and run over the whole
  globe, it matches the study at all 80,052 cells and times drawn from 2025 and 2026.

Every step was rehearsed on 2026 with both forecasts fitted through 2025:

| New design over live forecast, 2026 | Gain | Verdict it would have had |
| --- | ---: | --- |
| N1, 24 hours | +0.043 [0.018, 0.071] | pass |
| N2, 7 days | +0.031 [−0.007, 0.075] | fail |
| N3, 30 days | −0.005 [−0.029, 0.019] | fail |

These differ slightly from the table above, which estimates totals from sampled cells. This
sums every cell and uses the website's own live forecast. It checks the code and is not
evidence, because 2026 had already been examined.

**If N1 passes**, the Forecast page moves to the new design. **If it fails**, we say
so and the page does not.

```sh
npm run confirm:check
python3 scripts/confirm_next_2027.py rehearse   # needs .cache/next/2026 from `next freeze`
```

`next freeze <days>` fitted and saved the forecast. Don't run it in this checkout, because it
writes over the frozen files.

## Limits

- The held-back years were already known to this project, and the live model was designed on
  them. Only earthquakes that have not happened yet can confirm the gain.
- Scores use corrected records. First reports miss small aftershocks after a large
  earthquake, and this design leans on them more than the live one.
- We tried about 35 designs and settings on 2000–2013, so gains there are flattered.
- The website cannot run it yet. It would need M4.8 and M4.9 reports, running counts for each
  sequence and the forests.

## Reproduce it

Needs the models that `outlook past` leaves in `.cache/outlook/windows`.

```sh
cargo build --release --locked --manifest-path research/next/Cargo.toml
research/next/target/release/next check 1            # where the live model errs
research/next/target/release/next dev 1              # each step on 2000-2013
research/next/target/release/next dev 1 lean surfaces chosen
research/next/target/release/next level 1
research/next/target/release/next final 1            # every window, slow
```

Replace 1 by 7 or 30 for the other time windows. Scores go to
[research/next/results](../research/next/results).

## What to try next

1. Triggers down to M4.5 or M4.0. Adding M4.8 and M4.9 gave over a third of the physics gain, and
   smaller earthquakes are recorded worldwide. This needs a larger catalog before 2015.
2. Forecasts issued more often. Much of the skill at 24 hours is lost to aftershocks of
   earthquakes that strike inside the window.
3. A separate design for 30 days, where sequence learning helps least.
