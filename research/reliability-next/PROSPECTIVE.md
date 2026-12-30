# Proposed prospective test

Draft only. No registration, decision to deploy, reservation of data or
authorization to change a forecast is implied. Keep all current tests
and reserved periods untouched. No 2027 records enter this proposal.

## Question

Can a fixed Makoto pair correction improve a strong matched ridge and
CART forecast under actual reporting delays on new data? Treat the
transfer model and the apparent effectiveness of particular pairs as
exploratory. A model selected using the 2026 results requires a fresh
test even if it previously produced an out-of-sample historical score.

## Before the first issue

1. Use the first full, entirely unexamined, unreserved calendar year
   after 2027 for which an issue-time archive is available from the
   beginning. Fix a five-year run and a single final look before the
   start. You cannot make a used year fresh by hiding its labels.
2. Complete a separate engineering rehearsal on nonreserved data.
   Retain signed receipts of publication time, revision history, event
   identifiers and acquisition failures. Implement one ingestion path
   for all four forecasts. Feed time-stamped versions through the
   upstream systems as well as the corrections. Verify parity at issue
   time with the no-future-data check. In the primary replay use the
   delayed branch of the published models with actual available reports
   and no extra perturbation. Log any changes in the data source.
3. Specify hashes for frozen grid, rate and calibration parameters,
   input schema, data sources, code, build, and score program. Use the
   daily mixed candidate and its matched controls in this record with
   no refit during scoring. Include an explicit first-issue rule, a
   dated initial state for the lagged history and a common positive
   climatological fallback grid computed before opening the test.
   Require the study owner's separate approval for a future protocol.
4. Assess expected precision from historical blocks alone. The present
   difference against ridge is much smaller than its resampling
   uncertainty. Five years may leave it unresolved. If the scientifically
   meaningful margin cannot be estimated precisely enough, revise the
   proposed duration before registration or run a feasibility study.
   Do not extend an active test after inspecting scores.

## Issue, observe and decide

At 00 UTC write immutable grids of positive expected counts and chances
of at least one M5+ event for the next day, per model. Seal each before
any target arrives. Missing inputs use the common fallback, with outage
flags and reason. Count every fallback issue in the primary result. If
forecast delivery itself fails, score the precommitted fallback for
that system. Report the fractions separately. Use a fixed 90-day delay
for adjudicating each issue from a versioned global catalog. Fix rules
for duplicate, merged, relocated, deleted and revised events, UTC
boundaries, source disagreements and final catalog outages in advance.

Primary metric is the paired change in total count log score per event,
including empty cells. Require a gain of at least 0.005 nats per event
over Soon and positive simultaneous lower endpoints against Soon, ridge
and CART. Specify 20,000 paired draws of worldwide 28-day moving blocks
with seed 3, the same indices for every model and a one-sided family
error rate of 5% divided equally among three contrasts. Also publish
90-day block sensitivity, time and geographic splits, the first-event
and repeat decomposition, totals, and capture at the fixed 5% area.

Assess calibration independently with Brier loss, Bernoulli log score
and locked bands, including the unchanged high group for the previous
conversion. A calibration claim requires improved point estimates on
all three and positive paired lower bounds for both proper scores.
Failure or inconclusive intervals leave the current forecast unchanged.
No sample-specific removal of clusters or replacement by another model.
