# Arithmetic audit of the new multi-horizon replay

29 December 2026 UTC. Check the first complete issue of every two-year
fit window starting in 2008, across all three horizons under both
reporting conditions. Use all 130,392 cells. Development comes first.
Check the fixed choice before using 2014–25 or partial 2026 results.
The protocol and original control results are already known. The
audit found a development implementation issue before evaluating any
later period. The inherited two-coordinate activation helper emitted
two extra raw columns for a four-coordinate search. The audit expects
only the newly learned units and distinct terminal columns.

Independently read the fitted coefficients and reconstruct the neural
activations, oblique and axis tree branches with integer arithmetic.
Use the stored feature matrices and precomputed upstream inputs. Check
fit boundaries and verify the published means on completed history.
Independently recover prior forecasts and the six new forecasts.
Evaluate the latter on the entire grid using NumPy. Compare all stored
probability bands, event and occupied-cell capture at the same fixed
5% coverage, Brier losses, Bernoulli scores, expected counts and count
gains, including first-event and repeat terms. Require equal discrete
counts and summed continuous terms within 10⁻⁶ absolute error on
every checked issue. Use full stable sorting without a shortlist.

No change of forecast choices, fitted parameters or published scores.
This checks feature interpretation and arithmetic conditional on the
saved historical inputs. It cannot independently validate data vintages,
the source catalogs, fitting optimality or future performance.
