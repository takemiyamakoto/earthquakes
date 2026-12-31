# Does it help to know which reports are still on their way?

**Yes, a little overall and clearly after large earthquakes.** Small earthquakes often reach the
USGS catalog days or weeks late, and the project's best daily forecast takes a missing report for a
missing earthquake. Allowing for reports still due gains +0.015 nats per M5+ event over that forecast in
2014-2025 and +0.024 in 2026, when both read only what had been listed. Where an M6.5+ had struck within
300 km in the past 30 days, the forecast had expected 71% of the M5+ that followed. It now expects 101%.

It wins back about a fifth of what late reports cost. It does not beat the published scores, which assume that
every report arrives at once. It does not help with M6+.

[Plan](PLAN.md) · Amendments [1](AMENDMENT.md) and [2](AMENDMENT-2.md) · [Lock](lock.json) · [Notes](notes.md) ·
[Delays](results/delays.json) · [Scores](results/final-1.json) · [Scored again](results/recheck.json)

> **These are odds, not warnings.** 2014-2026 have been used many times, so the results are exploratory.
> No frozen forecast, protocol or website forecast has changed.

## What was done

[Soon](../../docs/soon.md) forecasts M5+ earthquakes a day ahead from records down to M4.0. It judges each
sequence by the aftershocks on record against the number that should be there. The version tested here,
*aware*, multiplies that number by the share that should be listed by now, given size, region, age and
whether a large earthquake had just struck nearby. Nothing else is refitted.

The version was chosen on 2000-2013. The plan, code and tables were then locked, and 2014-2026 was scored
once. Listing times are real for all M4.8+ of 2026 and for samples since 2016. The others are drawn from real ones.

## Results

Gains are nats per M5+ event at 24 hours, with 95% ranges from resampling regions by quarter.
There were 20,821 M5+ in 2014-2025 and 1,971 in 2026.

| *Aware* against | 2014-2025 | 2026 | Rule | |
| --- | ---: | ---: | --- | --- |
| **Soon, on the same records** | **+0.0151** [0.0088, 0.0217] | +0.0244 [0.0003, 0.0496] | +0.005, range above zero, ahead in 2026 | Passed |
| Earlier design, which reads M4.8+ only | +0.0693 [0.0569, 0.0832] | +0.0505 [0.0236, 0.0775] | range above zero, ahead in 2026 | Passed |
| *Aware* with a wrong table of shares | +0.0076 [0.0001, 0.0183] | -0.0017 [-0.0099, 0.0053] | range above zero | Passed by a hair. **Not shown** |
| Soon if every report came at once | -0.0573 [-0.0752, -0.0421] | -0.0112 [-0.0433, 0.0206] | none | An upper limit |

* **The gain over Soon is steady.** *Aware* was ahead in 10 of 13 years. Without the region and quarter
  that matter most, the gain is still +0.014.
* **Knowing *which* reports are late is not shown to help.** The wrong table has its size classes in reverse, and
  gives half the gain. The locked run puts the lower end of the range at +0.0001. With six other random seeds it
  lies between 0.0000 and -0.0002, and on the cells that were scored first the range includes zero (+0.0041 [-0.0006, 0.0100]).
  What is shown is that it helps to expect fewer listed aftershocks while reports are due.
* **M6+ does not gain**: -0.0097 [-0.0213, 0.0011] over 1,633 events in 2014-2025.
* **Won back**: 21% of what late reports cost in 2014-2025. In 2026 it was 68%, but one year says little.
* **Totals** are 2% low in 2014-2025 and 3% low in 2026. Soon was 4% and 2% low.

Versions that were also retrained on late records gained +0.0155 [0.0087, 0.0226] and +0.0181 [0.0110, 0.0258]. For M6+ both
did worse than Soon. They had been ruled out as the choice before the scoring.

## Where the gain lies

This was worked out after the scores were seen, so it describes and proves nothing.

| 2014-2025 | M5+ | Expected, Soon | Expected, *aware* | Gain |
| --- | ---: | ---: | ---: | ---: |
| Within 300 km and 30 days after an M6.5+ | 2,754 | 71% | 101% | +0.075 [0.039, 0.107] |
| Elsewhere | 18,067 | 99% | 97% | +0.006 [0.002, 0.010] |

In 2026 the first row reads 76%, 99% and +0.143 [-0.007, 0.236], from 268 events. After large earthquakes most reports are late:
of the M4.0-4.4 in the first hour after an M6+ nearby, 5% are listed within a day.

There Soon on late records shows no lead over the earlier design (-0.015 [-0.073, 0.053]). *Aware* does, by +0.060 [0.002, 0.121].

## Checks

* Deleting every report listed after an issue changes nothing in its forecast, to the last digit, at ten issues
  before 2014. With no delays, the code equals Soon. Given only what was listed, Soon's own frozen code gives the same
  numbers at eleven issues.
* **Three checks of the plan failed on 2000-2013**: a second draw of the delays picks another version, the wrong
  table helped, and 2012-2013 was 10.4% too high. The [second amendment](AMENDMENT-2.md) dealt with them before the
  later years were scored, by adding the control and its rule.
* [recheck.py](recheck.py) computes the level, gains and ranges again without the Rust code. Every gain agrees to
  0.0001.

## Limits

* **Most delays are drawn.** USGS keeps true listing times only since January 2021, and nothing usable from before
  about 2015. Earlier years show what these designs would do under today's delays.
* **The shares used up to 2025 come from the same real delays as the draws**, so those gains may be too high. The shares
  used in 2026 leave out that year, and its delays are real for every M4.8+, but for only 10 to 14% of smaller ones.
* **Places and sizes are the revised ones**, only at the real times.
* **The arrival study found Soon only +0.009 ahead of the earlier design in 2026.** Here it is
  +0.026. That study gave the earlier design complete records, scored every cell and drew other delays. It is
  in `research/makoto-arrivals`, which is not on the master branch. The link to it in PLAN.md leads nowhere
  until it is, and `delays.py` and `sample.py`, which made the delays, need it. The 2027 test does not.
* **Updating within the day is worth far more**: +0.37 in that study, against +0.015 to +0.024 here.

## What follows

* The First Week option on the website reads M4.0+ as USGS lists them, so it has the fault described here. This
  correction needs only a table of shares and could be added as an option of its own.
* A fair test needs 2027, with the version frozen before anyone looks at that year. It is [below](#the-2027-test).

## The 2027 test

A [written protocol](../protocol-late-2027.json) asks whether *aware* forecasts M5+ earthquakes of 2027 a day ahead
better than Soon, when both read only what USGS had listed. The project owner approved it. It was frozen on 31 December
2026 at 05:19 UTC and pushed as commit 7284015 at 05:33, 18 hours before 2027 began.
[Its lock](../protocol-late-2027.lock.json) holds a digest of every file the result depends on. It is scored once, in
March 2028 or later.

| Claim: the 95% range lies above zero | Rehearsal on 2026 | Past years that would pass alone |
| --- | ---: | ---: |
| **T1, primary: *aware* over Soon** | **+0.024** [-0.002, 0.054] | **10 of 27** |
| T2: *aware* over the earlier design | +0.052 [0.024, 0.079] | 27 of 27 |
| T3: *aware* over the live forecast | +0.097 [0.059, 0.135] | not scored |

**The chance of passing is about 40% for T1**, which is a judgment. The gain is small, most of it comes after large
earthquakes, and one year holds few of those. On 2026 alone T1 would have missed by a little. A miss would mean that
one year did not show the gain, and not that there is none, unless the whole range lies below zero.

* **Nothing is refitted.** [issue.rs](src/bin/issue.rs) reads the forecasts frozen for the earlier 2027 tests, the
  [shares](2027/shares.json) and the forecasts of 2026 that the level starts from ([ledger](2027/ledger.json)).
* **Real listing times.** The run asks USGS for the versions of every M4.0+ report, about 21,000, one at a time.
  Depth is dropped in memory.
* **It reads nothing ahead.** Without delays it equals Soon in every cell, and the earlier design to 0.00013% on average,
  with a few cells up to 9% apart. [How this was checked, and why](2027/notes.md).

## Run it

    python3 -I lock.py check        # nothing has changed since the scoring
    python3 -I recheck.py           # score the kept counts again
    cargo test --release --locked   # 97 tests

    python3 ../../scripts/confirm_late_2027.py check      # the 2027 test is as frozen
    python3 ../../scripts/confirm_late_2027.py rehearse   # 2026 again, from tables in .cache

[notes.md](notes.md) has the mathematics, every run on 2000-2013 and the command that was locked. The run needs what
`research/soon` and `research/next` left in `.cache`, and took 3 hours and 13 minutes on a busy machine.
