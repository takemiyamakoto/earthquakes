# What can be said with confidence after a large earthquake?

31 December 2026 JST. Twelfth study, written before any of its forecasts was made or
scored. The project owner asked for reliable predictions. Here that has a meaning that can
be checked: **when the forecast says it is at least 90% sure, it should be right at least 90%
of the time, and it should speak often enough to be useful.**

The [tenth study](../makoto-aftershocks/README.md) forecast aftershock counts once, from
the first report. This one follows the sequence and updates. All years here have been used
before, so results are exploratory. No 2027 earthquake is requested or read. The website, the
frozen forecasts and protocols, and earlier studies stay untouched.

## Forecasts and target

* **Main shocks.** Those of the tenth study: M6.0+ since 1990 with no equal or larger shock
  in whose zone they fall in the year before. The zone is 30 km plus the rupture length
  10^(0.59M - 2.44) km, and max(60, length) km in depth.
* **Issue times.** 1 hour, 6 hours, 1 day and 3 days after the main shock. A sequence is
  dropped from later issues once an equal or larger shock is known to have struck its zone.
* **Target.** The number of M5.0+ in the zone in the seven days after issue. From the same
  forecast come the chance of at least one M5+ and of at least one M6+.
* **What an issue may read.** M5.0+ reports at least one hour old, and the tables up to the
  day before the main shock. In 2026 USGS had listed 92% of M5+ within an hour, but the
  median M4.0-4.5 took 13 days (ninth study, `arrivals.csv`). So smaller ones are not used.

## Models

Counts are negative binomial, with a variance that may shrink as more is seen.

1. **Size.** Background plus a fitted Omori law with a yield that depends on magnitude.
2. **Place.** The same, with the yield also linear in the place inputs.
3. **Watch.** Size, then updated by the aftershocks seen so far as a gamma prior updates a
   Poisson rate. This is close to common practice in aftershock forecasting.
4. **Both.** Place and watch together.
5. **Ridge, CART and Makoto Learn.** Each multiplies *both* by a correction that reads 16
   inputs. Makoto's hinges and folds and CART's splits come from the same searches of four
   inputs at a time, by the pinned public crate, on what ridge leaves. Lines keep ridge's
   penalty.

Place inputs are own depth, typical depth, slab, crust thickness, local share of M5.3+, and the
record of earlier sequences within 300 km and from 300 to 2,500 km. The others describe the
sequence: size, time since the main shock, aftershocks expected and seen so far, seen lately,
the largest so far and what it should bring, the usual rate and the past 30 days.

**Speaking.** The chance of at least one M5+ is recalibrated by a straight line in log odds,
fitted to the same model's earlier out-of-sample forecasts. The forecast says "yes" at 90% or
more, "no" at 10% or less, and otherwise gives the odds only.

## Splits and choices

Two-year blocks. Every fit uses only main shocks whose last window closed before the block.
Choose penalties on 1998-2013 by log score: ridge 3, 10, 30, 100 or 300, then folds and
splits 30, 100, 300, 1,000 or 3,000. Makoto is the candidate whatever its rank. Lock, then
score 2014-26 once.

## Questions and rules

Ranges come from 4,000 resamples of 20-degree regions by year.

1. **Is it reliable?** Statements at 90% come true at least 90% of the time, with a lower 95%
   bound of at least 85%; "yes" and "no" each at least 85%; and 75 to 85% of counts fall in the
   80% interval, by randomized ranks.
2. **Is it useful?** It speaks in at least 1.25 times as many cases as the size law held to
   the same rule, with a lower bound above 1, and gains at least 0.01 nats per forecast over
   *watch*, with a lower bound above zero.
3. **Is Makoto needed?** At least 0.005 nats per forecast over ridge and over CART, with lower
   bounds above zero.

Without a pass mark:

4. **How long does place matter?** The gain of *place* over *size*, and of *both* over *watch*,
   at each issue time.
5. **M6+.** Calibration of the chance of at least one M6+.
6. **Real arrivals.** Issue 2026 again with the true index times of the ninth study.

Checks: deleting everything after an issue changes no input. Noise gains nothing and a planted
effect is found. Provisional magnitudes and places (0.2 units, 10 km) are tried in place of
revised ones.

If question 1 passes, a 2027 test is drafted for the owner's approval. It is not frozen
without it.
