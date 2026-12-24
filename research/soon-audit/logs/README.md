# Logs of the audit

What the programs printed, and the one-off Python scripts, from the audit described in
[../NOTES.md](../NOTES.md). It ran in December 2026 and scored 2000–2013 only. The files
first lay in `.cache/soon-audit/logs`, which Git ignores.

They are a record, not maintained code, and the scripts may not run as they stand. They read
caches under `.cache/` that are not in the repository. In twelve of them, absolute paths were
replaced with paths relative to the repository root, and temporary folders with bare file
names or `scratch`. Nothing else was changed. No test or workflow uses this folder.

## Logs

A number after a hyphen is the horizon in days, except in the three `shift` files.

| File | What it holds |
| --- | --- |
| `main-1`, `main-7`, `main-30` | `lean` and `m40 early` scored in this copy |
| `main-7a` | The same scores as `main-7`, with other running times |
| `again-1` | `lean again`, the baseline from nothing |
| `refit-1` | `m40 refit`, with the gap law fitted again |
| `shift-1`, `shift1`, `shift7` | 1 day, with small earthquakes moved 1 day earlier, 1 day later and 7 days later |
| `cut-1`, `cut-7` | `audit-cut`: issues computed again after the future was deleted |
| `spots-1` | `audit-spots`: the scored cells drawn again |
| `fresh-1`, `fresh-7`, `fresh-30` | `audit-fresh`: 60 new cells for each earthquake |
| `draws-1`, `draws-7` | `audit-draws`: ten draws of six cells |
| `designs-1` | `audit-designs`: steps between designs under the same ten draws |
| `exact-1`, `exact-7` | `audit-exact`: sums over every cell |
| `conc` | What `conc.py` printed |

`soon-small-NOTES.md` is a copy of the notes under audit, the same as
[../../soon-small/NOTES.md](../../soon-small/NOTES.md).

## Scripts

Only `conc.py` has its output here. Results of the others are in the notes where they were
used.

| File | What it does |
| --- | --- |
| `rescore.py` | Scores the kept counts with its own level correction |
| `terms.py` | Lists the control cells that weigh most, using `rescore.py` |
| `years.py` | Gains by year, whole years resampled, and earthquakes in neither table |
| `conc.py` | Which earthquakes the gain comes from, using `years.py` |
| `nested.py` | Chooses a design on earlier windows and scores it on the next |
| `miss.py` | Why earthquakes are in neither table, and a check of the hits against the CSV files |
| `dups.py`, `bigbig.py` | Look for earthquakes listed twice. The second uses the first |
| `lead.py` | Small earthquakes known before twelve chosen ones, using `dups.py` |
| `retro.py` | Whether small earthquakes were added just before large ones |
| `gaplaw.py` | Fits the gap law again |
| `cmp.py` | Compares files kept by two runs |
| `final_spots.py` | Compares the cells drawn for `dev` and for `final` |
| `sumcut.py` | Sums up the output of `audit-cut` |
