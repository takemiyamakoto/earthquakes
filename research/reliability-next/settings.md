# Fixed numerical choices

The detailed feature and fitting code is in [archive.py](archive.py)
and [model.py](model.py). Fit all earlier completed two-year exposures
starting in 2000. The coefficient fit weights each occurrence and
expected count by one half in each scenario, so duplicated cells have
one combined weight. For any untouched cell below the rate threshold
the inputs stay constant within the block and its sufficient statistics
are summed exactly. The reported study uses no randomly sampled
exposure or tuning of shrinkage.

## Discovery

The dynamic vector extends the [earlier 16 inputs](../residual/METHODS.md)
with the following fields in order, starting at zero-based index 16.

| Index | Quantity |
| --- | --- |
| 16–19 | Log steady rate, steady contrast, local magnitude mixture and past regional forecast residual from the earlier background model |
| 20 | Log ratio of daily Soon to steady rate |
| 21 | Log ratio of Soon to archived folded Outlook |
| 22 | Log ratio of Soon to the previous issue, zero on the first issue in a block |
| 23 | Log share of Soon within a Grid(18) cell plus four |
| 24–26 | Report available, delayed scenario and their product |
| 27 | Earlier quarter occupancy relative to the steady expectation |

The fallback profile has the archived log daily rate and log Soon/Next.
Set age to seven days, maximum to 4, nearest distance to 100 km, log
daily loading to log(10⁻⁶), both local fractions to log(1/8), and other
missing values to zero. The presence flags distinguish missing inputs.
The preliminary fixed location and scale arrays in the code allow
storage in steps of 1/32 after clipping at ±3.96. The second, learned
standardization uses only earlier Soon exposure, standard deviation
floor 10⁻⁵, clip ±4 and steps of 1/32. Both round ties to even.
The static model uses the earlier 16 background inputs with the second
standardization only.

A linear Poisson correction has penalty 120 per squared slope and
50 on the intercept in half-squared units. Use the Hessian at zero as
fixed preconditioner for at most 14 iterations, halving rejected steps,
with the objective evaluated at log change clipped to ±0.8. Save the
best step. For each pair in PAIRS, tabulate actual counts and adjusted
exposure on the full 257 × 257 lattice. Divide this exposure in 16 equal
parts along the first coordinate, then 16 again within each part along
the second. Split a tied coordinate proportionally, including its
observed count. This procedure cannot choose separate tail observations
within ties. Each group supplies the weighted mean inputs and clipped
log observed-to-expected ratio with three pseudo-events, bounded at ±2.
[Makoto Learn and CART](directions/README.md) search these groups.

Return to **all original occupied and empty exposures** via the sufficient
lattice tables. Residualize each proposed basis against the intercept
and both coordinates with weight equal to linear fitted exposure and a
10⁻⁷ diagonal stabilizer. Solve the regularized weighted normal equations
on the remaining features using the observed minus fitted counts as the
score vector. Add 16 plus 1,200 times the weighted mean square of that
feature to its Hessian diagonal. This is a single Newton update per pair.
Terms can overlap across pairs. Bound each contribution at ±0.3 and
sum. The mixed response uses 40% Deep, 30% ReLU, 30% Geometry. For all
nonlinear fits bound the sum at ±0.55, multiply by 0.55, add the linear
fit and cap at ±0.8. Multiply the result by 0.8. A missing basis contributes
zero. The matched linear control uses exactly the same final scaling.

## Occurrence

The clustered model assigns a negative binomial count to groups of
events, with mean aμ and dispersion k so variance is aμ + k(aμ)².
A group contains on average 1/a events. This gives an overall mean μ
and probability of one or more events 1 − exp(−log(1+k aμ)/k).
This is a model of multiplicity. No catalog event is assigned a cause.
Fit a in [0.50, 1] and k in [0.05, 20] from that horizon, forecast and
scenario's previous out-of-fold predictions, with four-year half-life,
starting in 2004. Use a quadratic penalty about a = 0.92 and log k =
log(1.5) with standard deviations 0.07 and 0.6 respectively. For fitting
only, group rates in log bins of width 1/128 and use the actual mean
within each bin. Use each original rate directly for scoring. Compare to
the preceding-block constant factor from the previous study, with identical
counts and labels on every issue. Report both the new high band and the
unchanged set of cells with original probability ≥50%.
