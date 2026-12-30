# Can the earlier Makoto nonlinear correction transfer?

29 December 2026 UTC. Supporting analysis. The earlier residual study's
results, including the 2026 CART reversal, and aggregate development
weakness of the new pair models are already known. This exploratory
analysis uses **daily counts only**. It cannot replace the main study's
winner or alter its criteria. No new model search or tuning sweep.

## One transfer procedure

Use the predictions of the already fitted models from each two-year
block as an ensemble training observation for the **next** block and
later ones. Keep all original labels, exposures and cutoffs. Reconstruct
each model's own historical prediction at issue, with revised and
delayed reports as in the main study. In either scenario each cell
belongs to exactly one of the new dynamic and fixed populations. The
new dynamic population includes every old recent row, with other rows
receiving the earlier background prediction. No use of the target
outcome to route, scale, choose components or fit any coefficient.

Let a be the new ridge log change to Soon including its actual shrinkage
and cap. Use this as an offset. Define columns in log-rate units.

1. Prior ridge minus new ridge, common to all methods, so an older
   linear feature set can still contribute if it generalizes.
2. Earlier Makoto Deep minus the earlier ridge on the same rows. This
   is the actual effect of both archived three-unit chains after
   removing their linear overlap, shrinkage and caps. Substitute the
   earlier CART minus its ridge for the matched tree control.
3. One column per new feature pair, using the main study's stored
   residualized count coefficients. For Makoto use its fixed mix of
   40% Deep, 30% rectified and 30% Geometry on each pair. For CART use
   its matching tree on the same pair. Multiply each by 0.8 before
   transfer. The learned weights replace the uniform sum shrinkage.

Fit one vector for dynamic cells and one for fixed cells, sharing
weights between revised and delayed histories with one half weight
per scenario. No time discounting. The linear control has only column 1.
For attribution also retrain models keeping 1 and 2 only, and 1 and 3
only, for both Makoto and CART. These are diagnostics. The sole
candidate is the complete Makoto transfer. Score the existing new
ridge, CART, mixed model, earlier ridge, CART and Deep as references.

For design X, set w to Soon times exp(a), with y the observed count.
Accumulate b = Xᵀ(y − w) and H = Xᵀ diag(w) X from strictly earlier
out-of-fold forecasts. Use the regularized Poisson quadratic
approximation about the new ridge. Maximize bᵀt − tᵀHt/2 minus

* half the sum of λⱼ(tⱼ − pⱼ)² with λ = 12, 8, 25 and prior centers
  p = 0, 0.5, 0 for columns 1, 2 and each pair respectively
* an additional √Hⱼⱼ × tⱼ for each pair to suppress weak improvements.

Solve by cyclic coordinate maximization under box limits [0,1], to
maximum update below 10⁻¹¹ or fail after 2,000 cycles. The direct
transfer receives partial trust at initialization. Each of the many
pairs must first overcome a one-standard-deviation Poisson noise scale,
a shrinkage heuristic with no significance interpretation. Limit the
total added log change to ±0.35 and the final log correction to ±0.64.
No adjustments after evaluating scores.

## Evaluation

Begin with prior centers for 2004–05. Evaluate 2004–13 for development.
Seal the code, methods, model inputs and development results before
running later years, and wait for the main study's release signal.
Run the new 2014–25 replay in order and then 2026 through 21 December
separately. No fallback to development winners, favorable reporting
scenarios or post hoc variants. Report any mismatch with prior archives.

Always use full-cell count log score including empty exposures.
Divide total paired gains by all events. In 2014–25 use 10,000 paired
resamples of Grid(18) region by two-year fit window blocks, including
empty regions, seed 3. Also enumerate all 6⁶ ordered resamples of entire
two-year windows. For 2026 use the same region procedure and a separate
10,000-draw resampling of seven-day worldwide blocks from 1 January,
retaining the short tail. Never draw individual events. Report the
paired 95% ranges and positive fit window counts against Soon, new
and earlier ridge and CART, the transfer linear and tree controls and
the ablations. Treat as robust in the replay only if, **in both
scenarios**, gain over Soon ≥0.005 and both lower endpoints exceed zero
against Soon and all six ridge and tree references. Require positive
point gains against those same seven references in both scenarios in
2026 to describe replication. A positive gain over the transfer linear
control is necessary for attribution to nonlinear terms. Already used
historical windows cannot supply prospective evidence.
