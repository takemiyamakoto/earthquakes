# Working notes

One file for each experiment behind [docs/soon.md](../../../docs/soon.md), as written while
it ran in December 2026. They hold the mathematics, every variant tried and the checks.

| File | Experiment | Outcome |
| --- | --- | --- |
| [cascade.md](cascade.md) | Aftershocks of earthquakes inside the window | No help |
| [sequence.md](sequence.md) | Sequences that inherit and forget | Failed alone, kept later as half of an average |
| [learner.md](learner.md) | The last stage | Kept at 30 days |
| [small.md](small.md) | Triggers down to M4.0 | Kept |
| [audit.md](audit.md) | A review that tried to break the small-trigger result | No leak found, one headline corrected |
| [old.md](old.md) | Earthquakes of 1973–1989 behind the maps | Kept |
| [mix.md](mix.md) | Combining what passed, and the held-back score | The design |
| [dense.md](dense.md) | Denser training cells | Failed at 7 days |
| [frozen.md](frozen.md) | The design saved as a forecast for 2027 | Repeats the study's counts |

Each experiment ran in a scratch copy of this crate, named `soon-small`, `soon-mix` and so
on, with a cache folder of the same name. The notes keep those names. What was kept is in
this crate, whose binary is `soon` and whose cache is `.cache/soon`. Commands that name
another crate need that scratch copy. Seven of them are kept beside this crate, as
`research/soon-small` and so on. `soon-mix` is not among them, because it became this
crate.

The scores for "new cells" in mix.md read those cells through 32-bit numbers, while the
forests had learned from 64-bit ones. Read in full, they move by up to 0.003. Its scores on
the cells of [docs/next.md](../../../docs/next.md) are not affected, nor are the other
files. docs/soon.md gives the corrected scores.
