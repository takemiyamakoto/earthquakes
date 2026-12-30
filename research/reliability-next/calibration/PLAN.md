# Daily occurrence after reporting delays

29 December 2026 UTC. Independent companion to the new Makoto study. This
is an exploratory analysis. Previous work has seen all of these periods
and has already identified overconfidence at the highest daily chances.
Date and hash this plan before any new comparisons. Do not tune on any
of the resulting scores or use reserved data.

## Question and denominators

Can a count-dependent allowance for repeated earthquakes improve the
estimated chance of at least one M5+ event? Keep the archived Soon and
previous Makoto Deep counts and every issue unchanged. Reconstruct the
130,392-cell daily grids from 2004 through 21 December 2026 UTC. Use
midnight UTC issues, no geographic or sequence exclusions, the original
revised ComCat labels and the original ten chance bands. Recover Soon,
Deep on revised reports and Deep with the original simulated delays,
location and magnitude perturbations. The scenario only delays the extra
recent-activity correction. The upstream Soon grid and block background
stay fixed. It cannot simulate true historical forecast vintages.

## Fixed comparison

Use the published conversion p = 1 − exp(−qμ) as reference at the same
expected count μ. Set q = (100 + occupied)/(100 + recorded) from the
immediately preceding complete two-year window. Also report the fixed
geometric count model p = μ/(1+μ).

The primary curve sets p = 1 − exp(−H(μ)), where H starts at zero and
has constant slopes between 0, .001, .01, .05, .25, 1, 4 and infinity.
Constrain slopes to [0.005, 1] and require each to be at most the
preceding slope. This enforces a monotone chance no bigger than μ and
allows larger expected clusters to have more repeats per occupied cell.
Fit all slopes jointly on all earlier scored forecasts for that same
model and reporting condition. Maximize Bernoulli log score minus
15 Σ(s/a − 1 − log(s/a)), with prior slopes a = (.95, .85, .75, .65,
.50, .30, .15). No tuning grid or alternative priors. Use a numerical
convex solver. Prior slopes alone apply to the first block in 2004.

As a diagnostic on delayed Deep only, transfer the curve fitted to the
corresponding revised Deep history. Do not select this curve or the
geometric model in place of a failed primary. Do not change any counts.
All fits update every even January using only completed preceding
out-of-fold issues. Never pool across the current or a later block.
Report development (2004–13), main (2014–25) and 2026 separately.

## Readout and decision

Report Brier loss per million cell-issues, Bernoulli log gain per occupied
cell, absolute band error divided by occupied cells, observed and predicted
rates for each band and in the original ≥50% group held fixed between
conversions. Include expected and recorded counts and reconcile old scores
with the archives. Pair model differences by whole UTC calendar quarters
(20,000 resamples with replacement and NumPy seed 3, 2.5% and 97.5%
quantiles). Also report whole-year sensitivity for the main period. Only
four quarters and one incomplete year are available in 2026. Report
positive years and omissions of one quarter at a time. Include paired
ranges for log gain, Brier improvement and band error reduction, with all
three positive for improvement.

Claim a daily delayed Deep calibration improvement in the main replay
only if Brier, log score and absolute band error all improve, with
positive paired lower endpoints for log and Brier. Separately report
whether all three changes retain their sign in 2026. Assess calibration
in the original high band separately to expose apparent improvement from
moving difficult forecasts below the cutoff. Do not treat the latter
as a separately powered test. Verify prefix invariance, monotonicity,
full denominators and the score identities on a small direct example.
