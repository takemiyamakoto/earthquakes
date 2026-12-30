# Can smaller reports sharpen the next forecast?

29 December 2026 UTC. Sixth exploratory study. Fix before estimating
any new scores. The historical catalogs and older forecasts have been
examined. No new test year is available. Separate plans for sequence
memory, direct probability fitting and nearby events cannot change
this choice. No changes to production or to earlier experiments.

## Input and clock

Use worldwide reported M5+ counts and occupancy, 130,392 equal-area
cells, all zeros, disjoint midnight UTC 1, 7 and 30 day issues reset
each even January. Use the prior five studies' fixed ComCat catalogs
and forecasts, all complete intervals ending by December 22, 2026
00 UTC. Never access any 2027 observations. Count score is the sum of
y log m − m divided by recorded events for comparisons. Primary is
24 hours, require the same evidence at seven and thirty days for
a general claim. Training blocks start in 2008 and end before each
two-year refit, with 2010–13 development. Lock before any new
2014–25 scores, then report partial 2026 separately. No exclusions.

New input is USGS ComCat 3.00–3.99 since 1990. Keep each distinct
ID, de-duplicate against all earlier M4+ catalog IDs without using any
later record as an input. Use no event outside its issue-time prefix.
For the occurrence-time replay include strictly earlier origins. For
stress testing with earlier delayed controls, add six hours to all
smaller report arrivals and 24 hours to those below 3.5. These delays
are assumptions. Upstream Soon grids stay fixed. Revised catalogs
lack original arrivals. Use no new depths. Stop on incomplete file
coverage. If a query exceeds service limits bisect it. Report changes
in local coverage and amount of data available. No report means no
new correction. Do not interpret missing activity as proof of quiet.

## Primary model

The earlier models discard reports below M4. A low-magnitude swarm
can signal substantially higher short-term counts than Soon, even
when its absolute expected number is small. Use the previous two-part
Makoto count and probability as base at every horizon. Compare with
Soon and the other archived models including the fifth study. Also
apply the exact same learned multiplier directly to Soon as a
lightweight standalone alternative. This direct transfer has no role
in selection and is scored separately.

Use a short-range kernel around eligible M3 reports, integrated
forward over the forecast duration with inverse time decay. Truncate
at 100 km and seven days. Let the correction depend on the kernel
relative to Soon, reported size, age, separation, count, horizon,
earlier local M3 reporting density and Soon rate. Fit count offsets
jointly on six equally weighted horizon/scenario combinations. Use
all exposure, with a multiplier of one outside this support. Use fixed
quantization and aggregate equal feature rows. Compare a regularized
linear correction with matched CART and Makoto Learn, using the same
earlier inputs and exposures. Search rectified, chained and folded
functions with pinned Makoto Learn. Estimate their coefficients on
the full training distribution. Use a conservative cap on movement
in both directions. Also fit a nuisance model omitting recent M3
characteristics inside support, and a timing placebo shifting the M3
reports 28 days into the past at inference. Keep all results.

Choice between two strengths, half and full, by higher mean gain
against two-part Makoto across six development conditions, ties to
half. No other choice, randomized searches, late ensembling or tuning
on replays. Use the same strength for matched controls. Hold the
earlier clustering correction fixed at issue, applying the multiplier
to minus log probability of no event, capped at the adjusted mean.
Assess occupancy with full Brier and binary log scores, reliability
bands and missed events at 6,520 cells. Compare revised and delayed
results separately. Numerical settings and code will be locked with
development outputs.

## Acceptance

Require at least +0.005 nats per event over previous two-part Makoto
for a material gain. Require positive paired 95% lower endpoints
against Soon, earlier ridge and CART, previous two-part Makoto,
ridge and CART, fifth-study activity Makoto and fresh matched ridge
and CART, using 2,000 region-quarter draws with seed 3 and exhaustive
resampling of six two-year blocks. Also compare with the separate
regional model on points and years. Require positive point differences
in the extension, improvement over the starting model in 8 of 12 years,
three of four longitude sectors and after dropping the busiest
region-quarter, aggregate expected count within 5% of observed and
no increase in misses. For probability improvement require better
Brier and binary scores versus the base in both periods, positive
lower endpoints resampling worldwide quarters in the main period
(2,000 draws, seed 3). Require both report conditions. No promotion
on failure. Stop after these experiments, audits and descriptive
analysis. Unknown reporting conditions, low support and concentration
in a few regions or issues constrain all interpretations.

## Usability

Build a separate offline location viewer with historical odds and
outcomes, coverage context and uncertainty. Make the correction
runnable on a new base grid and timestamped past reports, test
unavailable and stale inputs and verify numerical parity. Separate
any unscored illustration from evaluated forecasts. No operational
claim, hazard assessment or individual event timing follows.
