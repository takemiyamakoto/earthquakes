# Audit of `m40 early`

Question: does any of the gain of `m40 early` (`research/soon-small`, 26 features, level) over
the finished design in docs/next.md come from information a forecast could not have had when it
was issued, or from another scoring error?

Answer: no leak was found. Nine real issue times at 1 day and eight at 7 days, recomputed
after everything from the issue on was deleted, give the same forecast in every cell to the last
bits of a double. The 1-day score leans on a favorable draw of control cells: with ten times as many
cells it is +0.0797 [0.0655, 0.0939], not +0.0850. The 7- and 30-day scores do not move.

Everything here uses 2000-2013 only. "Measured" means a program was run. "Read" means only the
code was read. All gains are nats per M5+ over the finished design (`lean`, four forests, 20
features, level) unless a line says physics, which is over `lean`. Scores here use four forests;
the notes of `soon-small` also give twelve (+0.0847, +0.0555, +0.0533).

## How this copy differs

- `src/data.rs` and `src/study.rs` are copies from atlas and outlook. `set_cut(t)` drops every row
  at or after `t` from every file read, and its default is 2014-01-01. `set_shift(t)` moves
  the times in small.csv. Nothing is written to `.cache/outlook`.
- `src/trial.rs` keeps its steps in `.cache/soon-audit`, one subfolder per run. `final` is gone.
  New variants: `m40 refit` (my own fit of the gap law) and `lean again` (the baseline from
  nothing).
- `src/audit.rs` holds the checks: `audit-cut`, `audit-spots`, `audit-fresh`, `audit-draws`,
  `audit-designs`, `audit-exact`.
- The cache began empty except for hard links from `.cache/next` to the scored cells
  (`spots-*`) and the files of `lean` and its forests.
- Logs and the Python checks are in [research/soon-audit/logs](../../soon-audit/logs). They first lay
  in `.cache/soon-audit/logs`.

## Findings

### 1. The 1-day score sits on a favorable draw of control cells (measured)

Each M5+ brings six drawn cells that stand for the rest of the world. At 1 day a few of them
carry masses up to 1e5, and forests differ most in just such places.

| 1 day | As reported | 60 new cells per earthquake | Ten draws of six: mean, spread |
| --- | ---: | ---: | ---: |
| Physics over `lean` | +0.0836 | +0.0812 [0.0653, 0.0965] | +0.0815, 0.0034 |
| Forests, no level | +0.0837 | +0.0784 [0.0639, 0.0926] | +0.0790, 0.0073 |
| Full | +0.0850 | **+0.0797 [0.0655, 0.0939]** | +0.0794, 0.0086 |

The ten draws give the full pipeline +0.0850 (the scored one), .0836, .0832, .0727, .0876, .0887,
.0803, .0676, .0634 and .0818. Letting the new cells set the level as well gives +0.0798.

| Full | As reported | 60 new cells | Ten draws of six: mean, spread |
| --- | ---: | ---: | ---: |
| 7 days | +0.0557 | +0.0564 [0.0418, 0.0725] | +0.0570, 0.0011 |
| 30 days | +0.0533 | +0.0530 [0.0417, 0.0647] | not run |

`audit-fresh` draws the 60 cells from `m40 early`'s own unlearned physics with 20% spread wide.
`audit-draws` draws exactly as `Setup::spots` does (trial.rs:323-338). The masses are right on
average, so this is noise, not bias. The scored draw also flatters small steps between designs:

| 1 day | Scored draw | Ten draws: mean, spread, range |
| --- | ---: | ---: |
| 26 features over 20 | +0.0040 | +0.0011, 0.0037, -0.0086 to +0.0040 |
| `m40 early` over `m45 early`, 26 | +0.0168 | +0.0145, 0.0068, -0.0046 to +0.0188 |
| `m45 early`, 26, over the finished design | +0.0682 | +0.0649, 0.0060, .0528 to .0707 |

So the step from 20 to 26 features is not established at 1 day, and the remark in the notes of
`soon-small` that only gains below 0.002 are within the noise is too narrow: it covers the
forests' seeds, not the draw. The reported interval misses this too, because resampling the
drawn cells cannot show a rare heavy one that was not drawn. A 2027 test should use at least 60
cells per earthquake at 1 day, drawn from the new design's own rates, or exact sums.

### 2. Half the earthquakes gain nothing; swarms and foreshocks pay (measured)

At 1 day the median log ratio is -0.012 and 48.3% of earthquakes do better. The 1,278 with a
ratio above e add .0982, and the 108 above e^4 add .0232. With log ratios held to +-1 the gain is
+0.0370 at 1 day and +0.0349 at 7. The largest are places with small earthquakes in the hours
before midnight: Red Sea 2009-01-01 (M4.2 and M4.0, 2.1 hours before the issue), Harrat Lunayyir
2009-05-19 (M4.4, 16 h), Trinidad, Colorado 2011-08-23 (M4.7, 0.5 h), L'Aquila 2009-04-06 (M4.0,
3.2 h). All were in the table before the issue.

Mean log ratio by size, before expected counts are subtracted:

| | M5-5.5 | 5.5-6 | 6-6.5 | 6.5+ |
| --- | ---: | ---: | ---: | ---: |
| 1 day | .0990 | .0752 | .0543 | .0409 |
| 7 days | .0585 | .0442 | .0248 | .0056 |

### 3. The gain is smaller in later years (measured)

| Full, twelve forests | 1 day | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| 2000-2007 | .0929 | .0705 | .0649 |
| 2008-2013 | .0759 | .0396 | .0410 |
| 2011 alone | +.017 | -.008 | |

Physics alone falls from +.0775 to +.0253 at 7 days. For a forecast that runs now, the later
half is the better guide. The notes of `soon-small` report the weak 2010 window, not the trend.

### 4. How fresh the small earthquakes must be (measured, placebos)

The two shifts in the assignment have their signs the other way round for what they are meant to
show. A forecast sees the future if times are moved *earlier*. I ran them by purpose, and the
literal "later by 1 day" as well.

| Times in small.csv | Physics over `lean`, 1 day |
| --- | ---: |
| As recorded | +0.0836 [0.0676, 0.1016] |
| 1 day earlier (future visible) | +1.0159 [0.8067, 1.1916] |
| 1 day later (one day stale) | +0.0443 [0.0324, 0.0564] |
| 7 days later (a week stale) | +0.0256 [0.0154, 0.0357] |

Seeing one day ahead multiplies the gain by twelve, so the score reacts strongly to a leak. The
evidence that there is none is the deletion test below. About half of the physics gain (47%)
needs small earthquakes of the last day, and 31% comes from places and rates a week old. That is
in line with the drop to +0.0610 for a 6-hour delay in the notes of `soon-small`.

### 5. The gap law is near its maximum, not at it (measured)

I fitted the law in gap.rs again to the same 6,096 earthquakes of 1992-1999. `EARLY` beats no gap
by 125.0 in log likelihood (the notes say 131). The best I find is 128.4, at size .34, a -.75, b
.84, width .29, thin 2.21, on the same ridge. "Usual" comes out at 4.16 (4.15 there). `WHOLE`
scores only 79.6 on those years, so `EARLY` does come from early data. With my fit the physics
gains +0.0838 and the full pipeline +0.0848, against +0.0836 and +0.0850: it does not matter.
The crate holds no code that produces `EARLY`; it should.

### 6. Traps in the cache that did no harm here (read)

- Names of engine fits (trial.rs:495-512) leave out the gap law, the honest counts and which map
  trait is read. Safe for `m40 early`, because the parameters they touch (16 and 17) are fixed at
  zero there. A variant that frees them would silently reuse a wrong fit.
- `proximity-<floor>-<count>` (trial.rs:261) and `regions-<until>-<live>` (trial.rs:210) do not
  name the data. small.csv was written again at 03:09, after `m40 early` was scored at 01:45. The fresh run
  below shows that nothing before 2014 that matters had changed.

### 7. Small things, the same for both designs

- 216 earthquakes of M4+ in 1990-2013 are in neither table (measured): 193 for a depth outside
  0-700 km, 22 of M4.75-4.79, one other. Four are M5+ since 2000, with negative depth.
- Two pairs of M5+ since 2000 in data/ are probably one earthquake listed twice (measured), such
  as iscgem17576175 and usp000h5a9.
- The number of control cells and the total in their masses count the whole window, including
  what comes after an issue (trial.rs:323-338), and the level correction reads those masses. This
  adds noise, not bias (read). With new cells the level moves by at most 0.097 in the log at 1
  day and 0.023 at 7, and the gain by 0.0001 (measured).
- Exact sums before learning run about 0.1% above the drawn ones, probably because M4.8+ older
  than ten years count in `offspring` and not in the cells (read).

## Checks that passed

### No future (measured)

`audit-cut` computes one issue twice: with all data to 2013, and with every row at or after the
issue deleted from every file. It repeats declustering, all maps with the regional and the fourth,
the early fit, the engine fit, pace, books, gap states, honest counts, sequence and zone
learning, 26 features, the forests (grown again) and the level. It compares 50 stages, each over
all 130,392 cells or all earthquakes. The scored cells of earlier issues, which the forests and
the level read, are the one input taken from a file.

| 1 day | Largest difference | Without the last day's earthquakes: one cell, world total |
| --- | ---: | ---: |
| 2011-03-12, after M9.1 | 0 | x27,443, 67.2 to 6.2 |
| 2004-12-27, after M9.1 | 0 | x65,359, 21.8 to 3.8 |
| 2010-02-28, after M8.8 | 0 | x81,512, 48.3 to 5.3 |
| 2006-01-01, first of a window | 0 | x603, 4.22 to 3.92 |
| 2009-12-29, last week of a window | 0 | x680, 5.45 to 4.50 |
| 2002-07-15, quiet | 3.5e-18 (relative 3.1e-16) | x675, 3.01 to 2.82 |
| 2007-06-02, quiet | 0 | x261, 4.72 to 4.25 |
| 2013-07-02, quiet | 0 | x917, 4.03 to 3.84 |
| 2000-01-01, first scored issue | 0 | x66, 3.48 to 3.07 |

"0" means every bit is the same in every stage. The only difference anywhere is one unit in the
last place of the level on 2002-07-15. The right column shows that the test would notice the loss
of a single day.

| 7 days | Largest difference | Without the last day's earthquakes |
| --- | ---: | ---: |
| 2011-03-18, a week after M9.1 | 0 | x155, 124.2 to 97.5 |
| 2004-12-30, 4 days after M9.1 | 0 | x150, 57.1 to 48.9 |
| 2010-03-05, 6 days after M8.8 | 0 | x261, 92.6 to 76.6 |
| 2006-01-01, first of a window | 0 | x126, 32.3 to 31.5 |
| 2009-12-22, near the end of a window | 0 | x19, 36.8 to 36.4 |
| 2002-07-16, quiet | 0 | x31, 21.7 to 21.0 |
| 2007-06-03, quiet | 0 | x1,663, 35.0 to 32.9 |
| 2013-06-30, quiet | 0 | x28, 29.4 to 28.5 |

The line "proximity M4.0+ LENGTHS DIFFER" in the logs is an artefact of my comparison: one run
lists earthquakes to 2012 and the other to the start of its window. The common part is equal.

### Fits (read, then measured)

- Fits read windows b-5 to b-1 (trial.rs:916), pace the scored cells of b-3 to b-1
  (trial.rs:942-947), forests windows from 1996 to b-2 with b-1 as the check (trial.rs:1540-1541).
  Maps, thresholds and declustering stop at the window's start. The regional map uses an early
  model fitted on 1992-1999. `WHOLE` does not enter `m40 early`.
- Data cut at 2006-01-01 (1 and 7 days) and at 2000-01-01 (1 day), empty cache: the engine fits
  for those windows equal those in `.cache/soon-small` exactly (difference 0.0), pace agrees
  exactly at 1 day and to 8e-14 at 7, and 1-day forests for 2000-2004 agree to 1.5e-14.
- All windows from an empty cache, with nothing after 2013 read, against `.cache/soon-small`:

| | 1 day | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Engine parameters | 4e-16 | 4e-16 | 4e-16 |
| Physics counts, relative | 1e-14 | 2e-9 | 2e-10 |
| Forest outputs, relative | 6e-3 (window 2006) | 6e-3 (59 cells, window 2010) | 3e-11 |
| Physics over `lean` | +0.0836 | +0.0522 | +0.0479 |
| Full | +0.0850 [0.0705, 0.1019] | +0.0557 [0.0396, 0.0721] | +0.0533 [0.0415, 0.0656] |

  The two forests that differ were trained on rows equal to about 1e-13. The JSON reader can lose
  one unit in the last place, which can move a row across the edge of a bin (inferred, not
  traced).
  The scores agree to four decimals.
- `lean again`, the baseline from nothing: +0.0754 over live ETAS, as stored. Counts agree to
  2.3e-4 relative, and the full design to -0.0001 [-0.0004, +0.0002].

### Scoring (measured)

- The scored cells drawn again from nothing at 1 day: the same cell, issue and earthquake in all
  11 windows, masses to 1e-15.
- A separate Python reading of the CSV files: 36,916, 36,799 and 36,437 hits at 1, 7 and 30 days
  out of 36,916 M5+ in 1992-2013, none with a wrong time, size or issue, none twice. No
  earthquake falls exactly on an issue time. Times are UTC in both tables and in order.
- A separate Python score with its own level correction: +0.0850, +0.0557, +0.0533, and with
  twelve forests +0.0847, +0.0555, +0.0533. Both designs are scored on the same file of cells.
- The level reads only forecasts that ended by the issue, over the past 365 days (level.rs:74,
  read, and covered by the deletion test).
- Totals over every cell, for every 29th issue at 1 day: `m40 early` physics 926.9 against 926.8
  in the drawn cells, with forests 983.5 against 973.5; the baseline 925.9 against 933.3 and
  955.9 against 961.5. For every 8th at 7 days all four are 1 to 2% below the drawn cells.
- Cells drawn for `dev` and for `final` are identical up to window 2012, so sharing files
  between the two modes is safe.
- Whole years resampled instead of regions and quarters, twelve forests: [0.0659, 0.1026] at 1
  day with 14 of 14 years ahead, [0.0359, 0.0783] at 7 with 13, [0.0406, 0.0677] at 30 with 14.
- Choosing the best of 38 designs on earlier windows only and scoring it on the next: physics
  +0.0809 at 1 day (2002-2013) against +0.0811 for `m40 early`, and +0.0469 against +0.0469 at 7
  (8 designs). Picking the design after seeing the scores did not inflate them.

### Duplicates and additions (measured)

- No id is in both tables. small.csv ends at M4.74 and data/ begins at M4.8. Small earthquakes
  close in time and place to an M5+ are at the level of chance beyond 5 seconds. Two pairs lie
  within 3 s and 50 km.
- Two M5+ have a small earthquake just before them across midnight, within 10 minutes and 200 km:
  usp000h824 (2010-02-28 00:00:49, among Maule aftershocks) and usp000j8za (2011-10-06 00:03:03).
- Before 495 isolated M6.5+, small earthquakes per M4.8+ within 100 km: 1.06 in the last hour,
  1.04 in 1-6 h, 0.80 in 6-24 h, 3.00 in 1-3 days, 2.77 over 1-3 years. If analysts had gone back
  to add small ones just before large ones, the first numbers would be high. They are low.

## Not checked

- What the live feed held at each issue. Magnitudes, places and the list itself are today's. Only
  a saved copy of the feed can test that. The delay runs in `soon-small` cover late reports, not
  later revisions.
- The masses' use of the whole window is not covered by the deletion test, only by the new cells.
- Nothing after 2013 was scored or examined. The `final` files of drawn cells hold later windows; I
  compared only those up to 2012.
- Not run: the literal "earlier by 7 days" shift (it is a second future leak), the shifts through
  the forests, and sums over every cell of every issue.
