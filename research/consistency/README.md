# Does fine depth geometry win year after year?

**Direction does, by an amount too small to use.** Real depths beat shuffled ones at
predicting the direction of follow-ups in 8 of 10 years from 2014 to 2023. The gain was
+0.000051 nats per follow-up, a twentieth of the 0.001 set in advance as worth having. It
lost one follow-up from the top five tiles and found none. Distance and the full map did not pass.

[Replication](../../docs/replication.md) ended on a puzzle. Direction beat all 999 shuffles in
2024 and none in 2025. This study ran the same frozen models on ten earlier years, with
nearly five times as many follow-ups. The [plan](PLAN.md) was written before any of these
scores was computed.

## Ten years instead of two

Each year was forecast before it entered the fit. The gain is in natural log probability per
case, real depths minus the mean of 199 tight shuffles, 2014 to 2023.

| Part | Cases | Gain | 95% range | Years ahead | Consistent | Worth having |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| Direction of follow-ups | 3,913 | +0.000051 | [+0.000006, +0.000098] | 8 of 10 | Yes | No |
| Distance of follow-ups | 3,913 | +0.000040 | [-0.000017, +0.000099] | 6 of 10 | No | No |
| Full map | 30,624 | +0.000592 | [-0.000603, +0.001953] | 8 of 10 | No | No |

The direction result is narrow. Three parts were tested, and the 98.3% range that allows for
this is [-0.000004, +0.000107]. It does hold when the earthquakes are grouped in other ways,
and from 2005 to 2023 direction was ahead in 17 of 19 years, though the model gave it a tenth
of its strength before 2014. These [extra checks](results/sensitivity.json) were chosen after
the result was seen. The best 10 of 1,043 groups hold 86% of the gain.

Results against the original shuffles are almost identical. The quadrant-only fit, which has no fine
geometry, gained nothing on any part, as it should.

## Why 999 wins became none

**Counting beaten shuffles overstates how sure we can be.** The shuffled models learn almost
nothing about direction, so they nearly all make the same forecast. Real depths then beat all
of them or none, depending on the sign of one small number.

| Part | Sampling error over spread among shuffles | Years at 95% or more | Years at 5% or less | Flips |
| --- | ---: | ---: | ---: | ---: |
| Direction | 25 times | 8 | 2 | 4 |
| Distance | 4 times | 3 | 2 | 0 |
| Full map | 6 times | 6 | 2 | 2 |

Direction gave an extreme verdict in all ten years, and it reversed four times. The annual
gain in 2024 (+0.000071) and in 2025 (-0.000041) are each about one sampling error
or less from zero and from the ten-year mean. **The reversal needs no special explanation.** The outer ring, blamed
before, gained +0.000130 [-0.000073, +0.000343] over the ten years.

A rank answers whether the real assignment is unusual on one set of earthquakes. Whether it
would win on the next set needs the sampling error. At this size, 80% power takes about
6,500 follow-ups, or 17 years. A test on 2027 alone could not settle it.

## Default depths

The split at 10 km, seen in 2024-25, also appears in the earlier years.

| Part | Outcomes at exactly 10 km | Years ahead | Other outcomes | Years ahead |
| --- | ---: | ---: | ---: | ---: |
| Direction | -0.000086 [-0.000154, -0.000015] | 3 of 10 | +0.000141 [+0.000074, +0.000207] | 9 of 10 |
| Distance | -0.000033 [-0.000087, +0.000020] | 3 of 10 | +0.000089 [+0.000004, +0.000175] | 4 of 10 |
| Full map | -0.001477 [-0.002403, -0.000526] | 2 of 10 | +0.002160 [+0.000548, +0.003895] | 9 of 10 |

Default depths are left out when the geometry is fitted. The pattern suggests that it moves
probability toward earthquakes that will also get a measured depth. That may reflect how depths are
reported as much as where faults are. It cannot improve the forecast as it stands, because
nobody knows in advance which kind an earthquake will be.

## What follows

The plan called for stopping only if no part passed. Direction passed, so what follows is a
recommendation based on its size.

Stop adding variants of fine depth geometry and scoring them on 2024-25. Two years cannot
tell variants apart when their differences are this small, and the gain on offer is negligible.
Report a gain with its sampling error over many years, and use shuffles only as the baseline
to subtract.

All years here were used in earlier studies, and the design was chosen after seeing 2024-25, so
this is exploratory. Fitted surfaces establish no cause, hazard or future event time.

## Reproduce

The run needs the historical archives that Replication lists. It stops unless every shared
forecast matches the frozen digests and all 400 sets of coefficients equal the frozen ones.
The report stops unless the 2024-25 scores equal those on record.

```sh
ATLAS_THREADS=8 cargo run --release --locked
export PYTHONDONTWRITEBYTECODE=1
p=../../.cache/loading/py/bin/python   # any Python with NumPy
$p report.py                           # results/summary.json
$p sensitivity.py                      # results/sensitivity.json
$p -m unittest test_report
cargo test --release --locked
```

Yearly scores for all 21 years are in [summary.json](results/summary.json).
