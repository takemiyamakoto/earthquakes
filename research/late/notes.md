# Notes on the forecast half

See [PLAN.md](PLAN.md) for the question, arms and rules. All scores here are on 2000-2013.

## Fixed before any score was seen (31 December 2026, 01:50)

- The plan's rule for choosing an arm is applied to the **new cells**: every scored earthquake
  against 60 new cells for each one, which Soon drew. They give steadier totals than the six cells
  for each that were scored first. The scored cells are a check, and both are reported.
- *Unchanged* at an issue is exactly what Soon gives on a catalog of only those reports that had been
  listed before the issue. Nothing about a later listing may leak in: not through parents of
  earlier events, not through local ratios of small to large, not through gaps after
  large earthquakes.
- Maps of a window that starts at S read only reports listed before S, in every arm but *complete*.
- Forests and pace for a window learn only from hits listed before it starts.
- The level correction counts a hit once its forecast has ended and it has been listed. (Made
  exact later the same night, before the scores below: see The level.)

## The mathematics

Soon lets an earthquake i of age s count for (a + O) / (a + E) times the usual number of aftershocks. O
is what it seems to have triggered and what is on record, E what should be. With productivity N,
density g of aftershocks in time, share phi recorded despite the gap after large earthquakes, and local
ratio r of small to larger ones,

    E(s) = N r * integral over u from 0 to s of g(u) phi(u) du.

An offspring born at age u of its parent is itself s - u old. If A(v) is the share of reports listed by
age v, the expected number *on the list* is

    E'(s) = N r * integral from 0 to s of g(u) phi(u) A(s - u) du
          = E(s) - N r * integral over v from 0 to s of g(s - v) phi(s - v) [1 - A(v)] dv.

The code uses the second form, because it leaves E as Soon has it and takes something away, which
is exactly zero when A is one. That is why *aware* equals Soon to the last digit without delays.

- **Recent records.** For the past d days, v runs from 0 to min(s, d) only. Soon reads d = 7 and 30.
- **Classes.** A differs between M4.0-4.4, 4.5-4.7, 4.8-4.9 and 5+. Soon counts small ones (below M4.8)
  and larger ones. Among the larger, 36.9% are M4.8-4.9 (slope one). Among the small, the part of
  M4.5-4.7 follows from r itself: M4.5+ is nearly complete, so if there are R small ones for each larger
  one on record, about 1/R of the small ones are M4.5-4.7 (kept within 10% and 90%).
- **Regions.** A is that of the parent's region. Offspring that struck within one hour, or 1 to 6 hours,
  of an M6+ within 300 km use the shares of those stages, counted from the last such earthquake
  at or before the parent. A later M6+ near an old parent is not followed.
- **Local ratio.** Soon takes r from the counts of three years within 150 km and of one year worldwide.
  Each count is divided by the mean share listed over its span. This uses ordinary shares only.
- **Sum.** Ages from 0 to 120 days are cut into about 100 steps, each 12% longer than the last. A step takes
  the exact mass of g phi and A at the middle of that mass. For events without a gap the result is
  tabulated by age. A test compares both with a sum over 12,000 steps. They differ by at most 0.5%
  of what is due without a gap, 2% after an M7.5, and 4% in its first half hour, when little is due. The last two
  come from Soon's own table of what a gap hides.

### What an issue knows

Everything is worked out for the issue T from reports listed before T:

- who may trigger, and what is counted nearby;
- **parents.** An earthquake is shared out among its possible parents. If one of them was not listed at T, the
  shares are worked out again without it, for that issue;
- **the local ratio** at every recent earthquake, from the counts without unlisted reports;
- **gaps.** A large earthquake that was not listed hides nothing yet;
- **maps** of a window that starts at S, from reports listed before S. If the likeliest parent of
  an earthquake was not listed, it gets its next likeliest;
- **training.** Pace and forests of a window use earlier issues as they were known then, and only hits listed before
  the window starts;
- **the level**, as follows.

### The level

Soon multiplies every forecast by (300 + recorded) / (300 + expected) over the forecasts that ended in the past
year. It counts an M5+ as soon as its forecast has ended, listed or not. Here every arm but *complete*
counts it only once it is listed. *Unchanged* and *large only* keep the rest as it is, so they expect a few
that they cannot know of. *Aware*, *retrained* and *informed* also cut what each forecast expected to the share that
should be listed by then, for the region of the cell and taking earthquakes to strike half a forecast
before its end. The same is done where they learn: a forecast shortly before a window starts teaches the pace
and the forests with only that share of what it expected. The other way, to settle a day once its reports
are in, would need a fixed wait, and would no longer equal Soon without delays. This way takes something
away that is exactly zero when nothing is late.

This rule was completed after the first run. Until then an earthquake entered the
year on the day it was listed, and what was expected stayed whole.

## Scores at 24 hours, 2000-2013

25,635 M5+ earthquakes. Gains are nats for each of them, with 95% ranges. Listing times are the first
draw and shares are shares-2000.json, unless said otherwise.

| Arm | Over *unchanged* | Over *large only* | Over *complete* | Expected |
| --- | --- | --- | --- | --- |
| large | -0.0764 [-0.0896, -0.0644] |  | -0.1162 [-0.1323, -0.1016] | 25,305 |
| unchanged |  | +0.0764 [+0.0644, +0.0896] | -0.0398 [-0.0501, -0.0299] | 25,189 |
| aware | +0.0091 [+0.0044, +0.0144] | +0.0855 [+0.0751, +0.0979] | -0.0307 [-0.0397, -0.0223] | 25,434 |
| retrained | +0.0094 [+0.0043, +0.0151] | +0.0858 [+0.0757, +0.0977] | -0.0304 [-0.0389, -0.0224] | 25,623 |
| informed | +0.0109 [+0.0051, +0.0172] | +0.0873 [+0.0771, +0.0992] | -0.0289 [-0.0376, -0.0206] | 25,609 |
| complete | +0.0398 [+0.0299, +0.0501] | +0.1162 [+0.1016, +0.1323] |  | 25,816 |

On the cells scored first, over *unchanged*: aware +0.0075 [+0.0028, +0.0129], retrained +0.0079 [+0.0028, +0.0137],
informed +0.0095 [+0.0035, +0.0162].

By window, and the expected number of M5+ for each one recorded:

| Window | M5+ | Aware over unchanged | Retrained over unchanged | Informed over unchanged | Aware over large only | Aware over complete | Expected: large, unchanged, aware, retrained, informed, complete |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 2000-2001 | 2,843 | +0.0038 [-0.0049, +0.0121] | +0.0079 [-0.0030, +0.0179] | +0.0088 [-0.0029, +0.0197] | +0.1145 [+0.0868, +0.1489] | -0.0263 [-0.0414, -0.0109] | 0.956, 0.921, 0.937, 0.946, 0.946, 0.942 |
| 2002-2003 | 2,673 | -0.0057 [-0.0139, +0.0018] | -0.0054 [-0.0144, +0.0031] | -0.0050 [-0.0166, +0.0054] | +0.1012 [+0.0715, +0.1299] | -0.0270 [-0.0473, -0.0103] | 0.966, 0.948, 0.967, 0.977, 0.978, 0.977 |
| 2004-2005 | 3,514 | +0.0090 [+0.0021, +0.0153] | +0.0099 [+0.0017, +0.0178] | +0.0132 [+0.0040, +0.0219] | +0.0836 [+0.0510, +0.1147] | -0.0392 [-0.0564, -0.0195] | 0.951, 0.966, 0.980, 0.991, 0.995, 1.001 |
| 2006-2007 | 4,163 | +0.0060 [-0.0034, +0.0155] | +0.0054 [-0.0055, +0.0172] | +0.0061 [-0.0053, +0.0177] | +0.0946 [+0.0687, +0.1237] | -0.0382 [-0.0632, -0.0159] | 0.936, 0.889, 0.904, 0.909, 0.907, 0.912 |
| 2008-2009 | 4,036 | +0.0070 [+0.0005, +0.0144] | +0.0020 [-0.0062, +0.0112] | +0.0058 [-0.0032, +0.0154] | +0.0739 [+0.0543, +0.0958] | -0.0123 [-0.0275, +0.0022] | 1.025, 1.043, 1.050, 1.066, 1.057, 1.065 |
| 2010-2011 | 5,098 | +0.0188 [+0.0040, +0.0350] | +0.0139 [-0.0000, +0.0275] | +0.0152 [-0.0028, +0.0330] | +0.0644 [+0.0368, +0.1048] | -0.0232 [-0.0480, -0.0024] | 0.986, 0.998, 0.997, 1.004, 1.005, 1.019 |
| 2012-2013 | 3,308 | +0.0173 [+0.0021, +0.0359] | +0.0291 [+0.0101, +0.0530] | +0.0287 [+0.0085, +0.0541] | +0.0849 [+0.0626, +0.1088] | -0.0534 [-0.0795, -0.0280] | 1.088, 1.103, 1.104, 1.097, 1.101, 1.125 |

For M6+ (2,241) no arm beats *unchanged*: aware -0.0007 [-0.0080, +0.0073], retrained -0.0036 [-0.0116, +0.0051], informed -0.0037 [-0.0123, +0.0059].

### Which arm the rule picks

*Aware*, by the rule as fixed above: on the new cells no other arm beats it by 0.002. It is close. *Informed*
is ahead of it by +0.0018 [-0.0009, +0.0043]. Three other readings pick *retrained*:

| Listing times | Cells | Retrained over aware | Informed over aware | Informed over retrained | Rule picks |
| --- | --- | --- | --- | --- | --- |
| first draw | new | +0.0003 | +0.0018 | +0.0015 | **aware** |
| first draw | scored | +0.0004 | +0.0020 | +0.0016 | retrained |
| second draw | new | +0.0023 | +0.0036 | +0.0013 | retrained |
| second draw | scored | +0.0026 | +0.0036 | +0.0010 | retrained |

So the choice does not survive a second draw of the delays, which the plan asks for. The differences between the arms are
smaller than their ranges and about as large as the noise of the draw.

### What was tried

Every run is in these notes. No setting was changed because of a score.

| Run at 24 hours | Aware over unchanged | Retrained | Informed |
| --- | --- | --- | --- |
| first draw, before the level rule was completed | +0.0091 | +0.0095 | +0.0107 |
| **first draw** | +0.0091 [+0.0044, +0.0144] | +0.0094 [+0.0043, +0.0151] | +0.0109 [+0.0051, +0.0172] |
| second draw (listed-2.csv) | +0.0098 [+0.0052, +0.0150] | +0.0121 [+0.0066, +0.0181] | +0.0134 [+0.0073, +0.0201] |
| wrong shares (shares-wrong.json) | +0.0067 [-0.0012, +0.0158] | +0.0058 [-0.0010, +0.0131] | +0.0078 [+0.0008, +0.0151] |

The level rule was finished and its runs were under way before the first scores of these three arms came in.

**The dry run** (`late dry 1`) goes through every step of the real one, with 2012-2013 forecast from shares-2026.json in
place of 2026. There *aware* gains +0.0181 [+0.0026, +0.0371] over *unchanged*, against +0.0173 with
shares-2000.json.

## Scores at 7 days, 2000-2013

Run once, after the choice at 24 hours. It decides nothing. 25,561 M5+ earthquakes, new cells.

| Comparison | Gain |
| --- | --- |
| unchanged over complete | -0.0154 [-0.0241, -0.0075] |
| aware over unchanged | +0.0077 [+0.0019, +0.0148] |
| retrained over unchanged | +0.0103 [+0.0023, +0.0198] |
| informed over unchanged | +0.0088 [+0.0021, +0.0166] |
| aware over large | +0.0763 [+0.0642, +0.0887] |
| aware over complete | -0.0077 [-0.0155, -0.0003] |
| retrained over aware | +0.0026 [-0.0007, +0.0076] |
| informed over aware | +0.0011 [-0.0017, +0.0039] |

| Window | Aware over unchanged | Expected for each recorded: unchanged, aware, complete |
| --- | --- | --- |
| 2000-2001 | +0.0025 [-0.0092, +0.0152] | 0.926, 0.940, 0.946 |
| 2002-2003 | -0.0035 [-0.0076, +0.0013] | 0.940, 0.947, 0.953 |
| 2004-2005 | +0.0106 [+0.0014, +0.0210] | 0.958, 0.968, 0.978 |
| 2006-2007 | -0.0030 [-0.0115, +0.0053] | 0.888, 0.905, 0.905 |
| 2008-2009 | +0.0035 [-0.0035, +0.0097] | 1.031, 1.028, 1.031 |
| 2010-2011 | +0.0232 [+0.0002, +0.0512] | 1.016, 1.020, 1.032 |
| 2012-2013 | +0.0129 [+0.0017, +0.0275] | 1.109, 1.109, 1.121 |

Late listing costs less here, and *aware* wins back half of it. The rule would pick *retrained* at this
horizon.

## Checks

Run on the real catalog with `late same`, `late rebuilt`, `late cut`, `late cutall` and `late level`.

**The frozen code, given only what was listed.** `exact` (src/exact.rs) is a program of its own that reads
the modules of ../soon by path and changes none. For eleven issues it got the catalogs without any report
listed at the issue or later, and maps drawn from the catalogs as they stood when each window
started. It then gave its counts and features for all cells of the Earth. *Unchanged* gives the same numbers
to the last digit, for both halves: totals, every cell, every feature, and the cells where M5+ struck
within the day.

| Issue, midnight UTC | Why | M5+ in the day after |
| --- | --- | --- |
| 2003-06-15 | ordinary | 2 |
| 2004-12-27 | 23 hours after Sumatra, M9.1 | 49 |
| 2004-12-29 | three days after it | 24 |
| 2005-03-29 | 8 hours after Nias, M8.6 | 23 |
| 2007-04-02 | 3 hours after the M8.1 in the Solomons | 29 |
| 2009-09-28 | quiet, among the fewest reports in 30 days since 2000 | 3 |
| 2010-02-28 | 17 hours after Maule, M8.8 | 48 |
| 2011-03-12 | 18 hours after Tohoku, M9.1 | 86 |
| 2011-03-14 | three days after it | 31 |
| 2012-07-26 | longest wait since an M6.5 | 5 |
| 2013-05-25 | the day after the deep M8.3 of Okhotsk | 3 |

There is no gap from Soon's rule that drops parents with less than 0.1% of the shares, because the code
applies that rule again after leaving out parents that were not listed. x[16] and x[17] are zero in every fit
that it reads, and it stops if one is not.

One thing had to be settled for this. The regional map of a window rests on the maps of earlier
windows. A program started at S would draw those anew with everything listed by S. Mine keeps each as it was drawn
when its own window began. Neither knows anything too early. The two differ by up to 0.033 in the
log of that one of four maps. Drawn anew, mine is the same to the last digit, so nothing else is behind it. The
rebuild above reads my regional maps.

**No delays.** With every report listed as it strikes and every share equal to one, *unchanged*, *aware* and
*retrained* give the counts of ../soon to the last digit: before and after forests, for both halves, at 1,717,545 cells,
and after the level. The same holds at 7 days, at 1,712,587 cells. *Large only* does so at the new cells. At the cells scored first the kept counts came
from the older code of ../next, and differ from those of ../soon by about 0.000003 in the log on average and 0.12 at
most, where a row at the edge of a bin moved a tree. ../soon notes the same.

**Deleting later reports.** Every report listed at an issue or later was taken out of all tables, and maps, pace,
counts and features were worked out again. For *large only*, *unchanged*, *aware* and *retrained* (with every feature
that *informed* reads) nothing changed, to the last digit, at eight issues: 27 and 29 December 2004, 28 February and 2 March
2010, 12 and 14 March 2011, 15 June 2003 and 28 September 2009. At each it covers all cells scored in that window up to the
issue, and nearby draws moved to the issue. For 12 March 2011 it also covers every row of all earlier windows
(179,716), from which the forests are grown. The first run showed a difference of 2e-16 in one feature, the
regional map. One side had read it from a text file, which can lose the last digit. The check now writes and reads
both the same way.

**The level** at the same eleven issues is the same to the last digit in all five arms when later
reports are left out. If earthquakes counted before they were listed, it would be up to 3% higher
after Tohoku, when 83 were still hidden.

**Listed a day too soon** (`ahead=1`, never before the origin). Every arm gains, as a leak must: large only
+0.0084 [+0.0043, +0.0136], unchanged +0.0118 [+0.0076, +0.0169], aware +0.0094 [+0.0050, +0.0144], retrained +0.0092
[+0.0045, +0.0147].

**Wrong shares.** This check is not passed cleanly. A table with its size classes in reverse still gives
*aware* +0.0067 over *unchanged*, about three quarters of the gain, though its range includes zero. It gives
*informed* +0.0078 [+0.0008, +0.0151]. The right table beats the wrong one by +0.0024 [-0.0026, +0.0069] in *aware*,
+0.0036 [+0.0011, +0.0061] in *retrained* and +0.0031 [+0.0004, +0.0058] in *informed*. The wrong table still
knows that much is late and where. It takes M5+ for late instead of M4.0-4.4, and so also expects fewer
listed aftershocks and rates busy sequences higher. It overshoots: 26,795 expected for 25,635 recorded. So
a good part of the gain comes from expecting less in general, and only part from the right shares for each size.

**Maps.** With maps drawn from the finished catalog, *unchanged* scores the same to 0.0001. Late reports do
not matter for maps.

**A second reading.** A separate script in Python worked out the level, the gains and the ranges from the
kept counts. It agrees with every gain to 0.0001.

## Where this departs from the plan, or falls short

- The second draw gives a similar gain but not the same choice. The plan asks for both.
- The wrong table of shares helps, by less than the right one. The plan says it must not.
- *Aware* expects 10.4% too many M5+ in 2012-2013, outside the plan's 10%. *Unchanged* is 10.3% over and
  *complete* 12.5%, so this comes from Soon and the quiet of those years, not from the late reports. The other six windows are within
  10%.
- "Large" is M6.0 and above here. The table of shares was made with M5.95, which adds three earthquakes before
  2014. A later large earthquake near an older parent does not change the shares of that parent's offspring.
- The local ratio, the features of the background and the level use the ordinary shares, also in the first hours after
  a large earthquake.
- Maps, triggering laws and map weights are Soon's. Those fits have seen the finished catalog.
- Delays before 2016 are drawn from later years. On 2000-2013 the shares describe the very process
  that the delays were drawn from. These gains are more likely too high than too low.

## The real run

    cargo build --release --locked -j 6 --manifest-path research/late/Cargo.toml
    nice -n 10 research/late/target/release/late final 1

It takes no options, reads listed-1.csv, shares-2000.json and, for 2026, shares-2026.json, scores every arm and writes
results/final-1.json. It refuses to run if that file is there. It was run once, on 31 December 2026 from 06:09 to 09:22 JST,
after lock.json was made, with *aware* under the wrong shares added as a control (AMENDMENT-2.md). [README.md](README.md)
has the result. It was expected to take 8 to 10 hours of
processor time, which was about 4 hours on the clock at the load of this night, and up to 10 GB of memory and 2 GB in
.cache/late. If it is stopped, a second start picks up the parts that were finished.

## Timing

The machine was shared, with a load of 100 to 300 on 24 cores, so clock times say little.

| Command | Processor time | Clock |
| --- | --- | --- |
| `late dev 1`, nothing kept | 2 h 17 min | 1 h 56 min |
| `late dry 1`, aware arms with the second table only | 1 h 50 min | 43 min |
| `late dev 7` | 1 h 9 min | 32 min |
| `exact` for eleven issues | 38 min | 52 min |

