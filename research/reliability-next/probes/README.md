# Did removing outcomes change an earlier forecast?

[Plan](PLAN.md) · [Probe](probe.py) · [Recorded checks](result.json) · [Hashes](SHA256SUMS)

**No differences were detected** across 338,830 cell, issue and
reporting-scenario combinations, including 217,302 dynamic rows. All
30 training traces used only completed blocks. All 30 probability fits
matched the archived parameters and rejected all 60 invalid histories.
The record's `distinctTargetsRemoved` counts 4,862 event labels across
the 60 horizon–issue pairs, counted once across reporting scenarios.
An earthquake may occur in the target window of more than one horizon.

The first two complete issue dates starting in each year from 2004
through 2013 were fixed before running the probe. At 1, 7 and 30 days
this yields 60 issue–horizon combinations, each with the revised and
simulated delayed inputs. For every issue we tested every dynamically
routed cell and every 127th grid index, taking their union before
observing outcomes.

For each run, discard every target catalog origin from issue time onward
in an in-memory copy. Clear target counts and occupancy in that issue's
ledger, recent rows, dynamic records and sampled static summaries.
Recompute the dynamic routing and feature array using the historical
forecast grids, then pass the compacted samples through the actual
training-sample readers and correction code. Preserve global cell IDs
through every spatial computation. Compare bytes of the predicted
multipliers, counts and chances for the selected model, matched ridge
and CART. The per-case SHA-256 also covers the input vectors, cell IDs,
exposures and earlier model multipliers. Both cases must agree with the
archived feature tape. The same procedure exercises the delayed gate.

A separate trace passes two rows per real training block through the
model's training accessors. It fails on any non-earlier block request,
on missing prefix blocks or on overlapping target windows. For each
scenario and refit year, the probability fit must reproduce the saved
parameters exactly from preceding histograms alone. Injecting a current
or future two-year histogram must fail. Later keys are simulated without
reading future data files.

This checks inference and training access, conditional on the archived
predictors, upstream grids and fitted rules. It does not rerun the
catalog processing, fit the count learner again, validate as-of input
availability or rule out all forms of look-ahead. Deleting outcomes does
not remove recent reports from the predictor history.

After the [main study](../PLAN.md) development run, with its original
Python, NumPy, SciPy, zstd and caches, run from the project root without
Python optimization. The probe runs in one process and compares existing
records without overwriting them.

```sh
python3 -B research/reliability-next/probes/probe.py
(cd research/reliability-next/probes && shasum -a 256 -c SHA256SUMS)
```
