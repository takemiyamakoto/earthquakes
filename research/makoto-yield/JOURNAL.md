# Research journal

30 and 31 December 2026. Times are JST.

**23:50** Wrote and hashed [the plan](PLAN.md) before any score. The question comes from
the project owner: give each report in the hourly forecast a regional yield, in a new
study, and leave the website alone.

**23:52, inputs.** The record of earlier sequences was ported from the tenth study's
Rust to Python. All 3,165 parents and their counts matched its table. The record and the
size mix did not at first, because the port used the typical depth where the original
used the reported one. After the repair 99.97% of records match. The rest differ
because this study stops reading at midnight.

**23:55, learners.** A test with planted yields failed for Makoto. Its folds were wired
correctly, but training allowed larger moves than the forecast applies, and a fit could
exploit the gap. Training now has the forecast's own limit. This came before any
development score.

**23:59, development on 2008-13.** Ridge led both learners in the main scenario.
[Amendment 1](AMENDMENT.md) gave splits and folds their own penalty. They did best at the
strongest one and still trailed ridge. No further tuning. [Amendment 2](AMENDMENT-2.md)
added one stack, ridge yields under Makoto's correction.

**00:03** Locked. The stacks then failed to start, because Python found another study's
`run.py`. [Amendment 3](AMENDMENT-3.md) records the one-line repair and the second
lock at 00:06 ([choice.json](results/choice.json)). All 12 fits and 12 score files from
before the repair were made again and are byte-identical.

**00:06-00:17, scores.** 2014-25 once, then partial 2026. The refits without each group ran
alongside.

**00:17** The last six files, all for 2026, hung while being renamed, and the computer
restarted at about 00:24. The lock and results survived. The six stacks were computed
again and are identical to the copies caught before the restart.

**00:39** Read the comparisons. Question 1 passed. Questions 2 and 3 did not. Nothing was
refitted or tuned after that. [look.py](look.py) and [figure.py](figure.py) came after the
lock and only describe.
