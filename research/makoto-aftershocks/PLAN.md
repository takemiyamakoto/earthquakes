# What makes one large earthquake more productive than another?

30 December 2026 JST. Tenth Makoto study, written before any aftershock was
counted. The eighth found that nearly all of the gain from fresher forecasts is
aftershocks, and that its physics "uses one productivity law worldwide". This
study asks what sets productivity, one large earthquake at a time.

Every year here has been used in other studies, but this target has not been
looked at before. Results are exploratory. No 2027 earthquake is used, and
no frozen file, forecast or website file changes. Nothing is downloaded.

## Target

* **Parents.** M6.0+ from 1990 to 2026 in the project's USGS tables. Leave out a parent if
  a larger or equal earthquake struck within its own zone in the 365 days before.
  Nothing that happens later decides who is a parent.
* **Zone.** 30 km plus rupture length 10^(0.59M - 2.44) km horizontally, and
  max(60, length) km in depth.
* **Count.** M4.8+ in the zone from t0 to 7 days. t0 is 1 hour up to M7, 12 hours at
  M7.5 and 24 hours from M8, straight lines between, because catalogs miss
  events just after large shocks. If an earthquake at least as large as the
  parent strikes the zone, counting stops there and includes it.
* **Expectation.** background + A 10^(a(M - 6)) exp(g). A is the Omori integral over
  the counted time (p 1.1, c 0.01 days). Background is the share of 30-day spans
  since 1973 with an M4.8+ in the zone, up to a year before the parent. The
  count is negative binomial with one fitted dispersion.

## What the model may read

First report, for every parent: size; own and typical local **depth**; **slab**
(depth relative to the Slab2 top, on or off a slab, dip); **crust** thickness;
**activity** (background, count in the past 30 days, time since the last);
**record** (how productive earlier parents within 300 km were, completed windows
only); **mix** (local share of M5.3+ among M4.8+); **renewal** (time since an equal shock
in the zone).

Mechanism, for parents with a Global CMT solution (1990-2020): **style** (plunges of the
axes); **interface** (angle between fault plane and slab); **shape** (non-double-couple
share); **slowness** (centroid delay for its moment); **richness** (mb minus Mw).
A solution takes minutes to hours to appear, so this tier is not a first-report forecast.

## Models, all on the same rows, inputs and splits

1. Universal: size only.
2. Known: size, depth and record, linear.
3. Ridge: every input, linear.
4. Boosted trees of depth two.
5. **Makoto**: every input, linear, plus folds max(0, a.x - t) proposed by
   makoto-learn's rectified search on the ridge model's remaining errors. The negative
   binomial likelihood picks and weighs them.

Penalties, rounds, and number of folds (0 to 8) are chosen on forward blocks inside
1998-2013. Then the choice is locked. Later blocks (2014-15 to 2024-26) are each
forecast by a refit on earlier parents.

## Score and decisions

Log likelihood gain in nats per parent, paired, with 95% ranges from 2,000 resamples
of 20-degree regions by year.

* **Productivity is predictable** if Makoto beats Universal, lower bound above 0.
* **It adds to what is known** if Makoto beats Known, lower bound above 0.
* **Makoto is needed** if it beats Ridge and Trees, each lower bound above 0.
* **A finding about earthquakes** needs a group of inputs whose removal, with a refit,
  costs score in development and in later years, with a Holm-corrected p below
  0.05 over the 12 groups in later years, the same sign when whole regions
  are left out of the fit, and the same sign for M5.0+ counts.

## Checks

Planted effects of known size must be found and shuffled inputs must gain nothing.
Deleting later earthquakes must change no input. Report results without
the largest sequence, and every variant tried, including losses.
