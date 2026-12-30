# Why Residual 3D missed three more events than Combined

[Residual 3D](residual.md) gained two hits and lost five against Combined.
All seven were first events in their cell and UTC month. The directional
features explain only part of the difference. Disabling them with the other
coefficients fixed would have added **one hit** and **0.000407 nats/event**
in the 2024–25 replay. The direction check was made after scoring. No maps,
weights or hyperparameters were selected in this analysis.

## What happened at the boundary?

Combined uses the top 3,667 of 73,336 equal-area cells from Incremental
depth. To obtain the new ranking, multiply each original score by the
exponential of its [saved log correction](../public/data/residual-effects.bin).
We used the last selected score **before normalization** as the cutoff,
after verifying the selection against the stored Float32 probabilities.

| Change applied to the ranking | Selected cells | Hits |
|---|---:|---:|
| Original scores and cutoff | 3,667 | 5,713 |
| New scores at the original cutoff | 3,645 | 5,702 |
| Original scores at the new cutoff | 3,690 | 5,716 |
| New scores and cutoff | 3,667 | 5,710 |

With the original threshold, changing the individual scores cost 11 hits.
Lowering the cutoff by 1.07% restored the required area and added eight
hits. Reversing that order gives +3 and −6. The two middle rows have
different areas and serve only to explain the change. The split depends
on the order and choice of scale. The final difference of three hits
uses identical areas.

The final probability map preserves the selected cells while moving mass
at the cutoff. The ranks below are the original and corrected **ranking
scores** before that step. The globe shows the final probability ranks.

| Location | Cell | Earlier depths | Original rank | Local score change | Corrected rank | Hit change |
|---|---:|---:|---:|---:|---:|---:|
| Western China | 59,650 | 1 | 3,704 | +1.54% | 3,658 | +1 |
| Balleny Islands | 4,431 | 0 | 3,670 | 0.00% | 3,648 | +1 |
| Novaya Chara, Russia | 67,376 | 4 | 3,636 | −3.54% | 3,691 | −1 |
| Sangay, Philippines | 40,902 | 11 | 3,622 | −5.40% | 3,714 | −1 |
| Pauanui, New Zealand | 15,112 | 38 | 3,625 | −4.72% | 3,704 | −1 |
| Basotu, Tanzania | 33,598 | 2 | 3,637 | −2.92% | 3,677 | −2 |

Both gains required the lower cutoff. The Balleny Islands score stayed
unchanged. At Basotu, July and August 2025 each contributed one loss.
The cell stayed outside even with both new geometry blocks muted. The
same held for Novaya Chara and Sangay. Those three cells cost four hits.
The two blocks together gained one hit in western China and lost one
near Pauanui relative to muting both.

## Direction changed a different event

The transport block contrasts projected samples from fitted curved sheets
with equal-distance rotations and includes directional gradients toward
nearby components. The Direct block uses the earlier fitted shapes and
their interactions with activity. In each comparison we turned on one
block with the starting maps, activity terms and fitted coefficients fixed.

| Block enabled | Other block | Hit change | Total nats | First per cell-month | Repeats |
|---|---|---:|---:|---:|---:|
| Transport | Direct on | −1 | −2.598 | −0.685 | −1.913 |
| Transport | Direct off | −1 | −1.950 | −0.683 | −1.266 |
| Direct | Transport on | +1 | +2.805 | −2.923 | +5.728 |
| Direct | Transport off | +1 | +3.454 | −2.921 | +6.375 |

The final two columns partition the total over 4,175 first events and
2,207 repeats. Turning on transport with Direct present swapped one
selected cell each way. The incoming cell was empty. The outgoing cell
near Macquarie Island contained one event reported at exactly 10 km
(`#backtest/us7000py39?compare=transport`). It finished at ranking position
3,668, one place outside. Combined also missed it. This is a missed
opportunity to gain a hit over Combined. It accounts for just −0.098
of the −2.598 nats. With Direct off, the lost hit instead occurred on the
Southwest Indian Ridge. Both cells had zero eligible earlier depths.

Across all M4.8+ events, the paired 95% ranges for enabling transport
with Direct on were −0.0565 to 0 percentage points on hit rate and
−0.000963 to +0.000025 nats/event. Both include zero. The [paired
scorer](../scripts/score-footprint.mjs) resamples 5° × 5° regions by
calendar quarter 2,000 times. Removing reports at exactly 10 km left
3,406 events, tied hits and −0.000836 nats/event. Keeping only events
without a predecessor within 100 km in the prior 30 days left 2,873
events, one lost hit and −0.000039 nats/event.

## Did the model lack nearby depth measurements?

Sparse local support matters for the changed hits. A different pattern
explains the log score. The bins count eligible M4+ depths from 1973–2023
in the exact epicenter cell, excluding defaults by the [fitting rule](../research/atlas/src/data.rs).
These counts measure local catalog coverage. Sheets can also draw on
neighboring cells, so their effective sample sizes differ.

| Earlier depths | Occupied cells | Replay events | Transport hit change | Transport total nats |
|---|---:|---:|---:|---:|
| 0 | 273 | 446 | −1 | −0.199 |
| 1–9 | 519 | 956 | 0 | +0.030 |
| 10–99 | 837 | 2,116 | 0 | +1.414 |
| 100+ | 529 | 2,864 | 0 | −3.844 |

The largest loss occurred in cell 66,034 near Kamchatka
(`#backtest/us6000m579?compare=transport`). It had 134 earlier eligible
depths and 134 replay events over 11 active months. Transport reduced
its assigned probability by 1.34%, costing 1.809 total nats. Omitting it
leaves a loss of 0.790 nats. This cell was identified after scoring and
remains in every main comparison.

## Was the pattern visible earlier?

In the [2016–23 validation ablations](residual.md#where-the-validation-improvement-came-from),
transport with Direct on also cost one hit and about 0.000083 nats/event.
Direct with transport on gained ten hits and 0.000226 nats/event.

We compared the archived 16 ranking coefficients for each block across
all 45 pairs of two-year fits from 2004–23. A cosine of 1 means the
weight vectors point in the same direction. Near zero means little
alignment on average. The second comparison uses mean weights in
2004–15 and 2016–23. The late fits come from the final pre-2024 refit.

| Ranking inputs | Mean pairwise cosine | Early vs late cosine | Coefficients with the same sign |
|---|---:|---:|---:|
| Activity and depth | 0.393 | 0.581 | 10 of 16 |
| Transport | −0.010 | 0.150 | 8 of 16 |
| Direct | 0.207 | 0.762 | 14 of 16 |

The ranking weights for transport varied widely across periods.
Intensity weights for both geometry blocks also showed little average
alignment. Correlated inputs can trade weights, so these diagnostics
alone cannot establish why a particular event was missed.

The [Network study](network.md) tested a different way to use nearby
sheets. Connected 3D gained 12 validation hits over Local 3D but lost
0.001013 nats/event, trailing on log score in three of four pairs.
Their separately trained 2024–25 maps changed five cells in each
direction, all empty. Of the 3.701 total nats lost, 3.312 came from
repeats. The same Kamchatka cell cost 4.069 nats. These comparisons
reuse the same events and provide no independent confirmation.

## Reproduce

The [script](../scripts/direction-diagnosis.mjs) reads the [published
ablations](../public/data/residual-ablations.bin), checks them against
the cached copy when present, and verifies the prior maps and catalog
against their locks. The first ablation disables transport and the second
disables Direct. The [output](../public/data/direction-diagnosis.json)
includes all changed occupied cells and the block intervals.

The tests use committed files. Regeneration additionally needs the
pinned `.cache/footprint/history.csv` from `python3 scripts/footprint_history.py`.
With that cache in place the commands run offline under Node 24.

```sh
node --test tests/direction-diagnosis.test.mjs
node scripts/direction-diagnosis.mjs --check
```

Omit `--check` to regenerate the JSON. The diagnosis fits nothing. These
inspected years cannot establish general forecasting skill, causal
geometry, event times or hazard.
