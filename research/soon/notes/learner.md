# Learner: the last stage of the short-horizon forecast

Working notes for the coordinating session. Every score is on 2000-2013. Nothing from 2014
or later was scored or read. Gains are nats per event of the full pipeline, level included,
over the next.md design on the same cells, with 95% ranges.

## Verdict

**The forests are close to as good as they get on these 20 features.** I tried 28 designs.
The best gained 0.002 at 1 and 7 days, where the finished design gains 0.130 and 0.096 over
live ETAS.

| Design | 1 day | 7 days | 30 days | Decision rule |
| --- | ---: | ---: | ---: | --- |
| `joint`, production code | +0.0017 [−0.0002, 0.0036] | +0.0019 [−0.0007, 0.0042] | **+0.0056 [0.0023, 0.0091]** | **not met** |
| `joint`, bench, other seeds | +0.0019 [0.0001, 0.0038] | +0.0019 [−0.0005, 0.0041] | +0.0059 [0.0027, 0.0093] | met by a hair |
| wide blend, 48 forests (52 at 7 days), bench only | +0.0017 [0.0007, 0.0028] | +0.0015 [0.0004, 0.0027] | +0.0033 [0.0016, 0.0050] | met |
| eight tree shapes, 32 forests, bench only | +0.0010 [0.0001, 0.0020] | +0.0005 [−0.0005, 0.0015] | +0.0017 [0.0003, 0.0032] | met by a hair |

- `joint` was named as the final candidate before it was scored. Whether it meets the rule
  at 1 day depends on which seeds are drawn, so I count it as not met.
- The wide blend meets the rule at every horizon, but I chose its members after seeing their
  scores and left out runs that had lost or added nothing. Its gain is about 1.5% of the
  finished design's, for twelve times the forests.
- With 28 tries, a range just above zero is expected by luck. The 30-day gain of `joint` is
  too far from zero for that.

**Recommendation.** Take `joint` for 30 days. At 1 and 7 days it did no harm but is not
proven, so use it there only for the sake of one design at all horizons. Look for the next
gain in the physics or in new features, not in the learner.

## A correction to the brief

The brief said that window b-1 only decides when to stop. The baseline already does more.
`trees::fit` finds the number of trees on b-1 and then runs `boost` again on
`train.iter().chain(check)`, every earlier window with b-1 included. So item 1 was already
in the design. Leaving b-1 out (`stale`) loses 0.0023 [−0.0005, 0.0052] at 1 day and 0.0053
[−0.0001, 0.0116] at 7 days, which is about what that refit is worth.

## How trials work

A forest trained on windows before o and read on window o after every 25 trees gives the
forecast of o for any number of trees, and also the stopping curve that window o+1 may use.
So one fit per window and seed scores every stopping rule. Everything but the trees comes
from the cache.

```sh
soon-learner bench 7 base reseed base+pool       # + averages the logs of runs
soon-learner cross 7                             # physics that `cross` needs
soon-learner shift 7                             # physics that `phases` needs
soon-learner small 7                             # physics that `small` needs
soon-learner dev 7 lean chosen joint             # the final candidate, production code
```

## 1. Stopping and the newest window

Rules were compared on `base` alone, before any other run was scored. **Rolling** was chosen
and then held for everything below.

| Number of trees for window b | 1 day | 7 days |
| --- | ---: | ---: |
| shared: best for the four forests' average on b-1 | −0.0000 [−0.0005, 0.0005] | −0.0002 [−0.0010, 0.0007] |
| the same, times events before b over events before b-1 | −0.0014 [−0.0030, 0.0003] | −0.0004 [−0.0024, 0.0017] |
| **rolling: best over every earlier window, summed** | +0.0007 [−0.0004, 0.0017] | +0.0002 [−0.0009, 0.0012] |
| rolling, by trees per training event | −0.0024 [−0.0047, −0.0000] | −0.0041 [−0.0075, −0.0007] |
| no stopping, always 400 | −0.0086 [−0.0119, −0.0053] | −0.0157 [−0.0218, −0.0096] |

The best number of trees does not grow with the number of training events, so scaling it up
hurts. Stopping on b-1 alone is noisy (75 to 300 trees at 1 day, 50 to 175 at 7 days) but
costs almost nothing, because the curves are flat near their peak. At 30 days rolling gives
+0.0019 [0.0000, 0.0039].

**Luck of the seeds.** Four other seeds give +0.0004 [−0.0008, 0.0016] at 1 day and −0.0002
[−0.0012, 0.0008] at 7 days. A difference near 0.001 means nothing.

## 2 to 5. Rows, features and settings

All with the rolling rule. Blanks were not run.

| Run | Change | 1 day | 7 days | 30 days |
| --- | --- | ---: | ---: | ---: |
| shallow | depth 3 | +0.0003 [−0.0009, 0.0015] | −0.0009 [−0.0026, 0.0006] | |
| deep | depth 5 | +0.0006 [−0.0006, 0.0018] | +0.0012 [−0.0001, 0.0026] | |
| slow | rate 0.025, up to 800 trees | +0.0006 [−0.0003, 0.0017] | +0.0001 [−0.0015, 0.0014] | |
| fine | leaf 10 | +0.0008 [−0.0002, 0.0019] | +0.0002 [−0.0011, 0.0015] | |
| coarse | leaf 75 | +0.0003 [−0.0009, 0.0014] | +0.0003 [−0.0013, 0.0017] | |
| places | trees draw areas by quarter, not rows | +0.0006 [−0.0009, 0.0020] | −0.0015 [−0.0034, 0.0002] | |
| fade 4 | rows lose half their weight in 4 years | −0.0007 [−0.0033, 0.0018] | −0.0007 [−0.0028, 0.0013] | |
| fade 8 | in 8 years | +0.0008 [−0.0008, 0.0024] | +0.0001 [−0.0014, 0.0017] | |
| phases | rows issued on all seven days, weight 1/7 | | −0.0001 [−0.0045, 0.0039] | |
| cross | log count and learned growth from the other horizons' physics | −0.0025 [−0.0057, 0.0001] | −0.0037 [−0.0062, −0.0011] | |
| apart | cross, as differences of log counts only | +0.0008 [−0.0010, 0.0025] | −0.0003 [−0.0022, 0.0014] | |
| pool | rows of all horizons, weight 1/3, horizon as a feature | −0.0013 [−0.0044, 0.0018] | +0.0003 [−0.0047, 0.0047] | +0.0055 [−0.0008, 0.0115] |
| leveled | physics level-corrected before the trees see it | +0.0001 [−0.0027, 0.0026] | −0.0017 [−0.0052, 0.0017] | −0.0006 [−0.0062, 0.0052] |
| total | growth with its fitted overall factor | +0.0012 [−0.0004, 0.0028] | +0.0002 [−0.0022, 0.0025] | −0.0013 [−0.0045, 0.0019] |
| no growth | growth removed | −0.0007 [−0.0042, 0.0034] | +0.0010 [−0.0016, 0.0039] | +0.0010 [−0.0020, 0.0041] |
| total apart | `total` and `apart` | +0.0009 [−0.0011, 0.0028] | −0.0004 [−0.0034, 0.0022] | |
| small | M4.8 and M4.9 earthquakes as targets too | −0.0038 [−0.0064, −0.0011] | −0.0035 [−0.0067, −0.0008] | −0.0052 [−0.0090, −0.0014] |
| base+reseed | eight forests | +0.0008 [−0.0003, 0.0018] | +0.0002 [−0.0007, 0.0010] | +0.0017 [0.0001, 0.0033] |
| base+phases | average of both | | +0.0012 [−0.0009, 0.0033] | |
| base+pool | average of both | +0.0015 [−0.0004, 0.0034] | +0.0018 [−0.0006, 0.0041] | +0.0059 [0.0028, 0.0093] |

- **More issue times do not help** (item 2). With all seven phases the forests overfit
  later but do no better at their peak on average. The rows repeat the same earthquakes. I
  did not extend this to 1 or 30 days.
- **Smaller earthquakes hurt**, although they add about two thirds more hits and a feature
  tells the sizes apart. The loss at 1 and 7 days is mostly in 2006 and 2008. Probably M4.8
  and M4.9 are recorded in somewhat different places from M5+. I did not test that.
- **The other horizons' view adds nothing** (item 3), in either form.
- **Settings are flat** (item 4). Nothing in the grid moved a score by more than 0.0015.
- **Sharing rows between horizons helps at 30 days** (item 5), once averaged with that
  horizon's own forests.

**Why there is little left.** Refitting the size of the finished forests' corrections on the
years they forecast gives a slope of 0.90 at 1 day and 0.92 at 7 days, where 1 is right.
Split into fifths by any single feature, recorded over expected stays within about 10% of
its overall value, which the level step corrects.

## A flaw to watch: "learned growth" changes meaning

`cross` lost most in 2012 (−0.029 at 7 days). The inputs were sound: log counts correlate at
0.996 in every window. The likely cause is learned growth, feature 14, which `cross` takes
from the other horizons too. It is computed with the pace fitted before each window, and
that pace is poorly determined, so its zero moves. Without the growth columns (`apart`) the
2012 loss is gone. Mean over control cells, weighted by expected count:

| Horizon | 1996 | 1998 | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 | Largest jump |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 day | 0.10 | 0.02 | 0.00 | −0.02 | 0.19 | 0.10 | 0.11 | 0.18 | 0.25 | 0.5 sd |
| 7 days | −0.03 | −0.07 | 0.02 | 0.04 | 0.14 | −0.11 | −0.17 | −0.21 | 0.14 | 1.4 sd |
| 30 days | −0.00 | −0.00 | 0.00 | 0.05 | 0.07 | −0.15 | −0.07 | −0.07 | −0.36 | 2.9 sd |

No other feature jumps by more than 0.45 sd. In the finished design this costs nothing that
can be measured (`total`, `no growth`). **Any new feature built from parameters fitted for
each window carries the same risk.**

## The final candidate, by window

`joint`: eight forests on a horizon's own rows, averaged in the log with eight on the rows of
all three horizons, rolling stop. Chosen because `base+pool` was positive at every horizon.
Production code, `dev <days> lean chosen joint`:

| | 1 day | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| n | 25,635 | 25,561 | 25,312 |
| Over live ETAS | +0.1316 [0.1162, 0.1484] | +0.0983 [0.0824, 0.1149] | +0.0676 [0.0503, 0.0892] |
| Over the next.md design | +0.0017 [−0.0002, 0.0036] | +0.0019 [−0.0007, 0.0042] | +0.0056 [0.0023, 0.0091] |
| 2000 | +0.0027 | +0.0042 | +0.0019 |
| 2002 | −0.0002 | −0.0032 | +0.0072 |
| 2004 | +0.0007 | +0.0003 | +0.0032 |
| 2006 | −0.0010 | +0.0010 | +0.0123 |
| 2008 | +0.0025 | +0.0070 | +0.0046 |
| 2010 | +0.0040 | +0.0063 | +0.0078 |
| 2012 | +0.0020 | −0.0065 | −0.0001 |

Of the bench version, the half with four new seeds of each kind gives +0.0021
[0.0002, 0.0040], +0.0018 [−0.0007, 0.0040] and +0.0056 [0.0023, 0.0090]. That checks the
seeds, not the earthquakes: every number here comes from the same years.

The wide blend is `base+reseed+shallow+deep+slow+fine+coarse+places+fade 8+leveled+total+pool`,
with `phases` as well at 7 days. By window, 2000 to 2012:

| Horizon | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 day | +0.0027 | +0.0000 | +0.0014 | +0.0025 | +0.0023 | +0.0005 | +0.0029 |
| 7 days | +0.0018 | −0.0013 | −0.0010 | +0.0017 | +0.0053 | +0.0023 | +0.0002 |
| 30 days | +0.0014 | +0.0039 | +0.0051 | +0.0066 | +0.0015 | +0.0023 | +0.0017 |

## Count of things tried

28 designs: 5 stopping rules, 8 settings, 3 planned changes to rows or features (phases,
cross, pool), 6 added later (leveled, total, no growth, apart, total apart, small), 5 blends
and the final candidate. Three more runs were controls: `reseed`, `stale` and the seed check.
`bench` prints all five stopping rules for every run. Only rolling was used to judge.

## Checks

- Through this crate, `dev 1|7|30 lean chosen` gives exactly zero against the next.md design.
- `joint` gives the same forecasts for windows up to b when every outcome from b on is
  changed, for all horizons (test).
- Shifted issues never reach past their own window, and a row that would is refused with a
  panic rather than dropped (two tests, and an assertion in every bench run).
- A stopping rule gives the same answer when later windows are added (test).
- Physics read at new cells reproduces 500 cached rows of each window to 3e-12. My first
  version of that check demanded exact equality and failed, because reading JSON can change
  the last digit.
- `Setup::spots` was split in two to sample other cells. It still remakes the 30-day cells
  byte for byte.

## Merge guide

| File | Change |
| --- | --- |
| `joint.rs` | New. `logs(&horizons, first)` returns the log correction for each horizon, window and cell. With the change to `trees.rs`, this is all that `joint` needs. |
| `trees.rs` | Constants became `Shape`, with `PLAIN` as the finished design. `fit` and `Grove::fit` give the same forests as before. New: `stages` (read a forest every few trees), `Grove::grow` (forests with the number of trees chosen, for a model to publish), optional groups for sampling. |
| `trial.rs` | `joint()` and the `joint` option of `dev`. `against` prints the comparison. `sample`, `shifted`, `glance` and `more` serve only the trials and can stay behind. `finish` writes to this crate's `results`. |
| `bench.rs` | Trials only. Not needed. |

- Settings: depth 4, rate 0.05, leaf 25, ridge 20, 8 + 8 forests, at most 400 trees read
  every 25, shared rows weighted 1/3.
- `joint` needs the physics of all three horizons for the same variant. It runs `look` for
  1, 7 and 30 days if they are not in the cache.
- Its result is cached as `joint, 16 forests-<variant>-<until>`. Rename it if the rows change.
- `final` still scores the old forests. I did not wire `joint` into it, and never ran it.
- `.cache/soon-learner` holds 2.3 GB of trial results. All of it can be made again.

## Appendix: the plan as it was written, before the scores

One fit serves many questions. A forest trained on windows before o and read after every
25 trees on window o gives the forecast of o for any number of trees. It also gives the
stopping curve that window o+1 may use.

Stopping rules, for window b, from forecasts of windows before b only:

| Rule | Number of trees |
| --- | --- |
| own | baseline: each forest picks its own on b-1 |
| shared | best for the average of the four forests on b-1 |
| shared, scaled | the same times events before b over events before b-1 |
| rolling | best for the summed curves of every earlier window |
| rolling, scaled | best number per training event over every earlier window, times events before b |
| all | no stopping, always 400 |

Runs, one change at a time around the baseline (depth 4, rate 0.05, leaf 25, 4 forests):

| Run | Change | Why |
| --- | --- | --- |
| base | none | reference for the stopping rules |
| reseed | four other seeds | how much of a difference is luck |
| eight | base and reseed averaged | less variance |
| shallow, deep | depth 3, 5 | |
| slow | rate 0.025, twice the trees | |
| fine, coarse | leaf 10, 75 | |
| places | each tree draws area-quarters, not rows | aftershocks of one sequence are not independent |
| fade 4, fade 8 | rows lose half their weight in 4 or 8 years | newest rows are the most relevant |
| cross | log count and learned growth from the other horizons' physics at the same cell and issue | a second opinion |
| phases | 7 days only: training rows issued on each of seven days, weight 1/7 | more issue times |
| pool | rows of 1, 7 and 30 days together, weight 1/3, horizon as a feature | more rows |
| stale | forests never see window b-1 | what the refit the baseline already does is worth |

The stopping rule is chosen on `base` first and then held for the other runs.

Added after seeing base, reseed, shallow, deep, slow and fine at 7 days (all within
±0.0015), before scoring these:

| Run | Change | Why |
| --- | --- | --- |
| leveled | the physics count is level-corrected before the trees train on it | trees should not explain drift that the last step removes anyway |
| blends | logs averaged over runs of different shapes, all of them, none left out | different trees err differently, and nothing is picked |

Added after `cross` failed in 2012 (see Log), before scoring these:

| Run | Change | Why |
| --- | --- | --- |
| total | "learned growth" gains the window's fitted overall factor, `pace[3]` | the feature is measured with a pace refitted for every window, so its zero moves |
| no growth | that feature removed | control for the same question |
| apart | cross, but only the two differences of log counts, no growth | the levels are 0.996 correlated, and trees cannot subtract |
| total apart | both | |

Added after phases, pool, total, no growth, apart, total apart and leveled all came out
flat, before scoring it:

| Run | Change | Why |
| --- | --- | --- |
| small | M4.8 and M4.9 earthquakes join as training targets, with their own copy of the control cells and a feature that tells the two sizes apart | shifted issues and other horizons repeat the same earthquakes. These are new ones, over half as many again |

The control copy has its mass scaled by the ratio of small to large earthquakes in the same
training window, so that the small ones say where earthquakes fall and not how many.

**Final candidate, named before it was scored:** eight forests per horizon trained on its
own rows (`base` + `reseed`) averaged in the log with eight trained on the rows of all three
horizons (`pool` + `pool reseed`), rolling stop. Chosen because `base+pool` was positive at
all three horizons (+0.0015, +0.0018, +0.0059) and is the only change with a clear range
anywhere that has a reason behind it. `reseed+pool reseed`, the new seeds alone, checks
that this was not luck of the seeds. It is not a check on new earthquakes.
