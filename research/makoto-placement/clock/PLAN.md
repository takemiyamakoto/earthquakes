# Sensitivity to the provisional magnitude sign

30 December 2026 JST, after finding input discrepancies and before
computing their effect. This is a post hoc diagnostic. It cannot
change the locked experiment, its fits, its verdict or model choice.

Compare two ways of converting the same catalog timestamp to days.
Use the existing [audit](../verification/clock_check.py) to identify
rounding disagreements in the sign of provisional ±0.2 magnitude.
For inference only, use the sign obtained by the arithmetic in the
[Rust parser](../../atlas/src/data.rs) and [reporting model](../../residual/src/trigger.rs).
Keep actual times, ages, geometry, all other inputs including upstream
predictions, training and fits fixed. Reapply the same visibility rules.
Limit changes to delayed issues affected by a different provisional
magnitude or availability. Validate input counts against the audit.

After both main periods have been scored, replay only those affected
issues from the complete delayed archive at 1, 7 and 30 days. Check
that the original score rows can first be reproduced, including exact
captures. Recalculate neighborhood ownership and predictions with the
changed provisional magnitudes. Check conservation and score every
cell. Use unchanged archive rows elsewhere. Include all placement fits
with emphasis on the locked Makoto model versus unchanged sequence.

Report original, alternative and difference for 2014–25 and partial
2026 separately. Use count gain per event, Brier reduction per million
cell forecasts, binary log gain per occupied cell and changes in events
and occupied cells captured at 130, 1,304 and 6,520 cells per issue.
All gains relative to sequence remain paired within each period. No
retraining, optimization, inferential tests or promotion. No external
data. All writes confined to this directory.
