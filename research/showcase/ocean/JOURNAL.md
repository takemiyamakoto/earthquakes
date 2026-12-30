# Ocean work log

## 2026-12-29 UTC

* 08:50–08:52. Read the prior studies, scripts, source pins and tests. Replayed
  the complete east score from cached inputs with the documented environment.
  The JSON matched byte for byte and 23 east unit tests passed. Inventoried
  hourly tide gauges, pressure and metadata. The Davao A/B clock warning and
  early gaps were known before locking the comparison.
* 08:53. Hashed the [plan](PLAN.md) before new comparisons. A PO.DAAC
  TOPEX range request returned HTTP 401. Its metadata catalog remained
  searchable. Kept the event panel and all protected studies untouched.
* 08:54–08:58. Pinned four hourly gauge series with station histories,
  six pressure years and existing model inputs. Matched old disk ratios
  and load quadrature. A trial direct SuperLU factor was too slow for
  repeated solves, so used a shared SPD Cholesky factor (CVXOPT 1.3.2)
  with complex residual iteration. Computed 62 loads at each center,
  plus the material, finer mesh and inertia controls. Static and complex
  relative residuals stayed below 6 × 10⁻¹⁴ and 7 × 10⁻¹² respectively.
* 08:59–09:03. Replaced a bootstrap stack that failed on the paired
  station axis with an explicit draw dimension. All gauge and pressure
  estimates use the corrected routine. Checked against old 80-event
  contrasts, old 78-event common support and the 3D slab coefficients.
  The pressure scenarios change the cosine contrast materially. None
  could be judged compatible or incompatible across two frequencies,
  because the observed directions were too uncertain.
* 09:04–09:08. Launched an independent serial recomputation. Looked
  for missing gauge and satellite observations. Delft RADS timed out,
  but NOAA's public mirror supplied the two historical tracks and
  matched Jason-3 observations. Hashed the [additional inventory](ARCHIVES.md)
  after finding the archive and before computing coverage. Reinterpreted
  a signed 16-bit quality field as unsigned for the high orbit flag.
  WOCE copies of Davao yielded no additional hours. Neither the
  snapshots nor the older copies entered any fit.
* 09:09–09:11. Inspected the rendered figure, added the archive test,
  and verified the offline replay. All 15 tests passed. The independent
  serial run reproduced all three JSON files and the figure byte for byte.
  Nominal field changes are smaller than several modeling uncertainties.
  There is no new evidence of causal triggering or a predictive advantage.
