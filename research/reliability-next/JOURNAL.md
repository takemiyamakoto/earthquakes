# Study journal · 29 December 2026 UTC

- 13:58. Set the comparison goal. The second release verified all 195 files.
  Its decision and all 648 archived inputs matched. The original 921-file
  showcase also passed. No release is being reopened for changes.
- 13:59–14:01. Started separate archival and calibration audits. The initial
  directory name overlapped an existing conditional epicenter experiment.
  Moved only our newly created folders under reliability-next. The existing
  workspace was left intact. Both audits have their own hashed plans.
- 14:02:49. Hashed [the new comparison](PLAN.md) before generating new
  forecasts. SHA-256
  762f1355212cfa170c07f337bd4a71030546bde78e8c4a7633daa3c5a4d2377e.
  The two reporting conditions count equally in training. Choose the
  model by its worse scenario on the early daily development replay.
- 14:03–14:05. The earlier 2026 comparison traced most of its CART
  difference to one [cell with ten events](diagnosis/README.md).
  The new pair list was motivated by rate, sequence, concentration,
  persistence, forecast disagreement and activity changes. No feature
  selects a named place, time or sequence. Completed the development
  census with legacy exposure and label checks. No later forecasts yet.
- 14:06. Started full development fitting. The separate Rust program
  calls the pinned Makoto crate for three representations on each pair.
  The largest available ReLU width below the common cap is two.
- 14:07. The earlier-model [calibration study](calibration/PLAN.md)
  reports a better point estimate on all three metrics in the main
  replay. Its paired log-gain interval just includes zero. The new
  experiment uses a different, negative binomial conversion.
- 14:08. Early choice by worse reporting condition was the mixed
  response, +0.002262 revised and +0.001161 delayed on 20,119 events.
  The matched ridge scored higher on both. No adjustment of pair weights.
  The development forecast audit reproduced 180 gains independently.
- 14:10. Added a distinct [transfer hypothesis](transfer/PLAN.md) after
  the development weakness was visible. It learns from the earlier
  models' out-of-fold corrections. Its choice cannot replace the mix.
- 14:13:13. Sealed the [main choice](results/choice.json), recording
  the 149 input, method and early-result checksums. SHA-256
  2255bc429c73c73d5266004eff0cb7a3cd34274d47c7fa37604402cfe08a4a09.
  Selection used only the count gains. The full-grid development
  probability summaries finished later, around 14:16.
- 14:15. Main historical feature preparation finished. Locked the
  [separate transfer](transfer/results/choice.json) before later main
  gains arrived. SHA-256
  c7bfb39994f56f74c42babfef5ba6acf828161b650266496dfa3aa286ba3f32b.
  The independent monotone calibration ran twice with identical outputs.
- 14:17–14:22. Later count fits completed, starting with shorter jobs.
  Scored independent horizons as their blocks became available in order.
  Used each completed block only to train subsequent ones. Recomputing
  early features after deleting current and later labels left all
  338,830 [sampled forecasts](probes/README.md) unchanged.
- 14:22–14:25. Earlier-block daily predictions now available. Launched
  the separate transfer replay and the 2026 extension. All 216 main
  gains reconciled independently. Refit the 2014 seven-day block from
  scratch. Both components and all gain records were byte-identical.
- 14:25. The mix beat Soon in both daily replays. It also led ridge and
  CART on average and in the extension, but failed the paired lower
  endpoints for both controls under both reporting assumptions. Delayed
  daily calibration improved all three point estimates. The 30-day
  calibration degraded all three in the main replay. Retained all
  parameters and the original decision. Transfer had the best aggregate
  main score of the two candidates and trailed both new controls in 2026.
- 14:26. Checked all 36 extension totals and all 432 across the study.
  A separate arithmetic audit of first issues agreed within 5 × 10⁻¹⁰
  across count and probability summaries. Confirmed the original July
  cell has identical inputs under both reporting assumptions.
- 14:26–14:29. Hashed descriptive supplements on pairs, fixed-area
  capture and the [case selection rule](SCENES.md) after aggregate scores.
  All use frozen fits. The most consistent dynamic pair relates the
  forecast rate to steady activity. The mix missed two more events than
  Soon in the highest 5% of cells in 2026. Displayed each extreme and the
  median daily comparison against matched CART with delayed inputs,
  plus the original July example. Browser checks covered all 18 main
  combinations, the 28 local frames, a non-root prefix and offline touch.
- 14:30. Daily total and placement decomposition shows the gain over
  Soon mostly comes from placement. Omitting any one global week leaves
  the mix ahead of both controls in both periods. Resampling many weeks
  gives ranges across zero against both controls in the main period.
- 14:31. Earlier releases, archived inputs and seals verified again.
  All 46 Python tests and five Rust tests passed, as did lint and
  formatting checks on the Rust workspace. Started the [isolated
  extension reconstruction](clean.py) using earlier input archives.
- 14:31–14:32. The first isolated attempt stopped while reading the
  training history. The installed zstd skipped symbolic links to the
  compressed historical feature files. Used hard links to these
  read-only inputs inside the same temporary filesystem. No historical
  file contents or locked methods changed.
- 14:32:14–14:35:49. The [clean extension](clean.py) reproduced all 30
  checked files byte for byte including the six refitted models, count
  and calibrated probability summaries and final decision. Runtime
  215.04 seconds elapsed. No prospective success claim or deployment.
  Finalized the [prospective draft](PROSPECTIVE.md) for unreserved data.
