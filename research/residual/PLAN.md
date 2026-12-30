# A second test of Makoto Learn against Soon

29 December 2026 UTC. Exploratory. Write and hash before computing new
comparisons. Prior analyses have seen all the evaluation periods. This
does not register a prospective forecast or alter any existing test.

## Reason for a second study

The first correction compressed twelve historical predictors into two
sampled affine directions and a handful of hinges. Ridge kept all twelve
directions. Balanced event versus rate draws also inject Monte Carlo noise
into a small difference between already similar distributions. Assess these
explanations separately on the existing fitted models. A post hoc audit
of an existing result is descriptive. Do not use its later score breakdown
to tune the new design.

## New information and prediction targets

Read the exact historical Soon grids, schedule, levels, labels and activity
gate from the [showcase](../showcase/PLAN.md). Predict M5+ counts and
occurrence on all 130,392 cells. Steps are 1, 7 or 30 days with purged
two-year tails. End before 22 December 2026 UTC. For forecasts after
each Jan 1 even-year refit use only earlier issue histories and observed
origins strictly before the issue. No test location, magnitude, depth,
time or later history is a predictor. Use the archived probability
conversion from the previous complete two-year block. Historical inputs
are revised, so also perturb the recent record as in the original study,
holding the underlying Soon model and long-term data fixed.

Split the prediction into **disjoint** parts. The baseline in every cell
is Soon. Fit the following two corrections separately.

* Away from M4+ reports within 100 km and seven days, learn persistent
  local calibration. Use past reports including older earthquakes, recurrence
  across quarters, size and depth composition, local versus neighboring
  activity, steady background and earlier observed to expected ratios at
  multiple scales. Freeze these inputs at the start of the two-year block.
  Sum raw counts and Soon exposure over those issues per cell **only for
  fitting or scoring**, never as inputs to the same block.
* Inside that gate, use daily count per day, Soon versus Next, age,
  maximum size, seven-day activity and nearest epicenter from the original
  study plus ten new features. They describe subcell rupture kernels,
  loading concentration, recency, prior deep events, post-parent activity
  versus a decay curve, spatial alignment and persistence. At each horizon
  compare unrestricted changes with reallocating expected counts inside
  a Grid(18) region and issue, preserving the original active total.
  The latter uses no outcome from the current issue.

## Discovery budget

Refit on all earlier out-of-fold forecasts at each even year. Use a
16-slope Poisson log-rate ridge fit with Soon as offset per part. Standardize
by prior exposure, clip inputs at four standard deviations, use penalty
120 and bound fitted log changes at ±0.8. Retain these full linear terms.
Form two deterministic 512-group partitions of the past by recursive
weighted medians of predictor axes using the ridge-adjusted exposure.
Use the clipped log observed-to-fitted ratio with 2 pseudo-events as the
continuous supervision. Do not draw event/control pairs or let outcomes
choose the partition boundaries directly.

On these same groups compare a conventional axis-aligned regression tree,
the pinned Makoto axis tree, Makoto oblique geometry (all depths at most
three) and a Makoto deep network with at most three hidden units. For each
family use both partitions and refit proposed nonlinear features on the
original exposure. Separate linear trends by a weighted projection on the
full skip. Use a regularized second-order Poisson update, shrink sparse
features, bound the added correction and average the two updates. Use
one common strength of 0.75 on the total capped log change. No tuning
grid. Retain predictions from the two partitions separately for stability.
Controls include Soon, the full linear fit, removal of each part, and
the same spatial conservation constraint for matched learners.
Separately test the original Makoto hinges added to the original twelve
linear slopes on the old activity features. Keep its original fitted
strength schedule when comparing bases. This diagnostic cannot enter
selection.

## Decision and stop

Use 2000–03 for initial history. Score 2004–13 for development. Among
Makoto oblique and deep with and without conservation choose the largest
daily gain on development with ties in that order, unrestricted first
within family. Seal that one choice, all model code, inputs and development
outputs before running the new forecasts on 2014–25. No further tuning.
Run the same procedure through 2026, reported separately. Report failures
and every control.

Use the full count score Σ(y log μ − μ), including empty cells. Calculate
paired gain in nats per observed event, 2,000 paired Grid(18) × 91.3125-day
block resamples (seed 3), year and longitude-sector breakdowns, omission
of the busiest block, first and repeat event terms, expected counts,
occurrence Brier and probability bands. For the selected model also check
whole years, perturbed histories, the deep slab footprint and hits and
misses at 5% area. Reconcile counts, raw score and Brier with the prior
study. Verify an independent score computation and future perturbations.

Use the first study's gates without weakening them. Daily gain ≥0.005
over Soon, paired lower endpoint >0, positive in at least 8/12 years,
3/4 sectors and without the busiest block. Weekly gain ≥0, monthly
gain ≥−0.005. Daily expected count within 5%, Brier ≤1.002 times Soon
and added exposure-weighted absolute band error ≤0.02 per occupied cell.
Attribute incremental skill to Makoto only if daily paired lower endpoints
exceed zero against both the matched ridge and conventional tree. Never
replace a failed primary with a more favorable diagnostic. Seek independent
prospective confirmation before considering changes to any live forecast.
