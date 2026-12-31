# How the 2027 forecast was checked

These checks were made on 31 December 2026, before the freeze, with [issue.rs](../src/bin/issue.rs). It issues four
forecasts: *aware*, *unchanged* (Soon on the reports listed so far), *large* (the earlier design, which reads M4.8+) and
*complete* (Soon with every report at once). Each check compares every one of 130,392 cells, unless it says otherwise.

## Without delays it equals the frozen forecasts

Twelve issues from 1 January 2026, with every report listed as it struck:

| Forecast | Against | Result |
| --- | --- | --- |
| *aware*, *unchanged*, *complete* | `soon issue` | The same in all 1,564,704 cells, to the last digit |
| *large* | `next issue` | **Not the same to the last digit.** Counts differ by 0.00013% on average and 8.9% at most |

*Large* differs because this study took its code from Soon, which reads the decay of aftershocks from a table where the
older program works it out each time. Before the forests, the two agree within 0.0043% everywhere. A value that lies at the
edge of a bin can then take another branch of a tree. 27 of the 1,564,704 cells differ by more than 1%. The expected
total differs by 0.011%. Soon's own notes describe the same difference.

*Aware* needs shares that hold nothing back even in the first instant, as `Shares::prompt` in known.rs does. A table in a
file cannot say that. It always lets reports arrive over the first few minutes, so a file full of ones is not a test of this.

## On 2026 it equals the study, apart from the maps

The study kept its counts at 132,057 cells and times of 2026. *Complete* equals them, to 0.1% at most and 0.000004% on
average. With the maps that the study drew, *aware*, *unchanged* and *large* equal them too, at every one and to the
seven digits that the files hold.

The 2027 run does not draw maps. It reads those frozen for the earlier 2027 tests, which came from the finished catalog. The
study drew its own from what had been listed when each window began. With the frozen maps, *aware*, *unchanged* and *large*
differ from the kept counts by 0.09%, 0.09% and 0.07% on average, and their totals by 0.015% at most. A few cells near
late reports differ by much more, up to a factor of 1.9. Drawn from the finished catalog by the study's own code, the maps
equal the frozen ones to the last digit that those files hold.

## It reads nothing ahead

Reports listed at a time or later were deleted, and the forecasts up to that time were issued again:

| Deleted | Issues compared | Result for *aware*, *unchanged* and *large* |
| --- | --- | --- |
| Listed on 10 February 2026 or later | 41, from 1 January | The same in every cell, to the last digit |
| Listed on 8 June 2026 or later | 2, 7 and 8 June | The same in every cell, to the last digit |
| Listed on 10 October 2026 or later | 1, 10 October | The same in every cell, to the last digit |

Of the deleted reports, 408, 441 and 517 were of earthquakes that had struck by then and were still to be listed.

*Complete* was checked in the same way for 7 and 8 June 2026, without the earthquakes that struck later. It did not change.

The live forecast is given only the reports listed before each issue. A test checks that.

## The rehearsal agrees with the study

Gains in nats for each of 1,971 M5+ earthquakes of 2026, with 95% ranges. The study counted sixty sampled cells for each
earthquake. The [rehearsal](../results/rehearsal-2026.json) counts every cell, as the test will.

| | Rehearsal | Study |
| --- | ---: | ---: |
| *Aware* over *unchanged* (T1) | +0.0239 [-0.0020, 0.0539] | +0.0244 [0.0003, 0.0496] |
| *Aware* over *large* (T2) | +0.0519 [0.0243, 0.0790] | +0.0505 [0.0236, 0.0775] |
| *Aware* over the live forecast (T3) | +0.0967 [0.0594, 0.1347] | not scored |
| *Unchanged* over *complete* | -0.0365 [-0.0907, 0.0117] | -0.0357 [-0.0847, 0.0115] |
| *Aware* over *complete* | -0.0126 [-0.0440, 0.0182] | -0.0112 [-0.0433, 0.0206] |
| *Unchanged* over *large* | +0.0280 [-0.0004, 0.0586] | +0.0261 [0.0002, 0.0532] |
| Expected: *aware*, *unchanged*, *large*, *complete* | 1,898, 1,923, 1,907, 1,976 | 1,903, 1,929, 1,903, 2,012 |

*Complete* expects 1.8% less than in the study because of the level, which compares what past forecasts expected with what
was recorded. The study added up what they expected from six sampled cells for each earthquake, which for 2026 came to 1,780
where every cell gives 1,866. Worked out in the study's way, the total is its 2,012 again.

T1 would not have passed on 2026 in the rehearsal, though its gain is the same. Its range is a little wider here and includes
zero. In the study the lower end was +0.0003, and with other random seeds it lay between -0.0005 and +0.0008.

## The whole run in an empty copy

`run` was tried in a copy that held only the files the lock names, for three days of December 2026, with a made-up USGS that gave
every report the same odd depth. It was stopped after 500 answers and started again. It asked only for what was missing,
made all forecasts, scored them and wrote its verdicts. No file held the odd depth, not even after errors that quoted it.
The 2027 forecasts were also issued for 1 to 3 January 2027 from earthquakes through 21 December 2026, to see that
the real files work. No earthquake of 2027 was asked for or read.
