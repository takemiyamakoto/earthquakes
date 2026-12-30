# Does a regional aftershock yield improve the hourly forecast?

30 December 2026 JST. Eleventh study, written before any new score. It joins
two earlier ones. The [eighth](../makoto-refresh/README.md) updates the forecast
every hour, but gives every report the same aftershock yield for its size. The
[tenth](../makoto-aftershocks/README.md) found that yields differ between places
and that a place tends to keep its own. Here each report gets its own yield.

Every year used here has been examined before, so all results are exploratory. No
2027 observation is read. The website, frozen forecasts, protocols and earlier
studies stay untouched. The eighth study's cache is read and never written.

## Target and information

Unchanged from the eighth study: every M5+ earthquake in 2004-26 through 21
December 2026, 130,392 cells, 24 hourly bins a day, the Poisson log score over all
cells and hours, per event. **Prompt** is the main scenario (M5+ reports, usable one
hour after origin, shifted by 10 km and 0.2 in magnitude). **Ideal** is the upper
bound (all M4+ at once).

## The change

The yield of report j becomes `P(M_j) * exp(g(x_j))`. Spread, decay and the midnight
part keep the eighth study's parameters, fitted to earlier blocks. The level of the
midnight part is refitted with g. g is limited to a factor of e^2 either way.

x_j has eight inputs, all known when the report arrives. The last six read only
earthquakes before the report's UTC day.

| Input | Group |
| --- | --- |
| size | size |
| own depth, typical if a default was reported | depth |
| typical depth within 100 km | depth |
| on a Slab2 slab | slab |
| CRUST1.0 crust thickness | crust |
| local share of M5.3+ within 200 km | mix |
| record of M6+ sequences within 300 km | record |
| the same from 300 to 2,500 km | record |

The record is that of the tenth study: M4.8+ counted in the week after earlier M6+
main shocks since 1990 over the count expected for their size, with one added to
both. A sequence enters once its week is over. The tenth study's activity inputs are
left out, because their effect came from older sequences that were still running.

## Forecasts

1. **One law.** The eighth study's updated physics.
2. **Depth.** Size and the two depths, linear. A control for what is well known.
3. **Ridge**, linear in all eight.
4. **CART.** Ridge plus splits, four inputs at a time.
5. **Makoto Learn.** Ridge plus hinges and folds that the pinned public crate
   proposes in the same six searches of four inputs.

All are fitted by the same event likelihood on earlier two-year blocks from 2000 on.
Inputs are standardized with the expected count as weight.

**Stacks.** The eighth study's best forecast corrects cells and hours with twelve
inputs. Those corrections are refitted, by its own code and settings, on top of the
new yields. The ridge stack is ridge on ridge, and so on.

## Choices and lock

Use 2008-13 to choose a ridge penalty of 10, 30, 100 or 300 for each learner in each
scenario. Nothing else is tuned. Makoto is the candidate whatever its rank. Record
digests, then score 2014-25 once and partial 2026 after it.

## Questions and rules

Each needs, in both scenarios, a gain of at least 0.005 nats per event in 2014-25,
lower 95% bounds above zero from 2,000 region-quarter resamples and from all 46,656
resamples of six two-year blocks, and a gain in 2026. These are the eighth
study's rules.

1. **Do regional yields help?** Makoto yields over one law.
2. **Is the whole forecast better?** Makoto stack over the eighth study's Makoto
   forecast.
3. **Is Makoto needed?** Makoto yields over ridge and over CART yields.

Then, without a pass mark:

4. **What carries it?** Refit without each of the five groups other than size.
   One-sided p from the region-quarter resamples in the prompt scenario, with Holm's
   correction over five.
5. **Is the record an artefact?** Rebuild it from sequences more than a year old and
   refit. If the gain needs younger ones, it is running activity again.

Checks: a yield of one must reproduce the eighth study's rates and rows exactly.
Deleting everything after a moment must change no earlier input. Inputs dealt to the
wrong reports must gain nothing. A planted yield must be found.
