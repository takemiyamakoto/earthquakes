# Does hourly updating hold up on reports as they really arrived?

30 December 2026 JST. Ninth study, written before any report history was
collected and before any score. It follows the [eighth](../makoto-refresh/README.md),
whose plan said that real arrival times were unavailable. That was wrong. The
USGS event service returns every superseded version of a report with the time
it was indexed. Two 2026 earthquakes were looked at to learn the format.

2026 has been examined before, so the result is exploratory. It is still a
harder test than the last one, because nothing is fitted here. No 2027
earthquake is requested or read. Frozen forecasts, protocols and earlier
studies stay untouched.

## Data

* Histories of every M4.5+ earthquake of 1 January to 21 December 2026 in the
  project's tables, one request each, and of a random 800 of the M4.0-4.4 (seed 9).
* M5+ reports of that period that USGS later deleted as false.
* A report exists from the index time of its first origin with a magnitude. At any
  moment its values are those of the origin that USGS then preferred: the largest
  preferred weight, then the latest index time. Withdrawn origins stop counting.
* The origin time is the revised one. The size of that shortcut is reported.

## Scenarios

* **Recorded M5+**, primary. An hour may read a report if some version of M5.0 or
  more was preferred when that hour began. It uses the locked `prompt` physics and
  corrections of the eighth study for 2026, which were fitted to 2000-2025 with a
  simulated delay of one hour.
* **Recorded M4+**, secondary. All reports of M4.0 or more, with the locked `ideal`
  fits. M4.0-4.4 reports without a history get the delay of a random sampled one from
  the same region, or from anywhere if the region has fewer than ten (seed 9), and
  revised values. Those fits assume instant reports, so they are not suited
  to this and the gain may be understated.

Cells, hours, target events, midnight forecast, score and resampling are those of
the eighth study. The midnight forecast still reads revised reports up to
midnight, which favors it slightly over the updates.

## Checks before scoring

The new code must return the locked `prompt` and `ideal` 2026 scores when it is given
the simulated arrivals. Deleting every version indexed after a moment must change no
earlier rate.

## Decision

* **Updating holds up** if hourly physics gains at least 0.05 nats per event over
  midnight on recorded M5+ reports, with a lower 95% region-quarter bound above zero.
* **Makoto holds up** if it gains at least 0.005 over hourly physics, ridge and CART
  on the same reports, each with a lower bound above zero.

Report either way: the delay by magnitude, revisions within the day, the simulated
scores beside the recorded ones, and results without the busiest region-quarter.
Nothing is refitted or tuned after the scores.
