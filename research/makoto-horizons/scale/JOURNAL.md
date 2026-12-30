# Cross-scale study journal

All times are 29 December 2026 UTC.

- 14:41. Previous weekly and monthly results were already known. The
  initial hypothesis was that longer-horizon rate changes depend on
  how quickly Soon expects the current local rate to decay, relative
  to the anticipated regional change.
- 14:42:58. Hashed the [plan](PLAN.md) before building fields.
  SHA-256
  645cb32f40910889c3027a836e335af3857ba1727f2c0242ba82ccf8a992abb6.
  All controls use the same conservation rule. The daily-input
  removal refits every remaining predictor.
- 14:44. Constructed the first two pooled training blocks using both
  sets of forecast horizons and both reporting scenarios.
- 14:45:04. Began NumPy development replay. Each new fit used completed
  earlier blocks and saved all its response bases and coefficients.
- 14:47–14:49. Built a second decoder and a compiled C++ path for
  checking and speeding full-grid scoring. Synthetic tests exposed
  array handling of Python lists and a conflicting Python module name.
  Corrected these and reran all eight tests successfully. Forecast
  inputs were already NumPy arrays. Neither correction changed the
  forecasts. Recorded the 668 input digests.
- 14:49:57. Independent grid arithmetic on the complete initial test
  block in 2004–05 matched all training moments exactly. The largest
  single issue or region-quarter discrepancy in total score was under
  2.65 × 10⁻¹⁰ nats.
- 14:52:19. Completed the NumPy development replay. The first attempt
  at writing the aggregate stopped because two descriptive win counts
  were NumPy integers. Converted them to Python integers. No choice
  or later result existed yet.
- 14:52:58.994. The worst development gain over Soon was +0.001754
  with local conservation and +0.000787 with global conservation.
  Sealed the local policy, SHA-256
  4b8ca23b74c24489fc248f9b60f443ea203e11c775539eceef678016e661289c.
  Both use the same pooled fit. No substitution after selection.
- 14:53–14:54:11. Compiled replay processed the six main windows in
  chronological order. The first two windows lost ground on both
  horizons. The following four gained. Daily field removal weakened
  the weekly mix in all twelve years with both reporting histories.
  The monthly response remained inconclusive.
- 14:53:42. Hashed a descriptive example rule for examining the first
  2026 issue after seeing several main window comparisons, before
  calculating the extension.
- 14:54:11–14:54:41. The separate partial-year replay had positive
  weekly gains over Soon. CART overtook the mix. The prior ridge won
  the monthly comparison. The exact time interval checker reconciled
  112 intervals for the two normalizations, two report histories and
  two horizons in development and the main replay.
- 14:55:14. After reviewing all new results, hashed the descriptive
  reduced-control analysis. It tests whether other methods also
  use the daily contrasts. The locked decisions remain unchanged.
- 14:56:15. Weekly replay without any daily grids reproduced the
  reduced Makoto region-quarter scores exactly through 2026. All
  three learners benefited from adding the daily contrasts. Makoto
  gained more than ridge or CART from these new inputs in 2014–25
  but its weaker starting score limited the final advantage.
