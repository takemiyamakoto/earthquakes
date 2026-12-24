# A forecast fixed in advance

The design of [docs/soon.md](../../../docs/soon.md) as files that can be tested on 2027. `soon freeze`
fits it and saves it. `soon issue` reads what was saved and forecasts every cell, fitting nothing.

**The saved forecast is the study's design.** At all cells that the study drew in 2024 and 2026, at
every time window, it repeats the study's own counts to within one part in a million. No score was
computed here.

## What was built

| File | What it does |
| --- | --- |
| `src/freeze.rs` | `soon freeze <days>`: three fits, their ledgers, the comparison with the study |
| `src/frozen.rs` | The saved format, `soon issue`, the level correction, later earthquakes |
| `src/joint.rs` | Its steps are now functions, so that the shared forests can be saved |
| `src/trees.rs` | Forests can read many cells at once |
| `src/trial.rs` | `Setup::given` builds the maps of a saved forecast without the cache or a fit |

Freezing works in three steps, and each starts its level correction from the forecasts of the one
before.

1. Fit on everything before 2024 and issue 2024-2025. This only fills the ledger of step 2.
2. Fit on everything before 2026, save it in `.cache/soon/2026` for a rehearsal, and issue 2026.
3. Fit on everything through December 21, 2026 and save it in `research/soon/2027`.

Each forecast is written out and read back before it is issued. `soon freeze` stops if
`research/protocol-soon-2027.lock.json` exists. It checks when it starts and again before it writes.

## What is saved

| File | `research/soon/2027` | `.cache/soon/2026` | Holds |
| --- | ---: | ---: | --- |
| `1.json` | 5,344,580 | 7,514,699 | 24 hours |
| `7.json` | 5,337,034 | 1,990,771 | 7 days |
| `30.json` | 2,691,670 | 2,442,220 | 30 days |
| `maps.bin` | 3,650,976 | 3,650,976 | Seven maps of 130,392 cells as 32-bit numbers |
| `small.csv` | 21,750,968 | 21,750,968 | M4.0 to M4.7 since 1990, 343,414 earthquakes |
| `old.csv` | 2,410,693 | 2,410,693 | M4.8 and above, 1973-1989, 41,202 earthquakes |

Sizes are in bytes. The two tables are byte for byte those of `.cache/soon`. The maps are four
backgrounds, typical depth, clustering and regional productivity. All time windows share the maps and
tables, so `freeze` refuses to save a time window whose maps or tables differ from those in the folder.

Each JSON file holds `days`, `through` (the first day not used), `windows` (when each earlier window
starts), `early` (the early fit behind the regional maps), `parts` and `ledger`. A part holds its
`variant`, its fitted vector `x`, its `pace` and its `forests`, either `own` (four sets of four) or
`joint` (eight trained on its own time window, eight on all three). The ledger lists when each past
forecast ended, how many earthquakes came and how many were expected.

`soon issue` writes two files. `<out>.bin` holds, for each issue in order, the design's count in every
cell and then its physics in every cell, as little-endian 32-bit numbers. `<out>.json` holds `days`,
`cells`, `through`, `starts`, `level` and `ledger`.

## Agreement with the study

`freeze` compares its forecasts with the counts that the study left in the cache, at the cells the
study drew. All of them agree within 0.01%. The table gives the largest gap in the log of a count.
"Average" is the mean of the two parts before the level correction.

| | Drawn cells | Physics, recent weigh | With forests | Physics, m40 old quiet | With forests | Physics, average | With forests |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 24 hours, 2025 | 13,430 | 4.1e-7 | 4.4e-7 | 1.6e-7 | 1.4e-7 | 2.5e-7 | 2.2e-7 |
| 24 hours, 2026 | 13,797 | 2.4e-7 | 2.4e-7 | 1.4e-7 | 1.6e-7 | 1.5e-7 | 1.6e-7 |
| 7 days, 2025 | 13,278 | 3.8e-7 | 3.4e-7 | 2.1e-7 | 2.3e-7 | 2.8e-7 | 2.4e-7 |
| 7 days, 2026 | 13,643 | 3.2e-7 | 3.4e-7 | 1.5e-7 | 1.3e-7 | 2.4e-7 | 2.2e-7 |
| 30 days, 2025 | 13,031 | 6.1e-7 | 5.6e-7 | 1.2e-7 | 1.2e-7 | 1.9e-7 | 1.6e-7 |
| 30 days, 2026 | 12,873 | 5.0e-7 | 5.1e-7 | 1.0e-7 | 1.3e-7 | 3.2e-7 | 3.4e-7 |

Rows for 2025 come from the window that starts in 2024. Step 1 issues only the forecasts that end in
its last 365 days, so its drawn cells of 2024 are not issued.

What is left comes from storing maps and counts as 32-bit numbers. The forests alone, read at the
features that the study kept, repeat the study at every drawn cell of both windows to 9e-16 or less
(25,445, 25,382 and 25,109 cells from 2024 on, and the numbers above for 2026). That includes the
joint forests at 30 days, so nothing was left to explain there.

Totals, as `freeze` prints them:

| | Issues | Recorded | Expected before the level |
| --- | ---: | ---: | ---: |
| 24 hours, 2025 | 365 | 2,128 | 2,064.2 |
| 24 hours, 2026 | 355 | 1,971 | 1,866.4 |
| 7 days, 2025 | 52 | 2,126 | 1,774.9 |
| 7 days, 2026 | 50 | 1,949 | 1,710.1 |
| 30 days, 2025 | 12 | 2,101 | 1,753.3 |
| 30 days, 2026 | 11 | 1,839 | 1,688.1 |

## The future is ignored

Checked on real data, in a scratch checkout without a cache. Each run issued early 2026 from the
rehearsal forecast and was compared, byte for byte, with the full run in this checkout.

- **Deleted.** Every earthquake from a cut date on was removed from `small.csv` and from a copy of
  `data/confirm-2026.csv`.
- **Handed back.** The same earthquakes came back through `events.csv`, which has no depth.

| | Cut | Deleted | Issues before the cut | Issues after it | Handed back |
| --- | --- | ---: | --- | --- | --- |
| 24 hours, 40 issues | January 25 | 14,897 | 25 of 25 the same | 15 of 15 differ | 40 of 40 the same |
| 7 days, 8 issues | January 25 | 14,897 | 4 of 4 the same | 4 of 4 differ | 8 of 8 the same |
| 30 days, 3 issues | February 5 | 14,458 | 2 of 2 the same | 1 of 1 differs | 3 of 3 the same |

The issue at 00:00 on January 25 counts as before the cut. So a forecast reads only what came before
it, the depth of later earthquakes changes nothing, and a fresh checkout gives the same bytes.

## Commands and times

All with `ATLAS_THREADS=8`, on a machine that other work kept at a load of 80 to 280. Times would be
shorter alone.

| Command | Time |
| --- | ---: |
| `soon freeze 1` | 24 min 46 s |
| `soon freeze 7` | 13 min 34 s |
| `soon freeze 30` | 19 min 35 s |
| `soon issue .cache/soon/2026 1 2026-01-01 2026-12-22 - <out>` | 14 min 48 s |
| `soon issue .cache/soon/2026 7 2026-01-01 2026-12-22 - <out>` | 6 min 9 s |
| `soon issue .cache/soon/2026 30 2026-01-01 2026-12-22 - <out>` | 2 min 32 s |

The time for `freeze 1` leaves out the fits of the last window and the regional and proximity steps,
which earlier attempts had left in the cache. They took about 10 minutes. The three outputs hold 355,
50 and 11 issues and have the expected 370,313,280, 52,156,800 and 11,474,496 bytes. `issue` leaves
`.cache/soon` as it was. It builds the maps of all past windows again each time, which took 2 to
9 minutes, depending on what else ran.

**A trial of the 2027 folder.** To see that `research/soon/2027` runs, `issue` read it with 18,716
invented events: those of December 22, 2024 to December 31, 2025, moved two years ahead. A full year
gives 365, 52 and 12 forecasts, and the files have the expected sizes. In the issues sampled, one in
twenty, every count is positive and finite. It took 16 min 45 s, 7 min 56 s and 4 min 46 s. The output
was deleted.

## Surprises

- **Walking trees was the slow part.** Issuing a year of days reads 32 forests at 46 million cells. One
  cell at a time, the walk took most of the run. `Forest::logs` moves all cells of a chunk through one
  node at a time, three times faster in a small benchmark, and a test holds it to the same bits as
  `log`.
- **Small writes were slow too.** The first runs of `issue` spent 6 of 15 minutes writing 370 MB in
  pieces of 8 KB. The file is now written in pieces of 1 MB, and a year of days takes 8 seconds to
  write. The times in the table are from before that.
- **A number can move in its last binary place when a file is read.** serde_json reads fast rather
  than exactly unless told otherwise. That is why the ledger that `issue` writes for 2026 differs from
  the one in `research/soon/2027` in one or two entries, by 2e-16. One trip through a file turns the
  first into the second exactly. Reading is the same every time, so a saved forecast always gives the
  same counts.
- **Forest sizes jump.** At 7 days most forests have 45 to 170 trees in the rehearsal and 160 to 390 in
  the 2027 forecast. This is the study's rule. Each of the design's own forests stops where the latest
  earlier window stops improving, which is 2024-2025 for the first and 2026 for the second.
- **Earthquakes without a usable depth.** `scripts/small.py` leaves them out of the saved tables. `issue`
  cannot, because its input has no depth, so it reads any that the 2027 download holds.
- **M4.75 to M4.79 is in neither table**, as in `scripts/small.py`. `issue` leaves those out as well.
- **`outlook` wrote one of its cached files again, twice.** `World::new` keeps the isolation of each
  earthquake in `.cache/outlook`, and computes it again when it cannot read the file. That happened at
  the start of one `issue` and of the last `dry 7`. Why the file could not be read is not known. Computed
  apart in the scratch checkout, it is the same byte for byte, so no result depends on it.

## Nothing else moved

`soon dry 7` gives the same `results/dry-7.json` byte for byte, and all six files in `results/` have
the digests they had before. The regional maps come from code that was split in two. Computed again,
all 18 past maps differ from the cached ones by exactly zero. `VERSION` is unchanged, and new steps in
the cache have new names.

**Frozen twice.** With the final build, `soon freeze` was run again at all three time windows. All
twelve saved files, in `research/soon/2027` and `.cache/soon/2026`, came out the same byte for byte.
