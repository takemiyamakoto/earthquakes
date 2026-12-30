# Why Direct 3D lost log score near Kamchatka

**Changing the spread of the fitted components moved probability away from
cells that saw repeated earthquakes.** The initial and learned shapes both
caught the same 693 of 707 epicenters in the top 5% of Earth. The learned
shapes lost 18.39 nats of log score. The M8.8 event's own cell improved.

This is a **post hoc diagnosis** of the three July–September 2025 blocks
identified [after scoring Direct 3D](direct.md#what-changed-when-the-shapes-moved).
They cover 50–55°N, 155–165°E and 45–50°N, 155–160°E. We use each M4.8+
event's epicenter to assign its block, including lower edges and excluding
upper edges. The replay used maps fitted on records through 2023 and held
fixed for 2024–25. These results describe how a model allocated probability.
They cannot identify geological causes, fault dimensions or future event times.

## Where the loss came from

The forecast ranks 73,336 equal-area cells, selecting the first 3,667.
For each cell, multiply its event count by the natural log of its Direct 3D
probability divided by its initial probability. Both maps use the same
learned component weights. Probabilities below are parts per million of the
global distribution conditional on an event.

| Cell center | Example event | Events | Initial → direct ppm | Rank | Total nats |
| --- | --- | ---: | ---: | ---: | ---: |
| 51.38°N 160.20°E | M6.1 `us6000qwfe` | 69 | 207.8 → 194.2 | 1,002 → 1,081 | −4.67 |
| 49.87°N 157.28°E | M6.0 `us6000qwk1` | 29 | 170.6 → 147.4 | 1,249 → 1,446 | −4.24 |
| 52.13°N 161.08°E | M6.0 `us6000qu2r` | 78 | 218.1 → 209.3 | 957 → 1,002 | −3.21 |
| 52.13°N 159.86°E | M8.8 `us6000qw60` | 97 | 933.6 → 939.6 | 169 → 165 | +0.63 |

The first three cells account for 66% of the net loss. Across all 32
occupied cells, total probability fell from 0.9271% to 0.9152%. That change
cost 9.12 nats, calculated as 707 times the log ratio of the two totals.
Redistribution within those cells cost the remaining 9.27 nats.

## Which parts of the shape mattered

We applied all 32 combinations of five learned changes to the 4,048 initial
components, holding learned weights fixed. Each contribution averages the
change in score over all 120 orders of applying the changes (Shapley values).
The attribution depends on the chosen groups and includes global normalization.

| Change | Total nats |
| --- | ---: |
| Spread along the first axis | −17.60 |
| Spread along the second axis | −2.21 |
| Thickness | +0.09 |
| Height and tilt | +1.04 |
| Centered quadratic curvature | +0.30 |

Five components contributed integration points to the first cell. Component
3029, fitted to 65 earlier events, accounted for 89% of the cell's net
decline in projected mixture mass. Its first spread grew from 42.6 to
55.3 km, its second shrank from 32.0 to 29.4 km and thickness rose from
12.6 to 13.1 km. Dip at its local origin changed from 7.9° to 6.8°.
The share of that component landing in the cell fell from 13.8% to 10.8%.
The largest contributors to the next two losses also lengthened, from
32.0 to 46.0 km and from 13.7 to 18.8 km. These spreads are standard
deviations of statistical fits.

Separately, switching from normalized training counts to learned weights
with shapes fixed at their initial values cost 14.70 nats. That comparison
is outside the 18.39-nat shape loss. The model learned weights and shapes
jointly. None of these comparisons refits an alternative.

## How repeats affected the comparisons

| Sample within the blocks | Events | Nats/event vs initial | vs history | vs matched 30 km |
| --- | ---: | ---: | ---: | ---: |
| All | 707 | −0.02601 | −0.07906 | −0.00172 |
| First in each cell each UTC month | 66 | −0.01610 | −0.00050 | +0.03482 |
| First in each cell in the quarter | 32 | −0.00619 | −0.00144 | +0.04489 |

Direct 3D gained 13 hits in cell 64841 near 49.87°N, 158.45°E and lost
one elsewhere against history (681 hits). It gained the same 13 and lost none against the
separately trained 30 km control (680 hits). Both alternatives assigned
more probability to the first cell above, 380.8 and 370.9 ppm. That cell
alone cost Direct 3D 46.47 and 44.66 nats respectively, before gains
elsewhere. Of the 707 events, 623 followed the July 29 M8.8 in time.
We make no assumption about which events were triggered by others.

## Reproduce offline

Run `node scripts/kamchatka-diagnosis.mjs --check` with Node 24. Omit
`--check` to regenerate the [cell results](../public/data/kamchatka-diagnosis.json).
Cell and component indices are zero-based. Ranks start at one.

The [script](../scripts/kamchatka-diagnosis.mjs) verifies input hashes and
pairs the two volume exports by component frame. It repeats the
[fixed integration](../research/footprint/src/direct.rs) over depths
0–700 km, retaining the seed's centered quadratic basis. For projected
mixture mass G, initial projection G₀, initial map p₀ and N cells, normalize
`p₀ × ((1 + N G) / (1 + N G₀))^0.6` over every cell. This cancels the
common history and smoothing terms. At 512 nodes per component the result
matches the published Direct 3D map within 1.17 × 10⁻⁷ relative error in
every cell, with identical selection. Reintegrating both shapes with
4,096 nodes gives −18.09 nats. All scores in the cell table use the
published probabilities.
