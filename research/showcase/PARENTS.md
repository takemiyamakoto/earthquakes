# Reconciling the two raw ETAS counts

**The historical sampler and Outlook used different trigger cutoffs.**
The archive kept reports of magnitude 4.95 through just below 5.0 as possible
parents. Outlook used 5.0. Both used 5.0 for the events being scored. Removing
the extra parents from the archive leaves a maximum absolute log difference
of **0.00003165** across all 1,010,793 archived rows, rounded upward. This is
a post hoc implementation check. The fitted models, outcomes, sample weights
and selection rule stay fixed.

## A large discrepancy in one control

The 2002–2003 daily block has a control at 31.781° N, 115.478° W, cell 99358,
on 2003-02-12 UTC. It is zero-based archive row 6852, in chunk 408.
At 10:34:04.830 UTC on February 7 the catalog reported M4.99 at 31.628° N,
115.511° W (ID `ci9886485`). This one earlier report accounts for almost
the entire difference.

| Expected events in the cell over 24 hours | Count |
| --- | ---: |
| Archived sampler | 0.00462551500665 |
| Contribution from that M4.99 report | 0.00453330217115 |
| Archived count with that contribution removed | 0.00009221283551 |
| Raw Outlook ETAS grid | 0.00009221270739 |

The census-to-archive log ratio changes from −3.915245 to approximately
−0.00000139 after accounting for the parent. The cell is a weighted
integration draw. Its large ratio alone says little about overall accuracy.

## Initial direct grid checks

The retained [report](parents.json) decodes the first channel of the
compressed raw census before level adjustment. These checks cover 1,291
issues and 70,470 archived rows, including repeat draws. The first three
complete blocks agree with the independently accumulated
[Rust audit](src/compare.rs) on the event counts, affected-log count above
10⁻⁵, event log term, weighted expectation difference and largest discrepancy.

| Block | Days | Issues | Rows | Max absolute log ratio | After subtraction |
| --- | ---: | ---: | ---: | ---: | ---: |
| 2000–2001 | 1 | 731 | 19,901 | 0.338655 | 0.00001480 |
| 2000–2001 | 7 | 104 | 19,866 | 0.244156 | 0.00000983 |
| 2000–2001 | 30 | 24 | 19,719 | 0.550746 | 0.00001078 |
| 2002–2003, first 432 issues | 1 | 432 | 10,984 | 3.915245 | 0.00001394 |

Across those rows, 18 residuals exceed 10⁻⁵ after subtraction, down from
106. Small remaining differences are consistent with interpolated versus
direct kernels, numerical rounding and the sampler's tiny additional
background weights. This test does not identify each rounding contribution.

## Trigger contributions across all 42 historical blocks

The three fixed historical catalogs contain 68 reports in the disputed
interval. [parents.py](parents.py) independently computes their contributions
on the original six-control sample in **every** even-year block from 2000
through 2026. This section isolates the threshold effect without requiring
a completed census. A touched row received positive mass. Hit rows count
each recorded event once, including repeated cell-issues. The periods
overlap across horizons and end before 2026-12-22 UTC.

| Days | Rows | Touched rows | Touched hits / all hits | Event log change | Expected change, sampled | Expected change, integrated |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 338,989 | 6,073 | 957 / 48,427 | −21.7262 | −17.3007 | −16.0202 |
| 7 | 337,897 | 6,204 | 948 / 48,271 | −21.1806 | −18.3330 | −18.1196 |
| 30 | 333,907 | 6,063 | 926 / 47,701 | −20.6679 | −17.2370 | −18.7400 |

Let A be the archived raw ETAS count, P the extra parent contribution,
B = A − P and C the census count. The report's `threshold` compares B to A,
`census` compares C to A and `residual` compares C to B. The last two fields
only cover the indicated verified grid prefixes. For each comparison of U
to V, `hitLog` sums log(U/V) over events. `expected` sums w(U − V) using
the original importance weights w. The rightmost column is the negative
of `allCellsParentMass`, obtained by summing each disputed parent's spatial
kernel and temporal weights over all issued windows. It isolates the
same cutoff under full exposure. Differences between sampled and integrated
expectations reflect finite control sampling. A separate check using
analytic retained kernel mass and the difference in Omori survival between
the first eligible issue and the final window end agreed within 1.25 × 10⁻⁸
relative error across the 42 blocks.

Subtracting the sampled expected change from the event log change and
dividing by the event count yields −0.0000914, −0.0000590 and −0.0000719
nats per event for the three horizons. These values reconcile conventions.
They are unsuitable as evidence for selecting a different cutoff. The
largest threshold-only daily change is a 9.44039 absolute log ratio on
the 2004-06-16 control at cell 99898. The full check below includes that control.

## Complete census audit

After all grids became available, the [extended audit](parents-all.json)
independently compared all 42 blocks against the Rust diagnostics. Across
11,577 issues it read every original event and control row, including
repeats. Residual gain compares the census to the adjusted archived value
on the original weighted sample. It includes the expected-count penalty.

| Days | Issues | Rows | Max absolute log ratio | After subtraction | Residuals above 10⁻⁵ | Residual nats/event |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 9,852 | 338,989 | 9.440386 | 0.00003165 | 355 | −3.65 × 10⁻⁸ |
| 7 | 1,402 | 337,897 | 6.770342 | 0.00002455 | 97 | −9.02 × 10⁻⁹ |
| 30 | 323 | 333,907 | 2.839445 | 0.00001960 | 16 | −1.45 × 10⁻⁸ |

The largest remaining difference is on 31 January 2005 in cell 70163.
No disputed parent contributed there. The two implementations give
0.0013952549 and 0.0013952107 expected events. This bounds the observed
residual on the archived sample. It cannot establish an error bound for
unsampled cells.

## Reproduction

The tool needs only Python 3.11+, `zstd`, the [pinned inputs](inputs.json)
it reads and the relevant raw grids. It checks the source hashes, uses
the parameters trained through each window start, and reconstructs the
[original distance lookup](../next/src/engine.rs) with binary32 interpolation
on 1,024 steps. Each parent's truncated kernel is normalized to its retained
mass. Its Omori increment covers the issue horizon and includes only
origins in [T − 3650 days, T). The [archive lookup](../next/src/trial.rs)
and [Outlook catalog filter](../outlook/src/study.rs) specify the two cuts.
The code never fits a parameter or changes a grid.

Verify the retained report from the repository root.

```sh
python3 research/showcase/parents.py --check
```

With every census chunk present, check the complete report separately.

```sh
python3 research/showcase/parents.py --all-grids --check
```

The reader rejects incomplete chunks and checks the Rust audit for each
complete block when that audit is available. Large raw-grid files remain
local. Omitting `--check` prints the reconstructed report to standard output.

## A separate Next discrepancy

On stored feature rows, one Next control exceeded a 10⁻⁵ absolute log
difference. In cell 105405 on 25 February 2007 the archived 30-day count
was 0.00250107, versus 0.00252202 rebuilt. Its contribution to the weighted
expected count changed by 0.000770. No target count changed.

The [post hoc diagnostic](verify_split.py) found two possible splits.
At node 7 of tree 99 in forest 2, counting from zero, the new split uses
the time since an M5+ within 100 km. Its cutoff is about 1,097.62 days.
An alternative uses the presence of such an event in the last 1,095 days
and reverses the leaves. Both features were available during training.
The partitions agree on every one of the 688 earlier rows reaching
this node, including 411 retained by the random draw. Of 1,948 later rows
at the node, only this control, with age 1,097.35 days, changes leaves.

The change in leaf value divided by four reproduces the 0.0083415 log
difference. The [alternate route](results/split.json) exactly recovers the
archived output. The original tree is unavailable. This is a plausible
explanation for the one control, with no change to a fit or score. Rebuilt
sequence features cause other differences in Next, recorded separately
in [the reconciliation](results/reconciliation.json).

## Two Soon control rows at a tree boundary

[Direct traversal](results/boundaries.json) reproduces the two Soon
raw counts above the 10⁻⁵ threshold exactly at binary32 precision without
the forest memoization. Both were integration controls at cell 84019,
on 31 January and 2 March 2006. In each sequence variant the reconstructed
smoothed local magnitude excess (feature 18, counting from zero) was
0.36727115063685556. Its archived value of 0.3672711506368555 matched
the split threshold. The difference of one binary64 step changes the leaf
and raises the log rate by about 0.000756. The other features stayed on
the same sides of their splits. The 2006–07 monthly sampled difference
was −1.90 × 10⁻⁸ nats/event. Neither row was in the 2014–25 replay.
