# Does hourly updating hold up on reports as they really arrived?

**Yes. On the reports that USGS had really listed by each hour of 2026, hourly updates gained
+0.365 nats per M5+ event over a midnight forecast.** Most M5+ earthquakes are listed within about
20 minutes. Small ones are not: two thirds of M4.0–4.4 reports came more than a day late, often
weeks. With them as late as they were, the lead that they give Soon at 24 hours is no
longer shown.

[Plan](PLAN.md) · [Journal](JOURNAL.md) · [Run it](RUN.md) · [Report times](results/arrivals.csv) ·
[Scores](results/recorded.json) · [Soon as known](results/soon.json)

> **These are odds, not warnings.** 2026 has been examined many times, so the results are
> exploratory. Nothing was fitted here. No frozen forecast, protocol or website forecast has changed.

## 1. Updating holds up. Makoto's lead does not

Scores are nats per event over 1,971 M5+ earthquakes, every cell and every hour from 1 January to
21 December 2026. Brackets hold 95% of resamples over regions and quarters.

| M5+ reports | Simulated, an hour late | As recorded |
| --- | ---: | ---: |
| **Hourly physics over midnight** | +0.260 | **+0.365** [0.233, 0.505] |
| Makoto over midnight | +0.296 | +0.394 [0.256, 0.540] |
| Makoto over hourly physics | +0.036 | +0.029 [0.015, 0.047] |
| Makoto over ridge | +0.004 | +0.001 [−0.006, 0.008] |
| Makoto over CART | +0.001 | −0.003 [−0.009, 0.004] |

* **Updating passes** its rule, a gain of at least 0.05 with a range above zero. It did better than
  the [eighth study](../makoto-refresh/README.md) simulated, because an hour was too long a delay.
* **Makoto fails** its rule, a lead of at least 0.005 over hourly physics, ridge and CART. Any
  of the three learners adds about 0.03.
* **Most events gain nothing.** 229 had a report nearby since midnight that supplied at least a fifth
  of the rate. Those gained 3.9 in log rate. The 1,653 with none nearby lost 0.09.
* It does not rest on one sequence. Without the busiest region and quarter the gain is +0.377.
  With four reports that USGS later deleted as false, it is +0.363.
* Adding M4.0–4.9 reports as they came gives +0.389 [0.256, 0.529], against +0.615 if all came at once.

## 2. Small earthquakes are listed late

| Size | Reports read | Middle delay | Within an hour | Over a day |
| --- | ---: | ---: | ---: | ---: |
| M4.0–4.4 | 800, sampled | 13 days | 16% | 67% |
| M4.5–4.7 | 600, sampled | 3.9 hours | 34% | 45% |
| M4.8–4.9 | 1,396, all | 25 minutes | 73% | 14% |
| M5.0–5.9 | 1,834, all | 18 minutes | 92% | 5% |
| M6 and above | 137, all | 15 minutes | 99% | 1% |

* **Delays are longer where a forecast needs them most.** Within 300 km and 30 days after an M6.5+,
  13% of M5+ reports were over a day late, against 3% elsewhere ([numbers](results/pace.json)).
* **First values are close.** Magnitudes move by about 0.1 and not to one side, and epicenters by
  less than 10 km in the middle case. For M6+ the magnitude moves by 0.3.
* A snapshot of the catalog agrees. Taken on 24 December, it holds less than half the usual number
  of M4.0–4.4 for its last two weeks.

## 3. What this does to Soon

[Soon](../../docs/soon.md) is the project's strongest daily forecast. It leads the
[earlier design](../../docs/next.md) by reading M4.0–4.7 as well, and it was scored on complete
records. Here it was issued again for 2026 from only the reports listed by each issue.

| At 24 hours, 2026 | Gain |
| --- | ---: |
| Soon over the earlier design, complete records | +0.051 [0.014, 0.086] |
| **Soon as known over the earlier design** | **+0.009** [−0.041, 0.058] |
| Soon as known over Soon on complete records | −0.042 [−0.095, 0.011] |

* **The lead is not shown in real use.** The range includes a small loss and a gain as large as the one
  published. The earlier design had complete records in this table, which favors it.
* **It expects too few.** Soon as known expected 1,751 events and 1,971 struck. With complete records it
  expected 1,931. It was trained on complete records, so it takes missing reports for quiet.
* **Updating still pays, and more than anything above.** All of these start from Soon as known at
  midnight:

| Issued | Gain over midnight |
| --- | ---: |
| Soon every six hours | +0.174 [0.117, 0.225] |
| Simple updates every six hours, M5+ only | +0.124 [0.077, 0.170] |
| Simple updates every hour, M5+ only | **+0.389** [0.255, 0.530] |
| The same with Makoto | +0.422 [0.277, 0.571] |

At six hours Soon leads the simple updates by +0.050 [0.027, 0.074]. Every hour, the simple ones
beat it by far. Soon was not run every hour.

## What follows

* **The First Week option on the website** reads M4.0+ as USGS lists them, so its published
  24-hour scores are better than a reader should expect. The live forecast reads M4.8+ only and is touched far less.
* **The frozen 2027 test of Soon** will download its records after the year, when they are complete. Passing
  it would show skill on complete records, not in live use. It stays as it is.
* **A forecast in use needs to know what is missing.** Training on records as listed, or allowing for the
  share not listed yet, is the obvious next step. `research/late` has begun on it.
* **Speed beats detail.** Hourly updates from a few prompt M5+ reports are worth about seven times the
  lead that small earthquakes gave on complete records.

## Checks

* Given simulated arrivals, the code returns the eighth study's locked scores. Deleting every version
  listed after a moment changes no earlier rate.
* **Soon as known was wrong at first.** The first version expected 6–7% too few after large
  earthquakes, against exact rebuilds from only the listed reports. The [repair](AMENDMENT-5.md) came
  after its scores were seen, with a pass mark set before the check was repeated. Totals now agree within 0.4%
  on all five days. The [first scores](results/soon-first-patch.json) gave −0.005 [−0.060, 0.051] in the
  bold row above, so the conclusion did not turn on it.
* With no delays, the patched program returns January bit for bit. A unit test with 70% of small reports
  listed late agrees with deleting them to 4 parts in 10 million, once Soon's own cutoff for faint parents is lowered.
* The daily scores were computed again from the catalog with separate code, with the same result.

## Limits

* **An index time is taken as the moment of publication.** Readers could have seen a report a little later.
* **Delays of 11,058 small reports are drawn** at random from the sampled ones of the same region and
  size class. M4.0–4.4 near a recent M6.5+ were later than others (76% over a day, against 66%), and
  the drawn delays leave that out. For September to December 2025, delays of M4.0–4.7 are drawn too, and M4.8+
  count as listed at once.
* **Soon as known reads revised places and sizes**, only at the real times. The updates in section 1 read the values
  shown at each hour.
* **The archived midnight forecast in section 1 read complete records.** Section 3 starts from what was known.
* **Soon's running level still counted M5+ earthquakes that were not listed yet**, about five at a time out
  of a year's worth. Leaving them out changes +0.0091 to +0.0088.
* **Gaps after a late M6+ stay approximate** in the patch for earthquakes that struck between it and its
  listing. Only 2 of 137 came more than a day late.
* **Histories are not kept for deleted reports.** Their first known values stand in for them.
* **One year.** Delays in other years were not measured.
* The [amendments](AMENDMENT.md) say what changed after the plan, and which scores had been seen:
  [2](AMENDMENT-2.md), [3](AMENDMENT-3.md), [4](AMENDMENT-4.md), [5](AMENDMENT-5.md).
