# Research journal

30 December 2026. Times are UTC. The program was taken over from another
assistant after study seven, with nothing left running.

**09:31** Verified the seven studies' packages and the five frozen tests. All
passed, and none of the 2027 tests has retrieved data. The working tree had 583
changed or new entries, all kept as found.

**09:35** Every earlier study corrected one forecast a day, for about 0.01 nats
per event. `docs/soon.md` had reported that reports under a day old carry
half of the gain from small earthquakes, and nobody had tested updates within
the day. Wrote and hashed [the plan](PLAN.md) before any score.

**09:36–09:46, development on 2000–13**

* Hourly physics gained +0.467 nats per event with late reports. A gain that large
  called for doubt, so leak tests came next. They passed.
* A brute-force test found a real bug. The exposure sum used the wrong report's
  width, a 2% error. After the fix the gain was +0.4673.
* The first training run was too slow on millions of rows. It was stopped and
  replaced with a systematic sample of the exposure. Scores use every row.
* Ridge, CART and Makoto added +0.037, +0.039 and +0.040 with late reports. All did
  better at full strength. Nothing else was tuned.

**09:46** Locked the plan, code, inputs and choices
(`3f92d71df24fe9d818c999e10ae1a4920cec9bf27af01957c58981843074325a`).

**09:47–09:52** Scored 2014–25 once, then partial 2026 once. Updating passed all
eight checks. Makoto missed three: the 0.005 margin over ridge and over CART with
late reports, and CART's small lead in 2026 with all reports.

**After the scores**

* [cadence.py](cadence.py) gives each slower interval its own fit. The locked scorer
  had reused hourly parameters, which was unfair to them. It moved their gains by at
  most 0.011, and the order did not change.
* [reissue.py](reissue.py) runs Soon itself four times a day in 2026. It gained
  +0.289 over midnight, and the simple updates +0.256 at the same interval. Soon's
  lead of +0.033 has a range of [0.012, 0.052]. The last of the four runs was cut
  off when the session ended and was run again from its start.
* Found that USGS does keep the time each version of a report was indexed. The plan
  says the opposite. Real 2026 arrivals are tested in the
  [ninth study](../makoto-arrivals/README.md).
* Fixed the [rule for example days](DISPLAY.md) before looking at any day.
* No model, input or threshold changed after the lock.

The study stops here, as planned. The live forecast, the frozen tests and the
earlier studies are unchanged.
