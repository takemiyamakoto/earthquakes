# Journal

All times are Japan time on 31 December 2026.

* **00:45** Plan written and hashed. "Reliable" was defined before any forecast existed.
* **00:51** Seven tests pass. One rebuilds rows from a catalog cut at the issue time, for all four
  Tohoku issues and others spread through early 2011, and finds the same inputs.
* **00:52** Penalties chosen on 1998–2013: ridge 300, folds and splits 3,000. Both are the strongest on the grid,
  so the corrections would accept even less freedom. The grid was not extended.
* **00:53** Development, 7,139 forecasts: 94.9% of statements right. CART led Makoto by 0.001.
* **00:54** Locked, then every later block forecast once. The lock is `results/choice.json`.
* **00:55** Scored. *Reliable* and *useful* passed. *Makoto needed* was not shown.
* **00:56** Looked at groups and misses. Count ranges are too narrow at three days, and the forecast
  hardly speaks an hour after a shallow shock.
* **01:00** Checked what the plan had not asked. The size law does not know depth, and deep shocks rarely
  have aftershocks. A law with depth and the count speaks almost as often as the full model, so the
  "2.36 times" mostly measures those two. Places dealt at random gain nothing. Four locked blocks refit byte for byte.
* **01:04** Drafted a 2027 test. It refuses to freeze as a draft and refuses to run without a lock.
* **01:09** The first rehearsal stopped on its own check: its forecasts differed from the locked ones by
  4e-16, because one sum runs over fewer rows. It now compares to 1e-12, like the leak test.
* **01:18** Tried the freeze into a scratch folder, with the draft marked final there only. Nothing is frozen.
* **01:30** The project owner approved the 2027 test. Before freezing, ran its 2027 path on invented data. The
  first try found no main shocks, because exact copies 365 days later break the "none in the year before"
  rule. That was a fault in the invented data. Moved by 366 days, all 106 main shocks went through.
* **01:31** Frozen, 29 files.

Nothing in the plan was changed. `look.py`, `checks.py`, `figure.py` and `prospective.py` came after the
scores and are not part of the lock.
