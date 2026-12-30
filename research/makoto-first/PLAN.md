# First-event probabilities and earthquake counts

29 December 2026 UTC. Exploratory fifth study. Prior results including
partial 2026 are known. Record this plan before any new model scores.
The diagnosis, conventional calibration and adaptive pooling each have
their own plans. None can replace this study's choice.

## Hypotheses and clock

The previous model added a probability adjustment directly to its
count. We will learn a count without that constraint, then estimate
how many events represent first occurrences. A spatial adjustment
should depend on whether the forecast is unusually elevated relative
to local history. A persistent local bias and a transient concentration
of events may need different responses. Use past deviations from
issued forecasts and persistence of activity at multiple magnitude
thresholds as well as measured depths. Use no geographic exclusions
or future information.

Use all the previous forecast grids, the 130,392 cells, midnight UTC
anchors each even January, disjoint complete 1, 7 and 30 day windows,
reported M5+ origins and previous two reporting conditions. There is
no replacement for missing grid files. Stop on missing inputs. Preserve
the archived upstream reporting simulations, which only change the
recent reports in the added correction. Static history ends two days
before refit. Do not use any new data. Train on completed out-of-fold
blocks starting in 2008, refit each even January. Use 2010–13 for
development, lock before the new 2014–25 replay, then run partial
2026 through December 21 separately. Never pool the three event
denominators or count scenarios as independent observations.

## Two new models with separate targets

The anchor is the geometric blend of the previous two-part Makoto
mean (60%) with the preceding study's full ridge mean (40%). This
hedge is informed by earlier work. Preserve both originals as controls.
Pool scenarios and horizons with weight 1/6 each. Use full exposure,
including all zeros.

1. Fit a single conditional log-mean surface over historical cells and
   blocks with two states per cell. Elevated means Soon per day is
   above three times the pre-block steady rate. Sum observed and
   expected counts separately in both states, preserving the full
   objective. Use spatial history, past occupancy and repeat residuals
   at several widths, and activity in independent time bins. Compare
   ridge with extra CART or Makoto terms estimated jointly after
   removing linear effects. A diagnostic refit removes the state.
2. Given a forecast mean m, predict occurrence as q times 1−exp(−m).
   Learn q between zero and one. Each of the y events in an occupied
   cell supplies one mark, exactly one first and y−1 extra. Fit the
   probability that a randomly counted event is a first as
   q × (1−exp(−m))/m with a binomial working likelihood. Use earlier
   anchor means and only issuance features. Zero cells have zero
   event weight in this conditional fit. Include them all in both
   occurrence and count evaluation. Use log mean, horizon, local
   activation, archived recent indicators and spatial context. Fit
   the same three learner families. Apply the trained conversion to
   the issued mean without changing it. Compare on identical Makoto
   means against the linear and tree conversion, the old probability
   and the earlier unclustered conversion. Never use the realized
   count in a prediction.

Use the pinned Makoto Learn search on groups of four variables,
comparing Geometry, ReLU and Deep terms fitted jointly with ordinary
CART on identical compressed exposures. Record all terms and weights.
The ridge comparison omits the nonlinear terms. Numerical settings,
development inputs and outputs will be sealed with the choice.

## Choice and tests

Only two candidate count strengths, half and full, with identical
probability conversion. Choose the better minimum gain over Soon
across six horizon and reporting combinations in development, with
ties to half. Freeze before later scores. No searches over seeds,
regions, learners or post-score adjustments. All other runs are
diagnostics. The newly matched ridge and CART use the chosen strength.

Count gain is the change in sum of y log m − m divided by recorded
events. Report probability bands, Brier loss, Bernoulli score,
top 6,520 cells, raw counts and placement. Paired 95% ranges use
2,000 region-quarter draws with seed 3 and exhaustive draws of the six
two-year windows. For calibration use worldwide quarters and report
annual sensitivity. Require improvement in both Brier and binary log
score over the previous two-part Makoto in both conditions in 2014–25
and 2026 to call a horizon's probability performance improved. Require
positive lower endpoints for both measures in main-period worldwide
quarter draws for a robust calibration claim.

For each horizon require a count gain over Soon of 0.001 nats per event
or more in the main replay, positive in 8 of 12 years, 3 of 4 longitude
sectors and after excluding the busiest region-quarter, expected count
within 5% of observed. Require positive lower endpoints by both
resampling methods against Soon, both earlier ridge and CART pairs,
previous two-part Makoto and newly matched ridge and CART, plus
positive point gains against each in 2026. Require both reporting
conditions at each horizon and all three horizons for a general claim.
Report failures even if individual measures pass. Stop after the
locked comparison and explanatory diagnostics. No operational change
or claim of future reliability.
