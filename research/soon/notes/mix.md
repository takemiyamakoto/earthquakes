# What still helps on top of small triggers

Everything here uses 2000-2013 only. Gains are nats per M5+ earthquake in the whole pipeline (physics,
forests, level) unless a line says physics. 95% ranges in brackets. n is 25,635 events at 1 day,
25,561 at 7 and 25,312 at 30.

## In short

**Recommended: `m40 old quiet recent weigh + m40 old quiet`**, the plain average of two forecasts, at 1 and
7 days. **At 30 days the same with `joint` in both parts.** These are the names now in `FINAL`
(src/held.rs).

| | cells | 1 day | 7 days | 30 days, `joint` |
| --- | --- | ---: | ---: | ---: |
| over the design in docs/next.md | scored | +0.1051 [0.0913, 0.1213] | +0.0797 [0.0625, 0.0968] | +0.0798 [0.0676, 0.0935] |
| | new | +0.1028 [0.0899, 0.1177] | +0.0807 [0.0636, 0.0981] | +0.0779 [0.0662, 0.0912] |
| over `m40 early` | scored | +0.0201 [0.0156, 0.0244] | +0.0229 [0.0187, 0.0272] | +0.0257 [0.0204, 0.0313] |
| | new | +0.0214 [0.0174, 0.0253] | +0.0227 [0.0187, 0.0269] | +0.0249 [0.0198, 0.0302] |
| over `m40 old quiet` alone | scored | +0.0041 [0.0019, 0.0063] | +0.0042 [0.0022, 0.0063] | +0.0082 [0.0050, 0.0116] |
| | new | +0.0044 [0.0024, 0.0064] | +0.0039 [0.0020, 0.0059] | +0.0080 [0.0046, 0.0112] |

- **The older record is the large step**, +0.016 to +0.019 at every horizon. It is worth less in recent
  windows: +0.0122, +0.0112 and +0.0133 from 2008 on, against +0.0199, +0.0258 and +0.0225 before.
- **The step of round one survives on the new base** and passes the rule. It is small, about a
  twentieth of the whole gain over docs/next.md.
- **Nothing was scored after 2013.** `final` is ready and was never run. Its dry run on 2000-2013 gives
  the numbers of `mix`.
- **2011 is a draw at 7 days**, +0.0008 over docs/next.md and -0.0045 on the new cells. Every other year from
  2000 to 2013 is ahead, at every horizon.
- **Expect less on new years.** Gains over docs/next.md are smaller from 2008 on (+0.0916, +0.0566
  and +0.0612) than before (+0.1179, +0.1014 and +0.0974), and all choices were made on these years.

The first part below is round two. Round one, on `m40 early`, follows it unchanged but for headings and
its recommendation.

## Round two: the older record in the maps

### The port

`m40 old quiet` is `m40 early` with the record of 1973-1989 behind all four background maps, as found in
../soon-old. Only what it needs was taken over (src/old.rs): old epicenters of M4.8+ sharpen the maps inside each
region, M4.8+ since 1990 alone set how much a region gets, and old ones are judged lone by the
threshold of the M4.8+ list. Fading, depth, clustering and the other settings were left out.

| Physics over `m40 early` | 1 day | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| here | +0.0205 [0.0174, 0.0235] | +0.0217 [0.0179, 0.0258] | +0.0202 [0.0155, 0.0248] |
| ../soon-old | +0.0205 [0.0174, 0.0235] | +0.0217 [0.0179, 0.0258] | +0.0202 [0.0155, 0.0248] |

Everything here was fitted from nothing. The ETAS parameters of all 21 windows agree with those
kept by ../soon-old to 2e-16, so the maps are the same. The pace was fitted by the rewritten code
of this crate, which stops up to 0.002 away. Counts differ by 0.02% or less on average in every window, and
by more than 1% in 13 of the 536,000 spots, all at 1 day, for the reason given under
"Checks of round one".

### Scores

Gain per M5+ earthquake in the whole pipeline: physics, forests, level. Sixteen forests a part, so 16
against 16 where one side is a single design and 32 against 32 for an average. "Combined" is
`m40 old quiet recent weigh + m40 old quiet`. "New" cells are 60 per earthquake, drawn from the
physics of `m40 old quiet`. "docs/next.md" is that design as it stands, with its own four forests.

| | cells | 1 day | 7 days | 30 days |
| --- | --- | ---: | ---: | ---: |
| `m40 old quiet` over `m40 early` | scored | +0.0162 [+0.0118, +0.0204] | +0.0187 [+0.0148, +0.0229] | +0.0180 [+0.0135, +0.0229] |
| `m40 old quiet` over `m40 early` | new | +0.0174 [+0.0137, +0.0209] | +0.0190 [+0.0151, +0.0232] | +0.0172 [+0.0128, +0.0216] |
| **combined over `m40 old quiet`** | scored | +0.0041 [+0.0019, +0.0063] | +0.0042 [+0.0022, +0.0063] | +0.0031 [+0.0002, +0.0060] |
| **combined over `m40 old quiet`** | new | +0.0044 [+0.0024, +0.0064] | +0.0039 [+0.0020, +0.0059] | +0.0033 [+0.0006, +0.0062] |
| combined over the design recommended before | scored | +0.0160 [+0.0117, +0.0201] | +0.0181 [+0.0143, +0.0221] | +0.0194 [+0.0148, +0.0242] |
| combined over the design recommended before | new | +0.0177 [+0.0140, +0.0212] | +0.0184 [+0.0147, +0.0223] | +0.0188 [+0.0143, +0.0230] |
| `m40 old quiet` over docs/next.md | scored | +0.1011 [+0.0865, +0.1175] | +0.0751 [+0.0577, +0.0922] | +0.0718 [+0.0592, +0.0853] |
| `m40 old quiet` over docs/next.md | new | +0.0986 [+0.0848, +0.1135] | +0.0763 [+0.0589, +0.0937] | +0.0701 [+0.0584, +0.0831] |
| combined over docs/next.md | scored | +0.1051 [+0.0913, +0.1213] | +0.0797 [+0.0625, +0.0968] | +0.0747 [+0.0612, +0.0893] |
| combined over docs/next.md | new | +0.1028 [+0.0899, +0.1177] | +0.0807 [+0.0636, +0.0981] | +0.0732 [+0.0604, +0.0876] |
| `joint` combined over combined | scored | not run | not run | +0.0051 [+0.0021, +0.0085] |
| `joint` combined over combined | new | not run | not run | +0.0048 [+0.0017, +0.0080] |
| `joint` combined over docs/next.md | scored | not run | not run | +0.0798 [+0.0676, +0.0935] |
| `joint` combined over docs/next.md | new | not run | not run | +0.0779 [+0.0662, +0.0912] |

By two-year window, named by its first year, with ranges for the years before 2008 and from 2008 on:

| | days | cells | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 | to 2007 | from 2008 |
| --- | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `m40 old quiet` over `m40 early` | 1 | scored | +.0377 | +.0276 | +.0074 | +.0135 | +.0241 | +.0040 | +.0104 | +0.0199 [+0.0138, +0.0263] | +0.0122 [+0.0069, +0.0187] |
| `m40 old quiet` over `m40 early` | 1 | new | +.0383 | +.0332 | +.0075 | +.0140 | +.0215 | +.0073 | +.0118 | +0.0214 [+0.0158, +0.0271] | +0.0131 [+0.0092, +0.0172] |
| `m40 old quiet` over `m40 early` | 7 | scored | +.0347 | +.0345 | +.0145 | +.0237 | +.0186 | +.0056 | +.0106 | +0.0258 [+0.0197, +0.0319] | +0.0112 [+0.0061, +0.0164] |
| `m40 old quiet` over `m40 early` | 7 | new | +.0358 | +.0342 | +.0134 | +.0239 | +.0216 | +.0040 | +.0123 | +0.0258 [+0.0202, +0.0317] | +0.0119 [+0.0066, +0.0172] |
| `m40 old quiet` over `m40 early` | 30 | scored | +.0410 | +.0344 | +.0171 | +.0068 | +.0183 | +.0102 | +.0119 | +0.0225 [+0.0156, +0.0297] | +0.0133 [+0.0069, +0.0195] |
| `m40 old quiet` over `m40 early` | 30 | new | +.0395 | +.0334 | +.0161 | +.0091 | +.0158 | +.0084 | +.0118 | +0.0224 [+0.0158, +0.0291] | +0.0117 [+0.0058, +0.0177] |
| **combined over `m40 old quiet`** | 1 | scored | +.0040 | +.0030 | +.0093 | +.0018 | +.0062 | +.0055 | -.0021 | +0.0045 [+0.0021, +0.0069] | +0.0037 [+0.0001, +0.0073] |
| **combined over `m40 old quiet`** | 1 | new | +.0050 | +.0039 | +.0077 | +.0005 | +.0051 | +.0077 | -.0005 | +0.0041 [+0.0020, +0.0064] | +0.0047 [+0.0010, +0.0081] |
| **combined over `m40 old quiet`** | 7 | scored | +.0043 | +.0004 | +.0050 | +.0068 | +.0024 | +.0045 | +.0050 | +0.0045 [+0.0020, +0.0071] | +0.0039 [+0.0008, +0.0072] |
| **combined over `m40 old quiet`** | 7 | new | +.0036 | +.0017 | +.0053 | +.0056 | +.0013 | +.0054 | +.0032 | +0.0043 [+0.0021, +0.0066] | +0.0035 [+0.0005, +0.0064] |
| **combined over `m40 old quiet`** | 30 | scored | +.0094 | +.0051 | +.0090 | +.0021 | -.0004 | -.0041 | +.0065 | +0.0061 [+0.0018, +0.0108] | -0.0001 [-0.0034, +0.0030] |
| **combined over `m40 old quiet`** | 30 | new | +.0108 | +.0038 | +.0084 | +.0012 | +.0008 | -.0032 | +.0066 | +0.0057 [+0.0012, +0.0105] | +0.0007 [-0.0026, +0.0036] |
| combined over the design recommended before | 1 | scored | +.0379 | +.0271 | +.0098 | +.0125 | +.0245 | +.0031 | +.0085 | +0.0202 [+0.0145, +0.0264] | +0.0115 [+0.0057, +0.0176] |
| combined over the design recommended before | 1 | new | +.0373 | +.0326 | +.0114 | +.0134 | +.0235 | +.0062 | +.0114 | +0.0219 [+0.0165, +0.0275] | +0.0132 [+0.0088, +0.0175] |
| combined over the design recommended before | 7 | scored | +.0342 | +.0326 | +.0141 | +.0231 | +.0181 | +.0040 | +.0120 | +0.0250 [+0.0191, +0.0310] | +0.0107 [+0.0060, +0.0155] |
| combined over the design recommended before | 7 | new | +.0350 | +.0325 | +.0134 | +.0224 | +.0211 | +.0025 | +.0138 | +0.0248 [+0.0192, +0.0304] | +0.0115 [+0.0070, +0.0165] |
| combined over the design recommended before | 30 | scored | +.0436 | +.0420 | +.0208 | +.0125 | +.0159 | +.0054 | +.0133 | +0.0274 [+0.0208, +0.0348] | +0.0109 [+0.0044, +0.0171] |
| combined over the design recommended before | 30 | new | +.0418 | +.0424 | +.0209 | +.0150 | +.0145 | +.0022 | +.0132 | +0.0279 [+0.0211, +0.0348] | +0.0091 [+0.0031, +0.0153] |
| `m40 old quiet` over docs/next.md | 1 | scored | +.1202 | +.1136 | +.1074 | +.1125 | +.0878 | +.0594 | +.1342 | +0.1130 [+0.0945, +0.1333] | +0.0885 [+0.0647, +0.1167] |
| `m40 old quiet` over docs/next.md | 1 | new | +.1309 | +.1146 | +.1062 | +.1061 | +.0744 | +.0633 | +.1243 | +0.1132 [+0.0957, +0.1308] | +0.0831 [+0.0622, +0.1064] |
| `m40 old quiet` over docs/next.md | 7 | scored | +.1164 | +.0966 | +.1115 | +.0707 | +.0844 | +.0111 | +.0761 | +0.0967 [+0.0752, +0.1202] | +0.0521 [+0.0292, +0.0736] |
| `m40 old quiet` over docs/next.md | 7 | new | +.1174 | +.0933 | +.1112 | +.0785 | +.0934 | +.0063 | +.0746 | +0.0986 [+0.0765, +0.1214] | +0.0527 [+0.0303, +0.0756] |
| `m40 old quiet` over docs/next.md | 30 | scored | +.1359 | +.0819 | +.0583 | +.0821 | +.0654 | +.0428 | +.0625 | +0.0874 [+0.0687, +0.1070] | +0.0553 [+0.0402, +0.0710] |
| `m40 old quiet` over docs/next.md | 30 | new | +.1334 | +.0884 | +.0639 | +.0773 | +.0614 | +.0372 | +.0596 | +0.0881 [+0.0698, +0.1066] | +0.0510 [+0.0362, +0.0659] |
| combined over docs/next.md | 1 | scored | +.1246 | +.1167 | +.1168 | +.1150 | +.0933 | +.0644 | +.1314 | +0.1179 [+0.0995, +0.1381] | +0.0916 [+0.0692, +0.1178] |
| combined over docs/next.md | 1 | new | +.1360 | +.1186 | +.1144 | +.1073 | +.0788 | +.0704 | +.1228 | +0.1177 [+0.1003, +0.1355] | +0.0870 [+0.0679, +0.1086] |
| combined over docs/next.md | 7 | scored | +.1207 | +.0971 | +.1168 | +.0780 | +.0867 | +.0164 | +.0820 | +0.1014 [+0.0790, +0.1260] | +0.0566 [+0.0349, +0.0774] |
| combined over docs/next.md | 7 | new | +.1209 | +.0950 | +.1166 | +.0846 | +.0946 | +.0126 | +.0794 | +0.1031 [+0.0808, +0.1266] | +0.0569 [+0.0357, +0.0787] |
| combined over docs/next.md | 30 | scored | +.1442 | +.0870 | +.0660 | +.0846 | +.0642 | +.0393 | +.0691 | +0.0930 [+0.0723, +0.1152] | +0.0553 [+0.0397, +0.0716] |
| combined over docs/next.md | 30 | new | +.1432 | +.0922 | +.0711 | +.0791 | +.0613 | +.0346 | +.0665 | +0.0935 [+0.0728, +0.1142] | +0.0517 [+0.0364, +0.0673] |
| `joint` combined over combined | 30 | scored | +.0011 | +.0085 | +.0013 | +.0065 | +.0079 | +.0078 | +.0007 | +0.0043 [+0.0006, +0.0078] | +0.0059 [+0.0009, +0.0114] |
| `joint` combined over combined | 30 | new | +.0009 | +.0084 | +.0012 | +.0065 | +.0091 | +.0043 | +.0022 | +0.0043 [+0.0012, +0.0076] | +0.0053 [+0.0000, +0.0111] |
| `joint` combined over docs/next.md | 30 | scored | +.1453 | +.0956 | +.0674 | +.0911 | +.0721 | +.0470 | +.0698 | +0.0974 [+0.0779, +0.1180] | +0.0612 [+0.0471, +0.0760] |
| `joint` combined over docs/next.md | 30 | new | +.1441 | +.1007 | +.0723 | +.0856 | +.0704 | +.0388 | +.0687 | +0.0977 [+0.0783, +0.1172] | +0.0570 [+0.0425, +0.0714] |

**The step of round one passes the rule on the new base.** The combined design is ahead of
`m40 old quiet` at 1 and 7 days with ranges above zero at both, on both draws, and loses nothing at 30.
It is ahead in 6 of 7 windows at 1 day and 7 of 7 at 7 days.

- **At 30 days the plain step is worth nothing in recent windows**: -0.0001 [-0.0034, 0.0030] from 2008 on,
  +0.0007 [-0.0026, 0.0036] on the new cells. All of its +0.0031 comes from 2000-2007.
- **`joint` at 30 days passes the test set for it**, a range above zero on both draws: +0.0051 and +0.0048
  over the plain average, ahead in all seven windows on both. From 2008 on the lower end is at zero on
  the new cells (+0.0053 [0.0000, 0.0111]), so take it as likely rather than settled. It was not
  tried at 1 or 7 days, because it did not pass there in round one.
- **2010-2011 at 7 days is still the weak window**, +0.0164 over docs/next.md and +0.0126 on the new cells. The
  reasons are under round one. Without the issues before M8.5+ it is +0.0430.
- **The steps nearly add.** The combined design gains +0.0201 over `m40 early` at 1 day, where the two
  steps apart gained +0.0162 and +0.0041. At 7 days it is +0.0229 against +0.0187 and +0.0048.
- **Physics.** `m40 old quiet recent weigh` over `m40 old quiet`: +0.0172 [0.0125, 0.0225] at 1 day,
  +0.0172 [0.0110, 0.0242] at 7 and +0.0100 [0.0026, 0.0191] at 30. A small offspring counts for 0.11 to 0.34 at 1 day,
  as on `m40 early`. At 30 days the first window no longer ends in the other valley (1.4 instead of
  43).
- **Against sixteen forests of the docs/next.md design** instead of its own four, the combined design
  gains +0.1047, +0.0787 and +0.0738 at 1, 7 and 30 days (`joint` at 30: +0.0789), up to 0.001
  less.
- Three designs were scored in this round, by the plan at the end of this file, and none was changed
  after its score.

## The held-back score, prepared and not run

`final` has not been run and nothing after 2013 was scored. src/held.rs names one design for each
horizon in `FINAL`. Change a name there, build, and run

```sh
cd research/soon-mix
cargo build --release --offline --locked
export ATLAS_THREADS=8
target/release/soon-mix ready 1     # is everything in place? also 7, 30
target/release/soon-mix dry 1       # 2000-2013 only, again if the design changed. Also 7, 30
target/release/soon-mix final 1     # once. Then final 7, then final 30
```

- **What it writes.** results/<days>.json and the same as a printed sheet. It stops at the start if that
  file exists, and prints no number before all are known.
- **What it scores**, in 2000-2013, 2014-2025, 2026 alone, all years, and M6+ of 2014-2025: the design over
  the design in docs/next.md (its own four cached forests and level), over the live folded surface, over
  the live ETAS and over its own physics, the new physics alone over `lean`, and the older comparisons for
  reference. Also recorded against expected totals for all six forecasts, each year alone for the first
  three comparisons, and the years ahead.
- **M6+** counts are the M5+ counts times the share of M6+ on record in the same years, so that line
  tests places and times and not how many M6+ there were.
- **Everything twice**, on the scored cells and on 60 new cells per earthquake drawn from the physics of
  `m40 old quiet`. The docs/next.md design is read there with its own fits and forests, which are
  grown again and checked against the cached ones. The live ETAS and folded surface are read there too.
  Levels come from the scored cells, as in the forecast.
- **What it needs**: `spots-<days>-2026`, `lean-*` and `four forests, 20 features-lean-*` in `.cache/next`,
  read there and never linked, the live models in `.cache/outlook/windows`, and small.csv and
  old.csv in `.cache/soon`. `ready` looks for all of them. No name with 2028 is ever read.
- **The dry run** takes the same steps with windows through 2012 and lets 2008-2012 and 2013 stand in for
  the years held back, so that every line of the sheet is exercised. It writes results/dry-<days>.json.
  `final` compares its own 2000-2013 with that file and prints the largest difference.

**What the dry run showed.** For the designs in `FINAL`, and the plain average at 30 days, the gain over
docs/next.md and its range equal those of `mix` to every printed digit, for 2000-2013 and 2000-2007, on
the scored and the new cells (16 comparisons):

| dry run, 2000-2013 | 1 day | 7 days | 30 days, `joint` |
| --- | ---: | ---: | ---: |
| design over next.md, scored cells | +0.1051 [0.0913, 0.1213] | +0.0797 [0.0625, 0.0968] | +0.0798 [0.0676, 0.0935] |
| design over next.md, new cells | +0.1028 [0.0899, 0.1177] | +0.0807 [0.0636, 0.0981] | +0.0779 [0.0662, 0.0912] |
| design over live folded, scored cells | +0.1755 [0.1533, 0.1997] | +0.1419 [0.1164, 0.1707] | +0.1160 [0.0923, 0.1442] |
| design over live folded, new cells | +0.1761 [0.1568, 0.1978] | +0.1449 [0.1205, 0.1725] | +0.1173 [0.0948, 0.1443] |
| design over live etas, scored cells | +0.2350 [0.2125, 0.2601] | +0.1761 [0.1518, 0.2037] | +0.1417 [0.1182, 0.1719] |
| design over live etas, new cells | +0.2368 [0.2170, 0.2612] | +0.1801 [0.1567, 0.2076] | +0.1419 [0.1204, 0.1712] |
| its physics over lean, scored cells | +0.1165 [0.0999, 0.1356] | +0.0852 [0.0650, 0.1063] | +0.0763 [0.0614, 0.0928] |
| its physics over lean, new cells | +0.1148 [0.0995, 0.1316] | +0.0855 [0.0664, 0.1063] | +0.0757 [0.0614, 0.0918] |

`mix` and `dry` share the code that makes the counts, so this checks the sheet and not the counts. A
separate Python script read the cached counts and spots and got the same gain of the physics over the live
ETAS, the same expected totals and the same M6+ line to six decimals, at all three horizons.

**How long.** `final` was not run, so this is an estimate. Step times grow in a straight line with the
length of the record, and I carried those of 2004-2012 on to 2014-2026. With eight threads and the machine
as busy as it was today, that gives about 1 hour at 1 day, 1 hour at 7 and 1.5 hours at 30, of which
half an hour is `joint`. `joint` at 30 reads the 1-day and 7-day physics too, so run `final 30` last. A run that
stops can be started again and takes up where it left off, having printed no score. It adds about 5
GB to `.cache/soon-mix`.

**Not covered by the dry run**: any window from 2014 on. `ready` checks that the inputs are there, but
the fits, new cells and forests of those seven windows will be made for the first time in `final`.

## Checks

- `cargo test --release --offline --locked`: 45 passed, 0 failed. `cargo clippy --release --offline --locked
  --all-targets -- -D warnings` and `cargo fmt --check`: clean.
- **Nothing after an issue enters its forecast.** `deleting_the_future_changes_no_forecast` now builds its
  maps with an older record, from the same cut catalog.
  `maps_do_not_change_when_later_earthquakes_are_deleted` compares all maps of a window.
- **The same on the real catalog.** `soon-mix cut <days> "m40 old quiet" "m40 old quiet recent weigh"`
  deletes every earthquake from the first issue after the M9.1 of March 2011 on, makes the maps,
  the regional maps, the ETAS fit, the pace, the counts and the 26 features of the 2010 window again, and
  compares them for all issues before the cut. The largest relative difference is rounding (5e-9 is one
  feature close to zero):

  | | maps | ETAS fit | pace | counts | features | cells and issues |
  | --- | ---: | ---: | ---: | ---: | ---: | ---: |
  | `m40 old quiet`, 1 day | 2.2e-16 | 1.5e-16 | 0 | 2.2e-16 | 7.0e-16 | 20,941 |
  | `m40 old quiet recent weigh`, 1 day | 2.2e-16 | 1.5e-16 | 1.3e-16 | 7.4e-14 | 5.8e-13 | 20,941 |
  | `m40 old quiet`, 7 days | 2.2e-16 | 0 | 1.2e-16 | 2.2e-16 | 2.9e-16 | 21,873 |
  | `m40 old quiet recent weigh`, 7 days | 2.2e-16 | 0 | 1.3e-16 | 2.2e-16 | 2.9e-16 | 21,873 |
  | `m40 old quiet`, 30 days | 2.2e-16 | 1.6e-16 | 2.0e-16 | 2.2e-16 | 6.4e-16 | 23,591 |
  | `m40 old quiet recent weigh`, 30 days | 2.2e-16 | 1.6e-16 | 1.1e-13 | 1.2e-13 | 5.3e-9 | 23,591 |
- `without_an_old_record_the_maps_are_as_before` and `old_earthquakes_move_background_within_a_region_only`
  cover the port, `lone_follows_time_order_across_1990` the seam in 1990.
- The new cells of every window are checked as in round one: 1,000 scored cells and every forest are read
  again and must match. The counts of `lean` and `m40 early`, cached by other crates, are met to 2e-4 in
  the log on average. Single cells minutes after a mainshock are off by up to 0.05 (see round one).
- Files of docs/next.md are read from `.cache/next` and nowhere else, and only by three name
  prefixes. No file with 2028 in its name was read or linked.

**Not done or not checked**

- `final`, and any step on a window from 2014 on.
- `joint` on the new base at 1 and 7 days. Averages with `m45 early` on the new base.
- A reporting delay on the new base.
- The catalog of 1973-1989 itself. I took .cache/soon/old.csv as ../soon-old left it.
- A model file for the website. An average of two forecasts needs two fits and 32 forests.

**Disk.** `.cache/soon-mix` holds 23 GB, of which 14 GB are here alone and the rest hard links shared with
other crates. `dense *` (518 files, 5.8 GB) are the new cells of round one. Nothing here reads them now, so
`rm .cache/soon-mix/dense\ *` is safe. It frees 2.1 GB at once and the rest when ../soon-dense drops its
links. `60 from old*` (9.2 GB) can go once `final` has been run. `mix` then takes half an hour to an
hour a horizon to make them again.

## Merge guide

What changed since round one, on top of the list under "Merge guide of round one":

| File | Change |
| --- | --- |
| src/old.rs | New. `Record` (which earthquakes are lone), `fourth` (the fourth map) and `maps` (all four with the old record). |
| src/sharp.rs | `dues`, the factor that gives each region its share. `share` takes the time since which M4.8+ set the level. |
| src/trial.rs | `Setup.before`, `Variant.old`, `record`. `maps_for` takes the variant, and so does every call of it. A fit's name says `old`. `look` is split into `fitted` and `seen`. `Live` reads the live ETAS and the folded surface at any cells. `kept` returns what it reads back from the file, so a first run and a repeat agree to the last bit. Files of `next` are read in `.cache/next`. New commands `cut`, `dry`, `ready`. |
| src/held.rs | New. The held-back score. The old `finish` is gone. |
| src/mix.rs | Three rivals instead of two, and the docs/next.md design as it stands. `Bench` is public. |
| src/dense.rs | New cells come from `m40 old quiet`, are kept by window, and carry the live model too. |

New physics needs a new name for the variant and for each one built on it with `like`. If the physics
that draws the new cells changes, change `DRAWN` and `DRAW` in dense.rs together.

## Round one: `recent`, `joint` and averages on `m40 early`

**The result of this round was `m40 recent weigh + m40 early`**, the plain average of two forecasts.
Its 60 new cells were drawn from `m40 early`.

| | 1 day | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| over `m40 early`, scored draw | +0.0041 [0.0021, 0.0061] | +0.0048 [0.0023, 0.0073] | +0.0012 [-0.0018, 0.0045] |
| over `m40 early`, 60 new cells per earthquake | +0.0037 [0.0018, 0.0057] | +0.0043 [0.0022, 0.0065] | not run |
| over the design in docs/next.md, scored draw | +0.0888 [0.0751, 0.1049] | +0.0607 [0.0446, 0.0769] | +0.0544 [0.0421, 0.0678] |

- It is a small step, 5% to 9% of what `m40 early` gained over docs/next.md at 1 and 7 days. It
  gains in 6 of 7 windows at 1 day, 7 of 7 at 7 days and 5 of 7 at 30, and as much after 2007
  (+0.0039 and +0.0047 at 1 and 7 days) as before (+0.0043 and +0.0050).
- One half is `m40 early` as it is. The other half, `m40 recent weigh`, takes the same ETAS fits
  and learns more from each sequence: what the past days brought (`recent`), and how much a small
  aftershock should count (`weigh`, new here).
- `joint` on `m40 early` adds nothing at 1 or 7 days and +0.0067 [0.0034, 0.0105] at 30, in all
  seven windows. If the 30-day forecast may have its own last stage, use `joint m40 recent weigh +
  joint m40 early` there: +0.0083 [0.0049, 0.0118], also ahead in all seven windows.
- The average of `m40 early` and `m45 early` does not pass.
- 2010-2011 is weak at 7 days because of two weekly forecasts issued hours before the M8.8 and
  M9.1. Part of that is a flaw in how small aftershocks were counted, which `weigh` corrects in
  every window. The forests undo the correction in the week of the M9.1 itself.

**How far to trust it.** I scored 12 designs in the full pipeline and 9 new forms by physics, all
on the years that choose. Expect less on new years. No design was scored after 2013. `final` was
never run.

### Results

Sixteen forests for each part of a design, and as many for `m40 early` on the other side: 16
against 16, or 32 against 32 for an average. "60 new cells" replaces the six control cells per
earthquake by 60 drawn afresh (dense.rs, after research/soon-audit).

| Design | 1 day, scored draw | 1 day, 60 new cells | 7 days | 30 days | Passes |
| --- | ---: | ---: | ---: | ---: | --- |
| `m45 early` | -0.0170 [-0.0240, -0.0107] | not run | -0.0055 [-0.0141, +0.0031] | -0.0060 [-0.0124, +0.0009] | no |
| `m40 early, 20` | -0.0035 [-0.0070, -0.0006] | -0.0011 [-0.0032, +0.0010] | -0.0011 [-0.0044, +0.0022] | -0.0013 [-0.0065, +0.0048] | no |
| `m40 early + m45 early` | +0.0005 [-0.0021, +0.0031] | not run | +0.0026 [-0.0016, +0.0068] | +0.0007 [-0.0025, +0.0040] | no, no range above zero |
| `joint m40 early` | -0.0000 [-0.0037, +0.0044] | +0.0015 [-0.0007, +0.0035] | +0.0005 [-0.0039, +0.0036] | +0.0067 [+0.0034, +0.0105] | no, nothing at 1 day |
| `m40 recent` | +0.0030 [-0.0002, +0.0063] | +0.0026 [-0.0003, +0.0055] | +0.0043 [-0.0006, +0.0091] | +0.0024 [-0.0038, +0.0090] | no, no range above zero |
| `m40 recent weigh` | +0.0035 [-0.0005, +0.0075] | +0.0029 [-0.0011, +0.0068] | +0.0053 [+0.0008, +0.0099] | -0.0026 [-0.0083, +0.0035] | **yes**, by 7 days alone |
| `m40 recent weigh, 20` | -0.0009 [-0.0062, +0.0041] | +0.0011 [-0.0037, +0.0061] | +0.0047 [-0.0006, +0.0098] | -0.0008 [-0.0081, +0.0067] | no |
| `joint m40 recent weigh` | +0.0021 [-0.0041, +0.0081] | +0.0031 [-0.0017, +0.0077] | +0.0056 [+0.0002, +0.0109] | +0.0059 [+0.0009, +0.0111] | **yes**, by a hair, by 7 days alone |
| `m40 recent weigh + m45 early` | +0.0035 [-0.0004, +0.0070] | +0.0041 [+0.0006, +0.0075] | +0.0064 [+0.0019, +0.0114] | +0.0021 [-0.0022, +0.0061] | **yes**, by 7 days alone |
| `m40 recent weigh + m40 early` | +0.0041 [+0.0021, +0.0061] | +0.0037 [+0.0018, +0.0057] | +0.0048 [+0.0023, +0.0073] | +0.0012 [-0.0018, +0.0045] | **yes**, at 1 and 7 days |
| `joint m40 recent weigh + joint m45 early` | +0.0022 [-0.0033, +0.0075] | +0.0039 [-0.0008, +0.0083] | +0.0066 [+0.0007, +0.0124] | +0.0085 [+0.0038, +0.0129] | **yes**, by 7 days alone |
| `joint m40 recent weigh + joint m40 early` | +0.0036 [-0.0009, +0.0082] | +0.0048 [+0.0016, +0.0079] | +0.0049 [-0.0001, +0.0089] | +0.0083 [+0.0049, +0.0118] | no, by a hair |

The rule: ahead at 1 and 7 days, a range above zero at one of them, and no more than 0.005 lost at
30 days, on the scored draw.

- **At 1 day only an average has a gain that I would call established.** `m40 recent weigh +
  m40 early` is above zero on both draws. `m40 recent weigh` alone (+0.0035 and +0.0029),
  `joint` of it (+0.0021 and +0.0031) and `m40 recent` (+0.0030 and +0.0026) are ahead on
  both, but every one of those ranges includes zero.
- **20 or 26 features.** On the 60 new cells the last six features add 0.0011 [-0.0010, 0.0032] at 1
  day and 0.0009 [-0.0023, 0.0039] at 7. At 30 days they add 0.0013 [-0.0048, 0.0065] on the
  scored draw. Neither choice is established. With `m40 recent weigh` they add 0.0018 at 1 day
  (new cells), and lose 0.0018 at 30. I kept 26 because it is never behind for `m40 early`, not
  because it is proven.
- **Why average with the base?** The two halves share fits, forests' settings and most of their
  errors, so the mean is not much better than the better half. It is much steadier: the range is
  half as wide, and the worst window at 1 day is -0.0007 instead of -0.0077. I did not find out why
  the forests turn a physics gain of 0.0222 in 2012-2013 into a loss for `m40 recent weigh`.
- `m40 recent weigh + m45 early` scores more at 7 days (+0.0064), but it needs a second ETAS fit,
  its 1-day range includes zero on the scored draw, and it loses 0.0127 in 2012-2013 at 1 day.

**Noise of the seeds.** Sixteen forests of `m40 early` against sixteen others differ by 0.0002 at 1
day, 0.0008 at 7 and 0.0000 at 30, before the level. The ranges do not include that.

### By window

**1 day, scored draw**

| Design | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `m45 early` | -0.0066 | -0.0143 | -0.0202 | -0.0188 | -0.0083 | -0.0118 | -0.0411 |
| `m40 early, 20` | +0.0009 | -0.0016 | -0.0044 | -0.0028 | -0.0080 | -0.0018 | -0.0061 |
| `m40 early + m45 early` | +0.0028 | +0.0000 | +0.0004 | +0.0014 | +0.0051 | +0.0020 | -0.0098 |
| `joint m40 early` | +0.0002 | -0.0004 | -0.0015 | -0.0045 | +0.0094 | -0.0012 | -0.0025 |
| `m40 recent` | +0.0014 | +0.0038 | +0.0097 | +0.0004 | +0.0075 | -0.0012 | +0.0011 |
| `m40 recent weigh` | +0.0027 | +0.0015 | +0.0085 | +0.0024 | +0.0071 | +0.0070 | -0.0077 |
| `m40 recent weigh, 20` | +0.0028 | -0.0001 | +0.0051 | -0.0017 | -0.0049 | +0.0047 | -0.0142 |
| `joint m40 recent weigh` | +0.0050 | -0.0002 | +0.0047 | -0.0029 | +0.0107 | +0.0019 | -0.0054 |
| `m40 recent weigh + m45 early` | +0.0059 | +0.0025 | +0.0074 | +0.0035 | +0.0093 | +0.0057 | -0.0127 |
| `m40 recent weigh + m40 early` | +0.0037 | +0.0031 | +0.0066 | +0.0034 | +0.0048 | +0.0062 | -0.0007 |
| `joint m40 recent weigh + joint m45 early` | +0.0080 | +0.0015 | +0.0029 | -0.0017 | +0.0126 | +0.0048 | -0.0149 |
| `joint m40 recent weigh + joint m40 early` | +0.0051 | +0.0021 | +0.0042 | -0.0012 | +0.0115 | +0.0036 | -0.0009 |

**1 day, 60 new cells**

| Design | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `m40 early, 20` | -0.0004 | -0.0010 | -0.0014 | -0.0025 | +0.0021 | +0.0006 | -0.0063 |
| `joint m40 early` | +0.0022 | +0.0019 | +0.0015 | -0.0023 | +0.0079 | -0.0022 | +0.0029 |
| `m40 recent` | +0.0071 | +0.0059 | +0.0084 | -0.0013 | +0.0003 | +0.0012 | -0.0004 |
| `m40 recent weigh` | +0.0071 | +0.0037 | +0.0031 | -0.0015 | +0.0013 | +0.0115 | -0.0076 |
| `m40 recent weigh, 20` | +0.0068 | +0.0023 | +0.0032 | -0.0055 | -0.0008 | +0.0108 | -0.0111 |
| `joint m40 recent weigh` | +0.0087 | +0.0030 | +0.0052 | -0.0051 | +0.0050 | +0.0045 | +0.0019 |
| `m40 recent weigh + m45 early` | +0.0043 | +0.0054 | +0.0032 | +0.0014 | +0.0092 | +0.0113 | -0.0104 |
| `m40 recent weigh + m40 early` | +0.0060 | +0.0046 | +0.0039 | +0.0012 | +0.0022 | +0.0083 | -0.0011 |
| `joint m40 recent weigh + joint m45 early` | +0.0064 | +0.0055 | +0.0031 | -0.0027 | +0.0118 | +0.0087 | -0.0072 |
| `joint m40 recent weigh + joint m40 early` | +0.0080 | +0.0052 | +0.0058 | -0.0015 | +0.0083 | +0.0043 | +0.0050 |

**7 days**

| Design | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `m45 early` | -0.0220 | -0.0003 | -0.0297 | +0.0060 | -0.0108 | +0.0198 | -0.0167 |
| `m40 early, 20` | -0.0033 | +0.0036 | -0.0057 | +0.0044 | -0.0044 | +0.0054 | -0.0112 |
| `m40 early + m45 early` | -0.0047 | +0.0044 | -0.0095 | +0.0089 | +0.0002 | +0.0140 | -0.0026 |
| `joint m40 early` | +0.0004 | -0.0026 | +0.0001 | +0.0058 | +0.0012 | +0.0023 | -0.0071 |
| `m40 recent` | +0.0033 | +0.0009 | +0.0145 | +0.0073 | -0.0011 | +0.0056 | -0.0022 |
| `m40 recent weigh` | +0.0030 | +0.0002 | +0.0082 | +0.0089 | +0.0006 | +0.0100 | +0.0021 |
| `m40 recent weigh, 20` | +0.0002 | -0.0000 | +0.0031 | +0.0092 | +0.0022 | +0.0147 | -0.0036 |
| `joint m40 recent weigh` | +0.0030 | -0.0031 | +0.0055 | +0.0139 | +0.0033 | +0.0125 | -0.0035 |
| `m40 recent weigh + m45 early` | -0.0017 | +0.0067 | -0.0031 | +0.0134 | +0.0014 | +0.0195 | +0.0007 |
| `m40 recent weigh + m40 early` | +0.0049 | +0.0025 | +0.0047 | +0.0068 | +0.0025 | +0.0072 | +0.0035 |
| `joint m40 recent weigh + joint m45 early` | -0.0009 | +0.0032 | -0.0035 | +0.0159 | +0.0039 | +0.0207 | -0.0034 |
| `joint m40 recent weigh + joint m40 early` | +0.0051 | -0.0006 | +0.0034 | +0.0118 | +0.0038 | +0.0091 | -0.0034 |

**7 days, 60 new cells**

| Design | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `m40 early, 20` | -0.0038 | +0.0040 | -0.0064 | +0.0022 | -0.0027 | +0.0051 | -0.0077 |
| `joint m40 early` | +0.0005 | -0.0015 | +0.0013 | +0.0067 | +0.0027 | +0.0031 | -0.0100 |
| `m40 recent` | +0.0017 | +0.0023 | +0.0141 | +0.0059 | -0.0041 | +0.0073 | -0.0055 |
| `m40 recent weigh` | +0.0019 | +0.0017 | +0.0077 | +0.0090 | -0.0023 | +0.0116 | +0.0000 |
| `joint m40 recent weigh` | +0.0021 | -0.0016 | +0.0062 | +0.0145 | +0.0019 | +0.0124 | -0.0065 |
| `m40 recent weigh + m40 early` | +0.0042 | +0.0029 | +0.0044 | +0.0066 | +0.0003 | +0.0077 | +0.0024 |

**30 days**

| Design | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `m45 early` | -0.0055 | -0.0175 | -0.0102 | -0.0031 | +0.0076 | -0.0039 | -0.0161 |
| `m40 early, 20` | -0.0066 | +0.0039 | -0.0037 | -0.0007 | -0.0056 | +0.0168 | -0.0221 |
| `m40 early + m45 early` | -0.0002 | -0.0015 | -0.0022 | +0.0034 | +0.0077 | +0.0011 | -0.0061 |
| `joint m40 early` | +0.0023 | +0.0110 | +0.0026 | +0.0059 | +0.0104 | +0.0116 | +0.0004 |
| `m40 recent` | +0.0146 | -0.0019 | +0.0160 | -0.0092 | -0.0023 | +0.0002 | +0.0045 |
| `m40 recent weigh` | +0.0059 | -0.0128 | -0.0033 | -0.0116 | -0.0023 | -0.0011 | +0.0076 |
| `m40 recent weigh, 20` | +0.0047 | -0.0040 | +0.0026 | -0.0189 | -0.0043 | +0.0155 | -0.0047 |
| `joint m40 recent weigh` | +0.0097 | +0.0064 | +0.0109 | -0.0011 | +0.0051 | +0.0056 | +0.0073 |
| `m40 recent weigh + m45 early` | +0.0061 | -0.0041 | +0.0008 | -0.0014 | +0.0096 | +0.0031 | -0.0015 |
| `m40 recent weigh + m40 early` | +0.0061 | -0.0020 | +0.0033 | -0.0034 | +0.0008 | +0.0001 | +0.0055 |
| `joint m40 recent weigh + joint m45 early` | +0.0092 | +0.0101 | +0.0082 | +0.0068 | +0.0153 | +0.0105 | -0.0023 |
| `joint m40 recent weigh + joint m40 early` | +0.0087 | +0.0123 | +0.0101 | +0.0045 | +0.0089 | +0.0092 | +0.0051 |


### Without the forecasts that a great earthquake upset

Leaving out issues followed by an M8.5+ within the horizon (five earthquakes, 2004 to 2012), the
recommended design gains +0.0031 [0.0012, 0.0050] at 1 day, +0.0046 [0.0023, 0.0070] at 7 and
+0.0005 [-0.0028, 0.0036] at 30. `mix` prints this line for every design.

### Physics alone

Gain over `m40 early` before any forest, on the scored draw. All forms take the ETAS fits of
`m40 early` and fit only the pace. The first column counts.

| form | own total | past 30 days, own | past 7 days, clan | shapes |
| --- | --- | --- | --- | --- |
| `m40 again` | all sizes | | | |
| `m40 recent` | all | all | all | 0.01, 1 |
| `m40 recent wide` | all | all | all | 0.04, 4 |
| `m40 recent large` | all | M4.8+ | M4.8+ | 0.01, 1 |
| `m40 late own` | all | all | | 0.01 |
| `m40 late clan` | all | | all | 1 |
| `m40 weigh` | small count v | | | |
| `m40 ignore` | M4.8+ | | | |
| `m40 recent weigh` | small count v | small count v | small count v | 0.01, 1 |
| `m40 recent ignore` | M4.8+ | M4.8+ | M4.8+ | 0.01, 1 |

**1 day**

| form | over `m40 early` | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `m40 again` | -0.0000 [-0.0000, +0.0000] | +0.0000 | +0.0000 | +0.0000 | +0.0000 | +0.0000 | -0.0001 | +0.0000 |
| `m40 recent` | +0.0142 [+0.0099, +0.0189] | +0.0167 | +0.0087 | +0.0238 | +0.0154 | +0.0183 | +0.0046 | +0.0144 |
| `m40 recent wide` | +0.0141 [+0.0097, +0.0191] | +0.0180 | +0.0090 | +0.0244 | +0.0130 | +0.0171 | +0.0046 | +0.0163 |
| `m40 recent large` | +0.0125 [+0.0062, +0.0192] | +0.0127 | +0.0010 | +0.0178 | +0.0113 | +0.0120 | +0.0194 | +0.0076 |
| `m40 late own` | +0.0106 [+0.0072, +0.0142] | +0.0082 | +0.0104 | +0.0136 | +0.0094 | +0.0162 | +0.0091 | +0.0069 |
| `m40 late clan` | +0.0076 [+0.0031, +0.0124] | +0.0116 | +0.0018 | +0.0198 | +0.0059 | +0.0069 | -0.0024 | +0.0140 |
| `m40 weigh` | +0.0043 [+0.0012, +0.0077] | +0.0020 | -0.0025 | +0.0027 | +0.0061 | +0.0054 | +0.0107 | -0.0004 |
| `m40 ignore` | -0.0021 [-0.0099, +0.0054] | -0.0065 | -0.0109 | -0.0148 | +0.0054 | +0.0010 | +0.0099 | -0.0096 |
| `m40 recent weigh` | +0.0208 [+0.0158, +0.0264] | +0.0219 | +0.0071 | +0.0283 | +0.0218 | +0.0223 | +0.0195 | +0.0222 |
| `m40 recent ignore` | +0.0129 [+0.0060, +0.0205] | +0.0124 | +0.0000 | +0.0147 | +0.0134 | +0.0144 | +0.0201 | +0.0080 |

**7 days**

| form | over `m40 early` | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `m40 again` | -0.0000 [-0.0000, +0.0000] | +0.0000 | +0.0000 | +0.0000 | +0.0000 | +0.0000 | +0.0000 | +0.0000 |
| `m40 recent` | +0.0172 [+0.0118, +0.0235] | +0.0160 | +0.0047 | +0.0289 | +0.0164 | +0.0136 | +0.0162 | +0.0230 |
| `m40 recent wide` | +0.0175 [+0.0112, +0.0254] | +0.0164 | +0.0046 | +0.0357 | +0.0143 | +0.0119 | +0.0154 | +0.0234 |
| `m40 recent large` | +0.0145 [+0.0055, +0.0253] | +0.0088 | +0.0009 | +0.0001 | -0.0054 | +0.0116 | +0.0388 | +0.0370 |
| `m40 late own` | +0.0123 [+0.0079, +0.0174] | +0.0120 | +0.0100 | +0.0189 | +0.0081 | +0.0143 | +0.0105 | +0.0128 |
| `m40 late clan` | +0.0116 [+0.0054, +0.0193] | +0.0115 | -0.0043 | +0.0313 | +0.0091 | +0.0052 | +0.0097 | +0.0177 |
| `m40 weigh` | +0.0036 [+0.0011, +0.0069] | +0.0013 | -0.0016 | -0.0015 | -0.0021 | +0.0022 | +0.0115 | +0.0125 |
| `m40 ignore` | +0.0071 [-0.0010, +0.0156] | -0.0031 | -0.0055 | -0.0216 | +0.0154 | +0.0102 | +0.0270 | +0.0119 |
| `m40 recent weigh` | +0.0210 [+0.0138, +0.0289] | +0.0155 | +0.0030 | +0.0280 | +0.0165 | +0.0140 | +0.0238 | +0.0428 |
| `m40 recent ignore` | +0.0178 [+0.0087, +0.0285] | +0.0091 | +0.0008 | +0.0005 | +0.0100 | +0.0136 | +0.0397 | +0.0389 |

**30 days**

| form | over `m40 early` | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `m40 again` | +0.0000 [-0.0000, +0.0000] | +0.0000 | +0.0000 | +0.0000 | +0.0000 | +0.0000 | +0.0000 | +0.0000 |
| `m40 recent` | +0.0126 [+0.0043, +0.0227] | +0.0337 | +0.0099 | +0.0312 | +0.0059 | +0.0015 | +0.0056 | +0.0098 |
| `m40 recent wide` | +0.0112 [+0.0025, +0.0217] | +0.0320 | +0.0098 | +0.0305 | +0.0054 | +0.0028 | -0.0005 | +0.0095 |
| `m40 recent large` | +0.0036 [-0.0024, +0.0094] | +0.0110 | +0.0075 | +0.0037 | -0.0099 | -0.0006 | +0.0058 | +0.0125 |
| `m40 late own` | +0.0064 [+0.0025, +0.0101] | +0.0108 | +0.0103 | +0.0050 | +0.0029 | +0.0064 | +0.0051 | +0.0075 |
| `m40 late clan` | +0.0105 [+0.0014, +0.0218] | +0.0332 | +0.0048 | +0.0376 | +0.0029 | -0.0014 | -0.0003 | +0.0076 |
| `m40 weigh` | +0.0004 [-0.0004, +0.0012] | -0.0007 | -0.0018 | -0.0009 | -0.0002 | +0.0005 | +0.0008 | +0.0043 |
| `m40 ignore` | +0.0007 [-0.0033, +0.0041] | -0.0077 | -0.0027 | -0.0045 | +0.0078 | +0.0006 | +0.0031 | +0.0039 |
| `m40 recent weigh` | +0.0122 [+0.0045, +0.0214] | +0.0228 | +0.0106 | +0.0303 | +0.0063 | +0.0019 | +0.0070 | +0.0133 |
| `m40 recent ignore` | +0.0037 [-0.0022, +0.0094] | +0.0108 | +0.0077 | +0.0040 | -0.0095 | +0.0001 | +0.0053 | +0.0128 |

- `m40 again` is the base through the rewritten code. It gives the same score.
- **Everything from the floor or M4.8+ only?** Neither. Counting all is better than M4.8+ only
  at 30 days (0.0090 [0.0006, 0.0207]) and about even at 1 and 7. Letting the data decide beats
  counting all by 0.0067 [0.0031, 0.0108] at 1 day (0.0056 [0.0018, 0.0099] on the new cells, with
  a level) and 0.0038 [0.0004, 0.0079] at 7, and is even at 30.
- `m40 recent weigh` has the best mean of 1 and 7 days, so by the plan it went on. It is ahead of
  the base in all 21 windows. I ran its 7-day pipeline before its 1-day physics was in. The choice
  did not depend on it.
- **One departure from the plan.** The counterpart was to be the form that counts M4.8+ only. I
  ran `m40 recent`, which counts every size, because it isolates the port that was asked for. No
  form that ignores small offspring went through the forests, nor did `m40 weigh` alone.
- As on `lean`, the forests already know most of this. Of 0.0208 at 1 day they leave 0.0035, of
  0.0210 at 7 days 0.0053, and of 0.0122 at 30 days nothing.

What a small offspring counts for (v), and the powers of the two recent records, by window:

| | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| v, 1 day | 0.22 | 0.26 | 0.33 | 0.34 | 0.28 | 0.26 | 0.11 |
| v, 7 days | 0.25 | 0.38 | 0.55 | 0.97 | 0.82 | 0.68 | 0.03 |
| v, 30 days | **43** | 0.73 | 0.86 | 0.93 | 0.63 | 0.65 | 0.08 |
| r1, r2, 1 day | .37 .95 | .39 1.01 | .34 .85 | .32 1.01 | .36 .93 | .43 .89 | .45 .76 |

At 1 day v is steady. At 7 days it wanders, and at 30 days it is hardly held by the data. In the
30-day window of 2000 the search ended in another valley, where a small offspring counts for 43
large ones. That window loses 0.0109 to `m40 recent` in the physics. I left it as it was. A
tighter prior on v at 30 days would be the thing to try.

### The mathematics of what was ported

### Records with honest counts

For event i of magnitude m_i at issue T, with age s = T - t_i, ETAS productivity N_i and
survival S_i (the share of offspring still to come after s):

- **Born.** Each later earthquake j is shared among the background and the earlier events that
  may have triggered it, w_ij = N_i g_i(t_j - t_i) f_i(c_j) / rate(c_j, t_j). The offspring of i
  reported between times u and v are the sum of w_ij over those j. They are kept in two parts,
  M4.8+ (`O^L`) and below (`O^S`).
- **Owed.** What the record should hold for the same range. For everything from the floor F up,

      E_i(s) = N_i R_i [1 - S_i(s) - H_i(s)],    H_i(s) = integral 0..s of g_i(u) (1 - phi_i(u)) du

  where phi_i is the share recorded in the gap after i (gap.rs) and
  R_i = (1 + e^{r_i}) / 10^(4.75 - F) the local record at the time of i. This is `Honest` of
  soon-small and did not change. New is the same for M4.8+ alone,

      E^L_i(s) = N_i 10^-(4.75 - F) [1 - S_i(s) - H^L_i(s)]

  with H^L from the same gap law read at a floor of 4.75, and no local factor because M4.8+ is
  complete outside gaps. The small part is E^S = E - E^L, never below zero.

Born and owed cover the same magnitudes in each part, so any mix of the two parts is honest.

### `recent`

With F_i = (a + O_i) / (a + h E_i) from the totals, up to two recent records follow in turn:

    F <- F ((c + O_r) / (c + F h E_r))^r,     E_r = E_i(s) - E_i(max(s - tau, 0))

First the event's own past tau = 30 days, then its clan's past 7 days. c is a constant of the
design. r1 and r2 are fitted with priors of mean 0 and width 1, and r = 0 is the base.

The clan of i is everything its likely first ancestors set off. A record x is summed down over
offspring and read back up, s_i = x_i + sum_j w_ij s_j, then
clan_i = (1 - sum_p w_pi) s_i + sum_p w_pi clan_p. The code reads parents of one event only from
events before it, and the sums run over events before the issue.

What differs from soon-sequence:

1. O and E include M4.0 to M4.7, or not, by record (`Small`), and E is honest as above.
   soon-sequence had M4.8+ only and assumed a full record.
2. A small event itself is a member of a clan and may have a record.
3. ln h is centered on ln(10) (4.75 - F), as in soon-small, so F h E_r is on the scale of the
   recorded counts.
4. Kin (inherited priors), sharper attribution and zones from M5.5 were left out. They did not
   help on `lean`.
5. "Learned growth" includes the fitted overall productivity `up` when a recent record is on,
   as in soon-sequence. The fit trades h against `up`, so only their sum means the same in every
   window. "Expected count" is the new count. No other feature moves.

### `weigh` and `ignore`

    O = O^L + v O^S,      E = E^L + v E^S

v = 1 is the base, v = 0 `ignore`. `weigh` fits ln v with a normal prior of mean 0 and width 1.
All records of one variant share v. The learned zones still count every offspring.

### `joint`

Eight forests on the rows of the horizon, as in the base but stopped where the summed score over
all earlier windows was best ("rolling"), and eight on the rows of 1, 7 and 30 days together, with
the horizon as one more feature. The forecast is the count times the exponential of the mean log
of the sixteen. joint.rs and trees.rs are copies from research/soon-learner. Each window's
forests see only rows of earlier windows, at all three horizons
(`nothing_from_a_window_or_after_it_enters_its_forecast`).

### Averages

A plain mean of the counts of the parts, sixteen forests each, then one level correction on the
mean. No weights are fitted.

### Why 2010-2011 is weak at 7 days

**The thinner record after 2009 is not the main cause. Two weekly forecasts are.** They were
issued on 2010-02-26, hours before the M8.8 in Maule, and on 2011-03-11 at 00:00, 5.8 hours
before the M9.1 off Tohoku. The two weeks hold 749 of the window's 5,084 events, and nearly all
of those are aftershocks of a mainshock that no model saw. A forecast scores well there only if
it happened to have a high rate in the right cells.

Physics over `lean` in the 2010 window, nats per event:

| | 1 day | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| `m40 early`, whole window | +0.0428 | **-0.0091** | +0.0346 |
| `m45 early`, whole window | +0.0369 | +0.0071 | +0.0288 |
| `m40 early`, without the two issues | +0.0679 | +0.0272 | +0.0491 |
| `m45 early`, without the two issues | +0.0520 | +0.0284 | +0.0445 |

At 7 days `m40 early` loses 175 nats to `lean` around Tohoku and 30 around Maule, and gains 158
in the rest of the world. The issue of 2011-03-11 alone costs it 127, against 58 for `m45 early`.

**Around Tohoku it is sequence learning, not the background.** An M7.3 foreshock struck on
2011-03-09, 2.1 days before the issue. In the cells that the aftershocks hit, the background of
`m40 early` is a little higher than that of `lean` (mean log -5.59 against -5.73), but the rate
triggered by the foreshock is lower (-4.73 against -4.32, and -1.89 against -1.38 in the top
quarter). In the 48 hours after the foreshock and within 120 km the catalog holds 39 events of
M4.8+ and 22 of M4.0 to M4.7. That is 0.56 small ones per larger one, where the local record had
4.35 in 2009 and 3.27 from 2010 on. An honest expected count follows the local record, so it
expects far more small offspring than came. `soon-mix told 7 "m40 early" "m45 early"` prints it:

| the M7.3 of 2011-03-09, by the next daily issue | M4.8+: born of owed | smaller | factor |
| --- | ---: | ---: | ---: |
| `m45 early` | 7.9 of 1.9 | 2.1 of 1.0 | 3.11 |
| `m40 early` | 7.5 of 1.8 | 2.8 of 4.3 | **1.62** |

So the sequence had four times the usual number of larger aftershocks, and the missing small ones
halved what the model learned from that.

**This is general.** `told` takes the 120 mainshocks of M7+ in 2000-2013 that had eight or more
offspring on record a day or more later. How many of those are small scatters 1.92 times as much as
chance would make it, given what was owed. With M4.5 triggers it is 0.84 times (87 mainshocks),
so there is no excess. The number of M4.0 to M4.4 on record differs between sequences beyond what the
local record predicts. The gamma prior treats every offspring as one independent count, so it trusts
the small ones too much. I did not look into why the record differs.

**The fix** follows from that: let a small offspring count for v < 1 in both O and E, with v
fitted on earlier windows (`weigh`). It is not made for this window: v is 0.11 to 0.34 in all seven
windows at 1 day, and `m40 recent weigh` gains in all 21 windows by physics. In the 2010 window at 7
days:

| nats over `lean` | issue of 2011-03-11 | issue of 2010-02-26 | all others | per event |
| --- | ---: | ---: | ---: | ---: |
| physics, `m40 early` | -126.9 | -37.4 | +118.1 | -0.0091 |
| physics, `m40 weigh` | -91.8 | -35.1 | +138.9 | +0.0024 |
| physics, `m40 recent` | -92.8 | -46.5 | +175.4 | +0.0071 |
| physics, `m40 recent weigh` | -69.0 | -46.1 | +189.9 | +0.0147 |
| after forests, no level, `m40 early` | -110.6 | -42.6 | +152.3 | -0.0002 |
| after forests, no level, `m45 early` | -14.9 | -30.5 | +156.5 | +0.0219 |
| after forests, no level, `m40 recent weigh` | -100.1 | -25.7 | +186.1 | +0.0119 |

The physics gets back half of the loss off Tohoku. **The forests take it away again**: after them the
week of the M9.1 costs 100 nats instead of 111. What the design gains in this window comes from the
rest of the world and from Maule. I did not find out which feature does it. The six that count small
earthquakes are the first suspects, since the forests that do not read them gain more here
(+0.0147 against +0.0100 over `m40 early`), but in 2004 and 2012 they gain less. Dropping them for
the sake of one window would be a patch, so I did not.

Without the issues before great earthquakes the 2010 window is not odd at 7 days: `m40 early`
gains +0.0274 over docs/next.md there and the recommended design +0.0334. It is still the
lowest of the seven.

**Around Maule** it is different. The cells had little activity before the mainshock and both
small-trigger models have a lower total rate there (mean log count -6.44 and -6.40 against -6.27),
background and triggered alike. I found no principled fix for that, and tried none.

### Checks of round one

- `cargo test --release --offline --locked`: 41 passed, 0 failed
- `cargo clippy --release --offline --locked --all-targets -- -D warnings`: clean. `cargo fmt
  --check`: clean.
- `deleting_the_future_changes_no_forecast` now runs every form (own, clan, all three ways to count
  small ones) at two reporting delays. `further_places_change_nothing_and_are_forecast_alike` and
  `cells_without_mass_take_a_level_and_give_none` cover the new cells.
- The new cells carry the right totals. At 1 day the physics of `m40 early` sums to within 2% of the
  scored draw in every window, and the heaviest cell stands for 0.2 to 0.6 expected events
  where the scored draw has 6 to 42. `mix ... dense` reads 1,000 scored cells of each window again
  and stops unless they match, and does the same for every forest it grows again.
- **One difference from soon-small.** In the first minutes after a mainshock the honest count of
  all offspring can fall below the count of M4.8+ alone. The new code then keeps the larger. An
  M6.9 ten minutes before the issue of 2010-04-14 moves some cells by 5%. In the 2010 window 10 of
  35,686 cells move by more than 1%. The score of `m40 again` does not change.
- My own Python copy of the pipeline (three sets of forests and the level) gives the numbers that
  soon-small published.

### Merge guide of round one

On top of research/soon-small:

| File | Change |
| --- | --- |
| src/learn.rs | Rewritten. `Small`, `Whose`, `Late`, `Form` say what a sequence learns from. `Links` holds flat lists and two sizes. `Moment` holds what every event has shown by one issue, computed once for all cells. `Pace` has 8 numbers (r1, r2, ln v are new). The 26 features keep their code. |
| src/trial.rs | `Variant` has `form` and `alike`. `like` takes the ETAS fits of another variant and fits the pace anew, unless `alike`. `recent()` lists the new variants. `Sight` reads any cells issue by issue. `look` runs windows in parallel. `dev`'s `trees` and `blend` are gone, `mix` replaces them. New command `told`. Older cached paces are padded. |
| src/mix.rs, src/dense.rs | New. Whole designs against each other, and the 60 new cells. |
| src/joint.rs, src/trees.rs | From research/soon-learner. `Horizon` has a new list `also`, places to forecast and not learn from. trees.rs is unchanged. |
| src/gap.rs | `Loud::above`. |
| src/engine.rs | `Block::ages` is public. |
| src/level.rs | One test. |

To take only the recommended design: learn.rs, `Loud::above`, the `form` and `like` parts of
trial.rs, and one average before the level. An older record in the maps changes `Setup::maps_for`
and `merged`, which nothing here touches. Give the new physics new names, for `m40 early` and
for the variants built on it with `like`.

Cached steps are in `.cache/soon-mix`. Files of `m40 early`, `m45 early` and `lean` are hard links to
those of soon-small. The dense files take about 5.4 GB and can be deleted.

## The plan as it was written 2026-12-24 before any score below existed

Base: `m40 early`, 26 features. Rule (docs/soon.md): the full pipeline must beat the base at
both 1 and 7 days, with a 95% range above zero at one of them or more, and cost no more than
0.005 at 30 days. Twelve or more forests a side, same seeds, as many forests on both sides.
Differences under 0.002 are noise.

1. `m40 again`: the base through the rewritten code. It must change nothing.
2. `recent` on `m40 early`, in six forms, by physics alone at 1, 7 and 30 days: counting every
   earthquake from M4.0 (shapes 0.01 and 1, as on `lean`, and 0.04 and 4, because about four
   are recorded per M4.8+), counting M4.8+ only (0.01 and 1), and each of the two records
   alone. The form with the best mean of its 1-day and 7-day physics goes through the pipeline.
   Its counterpart (every size or M4.8+ only) goes through as well, as a check on that choice.
3. `joint` on `m40 early`.
4. Average of `m40 early` and `m45 early`.
5. Combinations: `recent` + `joint`, average of `m40 early` and `recent`, average of `joint`
   on both physics, average of all.
6. Why 2010-2011 gains nothing at 7 days: split that window by time, place and size. Any fix
   must have a reason that holds in every window and is judged on all seven.

Added at 03:35, after splitting the 2010 window (question 6) and before any score of a new
variant, `m40 again` excepted:

7. The split shows that the loss there comes from two weekly forecasts issued hours before the
   M8.8 and M9.1 mainshocks, and at Tohoku from the M7.3 foreshock's sequence, where M4.0-4.7
   were recorded eight times less often per M4.8+ than the local record promises. The learned
   factor then calls a productive sequence unproductive. So let small offspring count for v
   events of M4.8+ in a record, on both sides of O / E: v = 1 (base), v = 0 (`m40 ignore`), or
   v fitted on earlier windows (`m40 weigh`), alone and with the recent records (`m40 recent
   ignore`, `m40 recent weigh`). The reason holds everywhere: how many small ones are recorded
   varies between sequences, so their count is noisier than its size suggests.

Added at 05:56, after the manager asked for 60 new control cells per earthquake at 1 day, and
after the scores of `m40 recent weigh`, `joint` of it and three averages, but before the last
design was scored:

8. `m40 recent weigh + m40 early` passes, and its 1-day range is above zero on both draws of
   control cells. One more design is tried: the same average with `joint` in both parts. It
   replaces the plain one as the recommendation only if its 1-day range is above zero on both
   draws and its 7-day range is above zero too. Otherwise the plain average stands.

### Second round, written 2026-12-24 at 06:33 before any score on the new base

The older record joins the maps (`m40 old quiet` of ../soon-old). Scores at 1, 7 and 30 days, sixteen
forests a part, on the scored cells and on 60 new cells per earthquake drawn from `m40 old quiet`.

1. The port must give the physics gain of ../soon-old over `m40 early` (+0.0205, +0.0217, +0.0202).
2. `m40 old quiet recent weigh + m40 old quiet` against `m40 old quiet` with 32 forests. It is kept
   if it is ahead at both 1 and 7 days, the range is above zero at one of them or more, the new
   cells say so too at 1 day, and it costs no more than 0.005 at 30. If it fails, the
   recommendation is `m40 old quiet` alone.
3. At 30 days, `joint` in both parts against the same without it. It is worth its own last stage
   there if the range is above zero on both draws.
4. Nothing else is tried. No setting is changed after these scores.
