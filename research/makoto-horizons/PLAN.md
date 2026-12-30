# Recurrence, first events and repeats

29 December 2026 UTC. An exploratory comparison after the earlier
forecast releases. Their results, including the weak weekly dynamic
correction and monthly placement, are already known. Hash this plan
before evaluating any new forecast. The attribution, reference census
and cross-horizon study have separate plans. None can replace the
choice here.

## Data and clock

Use the previous archive of Soon, ridge and matched CART. Keep its
130,392 equal-area cells, midnight UTC issues and M5+ counts on complete
1, 7 or 30 day windows, restarting each even January. Include empty
cells. Use 2004–07 to initialize spatial learning. Compare on 2008–13
for development and seal before new predictions on 2014–25. Only
after those fits and scores, replay partial 2026 through December 21.
All time splits are exploratory. Use no later or external data. Use
both archived reporting scenarios. The delayed perturbation covers
only the earlier added correction. Static histories stop at least
two days before the refit. Never update them from a target period.

## Hypotheses

A well calibrated daily rate can hide two quite different problems.
Where will previously empty cells record their first event, and how
many additional events will a cluster produce? Earlier corrections
fitted a single noisy count. Separate these questions. Use the earlier
out-of-fold calibrated ridge probabilities at one and seven days and
the preceding-window factor at 30 days on a common anchor. After
inspecting earlier results we retain the daily ridge, attenuate its
dynamic log adjustment to one quarter at 7 days and both parts to one
quarter at 30 days. Report the unaltered ridge and anchor as controls.

Learn a transferable spatial response from the historical catalog.
Represent spatial concentration at two kernel widths, shifts in
magnitude composition and activity over time, frequency of independent
active periods, depth mix, uncertainty in reported depths and the
older catalog. Use no cell ID, coordinates or boundary fitted to
future data as predictors. Pool completed out-of-fold forecast
exposures across the three horizons and two scenarios with equal
one-sixth weights. This avoids treating six forecasts as six independent
catalogs. Use all cell exposures and labels in fitting.

Estimate a linear penalized offset for each target. Learn alternatives
to this linear model with Makoto Learn on four-dimensional subspaces,
using grouped residuals for structure discovery and original
exposures for coefficient fitting. Jointly estimate contributions
of oblique partitions, ReLU and Deep chains after projection off the
full linear fit. Use an ordinary axis-aligned CART control with the
same subspaces, grouping, projection and exposure. Keep all processing
and smoothing identical across the three learning methods. Include
a one-head count model with the same inputs, capacity and fitting
procedure. No post-score tuning. Retain all fits and losses.

For the separate heads use past exposure p for occupancy and μ−p for
the expected number of repeats. Adjust the former by p(1−p)(r−1),
with r a bounded learned factor below two. Adjust the latter by a
bounded multiplicative correction. Sum for a coherent expected count.
For the direct count model multiply μ by its single factor and use
the same bounded probability adjustment. Protect positivity and ensure
predicted probability does not exceed mean. All learned multipliers
are static for a two-year block, but their impact changes by issue.

## Selection, validation and decision

Choose one of the two Makoto models by maximizing the smaller pooled
gain over Soon across 7 and 30 days and both reporting scenarios on
development. In ties prefer two heads. Use the same choice at all
horizons, with corresponding new ridge and CART controls. Do not select
between methodologies after seeing later scores. Freeze the feature,
learning and scoring code, numerical settings and development results.
Refits may use earlier completed blocks. Compare all historical reference
scores on like targets.

Primary measure is the gain in sum of y log μ − μ divided by observed
events. Report counts, first and repeat terms, coverage of the top 5%
of cells, log score for occupancy, Brier loss and probability bands.
Use paired 95% ranges from 2,000 region-quarter resamples with seed 3
and all 6^6 ordered resamples of the six fitting windows. Report annual
and sector variation, removal of the busiest region-quarter, and 2026
point comparisons separately. A reliable result for a given horizon
requires a gain at least 0.001 nats per event over Soon, positive
lower endpoints by both methods against Soon, archived ridge and CART,
and the new matched ridge and CART, positive gain in 8 of 12 years,
3 of 4 longitude sectors and after the omission, expected totals within
5%, and positive point gains against all five in 2026. Require both
report conditions. Require both longer horizons to claim a reliable
long-horizon improvement, and all three for a general win. Gains over
an inherited anchor are distinct from the incremental contribution of
Makoto. All ranges are descriptive and no historical result establishes
a prospective advantage. Keep the operational forecast unchanged.
