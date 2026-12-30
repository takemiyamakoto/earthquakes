# Daily chances with delayed reports

**The monotone curve reduced overconfidence in the highest daily chances.
The full calibration test narrowly missed its log-score requirement.**
The same three point estimates improved in 2026, although also with
substantial residual overconfidence. This separate analysis keeps
the [previous Makoto Deep](../../residual/README.md) count forecasts
unchanged. It cannot improve the count score or establish an advantage
for any Makoto search over another learner.

[Hashed plan](PLAN.md) · [Methods and reproduction](METHODS.md) ·
[All curves and outcomes](results.json) · [Paired quarterly totals](quarters.json)

## What the curve changes

Consider the fitted conversion available at the start of 2026. At small
expected counts the new curve raises the estimated chance slightly.
At two expected events it allows about three events per occupied cell,
so fewer days need to contain events to produce the same expected count.

| Expected daily M5+ count | Original chance | Fitted chance with delayed inputs |
| ---: | ---: | ---: |
| 0.005 | 0.418% | 0.436% |
| 0.05 | 4.10% | 3.97% |
| 0.5 | 34.21% | 30.67% |
| 1 | 56.72% | 50.36% |
| 2 | 81.27% | 66.94% |

These are points on the fitted curve. An individual event remains
uncertain. The figures below compare the resulting chances with recorded
outcomes, including the many cells in which no event occurred.

## Daily delayed Deep, 2014–25

The reference converts the expected count to the chance of at least one
M5+ event using one clustering factor from the last complete two-year
period. We instead fit a monotone curve that lets the expected number of
repeats rise with the expected count. All fitted slopes use completed
earlier forecast windows and are updated every second January.

Across 571,508,136 cell forecasts, 20,821 M5+ events occupied 17,664
cell-issues. The simulated delays and perturbations apply only to recent
reports used by the correction. The archived Soon inputs stay fixed.
The comparisons use identical forecasts of counts and include empty
cells. Positive improvements favor the monotone curve.

| Metric | Reference | Monotone | Improvement [95% paired quarter range] |
| --- | ---: | ---: | ---: |
| Brier loss × 10⁶ | 30.261730 | 30.247386 | +0.014345 [+0.005342, +0.023933] |
| Total Bernoulli log score | −135590.53 | −135571.11 | +0.001099 nats per occupied cell [−0.000008, +0.002241] |
| Absolute band error per occupied cell | 0.073660 | 0.070153 | +0.003507 [−0.004229, +0.010236] |

Brier loss improved by about 0.047%. Its paired range also stayed
positive resampling whole years, at +0.002718 to +0.026910 per million.
The corresponding log range included zero, from −0.000742 to +0.002907.
Brier, log score and band error improved in 8, 7 and 6 of 12 years
respectively. All three pooled improvements remained positive after
dropping any single quarter. The [decision rule](PLAN.md) required
the log and Brier lower endpoints both to exceed zero. Retain the
negative lower log endpoint even though it is close to zero. Of 20,000
quarter draws, 517 had zero or negative log gain. The cutoff is near
the resolution of that Monte Carlo estimate. The planned test failed.

### Were high chances simply moved below the cutoff?

Hold the original ≥50% group fixed. Among its **405** forecasts,
**231** recorded an event (57.04%). The mean chance fell from
69.97% to **60.74%** on those same forecasts. The absolute gap shrank
by 9.23 percentage points, with a descriptive paired quarter range of
4.79 to 9.51 points. The Brier loss in that group also fell, with a
paired range of +0.0053 to +0.0298 on the original squared-error scale.
After recalibration, 314 forecasts remained at or above 50%, averaging
64.73% against 195 occupied cells (62.10%).

A [post hoc breakdown](tail.json) assigns **83.3%** of the net Brier
improvement to those 405 original high forecasts. They contributed
+0.011947 [+0.003878, +0.020201] per million **all** cell forecasts.
The rest contributed +0.002398 [−0.002789, +0.007109]. This shows
where the squared-error change arose. Even a curve that helps here
can leave lower-probability forecasts less accurate.

This improvement in the upper tail coexisted with **underestimation**
elsewhere. In the recalibrated 0.01–0.1% band, 7,216 cells recorded an
event against 6,642 expected. In the 0.1–1% band it was 6,171 against
5,671. The total expected number of occupied cells fell from 94.47%
to 93.61% of the number actually recorded. Better average scores do
not imply that the entire curve is well calibrated.

## What persisted in 2026?

Across the first 355 days through 21 December, 1,971 events occupied
1,649 cell-issues. On delayed Deep, Brier loss × 10⁶ fell from
34.921775 to 34.868117. Bernoulli log gain was +0.007716 per occupied
cell. Absolute band error fell from 0.122010 to 0.080309. The original
high group still averaged **60.79%** after calibration, down from
71.03% but far above the observed **20/49 (40.82%)**. Those 49
forecasts contributed 97.8% of the Brier improvement. Only four
calendar quarters contribute. This partial year was already inspected
and cannot validate future performance.

In development (2004–13), all three pooled metrics worsened with
delayed Deep. Changes were −0.002921 in Brier improvement per million,
−0.002511 in log score per occupied cell and −0.018070 in band error
reduction. The prior alone was used in 2004–05. The original high
group averaged 69.05% before and 55.47% after, versus 60.15% recorded.
No parameters were selected or revised using those outcomes.

## Controls and transfer

The following are 2014–25 improvements relative to each row's original
constant-factor conversion. Taking the same score differences across
different denominators, especially within high groups, would obscure the
change in membership.

| Input and curve | Brier × 10⁶ | Log per occupied cell | Band error |
| --- | ---: | ---: | ---: |
| Soon, monotone | +0.029679 | +0.004103 | +0.027631 |
| Revised Deep, monotone | +0.022506 | +0.002206 | +0.013474 |
| Delayed Deep, monotone | +0.014345 | +0.001099 | +0.003507 |
| Delayed Deep, geometric | +0.009138 | −0.000324 | −0.017077 |
| Delayed Deep, transferred from revised Deep | +0.015175 | +0.001376 | +0.005156 |

The predeclared transfer diagnostic used revised **earlier** Deep forecasts
to learn the curve applied to delayed counts. It produced a mean 58.66%
on the original high group. Its log improvement range was +0.000058
to +0.002774, with Brier improvement +0.002809 to +0.028052 per million.
The band-error range still included zero. These changes were all positive
on average in the partial 2026 extension as well. The transfer diagnostic
cannot replace the primary. These point estimates give no clear advantage to
training on delayed reports over using the revised historical inputs.
The observed differences may reflect changes in catalog quality, event
mix or sampling variation.

All 30 occurrence summaries matched a [second aggregation](verify.py)
across 92 calendar quarters. Reference Brier loss agreed with the earlier
study to within 0.000000021 per million in all nine cases. A separate
[full 2026 replay](replay_check.py) recomputed the outcomes and all ten
conversion streams over 355 issues
with NumPy. All 40 quarterly score summaries agreed within 6.19 × 10⁻⁹
in absolute units. The comparison is exploratory on revised catalogs.
It does not test actual historical data latency at each step of the
upstream forecast.
