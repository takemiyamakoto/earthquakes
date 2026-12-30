# Proposal for a future test, for owner review only

Draft dated 30 December 2026 JST. No reservation, registration,
data retrieval or integration into the live site. All existing studies
and their embargoes retain precedence. These historical results do not
justify deploying the placement correction.

## Hypothesis

Given the same sequence forecast, the frozen placement rules allocate
M5+ counts to nearby cells more accurately than matched ridge, CART or
no adjustment under real reporting delays. A null or reversed count
gain, poorer calibration or lower capture falsifies the practical
claim. Keep the raw locked rule. The separate centering diagnostic,
weekly probability experiment and all other alternatives have no
role in selecting the outcome.

## Independent record

Before any test issues or outcomes are seen, check for conflicts with
all other studies. The earliest suggested start is 1 January 2028,
or the next even January after approval if necessary. Use six
complete non-overlapping two-year blocks. If unavailable or already
inspected, use a different, genuinely unseen interval with approval.
Select no subset of origins after observing its performance.

Before registration, the owner would need to approve a timestamped
input archive and an issue runner independent of the replay caches.
Freeze the input formats, filtering and fallback behavior, comparison
set, training cutoff, weights, scoring code and independent verification
fixtures by hash. Pin the resulting forecast models for all arms
before the first issue. A delayed test requires actual arrival
timestamps for the entire pipeline. Preserve versioned records as
available then. Do not simulate revision jitter or substitute a later
catalog. Fail closed if forecast logging is incomplete. Report gaps
and the reason for each. Require at least 99% on-time availability
in every arm. A missing forecast uses that arm's predeclared
common fallback, the last successfully logged steady grid scaled by
duration. If that grid is unavailable, the study is inconclusive.

## Test

Use the same 130,392 cells and global M5+ targets. Issue at midnight
UTC over 1, 7 and 30 days with disjoint intervals restarting at each
two-year boundary. Omit trailing incomplete intervals. Seal forecasts
before issuing, including a common two-part probability conversion.
Take a fixed preferred-event catalog snapshot 90 days after the
last interval. Specify event identity, duplicate resolution, missing
coordinates, magnitude rounding and all version-handling rules before
starting. Score no interim data. Blinded coverage monitoring only.

Use the historical [plan](PLAN.md) with the actual receipt-time stream
as the primary condition. No supplementary revised replay or extension
can rescue a failure. Against all six count controls require positive
lower 95% bounds in paired region-quarter and exhaustive two-year
resampling. Require at least 0.002 nats per event over sequence, a
positive difference in eight or more years and after removing the
busiest region-quarter, total count within 5%, fewer misses at 1%,
no more at 5%, and no worsening of Brier or binary log loss. Also
require predicted occupied totals within 5% of observed. Require the
three durations to pass jointly. Report the fixed 130-cell budget,
all probability bands, years, active, quiet and deep subsets, boundary
sensitivity, and all losses. Report no conclusion about event times,
tectonic cause or preparedness decisions. A passing result would
still require independent review before any public change.
