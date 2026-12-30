# Can the one-day forecast correct longer horizons?

29 December 2026 UTC. New retrospective experiment. Earlier results
are known, including a small revised weekly ridge advantage and the
sensitivity of earlier long-horizon gains to preserving local totals.
Hash this plan before constructing any new predictions.

## Idea

At each weekly and monthly issue read the **one-day forecast made
at that same midnight**. The ratio of daily to longer-horizon average
rates encodes the decay the existing model anticipates. A region with
very transient activity can have a different longer-term distribution
from one with a similar weekly rate but no sharp daily peak. Learn
where this decay pattern warrants redistribution within the map.
Never average the actual forecasts made on future mornings.

Pool both horizons and both reporting histories in a **single fitted
model**, giving each one quarter weight. The same events contribute
across horizons. Never treat the resulting forecasts as independent
records when measuring uncertainty. Start in 2000 and refit at each
even January using complete previous two-year blocks. Use 2004–13 for
development and freeze one shared design and the analysis code before
2014–25. Keep 2026 through December 21 separate. Use all existing
nonoverlapping forecast issues and 130,392 cells, including all zeros.

## Fitting

Define five pairs at issue. Use fixed quantization and clipping.

1. One-day versus horizon-average rates in the cell and its region.
2. Horizon-average rate and its contrast with the earlier steady rate.
3. Historical quarter occupancy relative to steady rate and the
   neighboring magnitude mixture.
4. Recent activity strength and persistence. Use earlier seven-day M4+
   activity from within 100 km including the previous delayed-report
   simulation. When absent, use a fixed missing profile. Hold upstream
   forecasts fixed, so this remains a partial sensitivity.
5. Cell and regional residuals from earlier background forecasts.

Use a common ridge adjustment derived by a penalized Fisher step about
Soon. Supply the remaining residuals to the pinned Makoto Learn through
the prior study's directions executable. Discover responses to pairs on
equal-exposure groups. Return to all training exposures to estimate
nonlinear coefficients with a second regularized Fisher step for each
pair at the same origin. Keep a fixed average of the three Makoto
families. Use identical inputs and exposure with CART instead and with
the linear-only update. As a separate ablation, remove the two same-day
contrasts and refit every remaining slope and nonlinear term.

Limit log changes before normalizing. Compare normalization that
preserves every issue's global Soon total with normalization that
preserves every Grid(18) regional total. The latter has a much stronger
constraint. In development choose the normalization with the larger
**minimum** gain over Soon among both horizons and reporting conditions,
breaking ties toward local normalization. Apply the same choice to
all comparisons and both horizons. Also report the other normalization
regardless of selection. No switches after the seal.

## Decision

Use summed count log gain including all expected-count penalties divided
by all M5+ events. For each horizon and scenario report the candidate,
Soon, matched ridge and CART, the reduced refit and the previous
reliability study's matching ridge, CART and mixed Makoto. Also
compare the earlier revised monthly geometry-b-local point score.
Use paired geographic region-quarter resampling with seed 3 and 2,000
draws, and enumerate all ordered resamples of whole two-year blocks.
Do not infer prospective significance from previously inspected years.

To claim reliability, require positive paired lower 95% endpoints in
both resampling schemes on 2014–25 against Soon, both matched controls
and all three earlier reliability models under each reporting assumption
at **both** horizons. Require positive revised monthly gain over the
earlier geometry-b-local point score. Require positive gains against
those six main references again in the incomplete 2026 period. To
attribute value to using the daily forecast require positive paired
lower endpoints against the removal refit in the main period. No
additional monitoring, selection or alterations to existing studies.
