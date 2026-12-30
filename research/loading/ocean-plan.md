# Ocean timing comparison

Design recorded before calculating ocean scores outside 2000–2013.
Retrospective and exploratory. This is a follow-up to one of many
[diagnostics](../../docs/coupled.md), separate from all registered tests.

## One replication question

Is the signed **ocean-only Coulomb stress** higher at the recorded
earthquake times than at matched times? Use all other complete years of
standard Global CMT available from 1977 through 2025. Pool 1977–1999 and
2014–2025 with equal event weights. Show both eras and each year separately.
Use 1976 for history. Report 2000–2013 separately as a reproduction check.
The two comparison periods are new to this particular timing test. Other
studies have used historical earthquakes.

Keep Mw ≥ 5.5, centroid depth (0, 40] km and the previous exclusion of
a preceding Mw ≥ 5.5 within seven days and 200 km, at any depth. Preserve
the four GOT5.5 components, 500 km radius, 32 × 64 integration, both
planes, μ = 0.6 and B = 0.5. Use the same 127 steps within each UTC year,
the same 9,999 two-sided year shifts and 9,999 whole-year bootstrap
draws. Report the contrast against the average of all steps, including
the actual time. Count a replication if the pooled shift p is below
0.05, the pooled 95% year interval is above zero and both eras have
positive differences. Do not reselect parameters or the test period.

## Which earthquakes?

For the pooled comparison years, report the count, matched RMS, mean
excess and year interval in each band. Repeat the means by era.

- Centroid depth in km, (0, 15], (15, 25], (25, 40]. Repeat using
  FREE depths only. Show (40, 70] and (70, 150] separately as checks
  outside the shallow model. Keep them out of all other summaries.
- Signed distance in km to the nearest mapped ocean coastline, measured
  at the centroid, positive offshore. Split at −50, 0, 50 and 200 with
  a boundary assigned to the band on its right. Include zero-load sites.
- Mechanism by principal-axis plunge. Use T > 50° for reverse, P > 60°
  for normal, B > 60° for strike-slip and the rest mixed.

Compare every pair within each factor, 3 + 10 + 6 = 19 differences in
Pa. Also estimate the same 19 differences jointly by ordinary least
squares, with all three categorical factors, an earlier/later indicator
and the site's matched RMS stress in Pa. Use main effects only. These
adjustments are descriptive. Compare the raw and adjusted differences
using the same resampled years, 99,999 draws, refitting on every draw.
Show pointwise 95% ranges and Bonferroni percentile ranges for the family
of 38 comparisons. Interpret a group difference only if the adjusted
family interval excludes zero. The individual group intervals are descriptive.

## Checks

Show the effect of omitting each year in turn, relaxing the nearby-event
exclusion, keeping only FREE depths, omitting exact 10 km, either nodal
plane alone and B = 0 or 1. Check matching the same UTC time on all
calendar days of the year, to control for within-day catalog biases.
Report the fraction of alternative times with lower stress (ties half)
as a check on the influence of high-amplitude sites. Compare the primary
means in each era with the discovery mean. Do not treat any of these
diagnostics as independent confirmations. No forecasts, other catalogs,
regional search or data after 2025.
