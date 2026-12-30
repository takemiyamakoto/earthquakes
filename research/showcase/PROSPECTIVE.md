# Prospective replication proposal

**Draft for the project owner. No dates or data have been reserved.** This
document authorizes no downloads, live collection, publication, model
selection or test execution. It leaves the earlier protocols unchanged.

## Question and time boundary

Can the incremental, locked Makoto correction improve Soon in real time?
The proposed first issue is 1 January 2029 at 00:00 UTC. The last label
must end by 1 January 2033 at 00:00 UTC. Use these four years only if the
owner verifies before registration that they are unreserved, unseen and
available. Otherwise choose an entirely future interval of the same length
before any data collection. All historical replays in this folder are
exploratory. The first task for the owner is to decide whether the evidence
even merits replication.

Before enrollment, name **one** primary design from the hashed retrospective
choice. State its exact model file, comparator, level adjustment, geographic
grid, prior data cutoff and software digests. If changing the design, write
and review a new protocol. A retrospective failure does not license promoting
a better-looking seed, subgroup, physical variant or horizon.

## Preflight and publication

* Run an independent dry run on permitted archived records and a synthetic
  real-time feed. Check identical sorted forecast bytes on two machines or
  document a fixed numerical tolerance before signing. Register immutable
  source, versioned input schemas, the scoring binary and all checksums in a
  dated public record with an independent custodian.
* Freeze every parameter, tree, direction, coefficient, map, chosen shrinkage
  and probability conversion before the first issue. Use historical training
  only through the documented cutoff. No inference about reserved samples
  may affect these choices. The running sequence history and 365-day ledger
  may advance according to the signed code. Real-time reporting can differ
  from revised catalogs, so this requires an as-of implementation and a dry
  run before any registration.
* Archive a versioned, depth-free as-of feed of IDs, origin times, latitudes,
  longitudes, magnitudes, arrival times, revision times and deletions. Pin
  provider, query, tolerance at the magnitude boundary and duplicate-ID
  policy. Keep all raw input vintages needed to reproduce each issue subject
  to redistribution terms. Never reconstruct an earlier input by querying a
  later catalog. No test-period GCMT receiver, ocean observation or
  post-event mechanism is eligible as a predictor.
* Close the input at 23:45 UTC. Compute and deposit both grids of expected
  counts and occurrence probabilities, issuance time and digests with the
  custodian before 00:00. Use a UTC time service and authenticated append-only
  records. The issued forecasts are never replaced. The 15-minute gap is a
  declared operational difference from the idealized retrospective study.
  Use observations available at the cutoff only, even for earlier completed
  windows. Never use later revised labels to adjust the issued level.
* On missing recent observations, carry forward the last verifiable inputs
  in both systems, log their age and use the predeclared fallback. If either
  forecast misses publication, substitute the same deposited steady forecast
  for both in that issue. Record every outage. More than 1% missing or stale
  issues at any required horizon makes the result inconclusive. Define a
  stale issue as no successful incremental synchronization in 60 minutes.
  The paired fallback prevents deleting hard periods.

## Outcomes and inference

Use all 130,392 existing equal-area cells. Count USGS ComCat earthquakes of
reported magnitude ≥5.0, all depths, at a single fixed catalog vintage 180
days after the endpoint. Preserve origin, coordinates and reported magnitude,
drop depth, count each preferred ID once and use the provider's canonical
merged ID. Exclude events not classified as earthquakes. Test the primary
24-hour forecasts and required 7- and 30-day forecasts, each beginning at
00:00 UTC and advancing by its own horizon from January 1 in 2029 and 2031.
Purge each two-year tail. Include empty periods and every cell.

Compare the two deposited count grids with the paired score
Σ[y log(μnew/μSoon) − μnew + μSoon] / Σy. Use the exhaustive grid. Assess
binary occurrence with Brier loss and the same prespecified probability
bands in [the retrospective methods](METHODS.md). Use no tuning, annual
interim verdicts or optional stopping. A custodian should release scores
once after reconciliation of IDs at the fixed vintage. Technical monitoring
during the study must not expose scores to developers or trigger a refit.

Use the paired 2,000-draw Grid(18) by 91.3125-day block bootstrap, fixed
seed 3, and disclose effective event counts and dependence across blocks.
Require all of the following for a useful improvement.

* Daily gain ≥0.005 nats/event with a positive lower 95% bound, a positive
  gain in at least three of four years and three of four longitude sectors,
  and a positive gain after removing the busiest geographic quarter.
* Weekly gain ≥0 and monthly gain ≥−0.005. Daily expected total within 5%
  of observations, Brier at most 1.002 times Soon and added absolute band
  error at most 0.02 per occupied cell.
* To make a Makoto-specific claim, additionally deposit matched ridge and
  boosted-tree predictions at every daily issue and require positive lower
  95% bounds against **both**. These gates form a conjunction. No endpoint
  can substitute for another. Report the complete set, including failures.

Before approval, estimate power from pre-cutoff historical space-time blocks
with a declared effect-size grid and realistic outages. Four years may lack
power to separate small increments, particularly after clustering. Any
revision of sample duration must precede enrollment. Keep exploratory
first-arrival, deep-slab and sequence analyses separate from the decision.
These results could establish reproducible forecast improvement under the
specified feed and scoring conventions. Causation and individual-event timing
would remain open questions.
