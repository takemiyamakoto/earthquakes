# Did the new 30-day model fix September's miss?

**The new Makoto model beat all three ridge forecasts in partial 2026.
Its incremental win over the new matched ridge depended on May 31.**
That issue supplied more than the full gain in both reporting scenarios.
The previously identified September cell still lost to all three ridges.

This is a [post hoc diagnosis](PLAN.md) after the [choice](../results/choice.json)
and [results](../results/extension.json) were known. It includes all
130,392 cells and 1,839 reported M5+ events over eleven complete 30-day
issues from January 1 through November 26 UTC. Simulated delays affect
the added correction on revised upstream grids. Both scenarios score
the same outcomes.

## Where the gains came from

Each row starts at the reference forecast. First move to the geometric
blend of the previous two-part Makoto mean (60%) and the earlier full
ridge mean (40%). Then apply the new state ridge. Finally add the
nonlinear terms from Makoto Learn. Both state models use the locked
half strength. Entries are changes in **total count log score** in
nats, with rounding. A dash means that step has already been reached.

| Reports | Reference | To blend | To state ridge | To state Makoto | Total | Issues won |
|---|---|---:|---:|---:|---:|---:|
| Revised | Earlier full ridge | −1.013 | +0.353 | +1.713 | +1.053 | 6/11 |
| Delayed | Earlier full ridge | +0.751 | +0.280 | +1.660 | +2.691 | 6/11 |
| Revised | Previous two-part ridge | +3.280 | +0.353 | +1.713 | +5.345 | 8/11 |
| Delayed | Previous two-part ridge | +2.437 | +0.280 | +1.660 | +4.377 | 8/11 |
| Revised | New state ridge | — | — | +1.713 | +1.713 | 5/11 |
| Delayed | New state ridge | — | — | +1.660 | +1.660 | 5/11 |
| Revised | Previous two-part Makoto | +5.168 | +0.353 | +1.713 | +7.234 | 9/11 |
| Delayed | Previous two-part Makoto | +4.288 | +0.280 | +1.660 | +6.228 | 9/11 |

Most of the improvement over the previous Makoto came from the
starting blend. The last column of gains before the total isolates
the new nonlinear adjustment on a common baseline. Both new forecasts
inherit previous Makoto information.

## What happened in cell 49330?

The [earlier diagnosis](../why/README.md) identified this cell near
14.343° S, 165.774° E on September 28. It recorded 12 events.
Soon's rate was 2.913 times steady, below the threefold threshold
for the elevated state. Both reporting conditions gave the same means.

| Forecast | Expected count |
|---|---:|
| Earlier full ridge | 0.002377 |
| Previous two-part ridge | 0.002287 |
| Previous two-part Makoto | 0.001892 |
| Starting blend | 0.002073 |
| New state ridge | 0.002061 |
| New state Makoto | 0.002016 |

The blend recovered 1.094 nats here over the previous Makoto.
The state ridge adjustment then lost 0.071 and the new nonlinear
terms lost another 0.263. The net recovery of **0.759 nats** accounted
for 10.5% of the revised improvement and 12.2% with delays. The new
model still lost 1.975, 1.514 and 0.263 nats to the three ridges,
respectively.

## How sensitive was the result?

Figures below are gains over each reference in nats **per remaining
event**. Each omission stands alone. The focal-cell check removes
only its September 28 contribution. The issue check removes that date's
entire worldwide issue, including 207 recorded events. The largest absolute change
can be a loss. The final column instead removes the largest win.

| Reports | Ridge | All | Without focal cell | Without Sep 28 | Without largest absolute change | Without largest win |
|---|---|---:|---:|---:|---:|---:|
| Revised | Earlier full | +.000573 | +.001658 | +.002905 | +.002905 Sep 28 | −.001129 Aug 29 |
| Delayed | Earlier full | +.001463 | +.002554 | +.004169 | +.004169 Sep 28 | −.000278 May 31 |
| Revised | Previous two-part | +.002907 | +.003754 | +.005313 | +.000824 May 31 | +.000824 May 31 |
| Delayed | Previous two-part | +.002380 | +.003224 | +.004488 | +.004940 Apr 1 | +.000728 May 31 |
| Revised | New state | +.000931 | +.001082 | +.001859 | −.000552 May 31 | −.000552 May 31 |
| Delayed | New state | +.000903 | +.001053 | +.001826 | −.000580 May 31 | −.000580 May 31 |

Against the new ridge, May 31 supplied 2.629 / 2.623 nats on 178
events. Removing this issue leaves losses of 0.916 / 0.963 nats.
The older two-part ridge comparison survives even the largest win's
removal. All omissions are descriptive. The [locked decision](../results/verdict.json)
still includes every issue. The state model trailed the previous
Makoto on 30-day counts in 2014–25. This short extension cannot
establish reliable superiority.

## Reproduction

The [machine-readable record](results.json) includes every issue's
gain against Soon, the focal means, component gains and omissions.
The portable arithmetic check uses the parent study's lock and
extension summary. Run from the repository root.

```sh
w=research/makoto-first/reversal
python3 -B "$w"/checks.py
(cd "$w" && shasum -a 256 -c SHA256SUMS)
```

For a full replay use the [same local archives](../RUN.md) and the
[audit decoder](../audit/issues.py). No fitting is required.

```sh
unset PYTHONPATH
export VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1
export OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
.cache/loading/py/bin/python -B research/makoto-first/reversal/compute.py
```

All eleven full-grid mean totals and gains match the stored issue
tapes and published aggregates within 8.7 × 10⁻¹¹. The three earlier
means in the selected cell match the prior diagnosis within 10⁻¹³.
