# What the rolling 3D update changed

**Rolling updates changed 16,088 selections and left every qualifying
hit and miss unchanged.** Across 731 days the update replaced 0.60% of
2,680,577 selected cell-days, about 22 per day. It raised the rank
of 973 targets and lowered 976. Both forecasts caught the same 2,261
of 2,348 events. Including first reports at exactly 10 km added two
gains and one loss, all in that excluded group.

This retrospective audit compares two [locked first-event forecasts](clean.md)
on every UTC midnight in 2024–25. Both use daily activity, the historical
3D adjustment and identical fitted weights. The rolling forecast also uses
two changing directions of displacement. We keep the first M4.8+ event in
each cell per UTC month, then discard first reports at exactly 10 km.
Earlier same-month reports still remove cells from later maps. No replay
depth enters a forecast.

## Where the update fell short

Only three of 87 misses fell within 100 ranks of the historical cutoff.
The rolling update reduced local intensity for all three. Two rose
in rank because the competing cells changed more. The nearest miss
still needed about 1.50% more intensity to reach the cutoff.

| UTC day and place | Historical rank | Rolling rank | Local change | Cutoff change | Final margin |
|---|---:|---:|---:|---:|---:|
| 2025-05-23 · Timbiquí, Colombia | 3,699 | 3,691 | −0.00009 | −0.00280 | −0.01490 |
| 2024-01-19 · Qaraçala, Azerbaijan | 3,714 | 3,776 | −0.03922 | −0.01733 | −0.05217 |
| 2025-02-15 · Kosh-Agach, Russia | 3,716 | 3,706 | −0.00116 | −0.00839 | −0.02936 |

In Azerbaijan, [refitting the other weights with movement off](clean.md#inspect-the-two-decisive-events)
ranked the cell 3,633. The moving forecast's weights with movement off
already put it outside at 3,679. The historical shift pushed it farther
out. Rolling then worsened the miss by 62 places. Holding all competitors
fixed would have put it at 3,786. Updating only competitors would have
put it at 3,698. Neither would have recovered it.

Of the 87 misses, 25 had no fitted patch support, 38 received a negative
local change and 24 received a positive change. Even the largest boost
among misses, +0.158 log units near Hakui, Japan on 26 November 2024,
only moved the cell from 4,932 to 4,592. The mean log gain came from
events already inside the cutoff (+0.000590 nats per hit). The misses
lost 0.003077 nats each on average.

## What must change for a hit

A map has 3,667 slots for 73,336 cells. Each daily swap counts once, as
one new cell replacing one old cell. Each margin is the natural log
of the ratio of the event cell's probability to the last selected
cell's probability. Lower cell index breaks ties.

Let `p` denote the rolling probability and `q` the historical-only
probability. Outside the fitted patches their ratio `R` comes entirely
from normalizing the two maps. We check this on every eligible cell
outside the projection. With `cut` denoting the last selected probability,

    local change = log(p / q) − log(R)
    cutoff change = log(cut(p) / cut(q)) − log(R)
    margin change = local change − cutoff change

We also rerank each event after changing just its own intensity or just
its competitors' intensities. This tests whether one change alone would
cross the cutoff even when both changes together leave a miss or a hit.
Neither intervention alone flipped any of the 2,348 outcomes. The
comparison includes cells with no recorded events.

## What counts as new information

The [rolling inputs](../src/novel.ts) count occupied months in each cell
separately for M4.0–<4.8 and M4.8+ over the preceding 365 days. A second
report in the same band, cell and month adds nothing while both reports
stay in the window. Adjacent windows overlap by 351 days. The geometry
therefore has 53 states in 731 days. The activity map still changes daily.

Among the misses, **zero of 87** had another M4.0+ report in the same
cell from the latest refresh to just before forecast issuance. Among
hits, 386 of 2,261 did. A faster refresh could still affect neighbors,
the baseline or which earlier records expire. These counts give little
support to an explanation based on unprocessed local reports alone.

To isolate the timing of the refresh, we also held the entire 1 January
2024 displacement constant while updating activity and eligibility daily.
The script checks that this reproduces the rolling map for the first
14 days. Later refreshes recovered one hit compared with leaving that
initial displacement in place. Removing the rolling directions altogether
preserved that hit as well.

| Displacement used with daily activity | Hits | Mean log | Rolling minus this arm, 95% month range |
|---|---:|---:|---:|
| Historical only | 2,261 | −7.409071 | +0.000454 (−0.000861 to +0.001920) |
| Held at first issue | 2,260 | −7.408975 | +0.000359 (−0.001227 to +0.002089) |
| Rolling | 2,261 | −7.408617 | — |

Both ranges include zero. They use 2,000 paired resamples of the
24 UTC months. They do not account for trying multiple designs.

## Reproduce

From the repository root with Node 24, run

```sh
node scripts/rolling-audit.mjs --check
node --test tests/rolling-audit.test.mjs
```

The [script](../scripts/rolling-audit.mjs) verifies the earlier lock,
reproduces both scores and the paired month ranges, and checks the
[diagnostic file](../public/data/rolling-audit.json) byte for byte.
Without `--check` it creates a new file and refuses to overwrite one.
This is an exploratory analysis of inspected years. It fits no weights,
establishes no physical movement and needs fresh data for confirmation.
