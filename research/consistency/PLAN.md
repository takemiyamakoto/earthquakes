# Does fine depth geometry win year after year?

31 December 2026 JST. Written before any score below was computed. It follows
[Replication](../../docs/replication.md), whose models, code and results stay untouched.

## Why

That study asked whether real depths beat 999 shuffled assignments in 2024, in 2025 and
pooled. Direction alone beat all 999 in 2024 and none in 2025. The shuffled models had
learned almost no direction (mean gain 0.0000001 per follow-up), so all 999 comparisons
turn on the sign of one number: +0.000071 in 2024 and -0.000041 in 2025. Two years cannot
show whether that number is reliably positive. The same trainer already issues a forecast
for each earlier year before learning from it, but real and shuffled depths were never
compared on those years.

## Forecasts

The frozen modules in `research/replication/src` are read by path. Each year from 2004 is
forecast, scored, and only then used in the fit, in the order that study used. Arms: real
depths, the first 199 original and first 199 tight shuffles, and the quadrant-only fit.

* **Direction.** The bearing correction alone, over the shared summary. Follow-ups.
* **Distance.** The geometric distance correction over the common one. Follow-ups.
* **Map.** The full static correction over the shared summary. All M4.8+ epicenters.

All three are at full strength, as in that study's diagnostics. **Primary years are 2014 to
2023.** The model needs two reliability years (2010 and 2013) before it trusts a direction
or a regional map. 2005 to 2013 and the 2024-25 replay are shown separately.

## Before reading a score

Every shared forecast must match the digests in the frozen `model.json`, every arm's final
coefficients must equal the frozen ones, and the 2024-25 scores must equal `score.json`.

## Questions and rules

The score is the mean gain in natural log probability per case, real minus the mean of
the tight shuffles. Ranges come from 4,000 resamples of 10-degree squares by year.

1. **Is the gain real?** For each part: the 95% range over 2014-23 is above zero, and the
   gain is positive in at least 8 of 10 years. Three parts are tested, so 98.3% ranges are
   shown as well.
2. **Is it worth having?** At least 0.001 nats per case.
3. **Does "shuffles beaten" measure reliability?** Compare the sampling error of the annual
   gap with the spread among shuffles. Count the years in which real depths beat at least
   95% or at most 5% of them, and how often the verdict flips from one year to the next.
4. **How much data would settle it?** Cases and years needed for 80% power at the gain seen.

Descriptive only: hits in the top 5%, original shuffles, and outcomes at exactly 10 km apart
from the rest. The depth of an outcome is unknown when a forecast is issued.

Every year here has been used in earlier studies, and the design was chosen after seeing
2024-25. The results are exploratory. No 2026 or 2027 earthquake is read. If no part passes
question 1, this line of work should stop, and more variants should not be tried on 2024-25.
