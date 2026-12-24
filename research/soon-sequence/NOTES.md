# Learning more from each sequence

Every number here is for 2000-2013, the years used to choose. Nothing was run, scored or
looked at for 2014 or later. "Gain" is nats per recorded M5+ earthquake, with a 95% range.

## In short

- **Inheritance did little.** Letting an aftershock start from what its parents have shown
  gains 0.0027 [0.0004, 0.0052] at 1 day by physics alone, and loses a little at 7 and 30
  days. Once recent records are in, the 1-day gain is gone too.
- **Recency helped the physics a lot.** Adding what the past month brought to each event,
  and the past week to its whole sequence, raises the gain of the physics over live ETAS from
  0.0754 to 0.0981 at 1 day, 0.0445 to 0.0659 at 7 days and 0.0250 to 0.0348 at 30 days.
- **The forests already knew most of it.** About a quarter of that is left after them at 1
  day, about a seventh at 7 days, and at 30 days the full forecast gets worse.
- **By the rule set beforehand, the idea does not pass.** `recent` beats docs/next.md at 1
  day (+0.0056 [0.0018, 0.0098]) and by its point estimate at 7 days (+0.0029 [-0.0015,
  0.0073]), but loses 0.0059 at 30 days, where 0.005 is allowed. With sixteen forests a side
  it loses 0.0048, so this is a close call and not a clear one.
- **Averaged with the old design it does better than the old design with as many forests**:
  +0.0053 [0.0034, 0.0074], +0.0040 [0.0019, 0.0063] and +0.0015 [-0.0021, 0.0050]. That
  average was not in the plan. I tried it after seeing the first pipeline scores.

The 1-day gain is the only one I would call solid, and it was still picked from about 40 forms
on the same years.

## The model

For earthquake i at issue T, `O` is the number of later earthquakes attributed to it so far
and `E` the number expected, own_i (1 - S_i(T - t_i)). In `lean` it counts for

    F = (a + O) / (a + h E)

times its usual productivity. This crate can add two things. Both are read at the **issue**,
from events before it, except the `birth` record, which stops when the event struck.

**Kin.** The prior mean becomes m instead of 1, from a record (K, L) of attributed and
expected offspring of relatives:

    m = ((k + K) / (k + h L))^g        F = m (a + O) / (a + m h E)

g = 0 gives `lean`. The record is one of

- `birth`: likely parents as they stood when the event struck, weighted by their shares
- `parents`: the same, as they stand at the issue. This uses more, and is still causal
- `line`: every ancestor at the issue
- `clan`: the whole likely sequence at the issue, itself included.

**Recent records.** Up to two, applied in turn. With (O_r, E_r) born and owed in the past
tau days,

    F <- F ((c + O_r) / (c + F h E_r))^r

r = 0 gives `lean`. The shape c is a constant of the design, not fitted. A small c asks
whether there was anything at all. A c near 1 asks how much. The record is the event's own or
its clan's.

**The clan.** With w_ij the share of i in triggering j and w_j0 the share of the background,
a record x is summed down over offspring and then read back up from the first ancestors:

    s_i = x_i + sum_j w_ij s_j         clan_j = w_j0 s_j + sum_i w_ij clan_i

Both sums run once per issue over events before it, so they cost little.

**`recent`**, the variant that was scored in full: no kin; the event's own past 30 days with
c = 0.01; then its clan's past 7 days with c = 1. It has two new fitted numbers, r1 and r2,
each with a normal prior of mean 0 and width 1. I picked it from six forms by their 1-day
physics on all seven windows, and picked the two shapes after seeing where they went when
fitted. It is not the best physics at 30 days, where `late clan month` gains 0.0158 over
`lean` against 0.0098. I did not run that one through the forests.

**Slopes** are exact, in `grown` in learn.rs. `pace_slopes_match_finite_differences` checks
every entry with everything switched on.

**The forests** keep the same 20 features. Two of them change because the physics did.
"Learned growth" is the mean log of the whole factor and now includes the fitted overall
productivity `up`, since the fit trades h against `up` and only the sum means the same in
every window. "Expected count" is the new count.

## The physics alone

All seven windows, one fit per window on the three before it. The final screen:

**1 day**, n 25635. `lean` gains +0.0754 over live ETAS. `again`, which is `lean` run through
the new code, differs from it by 0.0000 in every window.

| form | over `lean` | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
|---|---|---|---|---|---|---|---|---|
| birth | -0.0002 [-0.0008, +0.0003] | +0.0001 | -0.0002 | +0.0007 | -0.0024 | -0.0000 | +0.0003 | +0.0001 |
| parents | +0.0027 [+0.0004, +0.0052] | +0.0030 | +0.0039 | +0.0105 | +0.0000 | +0.0030 | +0.0001 | -0.0002 |
| line | -0.0001 [-0.0014, +0.0013] | +0.0021 | +0.0021 | +0.0010 | -0.0064 | +0.0009 | +0.0008 | +0.0005 |
| clan | +0.0013 [-0.0008, +0.0037] | +0.0033 | +0.0007 | +0.0095 | -0.0052 | +0.0031 | -0.0007 | +0.0004 |
| late | +0.0152 [+0.0110, +0.0197] | +0.0224 | +0.0168 | +0.0261 | +0.0122 | +0.0182 | +0.0064 | +0.0098 |
| late day | +0.0188 [+0.0139, +0.0242] | +0.0276 | +0.0100 | +0.0311 | +0.0183 | +0.0200 | +0.0099 | +0.0185 |
| late week | +0.0194 [+0.0145, +0.0251] | +0.0290 | +0.0121 | +0.0328 | +0.0164 | +0.0204 | +0.0106 | +0.0192 |
| late clan day | +0.0225 [+0.0164, +0.0299] | +0.0321 | +0.0134 | +0.0422 | +0.0207 | +0.0208 | +0.0120 | +0.0210 |
| recent | +0.0227 [+0.0173, +0.0285] | +0.0338 | +0.0157 | +0.0350 | +0.0183 | +0.0219 | +0.0152 | +0.0238 |
| late parents | +0.0184 [+0.0137, +0.0233] | +0.0269 | +0.0088 | +0.0298 | +0.0183 | +0.0202 | +0.0098 | +0.0185 |
| late clan month | +0.0200 [+0.0154, +0.0247] | +0.0315 | +0.0163 | +0.0272 | +0.0165 | +0.0222 | +0.0134 | +0.0177 |
| recent, parents | +0.0233 [+0.0176, +0.0295] | +0.0336 | +0.0153 | +0.0359 | +0.0187 | +0.0223 | +0.0164 | +0.0255 |
| sharp | -0.0031 [-0.0043, -0.0019] | -0.0027 | -0.0006 | -0.0051 | -0.0018 | -0.0026 | -0.0036 | -0.0048 |
| recent, sharp | +0.0230 [+0.0177, +0.0287] | +0.0344 | +0.0151 | +0.0360 | +0.0185 | +0.0218 | +0.0156 | +0.0240 |
| zones 5.5 | +0.0004 [-0.0001, +0.0008] | -0.0007 | +0.0002 | +0.0007 | +0.0001 | +0.0002 | +0.0010 | +0.0005 |
| recent, zones 5.5 | +0.0228 [+0.0173, +0.0286] | +0.0330 | +0.0158 | +0.0352 | +0.0181 | +0.0218 | +0.0159 | +0.0240 |

**7 days**, n 25561. `lean` gains +0.0445 over live ETAS. `again`, which is `lean` run through
the new code, differs from it by 0.0000 in every window.

| form | over `lean` | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
|---|---|---|---|---|---|---|---|---|
| birth | -0.0010 [-0.0024, +0.0001] | -0.0000 | -0.0006 | +0.0006 | -0.0016 | +0.0006 | -0.0049 | +0.0007 |
| parents | -0.0017 [-0.0039, +0.0001] | -0.0002 | -0.0003 | +0.0002 | -0.0030 | -0.0004 | -0.0060 | +0.0002 |
| line | -0.0029 [-0.0055, -0.0002] | +0.0016 | +0.0002 | +0.0050 | -0.0126 | -0.0033 | -0.0059 | -0.0001 |
| clan | -0.0017 [-0.0057, +0.0024] | +0.0053 | -0.0018 | +0.0098 | -0.0099 | -0.0015 | -0.0079 | -0.0001 |
| late | +0.0143 [+0.0087, +0.0201] | +0.0230 | +0.0185 | +0.0318 | +0.0056 | +0.0162 | +0.0040 | +0.0093 |
| late day | +0.0151 [+0.0063, +0.0251] | +0.0150 | +0.0128 | +0.0335 | +0.0035 | +0.0149 | +0.0006 | +0.0346 |
| late week | +0.0184 [+0.0116, +0.0258] | +0.0260 | +0.0134 | +0.0333 | +0.0067 | +0.0128 | +0.0118 | +0.0315 |
| late clan day | +0.0186 [+0.0114, +0.0271] | +0.0196 | +0.0172 | +0.0391 | +0.0007 | +0.0112 | +0.0134 | +0.0369 |
| recent | +0.0214 [+0.0140, +0.0293] | +0.0273 | +0.0122 | +0.0336 | +0.0080 | +0.0153 | +0.0224 | +0.0337 |
| late parents | +0.0179 [+0.0085, +0.0289] | +0.0159 | +0.0145 | +0.0394 | +0.0081 | +0.0203 | +0.0016 | +0.0339 |
| late clan month | +0.0169 [+0.0108, +0.0231] | +0.0293 | +0.0179 | +0.0214 | +0.0088 | +0.0195 | +0.0077 | +0.0217 |
| recent, parents | +0.0204 [+0.0132, +0.0280] | +0.0354 | +0.0105 | +0.0258 | +0.0046 | +0.0155 | +0.0205 | +0.0356 |
| sharp | -0.0011 [-0.0027, +0.0004] | -0.0007 | -0.0005 | +0.0004 | -0.0010 | -0.0006 | -0.0008 | -0.0048 |
| recent, sharp | +0.0213 [+0.0141, +0.0289] | +0.0274 | +0.0116 | +0.0325 | +0.0085 | +0.0148 | +0.0243 | +0.0313 |
| zones 5.5 | +0.0001 [-0.0002, +0.0004] | +0.0000 | -0.0005 | +0.0002 | -0.0001 | -0.0000 | +0.0007 | -0.0000 |
| recent, zones 5.5 | +0.0214 [+0.0140, +0.0295] | +0.0272 | +0.0118 | +0.0338 | +0.0077 | +0.0151 | +0.0229 | +0.0337 |

**30 days**, n 25312. `lean` gains +0.0250 over live ETAS. `again`, which is `lean` run through
the new code, differs from it by 0.0000 in every window.

| form | over `lean` | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
|---|---|---|---|---|---|---|---|---|
| birth | -0.0025 [-0.0066, +0.0005] | +0.0042 | +0.0006 | -0.0187 | -0.0036 | -0.0000 | +0.0002 | +0.0011 |
| parents | -0.0031 [-0.0070, -0.0001] | +0.0042 | -0.0011 | -0.0134 | -0.0073 | -0.0049 | +0.0014 | +0.0002 |
| line | -0.0058 [-0.0187, +0.0028] | +0.0085 | +0.0035 | -0.0446 | -0.0032 | -0.0042 | -0.0001 | +0.0014 |
| clan | -0.0007 [-0.0057, +0.0036] | +0.0080 | +0.0008 | +0.0033 | -0.0056 | -0.0031 | -0.0043 | +0.0013 |
| late | +0.0120 [+0.0072, +0.0163] | +0.0266 | +0.0137 | +0.0135 | +0.0004 | +0.0149 | +0.0136 | +0.0053 |
| late day | +0.0106 [+0.0051, +0.0156] | +0.0290 | +0.0077 | +0.0108 | -0.0030 | +0.0151 | +0.0174 | -0.0018 |
| late week | +0.0118 [+0.0068, +0.0171] | +0.0266 | +0.0140 | +0.0170 | -0.0038 | +0.0132 | +0.0146 | +0.0056 |
| late clan day | +0.0072 [+0.0014, +0.0132] | +0.0267 | +0.0105 | -0.0059 | +0.0034 | +0.0058 | +0.0086 | +0.0056 |
| recent | +0.0098 [+0.0022, +0.0168] | +0.0369 | +0.0120 | -0.0087 | -0.0020 | +0.0078 | +0.0202 | +0.0056 |
| late parents | +0.0117 [+0.0041, +0.0191] | +0.0440 | +0.0107 | -0.0005 | -0.0041 | +0.0145 | +0.0186 | +0.0034 |
| late clan month | +0.0158 [+0.0082, +0.0234] | +0.0439 | +0.0214 | +0.0043 | +0.0054 | +0.0161 | +0.0244 | -0.0013 |
| recent, parents | +0.0124 [+0.0029, +0.0214] | +0.0477 | +0.0137 | +0.0004 | -0.0021 | +0.0119 | +0.0213 | -0.0016 |
| sharp | +0.0003 [-0.0003, +0.0013] | -0.0000 | -0.0000 | +0.0025 | -0.0002 | -0.0001 | -0.0004 | +0.0008 |
| recent, sharp | +0.0100 [+0.0024, +0.0170] | +0.0373 | +0.0122 | -0.0072 | -0.0025 | +0.0078 | +0.0200 | +0.0059 |
| zones 5.5 | -0.0001 [-0.0005, +0.0003] | +0.0000 | -0.0000 | -0.0009 | +0.0001 | +0.0000 | +0.0001 | +0.0001 |
| recent, zones 5.5 | +0.0097 [+0.0021, +0.0166] | +0.0371 | +0.0117 | -0.0097 | -0.0019 | +0.0078 | +0.0203 | +0.0056 |

`late` is the event's own past 30 days with c = 0.01. `late X` adds record X with c = 1.
`late parents` is `late day` with kin. `sharp` gives parents that have been productive larger
shares when later events are attributed. `zones 5.5` lets events from M5.5 learn a zone
instead of from M6.

### The inherited power g, by window

The inherited factor is at birth for `birth` and at the issue for the others.

- At birth it flips sign at every horizon, and gains nothing. That is noise.
- At the issue and at 1 day, `parents`, `line` and `clan` are positive in all seven windows.
  There is something there, but it is worth 0.0027 at best.
- At 7 and 30 days the same powers swing from -1.9 to +6.3, against a prior width of 1. Those
  are not measurements of anything.
- Next to a clan's past week (`recent, parents`) the power is **negative in all 21 fits**. It
  is stable, but it is not inheritance. It says that when parents have been productive in
  total and the sequence has gone quiet, the total should count for less. It adds +0.0006 at 1
  day, -0.0010 at 7 and +0.0026 at 30, by physics alone. I did not run it through the forests.

| days | form | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
|---|---|---|---|---|---|---|---|---|
| 1 | birth | +0.17 | -0.16 | +0.21 | +1.02 | +0.13 | -0.00 | -0.13 |
| 1 | parents | +0.50 | +0.44 | +0.33 | +0.83 | +0.57 | +0.58 | +0.15 |
| 1 | line | +0.46 | +0.40 | +0.28 | +0.87 | +0.20 | +0.25 | +0.15 |
| 1 | clan | +0.53 | +0.55 | +0.32 | +1.10 | +0.52 | +0.54 | +0.15 |
| 1 | late parents | -0.51 | -0.71 | +0.24 | +0.18 | -0.11 | -0.45 | +0.05 |
| 1 | recent, parents | -1.30 | -1.24 | -1.08 | -1.01 | -0.77 | -0.88 | -0.90 |
| 7 | birth | -0.04 | -0.70 | +0.21 | +0.99 | +0.42 | -0.76 | -0.25 |
| 7 | parents | -0.09 | -0.81 | +0.01 | +0.75 | +0.69 | +0.65 | -0.15 |
| 7 | line | +0.36 | +0.30 | +0.22 | +3.50 | +1.35 | +0.72 | +0.06 |
| 7 | clan | +2.04 | +2.57 | +0.35 | +4.21 | +1.00 | +3.76 | +0.00 |
| 7 | late parents | -1.18 | -1.31 | +0.78 | +0.77 | +1.52 | -0.28 | -0.07 |
| 7 | recent, parents | -1.09 | -1.47 | -1.38 | -1.57 | -0.63 | -0.97 | -1.06 |
| 30 | birth | -1.14 | -1.90 | -1.63 | +1.18 | +0.34 | -0.07 | -1.32 |
| 30 | parents | -1.70 | +1.14 | -1.91 | +1.88 | +3.23 | +2.77 | +0.50 |
| 30 | line | -0.37 | -0.57 | -1.13 | +4.54 | +4.96 | +3.68 | +0.24 |
| 30 | clan | -0.25 | +2.56 | +0.20 | +6.26 | +4.92 | +4.16 | +0.64 |
| 30 | late parents | -0.61 | -1.29 | -1.12 | +2.69 | +2.06 | +1.46 | -0.81 |
| 30 | recent, parents | -0.83 | -1.47 | -1.26 | -1.93 | -1.50 | -1.28 | -1.58 |

### The fitted pace of `recent`

r1 never changes sign or strays far. r2 is steady at 1 day. At 7 days it drops to about zero
in 2004, where the fit moved to another valley (ln h 2.86), and at 30 days it ranges from 0.61
to 2.15. Read both with care. At 30 days the physics itself loses to `lean` in 2004 and 2006.

| days | window | ln a | ln h | ln b | up | base | r1 | r2 |
|---|---|---|---|---|---|---|---|---|
| 1 | 2000 | +4.05 | +0.37 | +0.84 | +0.30 | -0.12 | +0.31 | +0.79 |
| 1 | 2002 | +4.23 | +0.70 | +0.44 | +0.41 | -0.17 | +0.35 | +0.96 |
| 1 | 2004 | +4.05 | +0.80 | +0.98 | +0.43 | -0.06 | +0.37 | +0.86 |
| 1 | 2006 | +4.10 | +0.28 | +1.03 | +0.14 | +0.09 | +0.35 | +0.79 |
| 1 | 2008 | +3.99 | +0.37 | +0.78 | +0.25 | +0.09 | +0.35 | +0.76 |
| 1 | 2010 | +3.91 | +0.46 | +0.35 | +0.29 | +0.11 | +0.39 | +0.75 |
| 1 | 2012 | +3.36 | +0.31 | +2.40 | +0.25 | +0.13 | +0.38 | +0.71 |
| 7 | 2000 | +4.44 | +0.35 | +0.83 | +0.32 | -0.13 | +0.31 | +0.88 |
| 7 | 2002 | +4.46 | +0.87 | +1.18 | +0.50 | -0.21 | +0.39 | +0.83 |
| 7 | 2004 | +4.89 | +2.86 | +1.46 | +1.10 | -0.19 | +0.39 | -0.10 |
| 7 | 2006 | +4.10 | +0.62 | +1.54 | +0.45 | +0.01 | +0.44 | +0.53 |
| 7 | 2008 | +3.96 | +0.76 | +1.31 | +0.52 | +0.02 | +0.40 | +0.44 |
| 7 | 2010 | +4.90 | +0.53 | +0.47 | +0.38 | +0.07 | +0.35 | +0.61 |
| 7 | 2012 | +3.80 | +0.01 | +4.11 | +0.29 | +0.12 | +0.34 | +1.26 |
| 30 | 2000 | +4.48 | +0.83 | +0.91 | +0.52 | -0.18 | +0.32 | +0.61 |
| 30 | 2002 | +4.57 | +0.80 | +0.95 | +0.63 | -0.31 | +0.45 | +1.69 |
| 30 | 2004 | +4.55 | +1.00 | +0.85 | +0.68 | -0.23 | +0.43 | +2.15 |
| 30 | 2006 | +4.26 | -0.09 | +1.52 | +0.17 | +0.06 | +0.30 | +1.33 |
| 30 | 2008 | +4.23 | -0.28 | +1.80 | +0.13 | +0.09 | +0.21 | +0.80 |
| 30 | 2010 | +4.31 | +0.09 | +1.45 | +0.24 | +0.09 | +0.27 | +0.74 |
| 30 | 2012 | +4.42 | +0.41 | +1.22 | +0.48 | +0.07 | +0.39 | +1.01 |

## The full pipeline

Physics, then four forests, then the level correction, against the docs/next.md design.

| | 1 day | 7 days | 30 days |
|---|---|---|---|
| physics over live ETAS | +0.0981 [0.0839, 0.1142] | +0.0659 [0.0498, 0.0838] | +0.0348 [0.0231, 0.0459] |
| whole forecast over live ETAS | +0.1355 [0.1194, 0.1529] | +0.0993 [0.0810, 0.1184] | +0.0560 [0.0389, 0.0761] |
| **over next.md, 4 forests each** | **+0.0056 [0.0018, 0.0098]** | **+0.0029 [-0.0015, 0.0073]** | **-0.0059 [-0.0141, 0.0018]** |
| over next.md, 16 forests each | +0.0051 [0.0015, 0.0092] | +0.0026 [-0.0018, 0.0072] | -0.0048 [-0.0123, 0.0023] |
| 8 new + 8 old over 16 old | +0.0053 [0.0034, 0.0074] | +0.0040 [0.0019, 0.0063] | +0.0015 [-0.0021, 0.0050] |

The docs/next.md design gains +0.1299, +0.0964 and +0.0619 over live ETAS. Gains over it by
window:

| | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
|---|---|---|---|---|---|---|---|
| 1 day, 4 each | +.0070 | +.0014 | +.0105 | +.0000 | +.0058 | +.0104 | +.0018 |
| 1 day, 16 each | +.0073 | +.0010 | +.0090 | -.0007 | +.0047 | +.0108 | +.0016 |
| 1 day, 8 + 8 | +.0064 | +.0034 | +.0087 | +.0029 | +.0049 | +.0073 | +.0028 |
| 7 days, 4 each | +.0092 | -.0010 | +.0012 | -.0055 | +.0066 | +.0123 | -.0062 |
| 7 days, 16 each | +.0081 | +.0002 | +.0026 | -.0033 | +.0020 | +.0125 | -.0076 |
| 7 days, 8 + 8 | +.0075 | +.0022 | +.0040 | +.0007 | +.0043 | +.0086 | -.0005 |
| 30 days, 4 each | +.0170 | -.0005 | -.0232 | -.0249 | -.0162 | +.0069 | +.0054 |
| 30 days, 16 each | +.0157 | +.0010 | -.0221 | -.0212 | -.0118 | +.0053 | +.0052 |
| 30 days, 8 + 8 | +.0100 | +.0036 | -.0031 | -.0078 | +.0004 | +.0046 | +.0054 |

Each new set of four forests against the old set with the same seeds: +.0056 +.0051 +.0050
+.0047 at 1 day, +.0029 +.0024 +.0026 +.0024 at 7 days, -.0059 -.0047 -.0039 -.0046 at 30.
Seeds do not explain the 1-day gain. The ranges resample time, not seeds or choices.

### The same model was scored twice, and why

I first ran this model as `late clan week`. A screen then showed `again`, which should equal
`lean`, losing 0.0080 to it in the 2010 window at 7 days. The weight b of a zone is so weakly
held that the search ends in different valleys from different starts, and I had been starting
from the fitted pace of `lean`. I changed the start to the fixed `STEADY` that `lean` itself
uses, renamed the model `recent`, and ran it again.

**The new start is not the better fit.** In that window the old start reached a lower cost on
the training windows (68275.96 against 68280.36 for `again`, 68103.09 against 68106.19 for
this model) and forecast worse. I kept `STEADY` because it makes `again` equal `lean`, so that
a comparison shows the idea and not the start. But I made the change after seeing scores, and
it helped:

| over next.md | 1 day | 7 days | 30 days |
|---|---|---|---|
| `late clan week`, 4 each | +0.0045 [0.0010, 0.0088] | +0.0022 [-0.0019, 0.0064] | -0.0057 [-0.0138, 0.0016] |
| `late clan week`, 16 each | +0.0047 [0.0013, 0.0089] | +0.0010 [-0.0030, 0.0049] | -0.0044 [-0.0119, 0.0026] |
| `late clan week`, 8 + 8 | +0.0049 [0.0031, 0.0071] | +0.0034 [0.0014, 0.0054] | +0.0016 [-0.0020, 0.0050] |

So where a fit happens to start is worth up to 0.0016 at 7 days, as much as most ideas there.
The verdict is the same for both.

### Other pipelines

- `recent beside lean` gives the forests the learned growth and expected count of both models.
  Scored only from the old start. Over next.md with 4 forests each: +0.0040 [0.0009, 0.0075],
  -0.0003 [-0.0044, 0.0037], -0.0028 [-0.0105, 0.0039]. With 16 each: +0.0037 [0.0007,
  0.0072], -0.0005 [-0.0045, 0.0035], -0.0032 [-0.0107, 0.0033]. Averaging two sets of
  forests does better than giving one set both.
- `month` at 7 days (own past 30 days, shape c fitted): physics +0.0583, but -0.0011
  [-0.0106, 0.0062] over next.md, with -0.0346 in 2012.
- `month, day` at 1 day (shapes fitted): physics +0.0947, +0.0019 [-0.0013, 0.0051] over
  next.md, with -0.0060 in 2012.

Those last two are why the shapes are now fixed. When c is fitted, the likelihood has two
valleys. The 2012 fit fell into the other one, "learned growth" changed its meaning, and
forests trained on the earlier windows misread it.

## What else was tried

About 40 forms of the physics and 5 pipeline designs in 11 runs, so the best of them is
flattered. No correction for that is in the ranges.

**First round, 7 days, shapes fitted.** Gain over `lean`, pooled over the windows 2000-2008:
birth -0.0002, parents -0.0009, line -0.0025, clan -0.0001, day +0.0007, week +0.0161, half a
year +0.0073, clan day +0.0056, clan week +0.0065. Records that fade instead of stopping:
day -0.0025, week +0.0096, half a year +0.0080.

**Then on one to three windows (2000, 2002, 2004)**, stopped early when they showed nothing:

| form | gains |
|---|---|
| month | +.0228 +.0184 +.0313 |
| quarter | +.0231 +.0143 +.0338 |
| year | +.0191 +.0056 +.0329 |
| ever | +.0053 +.0000 +.0002 |
| month, week | +.0265 +.0136 +.0330 |
| ever, month | +.0252 +.0249 |
| week, clan week | +.0299 +.0008 |
| year, week | +.0220 +.0050 |
| fading month, week | +.0200 +.0034 |
| week, day | +.0171 -.0012 |
| sharp month | +.0226 +.0176 |
| birth, week | +.0225 |
| sharp week | +.0192 |
| zones 5.5, week | +.0189 |
| sharp | -.0008 |
| zones 5.5 | -.0002 |

**Second round, 1 day, shapes fitted from two starts**, window 2000 (and 2002): birth +.0002
(+.0001), parents +.0030 (+.0039), clan +.0031, day +.0095, week +.0229, month +.0222, clan
day +.0177, clan week +.0210, week and day +.0277, month and day +.0278, birth and month
+.0224, birth, month and day +.0276.

The fading records and fitted shapes are gone from the code. All of the above came from the
older start, so they may differ a little from the final screen.

**What the data say directly** (`probe`). For each aftershock due, how many followed, by what
the event had shown: the strongest split is between nothing and anything in the recent past.
Events that brought nothing lately get about 0.5 of what is due at 7 days against 0.8 for the
rest, and the split is two to threefold at 1 day. A record of kin does matter where a sequence
has one, but few expected events are in such places.

**What the finished design still misses** (`residue`). Sorting its forecasts by any of these
summaries leaves almost nothing: the best is the past week at 7 days, +0.0007, with recorded
over expected between 0.91 and 1.27 across bins. At 1 day every one is negative. So I would not
expect more from sequence summaries of M5+ events alone.

## Recommendation

- Do not swap `recent` in for `lean` at every horizon. It fails at 30 days and is not
  established at 7.
- **At 1 day `recent` is worth carrying into the combined design.** It holds up with matched
  seeds and from both starts, and never loses more than 0.0007 in a window.
- If the combined design can afford two sets of forests, the average of forests on `lean` and
  on `recent` has the best estimate at every horizon for the same number of forests, and is the
  only version with a range above zero at 7 days. Treat it as a new idea to be tested, because it was chosen on these same scores.
- Do not add inheritance, `sharp` or `zones 5.5`. `sharp` alone hurts at 1 day, by 0.0031
  [0.0019, 0.0043].

## Merge guide

Everything is in `learn.rs` and `trial.rs`. `engine.rs`, `trees.rs` and `level.rs` are
unchanged from `../soon`.

learn.rs
- `Pace` grows from 5 numbers to 9: ln a, ln h, ln b, up, base, g, ln k, r1, r2. Unused ones
  stay at `STEADY`, which is off for g, r1 and r2.
- `Form` says which records a model reads: `kin` and up to two of `late` with their shapes.
  `ALONE` is `lean`.
- `Moment` holds what every event has shown by one issue, for several forms at once. It
  replaces per-cell sums, because a clan needs the whole catalog.
- `Links` gained `natal`, `above` and `clan` for the records of relatives, and an optional
  `sharp`.
- `view`, `merge`, `grown` and `growth` take the new records. `merge` joins sources in finer
  steps when they send more than 0.2% of a cell's total.
- `pace` takes the form and always starts from `STEADY`. Do not start it elsewhere (see above).

trial.rs
- `Variant` gained `form`, `large`, `sharp`, `beside` and `like`. `like: Some("lean")` reuses
  the ETAS parameters fitted for `lean`, so a variant differs only in what it learns.
- `padded` reads older caches with 5-number paces.
- `dev <days> <variant> chosen trees` scores sixteen forests a side with matched seeds, and
  eight and eight. `screen <days>` scores all forms by physics alone. `probe` and `residue` are
  the two looks above, in `probe.rs`.

To merge only the winner, take `Form` with `late: [Some((Late::Days(30.), 0.01)),
Some((Late::Clan(7.), 1.))]`, `Moment`, `Links::clan` and the r1 and r2 parts of `grown`. Leave
out kin, `sharp`, `beside` and `probe.rs`. The variant is `recent`, with zones from M6, back 5
windows as in `lean`, and four forests on 20 features.

Tests that cover it: `deleting_the_future_changes_no_forecast` (every form, nonzero pace),
`merging_sources_keeps_the_count`, `merging_keeps_the_count_in_a_real_sequence`,
`pace_slopes_match_finite_differences`, `clans_add_up_and_stay_apart` and
`powers_of_zero_recover_the_simple_model`.
