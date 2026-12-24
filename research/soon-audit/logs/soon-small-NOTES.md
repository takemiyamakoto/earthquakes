# Smaller earthquakes as triggers

Whether earthquakes of M4.0 to M4.7 improve the design in docs/next.md at 24 hours and
7 days. Everything here uses 2000-2013 only. Gains are nats per M5+ earthquake, with 95%
ranges in brackets.

**The idea helps.** Letting M4.0+ earthquakes trigger, counting honestly what was recorded and
sharpening the background with small epicenters beats the design in docs/next.md at every
horizon. With twelve forests and matched seeds on both sides:

| | 1 day | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Physics alone, over `lean` | +0.0836 [0.0676, 0.1016] | +0.0522 [0.0340, 0.0704] | +0.0479 [0.0370, 0.0591] |
| Full pipeline, over the finished design | +0.0847 [0.0703, 0.1018] | +0.0555 [0.0396, 0.0717] | +0.0533 [0.0415, 0.0663] |

The rule fixed beforehand asked for a gain at both 1 and 7 days, a range above zero at one of
them, and no loss above 0.005 at 30 days. The variant is `m40 early`, with forests that read all
26 features.

Four limits. It gains least in 2010-2011, after the record of small earthquakes thinned, and
nearly nothing there at 7 days (+0.0046). A 6-hour reporting delay leaves 72% of the 1-day
gain. The catalog is today's corrected one, not what was live. And the variant was chosen
among 36 on the same years that score it, so expect somewhat less on new ones.

## The data

`data/` holds M4.8+. `.cache/soon/small.csv` (scripts/small.py) adds 343,414 earthquakes of
M4.0 to M4.7, 1990 to 2026-12-21. No statistic below looks past 2013.

Recorded per earthquake of M4.8 to M5.2, by year. If sizes thinned out by a factor of ten
per unit, the two columns would read 6.3 and 1.46.

| Years | M4.0-4.4 | M4.5-4.7 |
| --- | ---: | ---: |
| 1990-1994 | 0.92-1.33 | 0.83-0.97 |
| 1995-1999 | 3.2-4.3 | 1.5-2.0 |
| 2000-2003 | 2.9-3.2 | 1.6-1.8 |
| 2004-2008 | 2.6-3.5 | 1.3-1.8 |
| 2009 | 1.16 | 1.13 |
| 2010-2013 | 1.7-2.8 | 1.2-1.9 |

So M4.5 to M4.7 is close to complete worldwide from 1995, a little short in 2009. Of M4.0 to
M4.4 only 20 to 70% is on record, and that share moves by a factor of three between years.
The jump of 1995 and the halving of 2009 that show in the raw row counts are mostly below
M4.5.

### Small earthquakes are missing right after large ones

Counts within two rupture lengths plus 30 km of mainshocks of 1992-2011 by hours since, per
aftershock of M5+. The last rows show the usual ratio.

| Hours since | M7.0-7.4 (202): M4.5-4.7, M4.0-4.4 | M7.5-7.9 (81) | M8+ (21) |
| --- | ---: | ---: | ---: |
| 0-0.5 | 0.48, 0.42 | 0.15, 0.13 | 0.05, 0.01 |
| 0.5-1 | 0.89, 0.90 | 0.80, 0.48 | 0.25, 0.13 |
| 1-3 | 1.99, 2.27 | 0.87, 0.79 | 0.49, 0.23 |
| 3-6 | 1.31, 1.84 | 0.95, 0.96 | 0.71, 0.70 |
| 6-12 | 1.75, 2.47 | 1.01, 1.32 | 0.85, 0.83 |
| 12-24 | 1.79, 2.34 | 1.58, 2.01 | 1.42, 1.58 |
| 24-48 | 1.88, 2.93 | 1.75, 2.42 | 1.88, 2.19 |
| 96-192 | 1.76, 2.36 | 1.76, 2.44 | 2.19, 2.34 |
| 768-1536 | 2.08, 3.09 | 2.38, 3.46 | 2.35, 2.64 |

They are missing for about an hour after M7, half a day after M7.5 and a day after M8. M4.8
and M4.9 are missing too: 0.06 per M5+ in the first half hour after M8+, against 0.9 later.

## The model

The count in cell c over h days after an issue T stays as in `lean`:

    mu h sum_k w_k u_k(c)  +  sum_i N_i [S(T - t_i) - S(T + h - t_i)] f_i(c)

**Triggers.** The sum now runs over a merged catalog. Below M4.8 productivity may follow its
own law,

    ln N_i = x1 + x2 (m - 5) + x10 depth  +  [m < 4.75] (x14 + x15 (m - 4.75) + x16 r_i + x17 g_i)

with normal priors of mean 0 and width 1, 1, 0.5 and 0.5, so "the same law" is the default.
r_i is the log of small earthquakes recorded per M4.8+ within 150 km over the 3 years before
event i, shrunk toward the worldwide ratio of the past year by 15 events. g_i is minus the log
share recorded in a gap (below). Both read only what came before event i.

A small earthquake reaches as far as `cutoff` allows, 106 to 135 km. The 200 km floor served
the features, which still count M4.8+ only, so dropping it for small ones changes no count. It
is remembered for 3 years. See "Checks" for what that bound costs.

**Gaps.** An earthquake of magnitude m that strikes s days after one of magnitude M nearby is
recorded with chance Phi((m - mu) / 0.35), where

    mu = 0.5 M - 1.05 - 1.19 log10(s)

is the largest value over earlier M6+ within 20 days and 30 km + 2 rupture lengths. The share
of earthquakes at or above a floor F that is recorded is then

    phi = Phi(-d) + exp(-beta (mu - F) + z^2/2) Phi(d - z),   d = (mu - F)/0.35, z = 0.35 beta

with beta = 2.20. The five constants maximize the likelihood of the magnitudes of 6,096
earthquakes of M4.5+, 1992-1999, given that each was recorded. Times and places do not enter.
The likelihood beats "no gap" by 131. For a floor of M3.95 a constant mu of 4.15 is taken as
normal, from all M4.0+ of 1995-1999, and phi is relative to it.

My first law came from 1992-2011: mu = 0.7 M - 2.22 - 1.06 log10(s), width 0.36, beta 2.46,
usual 4.35, 818 better than no gap on 23,458 earthquakes. That looks past the start of every
scored window but the last, which the rules forbid. I noticed only when writing this up. Every
variant below except `m45 early` and `m40 early` uses that first law. These two use the one
above, fitted before the first scored window, and they score the same. The physics moves by
+0.0002 [-0.0010, 0.0016] for M4.0 triggers and +0.0012 [-0.0008, 0.0040] for M4.5 at 1 day,
by +0.0003 for both at 7 and by -0.0001 for both at 30. So the slip did not make the gain.
**Use `early`.**

**Honest counts.** Sequence learning multiplies a parent's rate by (a + O) / (a + h E). O can
only count what was recorded, so E now covers the same range:

    E_i(s) = N_i R_i integral from 0 to s of g(u) phi_i(u) du,   R_i = (1 + e^{r_i}) / 10^(4.75 - F)

g is the density of the parent's aftershocks in time. h takes up the constant number of
recorded earthquakes per M5+, and its prior moves by ln(10) (4.75 - F). Nothing is discarded:
O counts every recorded earthquake from F up. The integral is tabulated once per parent.

**The map.** A fourth background map u_4 is a kernel sum over every lone epicenter from F up
before the window. "Lone" is the nearest-neighbor rule of the other maps, applied to the merged
catalog. Each epicenter spreads to its kth nearest neighbor, within 18 to 120 km, and carries
the weight

    (M4.8+ share nearby) / (share of all nearby),   both smoothed over 300 km

so that small earthquakes shape the map finely and M4.8+ set its regional level. Its mixture
weight x18 is fitted, with a prior at e^-2, so the data can reject it.

**Six new features**, for forests that may read them: small earthquakes in the past day, week
and month near the cell, small per larger ones there, the gap at the issue, and the fourth
map. The first 20 features keep their meaning.

## Experiments

n is 25,635 events at 1 day, 25,561 at 7 and 25,312 at 30. Windows are named by their first
year. "Physics" is the count before forests and level.

### Physics at 1 day

| Variant | What it adds | Over live ETAS | Over `lean` |
| --- | --- | ---: | ---: |
| `lean` | the finished physics | +0.0754 [0.0635, 0.0884] | |
| `same` | merged M4.5+ book, triggers M4.8+ | +0.0754 | **0.0000 [0.0000, 0.0000]** |
| `m45` | triggers M4.5+, one law | +0.1113 [0.0949, 0.1302] | +0.0359 [0.0232, 0.0490] |
| `m45 law` | own level and slope below M4.8 | +0.1113 | +0.0358 [0.0235, 0.0487] |
| `m45 gaps` | + honest counts in gaps | +0.1145 | +0.0391 [0.0255, 0.0533] |
| `m45 both` | + and by local record | +0.1156 | +0.0402 [0.0266, 0.0543] |
| `m45 stand` | + productivity by record and gap (x16, x17) | +0.1146 | +0.0391 [0.0248, 0.0540] |
| `lean gaps` | M4.8+ triggers, honest counts in gaps | +0.0786 | +0.0031 [0.0014, 0.0051] |
| `m45 map` | `m45 law` + M4.5+ map | +0.1336 | +0.0582 [0.0447, 0.0733] |
| `m45 all` | `m45 both` + M4.5+ map | +0.1378 | +0.0623 [0.0471, 0.0786] |
| `m45 one` | the same with one law | +0.1377 | +0.0623 [0.0466, 0.0788] |
| `m45 map40` | the same with an M4.0+ map | +0.1417 | +0.0663 [0.0503, 0.0826] |
| `m45 best` | the same with the map settings chosen below | +0.1457 | +0.0703 [0.0542, 0.0869] |
| `m40 all` | triggers M4.0+, own law, honest counts, M4.0+ map | +0.1546 | +0.0791 [0.0627, 0.0976] |
| `m40 full` | + productivity by record and gap | +0.1520 | +0.0766 [0.0591, 0.0966] |
| `m40 best` | `m40 all` with the map settings chosen below | +0.1588 [0.1395, 0.1805] | +0.0834 [0.0668, 0.1019] |
| `m45 early` | `m45 best`, gap law from 1992-1999 | +0.1469 [0.1291, 0.1670] | +0.0715 [0.0570, 0.0871] |
| **`m40 early`** | `m40 best`, gap law from 1992-1999 | **+0.1590 [0.1399, 0.1801]** | **+0.0836 [0.0676, 0.1016]** |

Direct comparisons at 1 day, paired:

| Step | Gain |
| --- | ---: |
| Own law below M4.8, over one law, M4.5 | -0.0001 [-0.0007, 0.0006] |
| Honest counts in gaps, M4.5 | +0.0033 [0.0000, 0.0064] |
| Honest counts by local record, on top, M4.5 | +0.0011 [-0.0004, 0.0026] |
| Both, M4.5 | +0.0044 [0.0009, 0.0079] |
| Both, M4.0 (`m40 bare` +0.1445, `m40 only gaps` +0.1489, `m40 all` +0.1546) | +0.0101 |
| Local record alone, on top of gaps, M4.0 | +0.0057 [0.0028, 0.0087] |
| Productivity by record and gap, M4.5 and M4.0 | -0.0011, -0.0025 |
| M4.0 triggers over M4.5, same map | +0.0129 [0.0071, 0.0192] |
| Mix in the all-epicenter and broad maps, M4.5 and M4.0 | -0.0004, -0.0004 |
| Let decay depend on magnitude, M4.5 and M4.0 | +0.0013 [-0.0013, 0.0041], +0.0008 |

### Maps alone, with M4.8+ triggers

One change from `lean`: the fourth map. 1 day.

| Map | Over `lean` |
| --- | ---: |
| M4.5+, levelled by region | +0.0270 [0.0220, 0.0325] |
| M4.0+, levelled | +0.0315 [0.0261, 0.0371] |
| M4.5+, pooled plainly | +0.0200 [0.0156, 0.0252] |
| M4.0+, pooled plainly | +0.0178 [0.0136, 0.0224] |
| M4.0 to M4.7 as a component of its own | +0.0132 [0.0097, 0.0171] |
| M4.0+, levelled over 150 km, not 300 | +0.0329 [0.0275, 0.0383] |
| M4.0+, levelled over 600 km | +0.0281 [0.0232, 0.0334] |
| M4.0+, spread to the 1st neighbor, not the 3rd | +0.0364 [0.0312, 0.0420] |
| M4.0+, spread to the 2nd | +0.0340 [0.0285, 0.0397] |
| M4.0+, spread to the 6th | +0.0209 [0.0162, 0.0258] |
| **M4.0+, 2nd neighbor and 150 km (chosen)** | **+0.0356 [0.0302, 0.0412]** |

Levelling matters: without it well-recorded regions take too much of the background, and M4.0+
is no better than M4.5+. Every window gains, by 0.024 to 0.054 for the chosen map. The fitted
weight gives it 74 to 81% of the background. "1st neighbor" and the chosen pair are a tie.

### 7 and 30 days, physics

| Variant | 7 days over `lean` | 30 days over `lean` |
| --- | ---: | ---: |
| `m45 map40` | +0.0446 [0.0316, 0.0574] | +0.0384 [0.0273, 0.0499] |
| `m45 best` | +0.0491 [0.0361, 0.0621] | +0.0438 [0.0331, 0.0552] |
| `m40 all` | +0.0466 [0.0284, 0.0645] | |
| `m40 full` | +0.0472 [0.0274, 0.0675] | |
| `m40 best` | +0.0520 [0.0339, 0.0702] | +0.0480 [0.0369, 0.0597] |
| `m45 early` | +0.0494 [0.0365, 0.0622] | +0.0437 [0.0330, 0.0549] |
| **`m40 early`** | **+0.0522 [0.0340, 0.0704]** | **+0.0479 [0.0370, 0.0591]** |

### Full pipeline

Forests, then the level correction, over the finished design in docs/next.md (`lean`, four
forests, 20 features, level). "26" lets the forests read the six new features. "Matched" uses
twelve forests with the same seeds on both sides. Gains below about 0.002 are within the noise
of the forests' seeds.

| Design | 1 day | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| `m45 map40`, 20 | +0.0629 [0.0486, 0.0787] | +0.0495 [0.0383, 0.0601] | +0.0377 [0.0269, 0.0494] |
| `m45 map40`, 26 | +0.0653 [0.0508, 0.0803] | +0.0511 [0.0408, 0.0614] | +0.0474 [0.0362, 0.0590] |
| `m45 best`, 20 | +0.0641 [0.0503, 0.0793] | +0.0505 [0.0385, 0.0617] | +0.0408 [0.0311, 0.0519] |
| `m45 best`, 26 | +0.0668 [0.0520, 0.0825] | +0.0515 [0.0407, 0.0620] | +0.0485 [0.0375, 0.0606] |
| `m40 best`, 20 | +0.0810 [0.0664, 0.0973] | +0.0548 [0.0391, 0.0707] | +0.0506 [0.0400, 0.0623] |
| `m40 best`, 26 | +0.0855 [0.0712, 0.1022] | +0.0548 [0.0383, 0.0717] | +0.0533 [0.0423, 0.0652] |
| `m45 early`, 20 | +0.0656 [0.0531, 0.0799] | +0.0498 [0.0383, 0.0607] | +0.0416 [0.0320, 0.0522] |
| `m45 early`, 26 | +0.0682 [0.0554, 0.0823] | +0.0512 [0.0408, 0.0617] | +0.0477 [0.0371, 0.0592] |
| `m40 early`, 20 | +0.0810 [0.0667, 0.0972] | +0.0549 [0.0395, 0.0700] | +0.0523 [0.0419, 0.0635] |
| **`m40 early`, 26** | **+0.0850 [0.0705, 0.1019]** | **+0.0557 [0.0396, 0.0721]** | **+0.0533 [0.0415, 0.0656]** |
| Matched: `m45 early`, 20 | +0.0658 [0.0531, 0.0803] | +0.0499 [0.0384, 0.0608] | +0.0413 [0.0317, 0.0521] |
| Matched: `m45 early`, 26 | +0.0675 [0.0544, 0.0818] | +0.0503 [0.0396, 0.0606] | +0.0471 [0.0365, 0.0587] |
| Matched: `m40 early`, 20 | +0.0809 [0.0666, 0.0972] | +0.0548 [0.0396, 0.0698] | +0.0519 [0.0416, 0.0630] |
| **Matched: `m40 early`, 26** | **+0.0847 [0.0703, 0.1018]** | **+0.0555 [0.0396, 0.0717]** | **+0.0533 [0.0415, 0.0663]** |
| Matched: average of the two `early`, 26 | +0.0853 [0.0717, 0.1008] | +0.0586 [0.0454, 0.0717] | +0.0542 [0.0432, 0.0657] |

Over the live ETAS, `m40 early` with 26 features and four forests scores +0.2149 [0.1921,
0.2416] at 1 day, +0.1521 [0.1283, 0.1791] at 7 and +0.1152 [0.0927, 0.1452] at 30. The design
in docs/next.md scores +0.1299, +0.0964 and +0.0619 there.

Two paired comparisons, matched seeds, 26 features:

| | 1 day | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| `m40 early` over `m45 early` | +0.0172 [0.0109, 0.0242] | +0.0053 [-0.0034, 0.0137] | +0.0062 [-0.0007, 0.0129] |
| The average over `m40 early` | +0.0006 [-0.0021, 0.0032] | +0.0031 [-0.0008, 0.0073] | +0.0009 [-0.0025, 0.0045] |

**By window**, matched seeds, 26 features, over the design in docs/next.md:

| | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 day, `m45 early` | .0737 | .0721 | .0790 | .0795 | .0554 | .0440 | .0817 |
| 1 day, `m40 early` | .0816 | .0861 | .0987 | .1002 | .0640 | .0548 | .1231 |
| 1 day, average | .0844 | .0868 | .0999 | .1007 | .0694 | .0569 | .1132 |
| 7 days, `m45 early` | .0587 | .0627 | .0677 | .0534 | .0525 | .0247 | .0469 |
| 7 days, `m40 early` | .0805 | .0628 | .0965 | .0466 | .0638 | .0046 | .0641 |
| 7 days, average | .0759 | .0673 | .0884 | .0571 | .0643 | .0185 | .0622 |
| 30 days, `m45 early` | .0879 | .0290 | .0312 | .0727 | .0533 | .0275 | .0339 |
| 30 days, `m40 early` | .0943 | .0466 | .0418 | .0761 | .0464 | .0307 | .0502 |
| 30 days, average | .0933 | .0445 | .0403 | .0795 | .0543 | .0333 | .0439 |

### The change of record in 2009

The windows from 2008 and 2010 are the stress test, because the count of M4.0 to M4.4 per M5
fell by more than half in 2009. Every design still gains in both, but 2010-2011 is the weakest
window at 1 and 7 days. With M4.0 triggers the gain there at 7 days is +0.0046, close to
nothing, against +0.0247 with M4.5. That is a real limit of M4.0 triggers. Letting productivity
follow the local record (`m40 full`) did not mend it. Averaging the two designs gives +0.0185.

The fitted productivity of small triggers, relative to an M5 of the same fit (`m40 best`, whose
engine fits `m40 early` shares):

| Fit for window | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 day, M4.2 | .131 | .137 | .145 | .154 | .157 | .148 | .135 |
| 1 day, M4.6 | .314 | .351 | .415 | .439 | .492 | .464 | .450 |
| 7 days, M4.2 | .133 | .162 | .182 | .212 | .198 | .173 | .127 |
| 7 days, M4.6 | .326 | .399 | .499 | .560 | .569 | .529 | .435 |
| 30 days, M4.2 | .105 | .122 | .150 | .164 | .142 | .131 | .126 |
| 30 days, M4.6 | .393 | .518 | .626 | .589 | .566 | .516 | .382 |

At 1 day it is steady. At 7 days it moves by a factor of 1.7. Fits for 2000 see mostly the
poorer record before 1995. In the 1-day fits from 2004 on, an M4.6 counts for
0.71 to 0.85 and an M4.2 for 0.40 to 0.47 of what one law over all sizes would give. That is
probably why M4.0 needs its own law and M4.5 does not.

### Late reports

USGS does not post small earthquakes at once. In these runs every earthquake below M4.8 is
hidden for 1 or 6 hours when a forecast is scored. The fits stay as they were and the forests
are trained again on the delayed features. Gains are over the design in docs/next.md, with
level, 26 features and four forests.

| | 1 day | 7 days |
| --- | ---: | ---: |
| `m45 best`, no delay | +0.0668 [0.0520, 0.0825] | +0.0515 [0.0407, 0.0620] |
| 1 hour | +0.0612 [0.0467, 0.0772] | +0.0495 [0.0383, 0.0605] |
| 6 hours | +0.0493 [0.0368, 0.0619] | +0.0465 [0.0367, 0.0557] |
| `m40 best`, no delay | +0.0855 [0.0712, 0.1022] | +0.0548 [0.0383, 0.0717] |
| 1 hour | +0.0783 [0.0639, 0.0949] | +0.0533 [0.0375, 0.0697] |
| 6 hours | +0.0613 [0.0499, 0.0728] | +0.0497 [0.0357, 0.0625] |
| **`m40 early`**, no delay | +0.0850 [0.0705, 0.1019] | +0.0557 [0.0396, 0.0721] |
| 1 hour | +0.0774 [0.0633, 0.0940] | +0.0555 [0.0398, 0.0715] |
| 6 hours | +0.0610 [0.0503, 0.0724] | +0.0514 [0.0370, 0.0645] |

So for `m40 early` 91% of the 1-day gain survives an hour's delay and 72% survives six. At 7
days nearly all and 92% survive. With 6 hours, 2010-2011 gains +0.0189 at 1 day and
+0.0084 at 7.

Three things flatter these numbers. The baseline's M4.8 and M4.9 are not delayed
either. The map ignores the delay, which touches only the last hours before a two-year window.
And the catalog is the corrected one: magnitudes, places and the list itself are today's. If
analysts went back after a large earthquake and added small ones that came before it, the
forecast sees them and a live one would not. Only a saved copy of the live feed can test that.

## Checks

- **No future.** `deleting_the_future_changes_no_forecast` now also runs on a merged catalog,
  with honest counts and with delays of 0 and 6 hours. Extending it found a real leak in the
  delayed case: the worldwide count of small per large earthquakes included unreported ones.
  It was fixed before any delayed score in these notes was made. The threshold for "lone"
  and the map use only earthquakes before the window's start, and a test covers the search.
- **Same as before.** `same` holds the merged catalog but lets only M4.8+ trigger. It scores
  exactly as `lean`, +0.0000 [0.0000, 0.0000].
- **Totals.** Expected counts over all cells against the drawn cells that are scored, before
  learning, 2000-2013, for `m40 best`: 23,689 against 23,643 +- 95 at 1 day, 23,500 against
  23,561 +- 52 at 7, 23,261 against 23,287 +- 37 at 30. `m40 early` has the
  same totals, since its engine fits are the same. After learning at 30 days, for `m40 best` in
  the window from 2012, 4,423.1 against 4,425.1, and with forests 4,764.3 against 4,753.1.
- **Memory of small triggers.** 3 years against 10: +0.0004 for `m40 all`, -0.0008 for `m45`,
  at 1 day. One year scores as three (`m40 short`). The reach of 106 to 135 km comes from
  `cutoff`, as for others. I did not score a longer reach.
- **Duplicates.** One earthquake could be listed twice, with two sizes. No small
  earthquake is followed by a large one within 2 minutes and 100 km across midnight UTC, when
  forecasts are issued, so duplicates cannot explain the gain.
- **Slopes and exact sums** are tested on a merged catalog too. `gap.rs` tests the recorded
  share against numerical integration, and `learn.rs` tests the honest expected counts.

## What did not help

- Productivity of small triggers that follows the local record or a gap (`stand`, `full`):
  -0.0011 and -0.0025 at 1 day.
- An own law below M4.8 when triggers stop at M4.5: 0.0000. It is needed at M4.0.
- Fitted weights for the other two maps, and a decay that depends on magnitude: within noise.
- Pooling small epicenters without levelling, or as a map of their own: 42 to 74% of the gain.
- Spreading epicenters to the 6th neighbor, or levelling over 600 km: worse.
- The six new features add nothing certain at 7 and 30 days (matched seeds, `m40 best`: -0.0002
  and +0.0029 [-0.0019, 0.0072]) and a little at 1 day (+0.0038 [0.0006, 0.0079]).

## How much was tried

36 physics variants besides `lean`: 12 with M4.8+ triggers (11 map settings, one with honest
counts only), 14 with M4.5 triggers and 10 with M4.0. Also the check `same`, eight delayed runs,
and seven fits of the gap law. Five designs went through the full pipeline (`m45 map40`, and
`best` and `early` for both floors), each with 20 and 26 features, and two averages.
`m40 law`, `m40 both`, `m40 stand`, `m40` and the `told` runs, which refit on delayed data,
are in the code and were never scored. Most screens ran at 1 day only. The map settings were
tuned at 1 day with M4.8+ triggers and then held at 7 and 30 days.

I stopped tuning the map at the 2nd neighbor and 150 km. The 1st neighbor scored the same.

No statistic, plot, fit or score here used anything after 2013.

## Recommendation

Merge `m40 early` with four or more forests on 26 features. If the time allows, average its
forecast with that of `m45 early`. At 7 days that adds +0.0031 [-0.0008, 0.0073], which is not
certain, and it lifts the weakest window from +0.0046 to +0.0185. If one design must be chosen
for steadiness across changes of record, take `m45 early`. It gives up 0.017 at 1 day and 0.005
at 7.

For a live forecast the feed must include M4.0+, and the count of small earthquakes per M5+
should be watched. A lasting drop like that of 2009 lowers the gain without any error message.

Not tried: M5+ epicenters from before 1990 in the map. The map was the largest single gain per
line of code, so a longer record may be worth a test.

## Merge guide

The crate began as a copy of ../soon. `level.rs` and `trees.rs` are unchanged.

| File | What changed |
| --- | --- |
| `gap.rs` | New. The gap law (`Law`, with `EARLY` and `WHOLE`), the share recorded and the missing share of offspring by age. |
| `sharp.rs` | New. The fourth map. `isolation` copies a private function of outlook's `study.rs`. |
| `engine.rs` | 19 parameters, not 14. `Book::small` holds the merged catalog with memory and delay, and keeps small and large neighbors apart. `Maps.quiet` has four maps. `Lift` has four entries. `START[18]` is -40, so an unused map has no weight. |
| `learn.rs` | `Honest` and `Links::owed` for honest counts. `pace` takes the floor. `F` is 26, and the first `OLD` = 20 features are as before. |
| `trial.rs` | `Setup.little`, `merged`, `maps_for`, new fields on `Variant` (`least`, `fade`, `delay`, `honest`, `sharp`, `law`, `like`), and the options `wide`, `trees` and `blend`. |

Settings of the two designs:

| | `m40 early` | `m45 early` |
| --- | --- | --- |
| Triggers from (`least`, `smallest`) | 3.95 | 4.45 |
| Free parameters beyond the first eight | 10, 14, 15, 18 | 10, 18 |
| Honest counts | gaps and record | gaps and record |
| Gap law | `EARLY` | `EARLY` |
| Map | M3.95+, Level, 150 km, 2nd neighbor | the same |
| Memory of small events | 1,095 days | 1,095 days |
| The rest | as `lean` | as `lean` |

`merged(least)` takes every earthquake of `data/` (M4.8+) and adds those of
`.cache/soon/small.csv` (M4.0 to M4.7, from `scripts/small.py`) at or above `least`, sorted by
time. Cells, targets and controls still come from the M4.8+ catalog, so scores compare event
by event. `CHOSEN` in `trial.rs` still names `lean`. Change it before running `final`, which I
have not run.

To repeat the main tables, from the repository root:

    ATLAS_THREADS=8 cargo run --release --offline --locked \
      --manifest-path research/soon-small/Cargo.toml -- \
      dev 1 lean "m45 early" "m40 early" chosen wide trees blend

with 7 and 30 for the other horizons. Add `"m40 early late1"` or `"m40 early late6"` for the
delays, and use `sums 1 "m40 early"` for the totals. Slow steps are kept in `.cache/soon-small`
by variant name, so give a changed variant a new name.
