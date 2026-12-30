# Where within the active neighborhood?

30 December 2026 JST. Seventh study, before new comparisons.
A follow-up to the [weekly sequence result](../makoto-local/sequence/README.md).
The existing 2012–26 forecast archive is already known. All new
results are exploratory. Earlier protocols, prior records and their
caches remain untouched. No access to 2027 observations.

## Question and design

Can past earthquake locations resolve which nearby cells will get
the next reports, while leaving the sequence model's total counts
fixed? Test for a persistent spatial alignment around recent origins,
allowing the catalog to contradict that assumption. The hypothesis
is predictive. Any inferred axis is a summary of prior epicenters,
with no interpretation as a unique geological structure.

Use the study six half-strength sequence model, unchanged. Every
midnight UTC issue, 130,392 cells, exactly the same global M5+ target
and disjoint 1, 7 and 30 day intervals restarting each even January.
Primary 24 hours, require replication at seven and 30 days. No
exclusions. Use all complete issues ending by 22 December 2026,
00 UTC. Run the ordinary and delayed scenarios in parallel. Reuse
the previous study's frozen upstream inputs and fitted models.

For each center within 150 km of a reported M4+ origin in the previous
week, assign the center to one origin by highest fixed age, magnitude
and distance weight. Ownership is mutually exclusive. Within each
group of centers multiply the existing sequence means by a bounded
factor, then normalize to their exact original sum. Elsewhere keep
the original means. On past blocks fit a conditional multinomial
likelihood for this redistribution. Groups with no events contribute
identically zero since total expected exposure cannot change. Include
every cell within an occupied training group. Never use issue outcomes
in defining support, features, normalization or the evaluation grid.

Use distance, event and sequence rate contrasts, relative background,
trigger size and age, competing recent origins, location in the same
cell, past M3 activity and the direction of prior M4+ concentration.
Estimate an orientation from the 12 years ending nine days before
the block. Downweight densely reported quarters. No recent swarm
is used to estimate its own historical axis. Weights and model
settings are fixed before evaluation. Read only the archived
1990–2026 catalogs. Use the inherited [delay and revision rules](../residual/TRIGGERS.md)
for recent M4+ data and six hours for M3.5 to 3.99 or 24 hours
below M3.5. Time is origin time, not actual arrival time. Historical
revision and incomplete reporting are unresolved. Fail on absent
files. Missing local reports produce no local support.

## Comparisons and stopping

Use 2012–13 solely to fit the first model. No selection or tuning
by score. Fit on expanding previous complete blocks at each even
January. Freeze one deterministic design with code and training
input hashes before any new 2014–25 scores. Score partial 2026
separately after the main replay. Keep the full Makoto fit, linear
ridge, matching CART, Makoto refits removing the directional inputs
or the M3 input and a quarter-turn orientation placebo at inference.
Use the same training population, penalties by family and fixed
search budget. Also compare with Soon, the earlier two-part, activity,
regional, sequence, sequence ridge and sequence CART controls and
older linear and tree results using aligned scores. No subsequent
feature additions, strength choices or late blends.

Use total count log score including the penalty in every cell,
divided by recorded events for differences. Score a companion
probability using the two-part model's negative log survival per
mean count applied to each new mean, capped at its mean. Compare
Brier and binary log scores and probability bands, missed events
and missed occupied cells at 130, 1,304 and 6,520 ranked cells
per issue. Resolve ties to lower cell number. Report first versus
repeat terms, untouched cells, per-year and regional stability.
Report sensitivity to excluding the busiest region-quarter and each
whole block. Resample paired region-quarters with seed 3 and 2,000
draws and enumerate the 46,656 resamples of six whole two-year
blocks. Scenarios and horizons share observations. No independence
or multiplicity-adjusted claims.

A material count gain requires ≥0.002 nats per event over unchanged
sequence, positive lower 95% bounds under both resampling schemes
against sequence, matched ridge and CART, Soon, activity and selected
regional Makoto, and positive gains against all six in partial 2026.
Require 8/12 years ahead of sequence, a positive change excluding the
busiest region-quarter, total expected within 5% of observed, fewer
misses than sequence at 1% area, no more at 5%, and no degradation
of aggregate Brier or binary log loss versus the unmodified sequence
conversion. Require both reporting modes and all three horizons to
promote. Stop after this experiment, independent companion work,
diagnostics and verification. No change to the operational forecast.
