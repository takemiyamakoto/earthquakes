# Denser training cells for the last stage

Everything here uses 2000-2013 only. The crate is a copy of research/soon-mix, whose notes explain
the physics, the designs and the commands that are not changed here. Gains are nats per M5+
earthquake for the full pipeline over the present design (`m40 recent weigh + m40 early`, trained on
six control cells per earthquake), 16 forests a part, same seeds. 95% ranges in brackets.

## In short

**It fails. Keep the last stage as it is trained now.** Pace and forests trained on 20 cells per
earthquake, drawn from the design's own physics, gain at 1 day and lose at 7. The rule
(docs/soon.md) asks for a gain at both.

| `m40 recent weigh paced own20 on own20 + m40 early paced own20 on own20` over the present design | 60 new cells | six cells, as scored |
| --- | ---: | ---: |
| 1 day | +0.0057 [+0.0035, +0.0082] | +0.0028 [-0.0011, +0.0074] |
| 7 days | **-0.0038 [-0.0063, -0.0014]** | **-0.0035 [-0.0061, -0.0010]** |
| 30 days | -0.0001 [-0.0029, +0.0026] | -0.0005 [-0.0033, +0.0022] |

- **The loss at 7 days is not luck of the scored cells.** Both draws show it, both ranges lie below
  zero, and six of seven windows are behind on the new cells. Luck of the single training draw was not
  tested.
- **At 1 day all of the gain comes from the forests.** A denser pace adds +0.0002 [-0.0005, +0.0010].
- **60 cells are no better than 20** at 1 day: -0.0003 [-0.0011, +0.0006].
- Nothing was ported to research/soon-mix. The breakdowns that were not run are listed below.
- **Do not use the 1-day gain alone** without a fresh test. The rule was written before the scores, and
  a design for 1 day only would be a new choice made after seeing them.

## What changed and why

**The rows that teach.** The pace and the forests learn from every M5+ of a window and from control
cells that stand for the rest of the world. The scored draw has six per M5+, 80% from the old live
ETAS and 20% spread wide. At 1 day the physics of the present design puts up to 38 expected
earthquakes in one such row, and the heaviest 1% of rows hold 5 to 8% of the total.

`thick.rs` draws new cells for every window, up to 60 per M5+. 80% come from `m40 early` before any
learning and 20% are spread wide:

    p(c, T) = 0.8 rate(c, T) / total + 0.2 wide(c) / issues,      mass = 1 / (n p)

`rate` is the model's own count and `total` its exact sum over all cells and issues, so masses are
exact and the sum of mass times anything is right on average. Nothing is capped or reweighted. No
row can hold more than total / (0.8 n) of the unlearned rate. What is left varies only because
learning and features move the count: the heaviest row holds 0.3 to 1.1 expected earthquakes with 20
cells, 0.1 to 0.4 with 60, and the heaviest 1% hold 2 to 4%.

| Expected in the heaviest training row, 1 day | 1996 | 1998 | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| six cells, as now (`m40 early`) | 7.9 | 3.8 | 38.3 | 5.9 | 11.9 | 8.0 | 35.8 | 31.7 |
| 20 cells, own physics | 0.34 | 0.29 | 0.29 | 1.09 | 0.79 | 0.71 | 0.37 | 0.44 |
| 60 cells, own physics | 0.12 | 0.10 | 0.11 | 0.36 | 0.27 | 0.24 | 0.16 | 0.15 |

- `own60` is the full draw and `own20`, `own20b`, `own20c` its three thirds, with three times the
  mass. `live20` and `live60` are drawn as the scored cells are, from the live ETAS.
- The draws have seeds of their own. None is shared with the scored cells, with the 60 evaluation
  cells, or between windows and horizons (test).
- A window is forecast by forests whose rows come from windows that had ended when it began. An
  assertion checks that in every fit, and a test checks that later rows change nothing.
- A part "`X paced own20 on own20`" fits the pace and the forests on `own20`. "paced" and "on" can
  be used alone.

**A trap: rounding told the forests which rows were earthquakes.** My first run showed +0.12 on the
new cells, and +0.42 with the level from them. Both were false. The new cells were kept as 32-bit
numbers and the earthquakes as 64-bit ones. "Largest recent" is a magnitude minus 4.5, and
6.1 - 4.5 is 1.5999999999999996 in one and 1.60000002 in the other. Forests put their cuts on such
values and learned the label. The totals gave it away: 28,723 expected on the scored cells and
10,645 on the new ones, where every honest design has both within 1%. Now every row that a forest
learns from or reads, earthquake or not, goes through the same reader and the same rounding (tests).
The void files are deleted.

**The same flaw, mild, in the published dense scores of soon-mix.** Its forests learned from 64-bit
rows and read the new cells in 32-bit ones, so "largest recent" slips by one bin in many of them. In
2008-2009 at 1 day 18% of the new cells move by more than 1%, some by half. The total of `m40 early`
on the new cells at 1 day is 25,830, not 25,710. Gains between designs hardly move, because both
sides had it:

| `m40 recent weigh + m40 early`, 60 new cells | As in soon-mix | Read exactly |
| --- | ---: | ---: |
| over `m40 early`, 1 day | +0.0037 | +0.0040 [0.0021, 0.0060] |
| over the design in docs/next.md, 1 day | +0.0846 | +0.0839 [0.0703, 0.0974] |
| over `m40 early`, 7 days | +0.0043 | +0.0050 [0.0029, 0.0072] |
| over the design in docs/next.md, 7 days | +0.0613 | +0.0612 [0.0472, 0.0773] |

Everything below reads the present design exactly. Against the 32-bit scores my gains would look
about 0.005 smaller, since the slip lowers the total that a forecast is charged for. (In the first
lines, soon-mix compares with 32 forests of `m40 early` and I with 16.)

## Results

All on 2000-2013. Every line compares equal numbers of forests from the same seeds. "Both" means
pace and forests.

| Trained anew, average of two parts | days | 60 new cells | six cells, as scored |
| --- | ---: | ---: | ---: |
| both, 20 cells (**the candidate**) | 1 | +0.0057 [+0.0035, +0.0082] | +0.0028 [-0.0011, +0.0074] |
| both, 60 cells | 1 | +0.0054 [+0.0030, +0.0082] | +0.0025 [-0.0016, +0.0074] |
| pace alone, 20 cells | 1 | +0.0002 [-0.0005, +0.0010] | +0.0001 [-0.0008, +0.0009] |
| pace alone, 60 cells | 1 | +0.0004 [-0.0004, +0.0011] | -0.0000 [-0.0009, +0.0008] |
| forests alone, 20 cells | 1 | +0.0055 [+0.0035, +0.0077] | +0.0027 [-0.0011, +0.0071] |
| forests alone, 60 cells | 1 | +0.0052 [+0.0028, +0.0077] | +0.0025 [-0.0016, +0.0071] |
| both, 20 cells (**the candidate**) | 7 | -0.0038 [-0.0063, -0.0014] | -0.0035 [-0.0061, -0.0010] |
| both, 20 cells (**the candidate**) | 30 | -0.0001 [-0.0029, +0.0026] | -0.0005 [-0.0033, +0.0022] |

`m40 early` alone with both on 20 cells gains +0.0054 [+0.0030, +0.0079] over `m40 early` at 1 day on the
new cells, +0.0028 [-0.0015, +0.0082] on the scored ones.

By window, 60 new cells:

| | days | 2000 | 2002 | 2004 | 2006 | 2008 | 2010 | 2012 | to 2007 | from 2008 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| candidate | 1 | +.0051 | +.0028 | +.0108 | +.0013 | +.0193 | -.0036 | +.0066 | +.0049 | +.0065 |
| both, 60 cells | 1 | +.0060 | +.0022 | +.0102 | +.0004 | +.0180 | -.0035 | +.0073 | +.0046 | +.0064 |
| pace alone, 20 cells | 1 | -.0002 | -.0014 | +.0021 | -.0009 | +.0012 | -.0011 | +.0020 | -.0000 | +.0004 |
| forests alone, 20 cells | 1 | +.0064 | +.0038 | +.0090 | +.0020 | +.0171 | -.0016 | +.0037 | +.0052 | +.0059 |
| candidate | 7 | -.0008 | -.0017 | -.0119 | +.0022 | -.0049 | -.0049 | -.0038 | -.0030 | -.0046 |
| candidate | 30 | -.0067 | +.0006 | -.0025 | -.0013 | +.0045 | +.0008 | +.0023 | -.0024 | +.0024 |

- **Taking the level from the new cells changes nothing**: +0.0057 at 1 day and -0.0037 at 7.
- **Without the issues before M8.5+**: +0.0061 [+0.0038, +0.0084] at 1 day, -0.0028 [-0.0050, -0.0008] at 7.
- **At 1 day about half of the gain is 2008-2009** (+0.0193). 2010-2011 is behind.
- **Over the design in docs/next.md** the candidate gains +0.0575 [+0.0431, +0.0728] at 7 days, where the
  present design gains +0.0612. At 30 days it gains +0.0544 [+0.0429, +0.0665].

**Expected totals** (recorded, then expected on the scored and on the new cells):

| | recorded | candidate, six | candidate, new | present, six | present, new |
| --- | ---: | ---: | ---: | ---: | ---: |
| 1 day | 25,635 | 25,674 | 25,659 | 25,780 | 25,840 |
| 7 days | 25,561 | 25,539 | 25,425 | 25,560 | 25,439 |
| 30 days | 25,312 | 25,435 | 25,356 | 25,495 | 25,429 |

Every total is within 0.9% of the record. At 1 day the present design expects 0.8% too many on the new
cells and the candidate 0.1%. At 7 days both are 0.5% low, so the loss there is not one of level.

**Why does 7 days get worse?** I do not know. The denser pace is not the main reason: before any
forest it moves the 7-day score on the scored cells by -0.0002 (`m40 early`) and -0.0007
(`m40 recent weigh`). That leaves the forests, or how they work with the new pace. I did not score
forests alone at 7 days, so this is an inference. At 7 days the six-cell rows were never as uneven (the heaviest holds 3.7 to 21
expected earthquakes, against 3.8 to 38 at 1 day), so there was less to mend.

## Not done

The instruction was to stop once the design failed. These parts of the plan were not run:

- 60 cells, pace alone and forests alone at 7 and 30 days.
- Number or placement: `own6` and `live60`. So **whether the 1-day gain comes from more cells or from
  better placed ones is open**. That 60 do no better than 20 only says that number stops mattering
  by 20.
- Luck of the training draw: `own20b`, `own20c`, `live6`, `live6b`, `live6c`. Every dense result above rests on
  one training draw, and its luck is not in the ranges.
- The retest of deeper trees with smaller leaves (`deep`). The code is there and was never run.
- An exact sum over every cell of the globe (`globe`). The code compiles and was never run. Totals above come from
  drawn cells.
- The new base with the older record, `m40 old quiet`. The result there could differ.

**Designs scored**: seven designs at 1 day, one at 7 and one at 30, and one void run (above).

## Running it

```sh
cd research/soon-dense
cargo build --release --offline --locked
ATLAS_THREADS=8 target/release/soon-dense mix 1 dense     # the candidate. Also 7, 30
```

- **Time**, on the busy machine: 26 minutes at 1 day for the candidate with 20 cells, 55 with 60 (both sizes and
  their comparison), about 15 at 7 days (stopped once and
  resumed, so roughly), 24 at 30 days. From the cache, 16 seconds at 7 days.
- **Memory**: fitting the pace on 20 cells needs 25 GB if all windows run at once, so they run in turn.
- **Disk**: 2.9 GB in `.cache/soon-dense` belong to this crate alone. The rest are hard links to `.cache/soon-mix`,
  which cost nothing here. The whole folder can be deleted once these notes are enough.
- `final` in this crate is a leftover of the copy. It was never run and must not be.

## Checks

- `cargo test --release --offline --locked`: 47 passed. clippy with `-D warnings` and `cargo fmt --check`: clean.
- The unmodified copy gave the numbers of soon-mix to every printed digit at 1 and 7 days.
- `redraw 1` and `redraw 7`: the rewritten draw gives the same evaluation cells, with masses within 2.2e-16.
- Every reader first reads 1,000 scored cells again and must match them.
- New tests: masses add up to the right totals, a seed gives one draw, no two draws share a seed, parts of a
  draw are apart, only ended windows teach a forecast, all rows are rounded alike, and names say what a part
  learns from. `deleting_the_future_changes_no_forecast` still passes.

## Merge guide

Nothing here should be merged as a design. Two things are worth keeping:

- **Read every row the same way.** soon-mix has since fixed its new cells (`READ` in its dense.rs).
- `thick.rs` (`Draw`, `full`, `lessons`, `before`, `tell`) if dense training is tried again.

| File | Change |
| --- | --- |
| src/thick.rs | New. Training draws, one reader for every row, lessons by window, and which may teach a forecast. |
| src/dense.rs | `draw` is general and takes any window, model and seed. `again` checks it. |
| src/mix.rs | Rewritten: `Part` and its words "paced", "on" and "deep", `grove`, `taught`, `given`, `trained`, `versus`, `globe`. |
| src/trial.rs | `flat` and `held` (binary lists), `Variant.paced`, `look` can learn the pace from a training draw, `Sight::light`. |
| src/trees.rs | `fit` and `Grove::fit` take a `Shape`. `DEEP`. Columns that no tree may use are skipped. |
| src/joint.rs | Deleted. `joint` designs do not run here. |

## The plan as it was written 2026-12-24 06:21, before any score below existed

**Question.** The pace and the forests learn from every M5+ of a window and six control cells for
each. Eight in ten of those come from the old live ETAS, so a few stand for a large part of the world.
Does the forecast improve if they learn from more cells, drawn from the design's own physics?

**Draws.** `own60`: 60 control cells per M5+ from `m40 early` before any learning, 20% wide, with a
seed of their own. `own20`: the first third of them, with three times the mass. `own20b` and
`own20c` are the other two thirds, and `own6`, `own6b`, ... are tenths. `live60` is drawn as the
scored cells are, from the live ETAS with 20% wide, with its own seed. The evaluation cells (`60 new
cells`, from dense.rs) and the scored cells are never trained on in the window that they score.

**Masses.** One over the expected number of times a cell and issue is drawn, exact, never capped or
reweighted. A draw from the model's own rate gives every row about the same expected count, so
there should be nothing heavy left to handle. I report the heaviest row.

**Designs**, each against the same design trained as it is now, 16 forests a part, same seeds, on
the 60 new cells and on the scored draw:

1. Both parts of the average with pace and forests on `own60`. This is the candidate.
2. The same with `own20`.
3. Pace alone, and forests alone, on `own60`.
4. Where or how many: both on `own6` (where alone) and both on `live60` (number alone).
5. Luck: `own20b`, `own20c` for the candidate at 20, and `live6`, `live6b`, `live6c` for the present
   design. They show how much a training draw moves a score.
6. One retest of the forests' settings on the best rows: depth 6 and leaves of 10 expected events
   instead of 4 and 25. On six cells, depth 5 and leaves of 10 were the best of a flat grid
   (research/soon-learner).

**Rule** (docs/soon.md): keep it if the full average beats the present average at both 1 and 7 days on
the 60 new cells, with a 95% range above zero at one of them or more, and costs no more than 0.005 at
30 days. If 20 cells score within 0.001 of 60 at both, take 20. Differences below 0.002 are noise
unless the draws of point 5 say otherwise.
