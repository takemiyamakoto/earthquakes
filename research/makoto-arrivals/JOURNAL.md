# Research journal

Times are JST, 30 and 31 December 2026.

**30 December, 22:37** Wrote and hashed [the plan](PLAN.md). The eighth study had said that
real arrival times were unavailable. USGS in fact returns every superseded version of
a report, with the time it was indexed.

**22:46–22:47** Collection began with four requests at a time. After 758 requests USGS
answered HTTP 429, too many requests. Stopped, waited, and went on at one a second. The
[amendment](AMENDMENT.md) cut the number of M4.5–4.7 histories to a random 600.

**23:45** A [second amendment](AMENDMENT-2.md) planned a comparison with Soon. It assumed
that small reports arrive within hours.

**31 December, 00:04** All 4,767 histories were in. Before scoring, the new code
returned the locked 2026 scores of the eighth study from simulated arrivals, and
deleting later versions changed no earlier rate.

**00:05** Scored recorded reports. Updating passed. Makoto failed against ridge and CART.

**00:06** The delays showed that the second amendment was wrong. About two thirds of
M4.0–4.4 reports came more than a day late, often weeks. Stopped that run before it gave a
forecast. The [third amendment](AMENDMENT-3.md) replaced it with Soon as really known, and the
[fourth](AMENDMENT-4.md) added the earlier design as a reference.

**01:02** The computer had restarted and ended the runs. Started them again, side by side.

**02:05** The first run of Soon as known was complete, with its scores. Its check against
exact rebuilds was poor after large earthquakes: 6–7% too few expected on two of five
days. Traced it to three shortcuts in the patch. The [fifth amendment](AMENDMENT-5.md)
says what changed and set a pass mark before any repaired forecast was checked. It was
written at about 02:11, not at 02:15 as it says.

**02:12** Reports soon after a large earthquake were listed later than others, as the third
amendment had asked to know ([numbers](results/pace.json)).

**02:20** The repaired patch passed on all five days: totals within 0.4%, rates typically within 0.5%.
With no delays January came back bit for bit, and the exact rebuilds did not move. A new unit test that
hides late reports missed its 1% limit by a hair. Two causes: settings that are zero in the frozen design, and Soon's
own cutoff for faint parents. With the design's settings and no cutoff, the largest difference was 4 in 10 million.

**03:27** Scored the repaired runs. Soon as known leads the earlier design by +0.009 [−0.041, 0.058],
where the first version gave −0.005. The lead on complete records was +0.051. Hourly updates from M5+
reports gain +0.389 over Soon as known at midnight.

**03:40** Rebuilt the program from the published patch. Before the level correction it gives the scored
forecasts to 1 part in 10 million. That check showed that the level still counted M5+ earthquakes not listed
yet. Without them the lead of +0.0091 becomes +0.0088, so nothing was run again. All tests, the
eighth study's seal and the five frozen checks passed. No 2027 earthquake was requested.
