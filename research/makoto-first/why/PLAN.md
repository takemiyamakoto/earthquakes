# What changed the 30-day comparison in the partial year?

29 December 2026 UTC. A post hoc diagnosis on the earlier
[locked study](../../makoto-horizons/PLAN.md). The two-part Makoto
forecast's 2026 count losses to both ridge references and the earlier
[contribution study](../../makoto-horizons/explain/PLAN.md) are known.
Hash this plan before preparing the new decompositions. No training,
tuning, case exclusion or model selection.

## Sample and checks

Use every archived cell and complete 30-day issue in 2014–25 and
separately in 2026, under both historical reporting assumptions. Retain
the original two-year alignment and label purge. Count every M5+ event
and every empty cell. Recompute the issue-level scores independently
with NumPy. Require agreement with both the per-issue ledgers and
published summaries. Keep all earlier programs, grids and locks read
only. Inputs are revised. Simulated delays perturb only the added
correction and its routing.

## Path from one ridge to the other

Start from the earlier full ridge with its own fitted negative-binomial
probability conversion. Separate these changes in order.

1. Keep its rates but switch to the locked anchor's previous-block
   constant conversion. The resulting probabilities are diagnostic.
2. Shrink dynamic cells' earlier log correction to one quarter while
   holding Soon fixed, then do the same in fixed cells. These disjoint
   changes lead exactly to the saved anchor.
3. Apply the two-part matched ridge to the anchor, then the two-part
   Makoto adjustments in place of the matched ridge. For each step,
   attribute the count score to first and extra **forecast changes** by
   averaging the two possible orders in which predicted first and
   repeat counts could be replaced. The two hybrid means are for
   accounting only.

Also compare Makoto directly to each ridge. For every comparison
decompose count gain by the observed first-event log term, additional
event log term and the common change in expected counts. Independently
isolate each issue's worldwide total term and its spatial remainder.
Compare dynamic and fixed cells and aggregate by the original Soon
30-day expected count in bands below 0.001, 0.001–0.01, 0.01–0.1,
0.1–1 and 1 or higher.

## Alternative scores and concentration

Compute binary log score, Brier loss, the original ten probability bands
and absolute band error per occupied cell alongside count scores. For
an occupied cell only, compute a separate working Poisson log score of
the observed extras using conditional mean (mean − probability) /
probability. These scores have different objectives and no assumption
that they sum to the original count score. Compare high probabilities
on the same cells defined by each reference's original ≥50% forecasts.

Give annual and individual issue differences. Within each reporting
mode and against each reference, find the 2026 best and worst cells,
Grid(18) region-issues, issues and full-period regions by signed total
count score. Report exact cell centers, rates, probabilities and counts.
For 2026 also report concentration within 300 km around the largest
positive and negative cells in their own issues, and show what would
remain on omitting these neighborhoods, issues or regions individually.
An overlapping neighborhood is never removed twice. Treat these as
descriptive influences, never evidence of a physical cause.

For main and partial-year comparisons report paired 95% sensitivity
ranges from 20,000 global issue resamples, seed 3. Hold labels and the
two forecasts together. Use the appropriate sampled denominator.
Tabulate all six prior fitting-period results. The partial year contains
few independent issues and clustering crosses boundaries. These are
descriptive diagnostics, with no replacement of earlier decisions.
