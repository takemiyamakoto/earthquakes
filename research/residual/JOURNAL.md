# Residual study journal · 29 December 2026 UTC

- 13:03. Opened a separate workspace, leaving the completed showcase intact.
  This study tests M5+ counts and occurrence. The older project page called
  Residual 3D addresses a different question about conditional locations.
- 13:05. Verified the showcase seal and its entire release and the clean
  isolated Makoto checkout at 34c6addbe54fd512d2ae5daaf1976ceb3d33be471ddd9072ca2253d37d636da5.
  The earlier model discarded the full affine skip, and its balanced class
  draws were noisy. A separate audit started on the existing fits.
- 13:07. Hashed [the new plan](PLAN.md) before running new comparisons.
  SHA-256 7ae545fa1fee4132f5314a062c7e2ac1178fd6bbdc07b4b774a889cbc1b90320.
  Decided to train on rates in groups of similar exposure and distinguish
  persistent spatial calibration from the redistribution of active rates.
- 13:08. The earlier daily audit split 14.28 nats between worldwide
  count (1.35), the share assigned to recent activity (3.36) and
  allocation inside the recent area (9.57). An independent control
  retained the original hinge directions and restored the linear slopes.
- 13:11. Verified 648 archived inputs and references. The
  [control](diagnosis/CONTROL.md) matched the earlier development slopes
  and gave a small and uncertain daily increment from the old bends.
- 13:14. Independent evaluation of the first monthly development CART fit
  found a difference of 0.677 nats. One rounding step in a deserialized
  scale moved tied rows across a split. Stopped that development run
  and retained its incomplete files in an ignored directory. Enabled
  exact binary64 JSON round trips and required gaps above 10⁻¹² for
  conventional tree cuts. Parallelized the exposure census by two-year
  block. The later comparison had not begun.
- 13:18. The rebuilt code passed 21 Rust tests. A synthetic response
  planted at |x₀ − x₆| > 0.6 was detectable in 6,000 later rows. The
  small ridge gain and the much larger oblique and deep gains check that
  the search can work when a strong signal exists. No such pattern
  is assumed in the catalog.
- 13:20. Sorted out how to report the 2026 extension. It includes a
  single partial year, so whole-year ranges are unavailable. Kept the
  paired space–time resampling. The constrained model preserves the active
  total after all model caps. Normalization can take the final log
  multiplier beyond the raw correction cap.
- 13:22–13:23. The independent check agreed with the corrected gain,
  active subset gain and background gain of all 18 designs on all 15
  development blocks to within 1.67 × 10⁻¹² total nats. Verified the
  original 921-file release and all 648 input and reference digests.
- 13:23:51. Sealed [the unrestricted Deep model](results/choice.json)
  for all horizons. SHA-256
  16e382f7151052b66295e15777ee01377e5913c9247fa6e37df9be432d3e2890.
  In development its daily gain of +0.002417 over Soon exceeded the
  oblique model's +0.002329, both above the matched ridge at +0.002059.
  Weekly Deep lost 0.002569. The selection rule remains daily only.
- 13:24:01. Began the 2014–25 replay after lock. For interpretation
  trace the largest change in expected count from ridge among 2024–25
  daily recent-activity cells. For the static background use the largest
  change in log multiplier. Neither rule uses the realized outcome. These
  are illustrations of the transformation, with no role in inference.
- 13:26. The [old-bends control](diagnosis/CONTROL.md) lost 0.000516
  nats per event against the original daily ridge, preserving all twelve
  slopes. This explains why simply restoring the linear basis was
  insufficient. The attribution changes when the order of removal changes.
- 13:27–13:28. Completed all 2014–25 horizons. The [independent replay](results/independent-replay.json)
  agreed with all 324 contrasts and both parts of each within 2.92 × 10⁻¹²
  total nats. The daily gain was +0.007231 over Soon, +0.000712 over
  ridge and +0.000698 over CART. Weekly gained +0.000951, with the
  sign reversing when the busiest ten geographic quarters were removed.
  The 30-day gain was −0.001246.
- 13:29–13:30. The [extension](results/independent-extension.json)
  agreed within 8.35 × 10⁻¹³ total nats across 54 contrasts. Deep beat
  Soon by +0.013395 on the partial 2026 daily replay but trailed CART.
  [Removing later reports](results/prefix.json) left 14,082,336 test
  forecasts unchanged, conditional on the baseline and fits. The main
  decision passed all ten gates plus the two incremental comparisons.
  A second run of all 36 component fits in 2014–25 produced the same
  model and gain files byte for byte.
- 13:31–13:33. Reconstructed global daily expected counts and split
  150.55 total nats into 146.12 for within-day placement and 4.43 for
  daily counts. Added this post hoc identity and separate whole-year
  sensitivity to [the record](results/allocation.json). Fixed a viewer
  error caused by changing the period while an old year retained focus.
- 13:34–13:36. Added the post hoc [matched delayed inputs](DELAYS.md).
  Deep kept a lead over ridge and CART under the perturbation. The
  full two-year resampling of ordinary reports widened the paired
  interval over ridge enough to include zero. This limits confidence
  in the incremental claim. The audit confirmed the primary scoring
  and the exclusion of later labels from fitting.
- 13:35–13:38. Exported each year's highest, middle and lowest daily
  score changes plus the earlier outcome-free example. The first
  display decoder failed the stored-rate check on a single strided
  column. Decoding along the full block's time axis as in the original
  census reconciled all 37 days. Added synchronized local grids,
  underlying counts and a calibration comparison. Reverified all
  648 historical inputs and references and the prior 921-file release.
- 13:39–13:41. Reviewed the 2026 daily refit time and peak resident
  memory, verified the local windows on a second export, and passed
  all 21 Rust and 19 Python tests, lint and formatting checks. Ran
  keyboard, touch, mobile and desktop checks at a non-root prefix
  and from a network-disabled local file. Prepared the [future test](PROSPECTIVE.md)
  as a draft only. No operational or frozen experiments changed.
