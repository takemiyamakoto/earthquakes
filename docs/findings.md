# Findings

What we learned, including what did not work. Every number comes from the JSON
files in [public/data](../public/data). [Methods](methods.md) defines each score.
The website's **Findings** page shows the same results as interactive charts.

We label evidence in three ways:

- **Confirmed**: held on 2026 earthquakes under a protocol frozen beforehand.
- **Exploratory**: measured on years we had already looked at.
- **Interpretation**: a physical reading that these data cannot establish.

## Summary

| Question | Answer | Evidence |
| --- | --- | --- |
| Do sheets add to a map of past earthquakes? | Yes, by 0.145 nats per event in 2026 | Confirmed |
| Are the sheets bent? | Probably. Location improved, depth is unclear | Partly confirmed |
| Are they known structures? | Mostly. 210 of 243 lie on Slab2 slabs | Exploratory |
| Did we find an unknown structure? | No | Exploratory |
| Does the hierarchy of sheets help? | Not measurably | Exploratory |
| Do the sheets really cross? | Not shown. Crossings seldom repeat | Exploratory |
| Do bends or crossings help say where? | Barely, if at all | No gain in 2026 |
| Do they help say when? | No | No gain in 2026 |
| Can we forecast the next earthquakes? | Only as odds. [A folded surface](outlook.md) improves them a little | Exploratory |
| Do sheets help say how deep an earthquake is? | A little, if it is not an aftershock | Exploratory |
| Does bending stress explain deep Antarctic events? | Not supported by the few we could compare | Exploratory |

Nobody can name the time, place and size of the next earthquake, and none of this
measures hazard.

## Earthquakes trace curved sheets

*Exploratory, 2024–2025.* We fitted 14,003 earthquakes with resolved depths from
2015–2023 and scored 3,053 later ones.

| Comparison | 3D location gain, nats/event | Depth score gain, km |
| --- | ---: | ---: |
| Flat sheets over round clouds | +1.077 [0.987, 1.171] | +19.76 |
| Bent over flat sheets | +0.187 [0.131, 0.244] | +1.75 |
| Bent over flat, declustered | +0.146 [0.101, 0.192] | +1.97 |
| Bent sheets over local history | +0.071 [−0.044, 0.190] | +0.21 |
| Bent sheets and history over history | +0.262 [0.205, 0.328] | +1.68 |
| Parent guidance over none | −0.005 [−0.035, 0.023] | −0.18 |

Ranges in brackets are 95% block resampling ranges.

- **Bending helps.** The gain survives removing clustered events.
- **Sheets do not replace history.** Alone they match a map of past earthquakes.
  Together the two beat either. Mean depth error falls from 23.8 km for
  history to 20.8 km for both.
- **The hierarchy did not help.** Regional sheets guiding local ones made no
  measurable difference.
- **More data helps.** Adding 1990–2014 improved location by 0.307 nats per event
  [0.243, 0.374] and cut depth error from 23.3 to 20.1 km.

### The same sheets appear in separate decades

We fitted 1990–2014 and 2015–2023 alone. Of 180 sheets in the earlier fit, 98 have
a later counterpart within 15 km and 20°. For the 152 that overlap the later fit,
the median gap is 7.9 km and 6.6°.

### Most sheets are known slabs

Of 243 sheets in the full fit, 210 lie over a slab in Slab2. The median angle to
the slab is 10.2°, against 43.6° for sheets with borrowed orientations. The
median distance is 14.9 km. Slab2 marks the top of each slab, and sheets
typically run about 9 km below it.
Curvature agrees too (rank correlation 0.37, p = 0.0005). Slab2 used some of the
same earthquakes. This shows that the method recovers known geometry.

### Off the known slabs

33 sheets match no part of Slab2. Of these, 32 dip less than 15° and span broad
belts of shallow earthquakes. The other stands at 84° beneath the Marianas
(18.5° N, 145.3° E), centered 537 km down, and rests on 56 events. Slab2 stops near
310 km there. Published tomography shows
[the Mariana slab continuing into the lower mantle](https://doi.org/10.1038/353037a0).
*Interpretation:* the sheet probably follows a known slab beyond the edge of the
reference model. Neither decade alone had enough events to repeat it.

We found no sheet that points to an unknown structure.

### Mechanisms agree at depth

| Depth | Fault plane to sheet | Turned sheets | Stress axis to sheet | Turned sheets |
| --- | ---: | ---: | ---: | ---: |
| 0–35 km | **36.8°** | 40.5° | 17.9° | 14.7° |
| 35–70 km | **32.0°** | 38.1° | 20.3° | 16.0° |
| 70–300 km | 42.8° | 42.2° | **11.3°** | 15.8° |
| 300–700 km | 42.6° | 44.1° | **10.6°** | 15.3° |

Bold marks angles smaller than all 200 random turns (p = 0.005). Near the
surface, fault planes lie closer to the sheets. Below 70 km, pressure or tension
axes do. *Interpretation:* this fits the established view of slip between plates
near the surface and stress guided along the slab at depth, described by
[Isacks and Molnar (1971)](https://doi.org/10.1029/RG009i001p00103). It is a
check on our geometry, and no new discovery.

## Crossings do not hold up

- In 30 of the first model's 42 groups with a crossing, most of the line lies
  within 8 km of 10 km depth, the most common default.
- The revised model skips default depths. It finds 79 crossings in 1990–2014 and
  52 in 2015–2023. Only 4.9% of the earlier crossing length lies within 25 km of
  a later one, against 1.9% for ordinary points on the same sheets
  (difference 3.0 points [0.1, 6.7]). In the other direction, 7.8% against 5.2%
  (2.6 points [−2.1, 8.2]).
- The method can find a crossing when one exists. With 250 events and default
  depths, it found a simulated vertical fault cutting a slab in 72% of catalogs,
  and in 98% with 800 events. It found none with 80 events. The first model
  found it in 0% to 10%, because a depth map cannot hold a vertical fault.
- On a single simulated slab, the revised model reported a false crossing in at
  most 5% of catalogs.

We do not treat any crossing on the map as a located fault junction.

## Curvature and crossings barely help say where

*2000–2013 is a replication on years this project had not examined. 2014–2025 is
exploratory.* We scored 80,874 earthquakes from 2000 through 2025 in 130,392 equal cells 63 km
across, using only earlier years at each step.

| Added information, nats/event | 2000–2013 | 2014–2025 | All |
| --- | ---: | ---: | ---: |
| Past activity over plate boundaries | +1.8156 | +1.8387 | +1.8262 |
| Sheets over past activity | +0.0002 | −0.0009 | −0.0003 |
| Curvature over sheets | −0.0010 | −0.0002 | −0.0006 [−0.0010, −0.0003] |
| Crossings over sheets | −0.0006 | +0.0015 | +0.0003 [−0.0003, +0.0010] |
| Crossings, declustered | +0.0002 | +0.0005 | +0.0003 [0.0000, 0.0007] |
| All eight geometric features over sheets | −0.0038 | +0.0018 | −0.0012 [−0.0036, +0.0011] |

- **The first study's gain does not replicate.** With finer cells, refitted sheets and
  history back to 1990, curvature and crossings together gain −0.0003
  [−0.0010, +0.0005]. The first study reported +0.0296.
- **Crossings leave a trace too small to use.** Spinning each crossing about its
  sheet gave a gain this large in 1 of 60 trials (p = 0.03). The gain is about 0.1%
  in probability, and it is absent before 2014.
- **Regions left out.** With weights from other regions, crossings gain
  +0.0001 [−0.0011, +0.0010] and curvature with crossings −0.0010
  [−0.0024, +0.0001].
- **Larger earthquakes.** Above M5.5, all geometric features together made
  predictions worse, −0.0046 [−0.0077, −0.0016].

Sheets help place events in depth, as shown above. On the map, past epicenters
already carry that information.

## Why Kamchatka dominated the first study

The first study gained 0.0296 nats per event from curvature and crossings.

| Refit | Gain | Events |
| --- | ---: | ---: |
| As published | +0.0296 | 6,382 |
| Without the July 2025 M8.8 sequence | −0.0031 | 5,560 |
| One event per cell | −0.0152 | 1,632 |
| Baseline also knows 1990–2014 | +0.0094 | 6,382 |
| Both changes | −0.0013 | 5,560 |

Leaving out the sequence removes the gain. A longer history alone cuts it by two
thirds.

One cell near 52.3° N, 160.7° E held 276 test events and half the net gain. It had
8 events from 2015 through 2020 and 156 since 1990. The first baseline had too short
a memory, and the geometry filled in for it. The same sequence placed in each of
90 groups gave a positive total in 18.

## Geometry does not improve timing

We scored 46,456 earthquakes of M5 and above in two-year windows, each with models
fitted to the four years before.

| Comparison, nats/event | 2000–2013 | 2014–2025 |
| --- | ---: | ---: |
| ETAS over a steady rate | +2.148 [1.998, 2.295] | +1.977 [1.815, 2.139] |
| Geometry in the background rate | −0.0001 [−0.0006, 0.0005] | −0.0002 [−0.0005, 0.0002] |
| Geometry in aftershock numbers | −0.0037 [−0.0068, −0.0009] | +0.0017 [−0.0010, 0.0045] |
| Geometry in both | −0.0042 [−0.0076, −0.0011] | +0.0014 [−0.0013, 0.0044] |

Aftershock clustering explains a great deal of timing. Sheets, bends and
crossings add nothing we can measure, and before 2014 they made scores worse.

## Folds in eleven dimensions sharpen the odds a little

*Exploratory, 2000–2026.* The live forecast starts from ETAS and issues odds for the next
24 hours, 7 days and 30 days. makoto-learn looks for folds in an eleven-dimensional
description of each place and moment.

| Nats/event | 24 hours | 7 days | 30 days |
| --- | ---: | ---: | ---: |
| Folded surface over ETAS | +0.064 [0.055, 0.075] | +0.035 [0.028, 0.042] | +0.031 [0.026, 0.036] |
| Folds alone | +0.023 [0.018, 0.027] | +0.005 [0.000, 0.009] | +0.007 [0.005, 0.010] |
| Adding sheets and direction | −0.002 [−0.006, 0.001] | +0.002 [−0.002, 0.006] | +0.001 [−0.002, 0.004] |

The gain is steady and small beside the 0.826 nats that ETAS itself adds at 24 hours.
Sheets add nothing here, and size stays unpredictable. [Live forecast](outlook.md)
gives the method, a replay of 2026 and what we changed after seeing it.

## Sheets help say how deep an isolated earthquake is

*Exploratory, 2002–2026.* Given an epicenter, we forecast depth from the nearest
earlier events and the sequence in progress, then added sheets. Every window was
forecast from earlier events only. Isolated events are those that no earlier event
makes likely.

| Adding sheets, isolated events | Events | Log score, nats/event | Depth score, km |
| --- | ---: | ---: | ---: |
| 2002–2013 | 15,386 | +0.054 [0.047, 0.061] | +0.27 [0.10, 0.45] |
| 2014–2025 | 13,879 | +0.062 [0.055, 0.069] | +0.36 [0.21, 0.52] |
| 2026, a rehearsal | 967 | +0.069 [0.040, 0.101] | +0.89 [0.14, 1.77] |

- **Steady but small.** In all 25 years, scored alone, the range for the log score
  lies above zero. The 2014–2025 gain is about 6% more probability on the observed
  depth, or 2% on the depth score.
- **Little for aftershocks.** Knowing the sequence helps clustered events a lot, by
  0.115 nats [0.094, 0.138] in 2014–2025. Sheets then add 0.009 [0.005, 0.014].
  Multiplying the sheets by the sequence raises that to 0.026 [0.019, 0.034], but
  the same version gained nothing in 2002–2013 (−0.001 [−0.018, 0.013]).
- **Unclear for larger events.** For isolated events of M5.5 and above in 2014–2025,
  the log score rose by 0.045 [0.027, 0.064]. The depth score did not
  (−0.01 km [−0.43, 0.42]).
- **Tails too heavy.** The forecast puts too much weight on great depths. In
  2014–2025, 4% of isolated events fell in its deepest tenth.

We chose the parts of this forecast after a first look at 2002–2025, and had already
examined 2026. A [protocol for 2027](../research/protocol-2027.json), frozen in December 2026,
will test it.
Only events with measured depths count, and the epicenter must be known.

## Antarctica

*Exploratory, 2000–2020.* The catalog has 60,006 events. 47,969 lie within 50 km of
Mount Erebus, and we exclude them below.

- **Instruments come first.** Station history predicts which cells record events,
  with a gain of 1.42 nats [0.70, 1.82] on sectors left out. Only 15% of the
  continent had four stations on record within 200 km for a year or more.
- **Warm mantle is a lead.** Temperature at 150 km raises the in-sample fit more
  than any of 33 rotations of the same map (p = 0.03). On sectors left out it
  adds 0.14 nats [−0.41, 0.33], which settles nothing.
- **No support for bending stress.** If changes in lithospheric strength focus
  deep events, those should sit on steep temperature gradients. Compared with
  shallow events, deep ones sit on slightly gentler gradients (−11.4 K per
  100 km, p = 0.10). Adding the gradient made predictions worse (−1.11 nats
  [−2.20, −0.42]). The catalog stops near 100 km, so it does not test the
  [deeper events reported in 2026](https://doi.org/10.1126/science.aea9895).
- **Tides reveal ice.** At Whillans Ice Stream, 66 separate events with depths
  resolved below the surface follow the solar day (p = 5 × 10⁻¹³) and the main
  lunar tide (p = 3 × 10⁻¹⁰). Both periods beat about 400 neighbors.
  *Interpretation:* these are probably ice slip, which is
  [known to follow the tides there](https://doi.org/10.1038/nature06990). A nominal
  depth of several kilometers does not prove a tectonic source.

| Place | Active cell-months | Expected from stations | What the model found |
| --- | ---: | ---: | --- |
| Mount Erebus | 222 | 206 | Set aside. Its network dominates the catalog |
| David Glacier | 228 | 100 | A thin, level patch near 4 km nominal depth, 13 km from the site |
| Transantarctic volcanoes (Melbourne, Rittmann) | 230 | 41 | Far more active than coverage alone suggests |
| Byrd Glacier | 95 | 16 | Active, no separate thin patch |
| Executive Committee Range | 48 | 17 | A cluster near 30 km depth, 31 km from the site |
| Thwaites and Pine Island | 80 | 41 | Active, sources unlabeled |
| Whillans Ice Stream | 28 | 32 | Tidal |
| Gamburtsev Mountains | 1 | 1.4 | Too few events to say |
| Lambert Graben, East Antarctic Rift | 0 | 0.0002 | Unwatched. No inference possible |

No sheet traces the boundary between East and West Antarctica. The catalog
follows the Transantarctic Mountains, and so do the seismometers.

## What the catalogs cannot show

- Default depths make up 41% of M4.8+ events in 1990 and 57% in 2025. The usual
  default changed from 33 km to 10 km.
- Where depths were resolved, the median reported error is 4.4 km.
- Completeness could be estimated in 274 of 1,654 regions. In 9 it exceeds M4.8.

## The 2026 test

*Confirmatory.* On December 22, 2026 we recorded [five claims](../research/protocol.json),
their tests and our expectations, with a digest of every source and training file.
We then downloaded 3,367 earthquakes of M4.8 and above from January 1 through
December 21, 2026 and ran the test once. A claim passes only if every range lies
above zero.

| Claim | Expected | Result | Requires a gain in | Measured | Events |
| --- | --- | --- | --- | ---: | ---: |
| Bent sheets describe later hypocenters better than flat sheets | Pass | Did not pass | 3D location | +0.097 [+0.062, +0.136] | 1,340 |
|  |  |  | 3D location, declustered | +0.114 [+0.067, +0.161] | 951 |
|  |  |  | Depth score, km | +0.54 [−0.21, +1.23] | 1,340 |
|  |  |  | Depth score, km, declustered | +0.66 [−0.33, +1.48] | 951 |
| Sheets add information to a map of past earthquakes | Pass | **Passed** | 3D location | +0.145 [+0.103, +0.189] | 1,340 |
|  |  |  | 3D location, declustered | +0.187 [+0.140, +0.239] | 951 |
| Proximity to a crossing helps locate later earthquakes | No pass | Did not pass | Map location | −0.0016 [−0.0044, +0.0015] | 3,367 |
|  |  |  | Map location, declustered | +0.0004 [−0.0019, +0.0027] | 2,048 |
| Sheet curvature helps locate later earthquakes | No pass | Did not pass | Map location | 0.0000 [0.0000, 0.0000] | 3,367 |
|  |  |  | Map location, declustered | 0.0000 [0.0000, 0.0000] | 2,048 |
| Curvature and crossings change how many aftershocks an earthquake triggers | No pass | Did not pass | Timing and location | −0.0026 [−0.0153, +0.0094] | 1,971 |

- **Sheets add information.** Combining sheets with a map of past earthquakes placed
  2026 events better, with and without clustered events.
- **Bending is only partly confirmed.** It improved 3D location. The depth score
  rose by 0.5 km, with a range that includes zero, so the claim as written failed. We
  had expected it to pass.
- **The gains shrank.** Bending gained about half of what it did on 2024–2025, and so
  did adding sheets to history. Earlier numbers were probably optimistic.
- **Crossings, curvature and triggering showed no gain,** as expected. The weight fitted to
  curvature was close to zero.

Only events with resolved depths enter the first two claims. Of 3,367 events,
2,027 had default depths. Recent entries may still carry automatic solutions.

2026 now counts as inspected. A changed model needs data no one has examined.

## Limits

- A sheet is a statistical description of where earthquakes were located. Other
  shapes could fit as well, and a fit is no proof of a fault.
- Location errors enter only the Antarctic fits. Elsewhere they widen sheets.
- Resampling ranges cover variation between blocks of events. They omit doubt
  in the fitted sheets themselves.
- We tested many quantities. Isolated p-values near 0.03 should be expected.
- Years through 2025 shaped our choices, directly or through earlier versions.
- The website's uncertainty layer omits doubt about which events belong together.

## Open questions

1. Do sheets fitted to relocated regional catalogs with independent depths still
   cross where the global ones do?
2. Do the sheets without a Slab2 counterpart appear in seismic tomography?
3. Does warm Antarctic mantle still go with more events once moment tensors
   separate tectonic from glacial sources?
4. Would per-event location errors sharpen the global sheets?
5. Does sheet geometry help forecast the depth of aftershocks within hours of
   a mainshock, when catalogs still carry default depths? With final depths, it
   added little in the week after M6.5 and larger events.
6. Would catalogs with better depths, such as ISC-EHB, sharpen the sheets?
