# Do the same bends help a complete linear fit?

**Adding the original Makoto bends to ridge lowered the 2014–25 score
at all three horizons under every common strength schedule.** Each
paired range for that increment included zero. This exploratory replay
provides no reliable evidence of added skill from those bends.

The [nested control](HINGES.md) keeps all twelve linear features from
the old showcase and adds just the rectified terms that Makoto Learn had
already proposed. For each new block it refits all coefficients from
scratch on all eligible **earlier** rows. It keeps the same amount of
shrinkage on each term. This measures adding the bends with a joint
refit. Correlated hinge features can also change the effective penalty
on existing directions.

## Development

Across 2004–13, using the original ridge strength schedule for both
models gave the following paired results, all in nats per M5+ event.

| Horizon | Events | Ridge vs Soon | With hinges vs Soon | Increment [95% time blocks] |
| --- | ---: | ---: | ---: | ---: |
| Day | 20,119 | +0.000299 | +0.000408 | +0.000109 [−0.000571, +0.000931] |
| Week | 20,058 | −0.003573 | −0.002776 | +0.000797 [−0.000304, +0.001921] |
| 30 days | 19,884 | −0.001969 | +0.000068 | +0.002036 [+0.000033, +0.004212] |

The small daily increment reversed to −0.000027 under the archived
rectified strength schedule. [All four schedules](develop.json) include
both half and full strength. The monthly relative improvement starts
from a loss against Soon. The ranges use 2,000 paired draws of worldwide
91.3125-day bins, retaining cross-region dependence within a bin.
No adjustment for multiple diagnostics. This test never selects a model.

## Forward replay, 2014–25

The [forward results](replay.json) use the same comparison after the
[main choice](../results/choice.json) was locked. At the archived ridge
strengths, the daily model with bends still improved on Soon. Its two
longer horizons lost ground. All entries are nats per M5+ event.

| Horizon | Events | Ridge vs Soon | With hinges vs Soon | Increment [95% time blocks] |
| --- | ---: | ---: | ---: | ---: |
| Day | 20,821 | +0.001516 | +0.001000 | −0.000516 [−0.001261, +0.000107] |
| Week | 20,761 | −0.002002 | −0.002445 | −0.000443 [−0.002370, +0.000925] |
| 30 days | 20,550 | −0.001234 | −0.002830 | −0.001596 [−0.003407, +0.000141] |

### How much of the daily gap did the bends explain?

Start with the archived ridge model and move to the original Makoto
model in three steps. The daily losses below sum to the original
14.28-nat difference across all 20,821 events.

1. Keep ridge's twelve slopes and strength schedule. Adding the bends
   and refitting every coefficient lost **10.75 nats**. Of that loss,
   10.60 came in 2022–25. At common half and full strength the paired
   changes were −0.000393 and −0.000931 nats per event, respectively.
2. Replace those slopes with the two sampled affine directions, retaining
   the bends and ridge strength schedule. The change cost **3.09 nats**.
3. Switch to the original Makoto strength schedule. The cost was
   **0.44 nats**. The daily gap persisted with strengths held equal.

The [archived affine control](README.md) takes the opposite path, changing
the linear basis first. That costs 10.56 nats before the hinges are added.
The two decompositions cannot be combined. They show that compression
and the bends interact. The bends overlap with linear terms and every
change of basis alters the joint fit and its effective regularization.
The share assigned to each step depends on its order. These differences
on previously studied years cannot establish which mechanism caused
the loss or how future Makoto searches will perform.

At seven days, switching just the original Makoto fit from ridge's
strength schedule to its own cost 44.94 nats, more than the observed
32.91-nat gap. This explains the reversal at fixed strength in the
archived comparison. Adding bends to the full linear model still lost
0.000461 and 0.001496 nats per event at common half and full strength.
At 30 days those losses were 0.001146 and 0.003080. The development
improvements failed to carry forward.

## Separate 2026 extension

Through 21 December, the [additional replay](extension.json) reversed
the daily comparison. The model with bends gained +0.013874 nats per
event over Soon on 1,971 events. It gained +0.001661 over ridge
[+0.000397, +0.003088]. The two archived schedules agreed at each
horizon. The weekly and 30-day scores still fell short of Soon by
0.001051 and 0.001000 nats per event. The daily range draws on just
four time blocks in one previously inspected year. It cannot establish
that the reversal will persist.

## Reproduce

Use the same environment and archived inputs as [the audit](README.md).
The solver uses the capped Poisson objective and fixed initial Hessian
from [the previous Rust fit](../../showcase/src/fit.rs). It checks the
matched ridge fit against the archived coefficients, objective, label
count, expected count and forward gain. The 15 development fits matched
all original coefficients within 2.25 × 10⁻¹⁴. Matrix reductions can
vary slightly across machines. The test rejects any coefficient
discrepancy larger than 10⁻⁷.

```sh
export VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1
python3 -B research/residual/diagnosis/hinges.py develop
python3 -B research/residual/diagnosis/hinges.py replay
python3 -B research/residual/diagnosis/hinges.py extension
```

The optional `--record` flag writes the original stage result once.
Otherwise the script refits and verifies numerical agreement.
