# Why did CART edge past Deep in 2026?

29 December 2026 UTC. Post hoc investigation. The previous study already
revealed the sign, magnitude and recent/background breakdown of the
contrast. This audit concerns its **daily** forecasts. It makes no new
forecasts, fits no parameters and does not enter a selection rule.

* Reconstruct CART, Deep and ridge from the original count fits on the
  exact archived cells, including cells with no events. Reconcile against
  the previous component scores for the 2014–25 replay and separately
  for the 2026 extension through 21 December. Use both original and
  delayed recent-report tables, holding historical baselines fixed.
* Express **CART minus Deep** in total nats and per M5+ event. Compare
  recent M4+ within 100 km and seven days against the rest of the grid.
  On recent rows split by Soon expected count (boundaries 0.001, 0.01,
  0.1, 1), age of the latest report (6 h, 24 h), largest magnitude (5,
  6, 7), and by whether each model raises or lowers ridge. Account for
  all exposure in each comparison. Keep empty-cell penalties and split
  the event log term into first and repeat contributions.
* Decode every 2026 daily issue. Separate changes in world totals from
  changes in placement within each day. Compare signs across days and
  calendar months, omission of individual weeks and paired resampling
  of worldwide weeks (seven-day blocks starting 1 January, retain the
  final short block, 20,000 draws, NumPy seed 3). Also report how the
  score changes when omitting the ten busiest days.
* For 2026 describe seven-day local windows centered on occupied cells
  starting on their issue day. Include all cell centers within 300 km
  and omit incomplete windows. Report the busiest and the windows with
  largest and smallest total CART advantage, together with the paired
  remainder of the global score after dropping each. These overlapping,
  outcome-selected windows are descriptive proxies for sequences.
* Trace the recent cell-issue with the largest single contribution to
  CART's lead and the one most favoring Deep using original reports.
  Follow each tree path and each rectified chain through the linear
  projection and clipping. Include changes relative to ridge. Compare
  whether the pattern transfers to the earlier replay via the fixed
  descriptive groups above. Selection of extremes cannot establish a
  physical process, a unique failure mode or a future advantage.
