# Can Makoto Learn tell when to trust 3D geometry?

**Stable 3D had higher mean log probability than all 49 earlier maps,
but Combined caught 13 more earthquakes.** Stable beat 30 of those
maps on both measures. Muting its new geometry terms kept the same
hit count and slightly improved log score. The replay gives no clear
evidence that the extra geometry helped.

The [daily learner](learning.md) builds on these frozen maps.
Open `#backtest` for the January 2024 forecast and the 2024–25
observations on a single globe. **Show only disagreements** isolates
all 27 events that changed hit status relative to Combined. **Which
events changed?** links to each one. Select an event to compare its
ranks and the changes attributable to geometry. Open
`#backtest?compare=stable&cut=tonga` to inspect the fitted volume.

![Stable 3D, Combined and the observed epicenters on one globe](stable.png)

## Why did Residual 3D lose three hits?

[Residual 3D](residual.md) changed 14 of Combined's 3,667 selected cells.
Four departing cells cost five hits. Basotu in Tanzania had two events,
and Novaya Chara, Sangay and Pauanui had one each. Two incoming cells
added two hits in western China and near the Balleny Islands. Changing
the individual scores at the old cutoff would have lost 11 hits. The
cutoff then fell 1.07% to maintain equal area, restoring eight hits.

The [direction check](direction-diagnosis.md) kept the other coefficients
fixed. Four of the five losses against Combined remained with both new
geometry blocks disabled. Direction alone cost one **different** event
near Macquarie Island, which Combined had also missed. Its cell had no
eligible earlier depths and finished at raw rank 3,668. Final probability
ranks on the globe include the subsequent adjustment at the cutoff.

Two patterns make directional features a weak guide in this experiment.

- **The weights varied over time.** Only eight of 16 direction weights for
  ranking kept their sign between 2004–15 and 2016–23. Fourteen of 16
  Direct weights did. Across all 45 pairs of earlier fits, mean cosine
  similarity of direction weights was −0.010. Correlated features can
  exchange weights, so this is evidence of instability with this fit.
- **Repeats amplified small changes.** Enabling direction cost 2.598
  total nats, including 1.913 from repeats within a cell and UTC month.
  In one Kamchatka cell alone, 1.34% less probability across 134 events
  cost 1.809 nats. The cell had 134 eligible earlier depths. Sparse
  coverage alone cannot explain that loss. Both paired 95% intervals
  for direction include zero.

Open `#backtest/us7000py39?compare=transport` and
`#backtest/us6000m579?compare=transport` for these examples. We chose
the examples after scoring. All locations remain in the main results.

## Training on earlier forecast errors

The [historical archive](../data/footprint-history.meta.json) covers
505,197 USGS M4+ epicenters in 1900–2023. The starting maps also inherit
2,546 earlier NOAA reports. Early coverage is uneven. The final [Direct
3D](direct.md) fit used 269,389 eligible depths since 1973, excluding
catalog defaults. It fitted 4,048 curved components. The earlier Direct
model learned to reshape that volume from forecast errors. Stable learns
how to use the initial and reshaped fits. It leaves their shapes fixed.
No geological reference model enters training.

At each January issue, rebuild both starting maps and all features using
only records through the preceding December. Each forecast covers two
complete years and includes empty cells. Combined takes the top 5% of
Earth from Incremental depth and its probability estimates from Depth
stats. Stable learns separate log corrections for these two tasks.

1. **Describe each cell.** Four blocks of 16 features cover recent
   activity and depth statistics, magnitude and persistence, Direct's
   fitted volume, and the depth, spread and overlap of curved components.
   The last block compares conditional depth at 30 and 100 km horizontal
   smoothing using the analytic mean and covariance of each 3D patch.
   This replaces the sampled comparison of activity along the sheets
   with radial spreading. The approximation loses some detail about
   individual bends. See [inputs and equations](stable-inputs.md).
2. **Fit the errors.** For each completed two-year period, [Makoto
   Learn](../research/footprint/src/bin/stable/fit.rs) fits two sets of
   affine corrections to observed minus expected counts. The probability
   model uses every event. Ranking uses active cell-months plus a quarter
   of repeats. Weight each cell for ranking by
   `exp(−0.5 × (log(p / cutoff) / 0.72)²)` using the starting rank score
   `p`. Match expected and observed totals in that neighborhood. For
   both tasks divide the error by the midpoint of expected and observed
   counts and weight the fit by the same midpoint times the focus weight.
   Make two passes through the blocks with 4,000 weighted draws per fit
   and a 0.45 update fraction.
3. **Reduce unstable adjustments.** For a coefficient with mean `m`
   and squared standard error `v` across earlier periods, multiply it
   by `max(0, m² − v) / (m² + v + 10⁻¹⁶)`. In each cell shrink the
   resulting correction toward zero by 0.8 standard errors for rank
   and 0.35 for probability. Clip each to ±0.6.
4. **Calibrate on later errors within the training history.** From
   2010 onward, apply only completed earlier fits at each issue. Record
   the gradient and covariance of the normalized spatial log likelihood
   on that issue's outcomes. At the next issue use only completed
   records for a [regularized update](../research/footprint/src/bin/stable/calibration.rs).
   The final weights were 1.2254 for the activity and depth correction,
   0.2847 for adding Direct, 0.0657 for adding the new projection, and
   0.0195 for the geometry contribution to the rank correction. These
   multipliers apply to inputs with different scales.
   Clip the resulting log intensity correction to ±0.55.
5. **Issue one map.** Average rank corrections with Direct alone and
   with both geometry blocks, each including the activity terms. A
   negative change can lower a cell's score only as far as the corrected
   intensity supports. Keep the highest 3,667 of 73,336 cells. Use
   [the same reconciliation as Combined](../research/footprint/src/bin/frontier/learn.rs)
   to move probability at the cutoff until that selection holds. Both
   scores use this one normalized distribution. Test event depth has
   no role in locating an event or assigning a hit.

## What the earlier years suggested

The first six training periods contained 40,586 targets in 2004–15.
Each later development forecast added all periods completed by that
January. We used 2016–23 to compare ways to weight and limit corrections.
These are development results. Each row shows Stable minus Combined.

| Period | Events | Hits gained | First per cell-month | Mean log gain |
|---|---:|---:|---:|---:|
| 2016–17 | 5,726 | +62 | +8 | +0.004873 |
| 2018–19 | 6,162 | −5 | −4 | +0.004593 |
| 2020–21 | 6,532 | +7 | +5 | +0.001566 |
| 2022–23 | 6,245 | +4 | +7 | +0.003551 |
| 2016–23 | 24,665 | +68 | +16 | +0.003593 |

Stable caught 21,978 versus 21,910 for Combined. One cell in the
South Atlantic (6,560, center 55.13° S, 30.88° W) accounted for **55
of the 68 additional hits**. Those 55 occurred in five active months
in 2016–17. Both controls that omitted the new geometry also caught
all 55. Across 2016–23, muting the new terms gained 55 hits and
0.003592 nats/event over Combined. Retraining without them gained 64
and 0.002763. Counting each active cell-month once greatly reduces
the apparent improvement of all three models.

## Fixed 2024–25 replay

We used all 65,251 earlier targets through 2023 for the final fit.
The January 2024 input packet contained zero target events. The model,
maps, controls and scorer were [locked](../public/data/stable-lock.json)
before scoring. The model stayed fixed through December 2025. Earlier
experiments had already examined these years, so this is an exploratory
replay. There was no further selection on this replay.

A hit is an M4.8+ epicenter inside the same fixed top 5% of Earth.
Every event counts, including repeats. Mean log is the average natural
log of the probability of the observed cell. Higher is better. Both
columns use all 6,382 events. Differences are Stable minus each map.

| Map | Hits | Mean log | Δ hits | Δ nats/event |
|---|---:|---:|---:|---:|
| **Stable 3D** | **5,700** | **−8.194198** | 0 | 0 |
| Combined | 5,713 | −8.196494 | −13 | +0.002296 |
| Incremental depth | 5,713 | −8.208841 | −13 | +0.014644 |
| Frontier without new geometry | 5,713 | −8.198458 | −13 | +0.004260 |
| Frontier | 5,712 | −8.197332 | −12 | +0.003135 |
| Residual 3D | 5,710 | −8.196029 | −10 | +0.001832 |
| Depth stats | 5,653 | −8.198082 | +47 | +0.003885 |
| History | 5,585 | −8.299185 | +115 | +0.104988 |
| Stable refitted at 30 km | 5,704 | −8.208317 | −4 | +0.014119 |
| Stable refitted without new geometry | 5,705 | −8.194608 | −5 | +0.000411 |
| Stable with new geometry muted | 5,700 | −8.194034 | 0 | −0.000163 |

The last three are matched controls, separate from the 49 earlier
forecasts. The 30 km fit uses identical eligible historical locations
with constant depth. The last two keep the geometry in Combined.
Retraining omits the two added geometry blocks throughout learning.
Muting disables them after fitting while holding the remaining weights
fixed. Enabling those terms gained four hits and lost four. Against
retraining, the full model gained one and lost six.

The [full scoreboard](../public/data/stable-score.json) covers 162
paired comparisons. In addition to 49 earlier forecasts and the three
controls, it includes two retrospective checks of Residual and 108
shuffled-depth maps. Separately it checks six published variants and
1,998 more shuffles from their summary scores. Stable beat 1,339 of
2,106 shuffles on both scores. Some shuffles and the muted control
had higher log scores. The 49-map result applies to the named earlier
forecasts with archived maps, excluding these checks and controls.

### Why the metrics split

[Replaying the changes](../public/data/stable-diagnosis.json) one at a
time reproduces the probability maps at both endpoints. Averaging
both orders of replacement attributes **+0.002869 nats/event** to
the intensity correction and **−0.000572** to the changed selection.

- **Hits.** Stable exchanged 48 cells with Combined. Five incoming cells
  held seven events. Fifteen outgoing cells held 20. The largest loss
  was four events on the southern East Pacific Rise, where the final
  rank moved from 3,462 to 3,708. The muted model ranked it 3,709.
  See `#backtest/us6000qk7h?compare=stable`. The largest gain was three
  events southeast of Severo-Kurilsk at `#backtest/us6000qwqm?compare=stable`.
- **Log probability.** The 5,693 events both maps caught contributed
  +31.884 total nats. Their 662 shared misses cost 13.938 and the 27
  disagreements cost 3.290. The first events in each cell-month gained
  21.068 nats, while repeats lost 6.412. The net gain was 14.656.
- **Timing and clustering.** Stable lost eight hits in 2024 and five
  in 2025. Its log gains were +0.003075 and +0.001733 nats/event.
  Counting the first event per cell-month (4,175) gave −10 hits and
  +0.005046. Keeping only events without a nearby predecessor within
  100 km in 30 days (2,873) gave −12 and +0.004989. Omitting exact
  10 km reports (3,406) gave −9 and +0.011775. Both maps caught all
  27 events in the previously inspected Amorgós cell.

### How much confidence is warranted?

The scorer resamples 5° × 5° regions by calendar quarter 2,000 times,
keeping each pair of forecasts together. These are descriptive 95%
ranges with no adjustment for multiple comparisons or prior exploration.

| Stable minus | Hit rate, percentage points | Nats/event |
|---|---:|---:|
| Combined | −0.425 to 0.000 | −0.000991 to +0.005492 |
| Residual 3D | −0.370 to +0.044 | −0.001408 to +0.004984 |
| Stable refitted at 30 km | −0.233 to +0.121 | +0.000530 to +0.026446 |
| Stable refitted without new geometry | −0.184 to 0.000 | −0.000267 to +0.001038 |
| Stable with new geometry muted | −0.106 to +0.097 | −0.000526 to +0.000167 |

Only 16 of the 49 paired comparisons favored Stable on both intervals.
The data support higher probability at observed epicenters relative to
the fixed-depth control. They leave the contribution of the added 3D
geometry unresolved. A prospective test would need fresh, uninspected
data. These fitted shapes cannot identify physical causes, unique
faults, hazard or individual event times. The live forecast and
registered experiments are unchanged.

## Reproduce

From the repository root with Node 24, use the archived maps for the
replay and browser checks. The tests also reconstruct the two projections
and compare cell rankings with every plotted event.

```sh
npm run stable:score
node --test tests/stable-*.test.mjs tests/direction-diagnosis.test.mjs
```

For a full refit in a clean checkout, use the pinned Makoto source,
Python 3 and Rust 1.94 or later. The historical preparation downloads
missing historical inputs. The direction check needs the history cache.

```sh
sh scripts/setup-makoto.sh
cargo test --release --locked --manifest-path research/footprint/Cargo.toml --bin stable
npm run stable
npm run stable:diagnosis
```

With the [earlier input preparation](residual.md#reproduce-the-fit)
complete, run development or refit directly.

```sh
cargo run --release --locked --manifest-path research/footprint/Cargo.toml --bin stable -- dev
cargo run --release --locked --manifest-path research/footprint/Cargo.toml --bin stable -- fit
```

The [training trace](../public/data/stable-model.json) records every
period, feature, coefficient and calibration. The [four maps](../public/data/stable.bin)
and [log adjustments](../public/data/stable-effects.bin) are little-endian
Float32 arrays in the orders listed there. With the lock in place,
refitting verifies these files byte for byte. The [scorer](../scripts/score-stable.mjs)
checks input digests before opening the catalog. The [diagnosis](../scripts/residual-diagnosis.mjs)
runs after scoring with `--stable --check` and fits nothing.
