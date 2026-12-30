# Proposed independent test of the recurrence model

**Draft for owner review only.** No dates are reserved, no tests
registered, no data acquired and no operational forecasts changed.
The earlier experiments and all of their embargoes remain in force.

## Question and clock

Does the selected [two-part model](results/choice.json) outperform
Soon, both earlier ridge and CART and both refitted two-part controls
on newly issued 7- and 30-day forecasts? Evaluate 24 hours separately.
Make a general claim only if all three pass. Test the two-part method
as published, including the common anchor, probability conversion,
projection, penalties and caps. Do not substitute the cross-horizon
method, direct count, area guard or a preferred subset of regions.

Before any covered observations, the owner would choose the first
unseen, unreserved even-January start after 2027 that allows advance
registration and operational recording. Specify six complete two-year
blocks with fixed endpoints at registration. This long duration
preserves the six-block uncertainty calculation and permits changes
in reporting and seismic activity. It does not guarantee adequate
power. Interim summaries would remain descriptive and could neither
trigger early success nor alter the methods.

## Issue ledger

- Sign and publish immutable source, toolchain, training manifests,
  forecast parameters, grid, reference implementations and scoring
  code before the first issue. Require a historical parity check for
  all methods before accepting a prospective issue. Include data terms
  and revision policies. Resolve missing permissions before registration.
- Keep the project's 130,392 cells and the nonoverlapping midnight UTC
  issue schedules anchored at each even January, dropping incomplete
  tails identically. Train on permitted preceding complete blocks only,
  excluding labels whose finalization date has yet to pass. Freeze
  the exact last usable block for each training vintage before issue.
  Exclude raw origins within two days of a static feature update.
- Archive actual received versions, receipt times, magnitudes and
  locations for every input. Use only information received before the
  cutoff. Archive identical input snapshots for all competitors.
  Record all forecast grids, probabilities, data availability and
  digests before any outcome is revealed. Score actual availability
  as primary. Keep a second, fixed delay stress test on the additional
  reports. Revised-catalog replay is diagnostic only.
- Retain the most recent known input snapshot during outages and
  mark it stale. If a challenger fails to issue, assign it the
  contemporaneous Soon grid and record the failure. If Soon itself is
  missing, use the precommitted steady forecast for every model.
  Count every scheduled issue. Declare the evaluation inconclusive
  if more than 1% of issues at either primary horizon need fallback.
- Lock reported M5+ ComCat labels 90 days after each target interval
  closes. Use origin time in the half-open interval, resolve duplicate
  identifiers on the locked snapshot, include empty cells and retain
  later revisions only for a separate sensitivity analysis. A missing
  label snapshot requires a documented inconclusive result.

## Decision before collection

For each required horizon in each reporting condition, require at
least +0.001 nats per event over Soon, positive lower endpoints
against **each** of the five references for paired region-quarter
and whole-block 95% ranges, gains over Soon in at least eight of
twelve years, three of four longitude sectors and after dropping the
busiest region-quarter. Require expected totals within 5% and no
increase in occurrence Brier loss versus Soon. Use the same draw
units, seed and exhaustive block calculation as [the historical
plan](PLAN.md). Require a positive comparison with all five controls
in the final two-year block separately. Treat this as a conjunction.
No inference from the best of multiple settings is allowed.

Publish signed differences, probability bands, count and binary
scores, first and repeat terms, spatial allocation, top-area misses
and individual years, with all losses and fallback counts. A failure
of any required contrast blocks the corresponding claim. The 2026
loss makes monthly first-event calibration a specific reason to
withhold a positive verdict even if average weekly results look good.
Any revised design needs a new prospective test on different data.
