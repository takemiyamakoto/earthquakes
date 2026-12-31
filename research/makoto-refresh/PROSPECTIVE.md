# Proposed future test

A draft for the project owner. Nothing is registered or reserved. The frozen
2027 tests come first, so this could start in 2028 at the earliest and may not
read any 2027 earthquake.

**Question.** Does a forecast updated every hour beat the same forecast issued at
midnight, on reports as they really arrived?

1. **Take arrivals from USGS after the year ends.** Its event service returns the
   earlier versions of each report with the time they were indexed, so no recorder
   has to run during the year. The [ninth study](../makoto-arrivals/README.md) does
   this for 2026. It gives no history for reports that were deleted.
2. **Freeze** the midnight forecast, the hourly physics and the Makoto, ridge and
   CART corrections, with digests, before the first hour.
3. **Score one full year** of M5+ events, 180 days after it ends, on every
   cell and hour.
4. **Updating passes** with a gain of at least 0.05 nats per event and a 95%
   region-quarter range above zero. All 12 years of 2014–25 gained more than that here.
5. **Makoto passes** with at least 0.005 over hourly physics, ridge and CART, and
   ranges above zero. On the scores here it would be expected to fail against
   ridge and CART with late reports.
