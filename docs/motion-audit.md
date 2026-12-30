# Why 2,261 hits survived switching off the updates

The [weekly support study](support.md) placed the same 2,261 of 2,348
targets inside the selected area with or without its new 3D terms.
**Turning those terms off improved mean log probability by 0.001693
nats per event.** The 95% range from 2,000 paired UTC month resamples
was +0.000101 to +0.003141. These years have been inspected repeatedly.
This retrospective comparison is exploratory.

For scoring we take the first M4.8+ report in each cell per UTC
calendar month of 2024–25, then exclude first reports at exactly
10 km. An excluded first event never promotes a repeat. The midnight
forecast removes cells occupied on earlier days of that month. Empty cells
still compete. All four maps keep the fitted volume summaries,
reporting calibration and daily activity. The control called *off*
removes the new signed displacement and its unsigned evidence terms,
holding the other weights fixed.

## Why no hit changed

The updates replaced 22,672 of 2,680,577 selected cell-days (0.85%).
They improved 1,039 event ranks and worsened 941. Only four hits
and one miss began within 100 ranks on either side of the daily
cutoff at 3,667 of 73,336 cells. Of 87 misses, 27 lay outside the
fitted patch footprint, 45 received local decreases and 15 received
local increases. Even the closest miss after updating needed a
7.19% increase in local intensity to reach that day's cutoff.

Local and competing changes sometimes canceled. Applying only the
local change for each target would have lost three hits. Applying
only changes to the other cells would have gained one. These are
separate per-event comparisons. No single forecast can update
every cell while holding all its competitors fixed.

| Event | Off rank | Local change alone | Competitors alone | Both |
|---|---:|---:|---:|---:|
| 2024-08-22 · South of Kokopo, Papua New Guinea | 3,706 | 3,811 | 3,659 | 3,771 |
| 2025-11-22 · Near Alotau, Papua New Guinea | 3,667 | 3,703 | 3,625 | 3,662 |
| 2024-11-03 · Near Barrancas, Argentina | 3,647 | 3,659 | 3,595 | 3,609 |
| 2024-01-19 · Near Qaraçala, Azerbaijan | 3,267 | 3,270 | 3,241 | 3,242 |

The M4.9 south of Kokopo (6.8657° S, 152.426° E) was the closest miss
on both maps. On the log intensity scale, its local score fell 0.07675
while the cutoff fell only 0.03501. Its deficit grew from 0.02767 to
0.06940. Near Alotau the event began exactly at the cutoff. The local
drop of 0.03222 was smaller than the cutoff drop of 0.03575, keeping
the hit even as the assigned log probability fell by 0.02014.

## Why mean log fell

The map raised the probabilities of 1,420 targets by an average of
0.01981 log units. The 928 reductions averaged 0.03460, enough to
erase those gains. **Already captured events accounted for 98.9% of
the net log loss.** A hit counts once anywhere inside the selected
area. Log score still measures how much probability that cell receives.

| Outcomes | Count | Mean log change | Sum of log changes |
|---|---:|---:|---:|
| Inside both maps | 2,261 | −0.001738 | −3.93070 |
| Outside both maps | 87 | −0.000521 | −0.04531 |
| All qualifying locations | 2,348 | −0.001693 | −3.97601 |

The full model lost mean log in 17 of 24 months and in both years.
Leaving out any one month kept the difference negative, between
−0.002212 and −0.001414 nats per event.

## Two ways to trace the same difference

Read each pair of rows from the off map to the full map. Changes
are measured in mean natural log probability per event. Each pair
sums to the same difference. The paths overlap, so adding all four
rows would count each update twice.

| Starting map | Terms added | Change in hits | Change in mean log |
|---|---|---:|---:|
| Off | Unsigned evidence | −1 | −0.000181 |
| Unsigned only | Signed displacement | +1 | −0.001512 |
| Off | Historical adjustment | −1 | −0.000767 |
| Historical only | Weekly adjustment | +1 | −0.000926 |

Adding the signed displacement after unsigned evidence accounted for
89% of the log loss on that path. Its paired month range was −0.002862
to −0.000088. The weekly step's range was −0.002184 to +0.000407.
The historical-only map continues to use recent activity statistics.
Unsigned evidence alone dropped Barrancas to rank 3,702. Adding
signed displacement restored it. The historical adjustment alone
dropped Alotau to 3,668. Adding the weekly terms restored it. Both
events were hits with all new updates off.

## Accounting for probability across the globe

Let q be a reference map and p the map after adding a set of terms.
Where no fitted patch contributes, all local updates vanish. The
log probability ratio there gives the common normalization change C.
We check it against every eligible cell outside the fitted footprint.
For each cell, subtracting C from log(p/q) recovers its local change L.

    log gain = L at the reported cell + C
             = (L at the reported cell − average L under q) − KL(q || p)

The second line compares the observed local change with the change
expected if the old map described event locations perfectly. The
Kullback–Leibler divergence KL(q || p) is the average log score cost
of moving probabilities in that case. It is nonnegative. The audit
computes both averages across all eligible cells each day and uses
the same event counts to weight the daily terms.

| Update | Observed local change | Common normalization | Expected local change under q | KL cost | Mean log change |
|---|---:|---:|---:|---:|---:|
| All new terms | −0.014855 | +0.013162 | −0.014055 | 0.000893 | −0.001693 |
| Signed after unsigned | −0.004799 | +0.003287 | −0.003982 | 0.000694 | −0.001512 |
| Weekly after historical | +0.004831 | −0.005757 | +0.005345 | 0.000412 | −0.000926 |

For the full update, the observed local change fell 0.000800 below
what the off map already expected. Redistributing probability cost
another 0.000893 under that reference. The weekly terms alone lifted
local scores on average, but lifted too much probability elsewhere.

We independently projected the displayed displacement through the
depth-weighted fitted volume and applied each receiving cell's support
weight. Offset, slope and curvature contributed −0.005027, +0.000444
and −0.000216 to the average local signed change. Their sum reproduced
the local signed change within 10⁻¹⁰ for every target. Those are local
components before normalization. They cannot establish how each
component would score separately.

## Reproduce

From the project root with Node 24, run

```sh
node scripts/motion-audit.mjs --check
node --test tests/motion-audit.test.mjs
```

The [audit script](../scripts/motion-audit.mjs) verifies the
[locked model](../public/data/support-lock.json), replays the four
maps and checks the scores, area substitutions and paired month
ranges against the [original results](../public/data/support-score.json).
It compares the [audit file](../public/data/motion-audit.json)
byte for byte. No model is trained here. Fitted displacements describe
the forecasting rule and establish neither physical fault motion nor
future earthquake times.
