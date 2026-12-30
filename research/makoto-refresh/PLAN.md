# What is a fresher forecast worth?

30 December 2026 JST. Eighth study, written before any new score.
It follows the [seventh](../makoto-placement/README.md). Every year used
here has been examined before, so all results are exploratory. No 2027
observation is read. Frozen forecasts, protocols and earlier studies
stay untouched.

## Why this question

The seven earlier studies corrected a forecast issued once a day at
00 UTC. Their best daily gain over Soon was about 0.01 nats per event.
Two results in [docs/soon.md](../../docs/soon.md) point elsewhere. M4+
reports less than a day old carry about half of their 24-hour gain, and
a planted leak of one day was worth a full nat. Nobody measured what
updating within the day is worth, or whether Makoto Learn adds anything
once a forecast is kept fresh.

## Target

Every M5+ report in 2004–26 through 21 December 2026, in 130,392 equal-area
cells and 24 hourly bins per UTC day. The score is the Poisson count
log score over all cells and hours, including empty ones, per event. A
forecast for an hour may use only what was available when that hour began.
Days, cells and events are those of the earlier daily studies, so a daily
gain there and an hourly gain here are in the same units.

## Information

* **Prompt**, primary. A report can be used one hour after origin if its
  provisional magnitude is at least 5. Smaller ones are never used within
  the day. Provisional values follow the [earlier rule](../residual/TRIGGERS.md):
  latitude shifted by 10 km and magnitude by ±0.2, with signs from the
  parity of the origin time.
* **Ideal**, an upper bound. Every M4+ report is usable from its origin,
  with today's revised values.

Both start from the archived midnight Soon grid, which reads revised
reports. Real arrival times are unavailable.

## Forecasts

1. **Midnight.** Soon's daily count, spread over 24 hours. A fitted share
   follows the Omori decay of the past week's reports, so that this
   control has a fair hourly shape. It never updates.
2. **Updated physics.** The midnight forecast times a fitted level, plus
   direct aftershocks of each report available since midnight. Productivity,
   magnitude exponent, Omori c and p and two distance scales are fitted by
   maximum likelihood to earlier two-year blocks only.
3. **Ridge, CART and Makoto Learn.** Each multiplies the updated physics in
   the cells and hours where reports since midnight supply at least a fifth
   of the rate. Same twelve inputs, same rows, same penalties, same
   searches of four inputs at a time. The change is capped at a factor of
   e in either direction. Makoto proposes hinges and folds with the
   pinned public crate. The count likelihood fits every coefficient.
4. **Soon reissued** at 00, 06, 12 and 18 UTC by its own saved code, for
   2026 only. This is the strongest available opponent for step 2. It
   exists only for 2026 because its other rolling fits were never saved in
   an issuable form.

Physics is fitted from 2000 on and first scored in 2004. Corrections train
on rows made with out-of-fold physics from 2004 on.

## Choices and lock

Use 2008–13 to choose a strength of 0.5 or 1 for each learner separately.
Nothing else is tuned. Makoto is the candidate whatever its rank. Record
digests of the code, inputs and choices, then score 2014–25 once. Score
partial 2026 after that. No later change of design.

## Decision

* **Updating is worth it** if updated physics gains at least 0.05 nats per
  event over midnight in 2014–25 in both scenarios, with positive lower
  95% bounds from 2,000 region-quarter resamples and from all 46,656
  resamples of six two-year blocks, and gains in 2026 too.
* **Makoto adds to it** if it gains at least 0.005 over updated physics,
  ridge and CART, under the same tests.

Report either way: updates every 1, 3, 6 and 12 hours, results by year,
events with and without an earlier report nearby that day, gain without
the busiest region-quarter, expected and recorded counts, reliability
by rate, and the share of events in the top 0.1%, 1% and 5% of cells in
their hour. Updating cannot help the first event of a sequence, and the
report must say how many events that is.

Stop after this study and its checks, whatever the outcome.
