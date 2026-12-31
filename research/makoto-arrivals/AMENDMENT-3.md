# Third amendment to the plan

31 December 2026, 00:06 JST. The main scores had been computed a few minutes
earlier but not opened. No score of any part of this study had been read. The delays
had been summarized, and they are the reason for this change.

**What was found.** About two thirds of sampled M4.0-4.4 reports and almost half of
M4.5-4.7 were first indexed more than a day after the earthquake, often weeks after.
Larger ones came within half an hour. The project's own snapshot of 24 December
agrees: its weekly number of M4.0-4.4 falls by more than half in its last two weeks.

**What was wrong.** The second amendment assumed delays of hours. Its rule would
have left out half of all reports, and it compared Soon with an archived midnight
forecast that had read every one of them. That run was stopped before it gave a
forecast. This replaces it.

* **Soon as really known.** A scratch copy of Soon reads each report only from its
  index time, with its true origin time and revised place and size. The change to
  the code is kept in [as-known.patch](as-known.patch). Nothing is refitted. It is
  issued at 00, 06, 12 and 18 UTC for 2026.
* **Checks.** With no delays it must return the eighth study's counts. For some days
  it must also agree with the unchanged program given only the reports indexed by
  that day's issue.
* **Reported, with paired ranges and no pass rule.**
  1. Midnight Soon as known, against the archived midnight Soon. This is what late
     reports cost the published 24-hour forecast.
  2. Soon as known every six hours, against Soon as known at midnight.
  3. The simple updates every six hours and every hour on M5+ reports as recorded, now
     starting from midnight Soon as known, and Soon against them at six hours.
* Reports without a history get delays by the rule already set. If reports near a
  recent M6.5+ were indexed at a different pace from the rest, that is reported.
