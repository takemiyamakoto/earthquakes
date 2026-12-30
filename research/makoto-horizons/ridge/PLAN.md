# What the earlier linear correction learned

29 December 2026 UTC. This is a descriptive analysis of the locked
[third study](../../reliability-next/README.md). Aggregate scores and
the 96% figure are known. Hash this plan before decomposing ridge.
The checks below cannot select a new model.

## Question and denominator

Use complete archived 24-hour, seven-day and thirty-day issues in
2014–25 and the separate partial 2026. Retain both reporting scenarios
and all empty cells. Normalize score changes by **all** recorded events
at that horizon. The 96% is the ratio of the matched ridge gain over
Soon to the gain of the mixed correction over Soon. Only interpret such a
share where the latter is positive. A small denominator makes it unstable.
Score using the original clipped penalized log-rate corrections.

## Attribution at fixed coefficients

Scale every standardized ridge contribution, including the intercept,
along the straight line from zero to its fitted value. Integrate the
derivative of the count score along that path, respecting both clipping
and final scale. Check additivity against the stored gain in each block.
Report the following groups, with zero-based indices from the archived
[settings](../../reliability-next/settings.md) and
[historical variables](../../residual/METHODS.md).

* Dynamic population. Intercept. Forecast level and contrasts (0, 1,
  20–23). Direct recent summaries (2–5). Engineered sequence terms
  (6–15). Historical spatial terms (16–19, 27). Reporting flags (24–26).
* Fixed population. Intercept. Steady rate and contrast (0–1).
  Catalog activity (2–6, 9, 12, 13). Magnitude and depth mixture
  (7, 8, 10, 11). Earlier forecast errors (14–15).

Check dynamic and fixed totals, individual-feature contributions, the
variation across the six two-year blocks, and how much of ridge's gain
reflects placing the day's or issue's total versus changing that total.
Use the archived count and expected-rate records to isolate the
worldwide total term. Reconcile the count score via occupied-cell log
term, repeat log term and change in expected counts. A change in the
count score need not increase the number of captured events.

## Reduced fits

A path contribution is sensitive to correlated predictors. Independently
retrain the following simpler **linear** designs on all earlier complete
blocks from 2000, with the same clipping, penalty, routing and exposure
weights as the original. Preserve all original models. Keep all
unmentioned columns. Never use current labels to train or route.

* Intercepts only in both populations.
* Remove dynamic forecast level and contrasts (0, 1, 20–23).
* Remove dynamic direct and engineered sequence inputs together (2–15).
* Remove dynamic engineered sequence inputs only (6–15).
* Remove dynamic historical spatial terms (16–19, 27) and reduce fixed
  to its intercept. Keep the flags and routing in all three types of
  removal. These comparisons are conditional on the Soon rates.
* On the fixed population alone also remove earlier forecast errors
  (14 and 15) while retaining the other fixed features.

Record paired full-minus-reduced gains, number of positive two-year
blocks and 95% ranges enumerating all 6⁶ draws of six whole fitting
periods, using the same draws for numerator and denominator. No range
for the single 2026 period. Check the numerical fit implementation
against the archived full coefficients and gains. Interpret the pairwise
differences as conditional predictive evidence. No unique attribution,
causal inference or prospective claim. Preserve all signs and failures.
