# Fixed implementation

All predictors use recorded origins before the issue. Read the four
catalog tables listed in [the feature code](neighbors.py), with the
M4.75–4.8 reporting gap in the earlier archive. The M3 features use
study six's filtered history. The first fit includes 6,033 informative
groups with 83,620 center exposures in 2012–13 across both reporting
assumptions and all durations. Events can recur across assumptions and
durations. No development gain or accuracy ranks select a method.

Use a 6,371 km sphere. Around every input origin, center a tangent
plane with radial distance preserved. From the 12 years of earlier
M4+ reports ending nine days before January of the fit year,
keep points within 150 km. Weight by exp(−0.5 (distance / 65)²)
divided by the number within that radius in that 91.3125-day bin.
Center east and north coordinates at their weighted mean. For the
weighted sums X of squared east offsets, Y of squared north offsets,
and C of offset products, compute

    a = (X − Y) / (X + Y + 6 × 65²)
    b = 2 C / (X + Y + 6 × 65²).

A center at offset (u,v) gets alignment
(a (u²−v²)+2 b u v)/(u²+v²+30²). The denominator shrinks the
effect when history is scant. A 90° rotation negates this feature.
A refit removes the signed alignment and its interactions, keeping
the earlier amount of reporting.

For the seven days before issue, construct all qualifying origin
and center pairs within 150 km. Use the fixed provisional magnitude
and latitude perturbations through two days in the delayed scenario.
For age t in days, magnitude M, radius d in km and horizon h define

    s = 23 + min(70, 6 × 10^(0.45 (M−5)))
    weight = 10^(0.75 (M−5)) log(1+h/(t+0.03)) / (s² (1+(d/s)²)^1.5).

Choose the maximum, with earlier report index resolving ties. This
heuristic does not measure a rupture. All load is the sum over
competitors including the winner. For M3 within 100 km use a
32 km Gaussian times log(1+h/(t+0.04)). The M3 ablation removes
that field without changing group definitions. The fourteen inputs
and units are explicit in [headings](allocation.py). Clip each to
±4 and round to eighths. The share coordinate is log of the
sequence rate relative to the group average times 0.65. No cell
outside these groups moves. A singleton cannot move either.

Let m be sequence means and f the model output. Use

    m'ᵢ = mᵢ exp(fᵢ) Σⱼ mⱼ / Σⱼ mⱼ exp(fⱼ),

with sums inside a group. Score every group, even a group with
no observations. With the totals fixed, the log score increment is
the conditional multinomial log score increment. Its training weight
is the group's observed event count divided by six. Empty groups
and singletons have identically zero gradient and are omitted only
during fitting. Labels never determine who receives a forecast.

Use up to 16 conditional ridge Newton steps with step halving,
penalty 55 + 170 times within-group exposure-weighted variance.
Compress the remaining gradient into 256 equal-information summaries
in each of eight groups of four inputs. Use the [Rust workspace](search/src/main.rs)
for the previous pinned ReLU, Deep and Geometry searches and matched
CART on those same summaries. Project out the conditional affine
subspace, fit full-exposure conditional score coefficients with one
Fisher step, penalty 22 + 550 times the projected variance, tripled
for the three Makoto families. Refit after removing either feature
and all groups containing it. Use 0.8 times the clipped linear effect
(±0.7) plus 0.55 times the clipped nonlinear effect (±0.5). Clip
the combined log effect to ±0.72 before group normalization. Prior
forecasts already contain Makoto terms. Only the increment versus
matched controls can be attributed to the new learner.

For probability comparisons set k = −log(1−p₂)/m₂ using the previous
two-part mean and probability with survival floored at 10⁻¹⁵. Use
min(m', 1−exp(−k m')). This fixed mapping estimates clustered
occurrence. It is separate from the weekly calibration study.

Retain the three area budgets and paired tests in the plan. Define
the busiest region-quarter by event count, ties in chronological
then region order. Require the count interval checks in 2014–25,
point gains in 2026, and the annual, omission, area, total and
probability checks in 2014–25. Also report all applicable extension
checks descriptively. Keep the strict requirement across scenarios
and horizons. Never switch to a winning ablation after scoring.
