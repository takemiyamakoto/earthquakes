# Makoto Learn under delayed earthquake reports

29 December 2026 UTC. Exploration after two earlier studies on these
same years. Hash this plan before any new forecasts. The previous 2026
CART advantage and the broad earlier calibration errors are known.
The two separate audits of the archived forecasts have their own plans.
Their results cannot be used to select the new method.

## Forecast and input boundary

Use the [residual study](../residual/METHODS.md) full global M5+ cells,
reference levels, issue days, complete windows, rolling refit boundary,
past-only features and equal area. Use no new external data. End before
22 December 2026. Do not touch reserved data, prior releases, frozen
experiments or production. Issue both historical catalogs as revised
and the previous simulated delayed and perturbed recent reports for
the added correction. Neither simulation changes upstream historical
forecast grids, frozen background predictors or previous labels. No
claim of end-to-end real-time performance is possible. Use both scenarios
in the training objective at weight one half each. Include all empty
cells. Refit every even January using only prior, complete blocks. Use
2000–03 for initial history, evaluate 2004–13 for development. Lock all
code for model and selection, digests of source inputs and one choice
before evaluating the new forecasts on 2014–25. Report 2026 separately.
No exclusions by area or event.

## Mechanisms to test

1. A missing recent report can incorrectly route an elevated cell to a
   model with no dynamic inputs. Keep a dynamic model whenever Soon
   expects at least 0.001 per day or the scenario has recent activity
   using the original seven-day M4+ and 100 km criterion. Else use
   one spatial multiplier per cell and block. Retain the 16 original
   inputs per population. Where recent inputs are missing substitute
   a fixed inactive profile and a presence indicator. In the dynamic
   model also use local history, changes since the previous issue,
   relative rates across forecast systems, neighborhood concentration,
   differences from steady activity and a reporting-mode indicator.
   These are forecast inputs. The count label and actual current
   epicenters cannot determine eligibility or predictors.
2. A small global network proposed on averages across 16 heterogeneous
   variables can wash out narrow regimes. Instead discover functions on
   physically motivated pairs, with dense coverage of the two relevant
   coordinates. Begin with the same penalized log-rate linear offset
   fit. Form at most 256 groups per pair from earlier fitted exposure,
   with bounded continuous rate-residual targets. Supply both coordinates
   jointly to the pinned Makoto Learn. Compare shallow rectified units,
   connected Deep chains, oblique Geometry partitions and a conventional
   regression tree. Use at most three levels or hidden units. Retain
   proposals, project off linear trends, shrink and refit using the
   original exposures. Compare a mixed smooth and partition correction
   and separate families, all bounded. Record all pairs, weights, fixed
   numerical settings and proposals. No tuning of individual pairs or
   seeds. Ridge and CART have identical inputs and exposure. Compare
   also with the prior ridge, CART and Deep on their original inputs.
3. Earthquakes cluster. A rate-dependent conversion from counts to
   probability of one or more events might improve calibration over the
   constant previous-block factor. Use a negative binomial zero mass,
   allowing a different dispersion in each reporting scenario. Fit it
   only from previous out-of-fold forecasts. Keep the original conversion
   as a direct control on the same model's counts. Score all cells and
   report the complete probability bands. The separate calibration
   experiment examines the previous generation of forecasts.

## Selection and falsification

Only four candidates are eligible, in tie order mixed, Deep, rectified
and Geometry. Select the largest **minimum** of the two pooled 24-hour
development gains over Soon. Keep this same choice for every horizon
and both scenarios. No substitution, no re-tuning after the lock.
The primary statistic is total change in Σ(y log μ − μ) divided by
recorded events at that horizon. Use 2,000 paired region-quarter draws
with replacement and seed 3. Report paired year and fitting-window
sensitivities, sector and annual variation, busiest-quarter omission,
total counts, first and repeat event terms, Brier, occurrence log score,
band error per occupied cell and high-probability frequencies. Audit the
earlier reference scores and new forecasts with separate arithmetic.

To call a daily improvement reliable in the rolling comparison require,
in **both** reporting scenarios, ≥0.005 nats per event over Soon,
positive paired lower 95% endpoints versus Soon and the new matched
ridge and CART, positive point gains against the archived ridge and
CART, a positive gain over Soon in at least 8 years and 3 longitude
sectors and after omitting the busiest region-quarter, weekly ≥0,
monthly ≥−0.005 and daily expected counts within 5% of recorded.
Check whether the daily gain over each matched learner remains positive
when resampling whole fitting windows. To claim replication require
positive daily point differences against all three references in the
separate 2026 replay as well. Report failures. A delayed probability
improvement requires lower Brier, lower absolute band error and higher
Bernoulli log score than the same counts at the original conversion.
Also compare with Soon, and report whether the sign carries to 2026.
These checks cannot establish prospective reliability. Use fresh
unreserved data for any future confirmation.
