# Independent checks of the state and first-event mark study

29 December 2026 UTC. Seal this plan before new numerical checks.
The model and scoring source have been reviewed. Prior 30-day results
and the upstream diagnostics are known. This is an implementation
audit. It cannot choose, replace or optimize forecasts.

1. Reconstruct the first complete issue of each horizon, even-year
   block and reporting condition in NumPy. Check all cells and all
   38 quantities for each model against the saved issue tape. Rebuild
   the mark and rate lookup outputs from serialized coefficients,
   compare with the issuing code, and check the new anchor and
   threshold rules independently. Recompute ranks without pruning.
2. Check all retained eight controls, labels, time alignment and
   geographical accounting against the archived prior release on every
   issue and block, including totals on the common evaluation years.
   Verify count identities, observed totals, coverage, and calibration
   band totals. Verify probability controls leave counts unchanged.
3. Check development selection, aggregate published scores, paired
   contrasts, calibration ranges and final gates independently from
   saved tapes. Include all three horizons and both reporting scenarios.
   Check mark gradients numerically and inspect threshold edge cases.
4. Stop on disagreement above 1e-7 absolute for additive score totals
   or non-identical discrete quantities. Report numerical tolerances,
   scope and any repairs. Future extensions require the main choice
   lock and preceding stages. No external data or operational changes.
