# Fifth amendment to the plan

31 December 2026, 02:15 JST. This one was written **after** seeing scores of Soon as
known, from a first version of the patch. No forecast from the repaired version had
been checked or scored.

**What was found.** The third amendment asked for agreement with the unchanged program
given only the listed reports. The first version did not agree well enough. On two of
five days, both after large earthquakes, it expected 6-7% too few earthquakes, and a
rate typically differed by 7-8%. It was also 1-9% low where M5+ earthquakes then struck,
so its scores were too harsh on Soon.

**Why.** The first version hid late reports but took three shortcuts. Offspring stayed
shared with parents that were not listed yet. The local number of small reports per large one was
read as of each earthquake, not as of the issue. Late M6+ reports still counted as
hiding smaller ones.

**What changes.** [as-known.patch](as-known.patch) now does all three as of the issue.
Nothing else changes: not the listing times, the comparisons, the ranges or the scores.

* **Pass mark, set now.** On each of the five days the total must be within 1% of the
  exact rebuild, and the typical change in rate below 1%. With no delays, January must
  still come back bit for bit, and the exact rebuilds must not move. If any of these
  fails, the scores are given only with that failure beside them.
* **Both sets of scores are published.** The first are in
  [results/soon-first-patch.json](results/soon-first-patch.json).
