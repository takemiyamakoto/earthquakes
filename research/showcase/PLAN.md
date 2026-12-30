# Forecast protocol • 2026-12-29 UTC • exploratory

This plan precedes new model scores. Verify the two archived sampling schemes first.
The companion plans for tidal inference, detection and ocean physics govern those
independent tests. None of their new outcomes can be used to change this menu.

## Population

Use ComCat M ≥ 5.0 (the actual Block::targets cut on the project's reported
magnitudes), all depths and the 130,392 equal-area Grid::new(320) cells. A
forecast issued at T counts origins in [T,T+h). T starts at midnight UTC on
January 1 of each even year, advancing by h = 1 (primary), 7 or 30 days.
Drop incomplete tails before the next two-year fit and before 2026-12-22 UTC.
Never cross a fit boundary with a label. No geographic exclusions. Keep
2026 separate. Never read later events. All comparisons use the same labels.

The offset is Soon at all three horizons, including its joint forests at 30
days. Rebuild from retained out-of-fold physics, forests trained on prior
windows, then apply the level to predictions with an exact past-365-day
ledger and 300 prior events. Verify against original sampled outputs before
level adjustment. Also show Next, live Outlook, its ETAS, and a steady prior
(declustered background scaled to the pre-window mean daily M5+ rate).
Retain the original 6 and 60 control estimates for reconciliation. Compute
the new fit and scores with the expected-count penalty on **every** cell,
including empty issues. The conditional location studies use a different
threshold, grid or known outcome and cannot serve as count offsets.

## Hypotheses

A. Even after Soon, the distinction between new and waning activity,
sequence compactness, event size mix, the reliability of small reports, and
disagreement between forecasts contain information about residual rate.
Let the correction act near recent activity, where an update is supportable.
Use every cell within 100 km of an M4+ in the preceding seven days, whether
or not anything follows. Other cells retain Soon exactly. Use a bounded log
multiplier (absolute cap 0.8). Shrink for weak local history. Fit on summed
count likelihood, including all the exposure under the correction. This
restriction is shared by controls. It means no gain at truly isolated starts.

B. Model a continuous modulation from predictable M2/S2 forcing, with a
pre-2000 equilibrium ocean approximation, averaged over prior centroid
depths and mechanisms, and a delayed attenuated response. Integrate over
the whole issue, including interference. Allow activity and support to gate
the modulation. No later observed tide, fitted 2024 ocean atlas or focal
mechanism of an outcome enters a forecast. Missing physical support has
zero contribution. Favor a history-only design if these features add little.
Prior studies found weak or negative results with other tidal descriptions.

C. Tests use a corrected historical catalog. Restrict histories to origins
strictly before issue and use a conservative one-year lag on standard CMT.
This is an idealized replay. Also stress the sensitivity of the new features
to delayed reports (one day for M4s, one hour for M5+) and deterministic
provisional magnitude errors of ±0.2 and location errors of 10 km in the
last two days. Distinguish any test at fixed offset from end-to-end tests.
Mutate or delete the future to check invariance.

## Selection and controls

Use rolling two-year prediction blocks beginning in 2000. The first two
blocks initialize the correction and serve unmodified forecasts. Start
validating in 2004. For each subsequent prediction choose shrinkage using
only the immediately preceding complete block, with direction discovery,
standardization and coefficients fitted to blocks before that one. Refit
on all past out-of-fold blocks. Use the same two candidate strengths (half
or full, weaker on a tie) and ridge regularization for all. Never tune with
later results. Always include the unchanged offset, conventional linear
ridge, Makoto affine and rectified search, and boosted depth-limited trees.
Use two deterministic draws of up to 4,096 balanced event and offset samples
for Makoto proposals, at most 16 inputs, seed 731, repeat the rectified
model with 1731 and 2731. Estimate the final coefficients on full exposure.
Keep the integer proposals and fitted weights separately. Retrain without
nonlinear terms, detection, ocean, delayed transfer, tides altogether, and
with all physical inputs shuffled within the past-independent design or
the tidal clock shifted by 5.25 days. Include a shuffled history control.
All diagnostics are secondary.

Lock **one** design across horizons before any 2014–25 candidate replay.
Choose between rectified Makoto with history alone and with all inputs by
2004–13 daily gain over Soon, preferring history unless adding physical
inputs improves by >0.001 nats/event. Run even a losing design for diagnosis.
Controls can defeat that design. No further search or retuning. Refit forward
in 2014–25 and finally 2026, both previously inspected. No confirmatory
claim or operational changes.

## Endpoints and decision

Primary gain is Σ[y log(new/old) − new + old] / Σy, in nats/event. Report
paired 95% ranges (2,000 resamples, seed 3) over Grid(18) by 91.3125 days,
with year, longitude quadrant, and largest sequence-block omission checks.
Compare first arrivals and repeats (first event per occupied cell-issue,
then additional events), active and quiet exposure (any M5+ within 100 km
during the prior 30 days), and the deep subduction subset (fixed Slab2
footprint with depth ≥70 km, for assessment only). Separate event-only log
terms from proper scores. Report hits and misses at top 5% equal area each
issue, raw log scores without the common factorial, expected and observed
counts, Brier, reliability by probability band. Test Poisson conversion
against a prior-block cluster adjustment based on occupied cells per event.
Use the same conversion for paired methods.

Require daily gain ≥0.005 over Soon, block lower bound >0, positive gain in
at least 8/12 years, positive in at least 3/4 sectors, positive without the
largest block, 7-day gain ≥0 and 30-day gain ≥−0.005. Require expected counts
within 5%, Brier no more than 0.2% worse than Soon and mean absolute
calibration error weighted by exposure no more than 0.02 extra per observed
occupied cell. Attribute a Makoto-specific win only if daily paired lower
bounds over both matched linear and tree controls exceed zero. Treat results
as exploratory regardless. Report all attempts.

Offline examples are daily issues ranked by total paired gain in 2014–25.
Use maximum, median and minimum, breaking ties by time. If the candidate
fails, also demonstrate the historical Outlook folds against ETAS. Include
chances, misses, coefficients, support, and uncertainty alongside the maps.
