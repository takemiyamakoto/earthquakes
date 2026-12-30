# Is improvement concentrated in a few time periods?

Descriptive sensitivity after all main results on 29 December 2026.
Keep the selected two-part procedure and all original weights and
decisions. For 2014–25 and the partial 2026, compare the selected
forecast with Soon, matched ridge and matched CART. Report gain in
count log score per event, improvement in Brier loss per million cell
forecasts, Bernoulli log improvement per occupied cell and reduction in
missed events at fixed area. Take paired 95% ranges from 10,000 draws
with replacement of whole worldwide 91.3125-day bins, using the issue
date and seed 3. All dates begin at midnight UTC and bin indices run
from the Unix epoch. Keep short tails. Report the number of nonempty
time bins. The partial year is too short for a precise interval.

Show leave-one-year-out count gain ranges for the main period and
leave-one-issue-out ranges in partial 2026. Neither omission changes
any estimated parameters or decisions. This is a sensitivity of
the realized score, distinct from estimating it again after removing
parts of the training history. No new model or threshold follows.
