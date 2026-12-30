# Can we forecast occurrence within 150 km of a place?

29 December 2026 UTC. This is a new exploratory target on known historical
data. Hash this plan and cities.json before computing any scores. Fit on
8,192 fixed Fibonacci directions (north to south at equally spaced sine
latitude midpoints, longitude index times the golden angle from zero).
Report separately on the 24 named locations in cities.json. They were
chosen for geographic variety and include known active areas. Never use
named query rows for training. Circles overlap, including the global
training locations, and the two panels share earthquakes.

The outcome is at least one reported M5+ origin with catalog epicenter
within 150 km on a sphere of radius 6371 km. Count exact epicenters.
Include every zero. Include forecast cells by center distance using the
same radius. This approximation can change boundary membership. Use all
complete 1, 7 and 30 day issues, restarting every even January, both
archived reporting conditions. No new inputs or future observations.
Use 2010–11 to initialize learning, 2012–13 to check the method, seal
before replaying 2014–25, then evaluate partial 2026 through December
21 separately. Refit only on completed earlier blocks. Existing protocols,
models, raw grids and earlier scores stay unchanged.

## Forecasts

1. Pool the underlying Soon means and convert with a Poisson model,
   or the previous archived constant factor for each horizon.
2. Multiply independent no-event probabilities of the previous
   two-part Makoto model. Also test the selected state Makoto forecast
   with Poisson conversion and the product of its mark probabilities.
3. Learn a multiplicative adjustment of the latter negative log survival
   on the new binary outcome using a complementary log-log link.
   Use log exposure, horizon, relative local rate, spatial concentration,
   clustering already implied by the cell probabilities, depth profile,
   and recent reporting. Group empty outcomes exactly at fixed predictor
   codes, retaining individual occupied rows. Pool both reporting modes
   and all horizons at weight 1/6 each. Fit a penalized linear model,
   then compare identical search inputs to the earlier CART and pinned
   Makoto Learn engines. Retain linear, CART and nonlinear Makoto results.
   No candidate selection by later performance. Makoto is the primary
   method. There is no search over radii, panels, dates or thresholds.

## Scoring

Report binary log score per occupied query and Brier loss per million
queries, expected and actual occupancy and calibration bands. Show
paired differences for Makoto versus all controls with 95% descriptive
ranges from 2,000 resamples of whole worldwide 91.3125-day issue groups
(seed 3). Hold overlapping locations and forecasts together. Include
all issues of each condition. Require positive differences on both
scores and positive lower limits in 2014–25 and positive point gains
in the partial year in both reporting modes versus every alternative
to call a horizon robust. Report the named panel separately. It is
descriptive, not a representative sample of cities. Supply offline
point forecasts and counts for every complete issue of partial 2026
and the full panel. None of these comparisons estimates hazard,
supports warnings or changes the live forecast.
