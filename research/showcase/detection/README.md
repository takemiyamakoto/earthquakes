# Which earlier earthquakes could this network have seen?

**The historical station sets lost both small events the full detector recovered.** We used the same detector on real vertical broadband recordings from all seven target sequences at 2° and 6° N, 127° E. It recovered six of seven larger earthquakes but only two of the five known M4 predecessors. Those two disappeared when we limited the recent data to sites available in 1993 or 1995. All five larger recent targets remained detectable. These are retrospective tests given the correct source and approximate time. Even the full detector missed the October 1993 target.

![Recovery of injected arrivals and frequency of retaining each neighbor label](detection.svg)

The [plan](plan.md) predates the new comparisons. We first reproduced the [east study](../../../docs/east.md) byte for byte, including its 272 targets across eleven cells, 80 at 127° E and five recent opposing cases. Nothing here changes a forecast or a reserved study. [Run the tests and inspect provenance](reproducibility.md) · [Research log](journal.md) · [Waveform results](results/waveforms.json) · [Coverage](results/coverage.json) · [Label scenarios](results/labels.json).

## Matched recordings

We requested 35 minutes from 20 minutes before through 15 minutes after each of 12 USGS origins. Each has a second window exactly one day earlier, giving 14 hours of network recordings across 24 windows. The seven anchors include the two early northern cases plus five recent targets, each of the latter paired with one preceding M4 origin. We examined seven earlier control times per recording, from 1,000 to 100 seconds before its center, plus the center on each previous day. No control origin was within 12 seconds and 200 km of a cataloged M4+ event.

| Era and selected sites | Larger targets recovered | Small predecessors recovered | Control triggers |
| --- | ---: | ---: | ---: |
| 1993 and 1995, all usable | 1/2 | None labeled | 0/30 |
| 1993 and 1995, four common | 1/2 | None labeled | 0/30 |
| 2016–21, all usable | 5/5 | 2/5 | 0/150 |
| 2016–21, excluding Davao and Ternate | 5/5 | 1/5 | 0/150 |
| 2016–21, 1995 sites | 5/5 | 0/5 | 0/150 |
| 2016–21, 1993 sites | 5/5 | 0/5 | 0/150 |
| 2016–21, four common | 5/5 | 0/5 | 0/150 |

The same 180 control times recur across masks. Each test searches 24 seconds, or 72 minutes of nonoverlapping control search time overall. Zero apparent false positives over this limited exposure cannot establish the false discovery rate of a continuous regional search. Only selected known origins were tested. We did not scan every second of the seven preceding weeks or try to locate additional events.

**Signal processing.** We preserve the original clocks, merge contiguous samples and require one uninterrupted trace spanning the analysis interval plus margins. Missing data stay missing. Choose one BHZ channel per network and station in location-code order, using the next available sensor when needed. Remove its StationXML response to velocity, taper the inverse response at 0.3, 0.6, 4 and 5 Hz, apply a zero-phase fourth-order 0.8–3 Hz Butterworth bandpass and interpolate onto a 20 Hz time grid. The input rate must be within 0.01 Hz of 20 or 40 Hz. Filtering uses both sides of the arrival, so this procedure is retrospective.

We align stations on the first modeled P or p arrival from the USGS origin with iasp91. A trigger requires 2 s RMS at least three times the preceding 40 s RMS with a 2 s guard. Three distinct stations must trigger in one 8 s span inside the ±12 s search. Only two stations qualified in 1993. Of the five small events, E and F (mb 4.7 and 4.3) passed. Without Davao and Ternate only E passed. Ternate alone crossed the threshold in each of A, B and C. We never estimated magnitude or relocated an event from this subset.

### Stations, outages and phase products

The [listed station inventory](results/waveforms.json) within 3,500 km grew from 14 and 19 around the two early targets to 203–227 around the five recent targets. We selected eleven stations including more distant sites with long histories. Four provided usable records in every matched window (IU.CHTO, IU.CTAO, IU.GUMO and IU.MAJO). The 1993 pair also supported II.ERM. The 1995 pair added IU.DAV, IU.PMG and IU.TATO. Recent records also include GE.TNTI, II.KAPI and II.WRAB. II.ERM was unavailable for the B predecessor and its control. Restricting recent recordings to historical sites preserves the newer instrumentation, noise and processing.

- Across every UTC date touched by the preceding week, four sites in 1993 and eight in 1995 had a BHZ channel with at least 99% daily coverage. Recent weeks had 11, 10, 11, 11 and 9 in case order. We take the best channel each day and keep missing reports distinct from measured zero. TATO had zero archived coverage October 6–8, 1993. CHTO location 00 was down on October 8, 2016, so we used location 10. Stations may backfill data later.
- Median 20 s RMS in the pre-event background varied substantially. CHTO measured 8.49 and 6.97 nm/s before the early targets and 3.14–5.88 before the recent targets. GUMO measured 139 and 170, then 71–141 nm/s. The [full results](results/waveforms.json) include response epochs, gains, trace lengths, rate, missing channels, band noise and station-level detector statistics for every window.
- The 1993 USGS preferred origin has 143 distinct positive-weight arrival stations, including **IR.DAV** (P, 1.78°, weight 1). In 1995 it has 502, with a DAV pick at 1.44° assigned zero weight. The [IU.DAV operating record](https://earthquake.usgs.gov/monitoring/operations/stations/IU/DAV/) starts in December 1994. The 1993 EarthScope station query returned only synthetic DAV channels. An earlier pick cannot verify continuous broadband operation. Duplicate 1995 identifiers resolve to the same stations, so we use those IDs for station membership only.
- For the small events, 27, 23, 14, 34 and 46 distinct stations carried positive arrival weights. Positive mb contributions came from 10, 7, 5, 45 and 12, with neither Davao nor Ternate in those magnitude lists. Counts of positive contributions can differ from the preferred product's reported count. Access to a local arrival alone establishes neither a successful location nor an mb measurement.

## Blinded packet recovery

We injected band-limited synthetic P packets directly into response-corrected archived velocities. The detector receives only shuffled waveform arrays and station masks. A separate key pairs detections with signal levels after processing. Each of 204 background times is tested at both cells and at 80 and 130 km depth, with four magnitude scenarios, three amplitude scales and a no-signal control. This gives **10,608 trials** across 816 background and source combinations, grouped in seven sequences, two early and five recent. The 816 no-signal tests returned zero coincidences. They reuse controls from the real-event comparison.

| Background and station mask | Trials per level | M4.0 | M4.3 | M4.6 | M5.0 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Early, all usable | 136 | 0 | 0 | 60 | 125 |
| Early, four common | 136 | 0 | 0 | 42 | 112 |
| Recent, all usable | 680 | 297 | 604 | 665 | 675 |
| Recent, excluding Davao and Ternate | 680 | 145 | 522 | 657 | 675 |
| Recent, 1995 sites | 680 | 14 | 192 | 523 | 674 |
| Recent, 1993 sites | 680 | 9 | 156 | 445 | 654 |
| Recent, four common | 680 | 9 | 147 | 426 | 645 |

At the central M4.3 scale, recent recovery fell from 88.8% to 22.9% with the 1993 mask. The paired difference ranged from 59.3 to 72.8 percentage points over 1,999 whole-sequence resamples. Restricting both eras to the four common stations left a gap of 0/136 against 147/680. The many injections share a small number of independent noise histories. These ranges describe sensitivity to those histories only.

**Amplitude matters.** For each prior event, take the median station peak 2 s RMS in the search window after subtracting pre-arrival noise power, scaling for hypocentral distance and mb. The median across these five calibrators is 83.56 nm/s at 1,000 km for M4.3. Packet RMS then varies as 10 raised to the magnitude difference from 4.3, divided by distance in thousands of kilometres, with 0.30 dex Gaussian station scatter. The carrier ranges from 1.25 to 2.15 Hz with random phase and ±1.8 s timing jitter. Halving and doubling amplitude moved recent M4.3 recovery from 296 to 665 of 680. The same sensitivity in early noise runs from 0 to 60 of 136.

At the central M4.3 scale, pooled recovery was 316/408 south and 288/408 north, 301/408 at 80 km and 303/408 at 130 km, and 231/408 in local solar daytime versus 373/408 at night. Daytime runs from 06:00 to 18:00. The early anchors both occurred by day. The apparent day effect mixes era, site, noise and sequence. The first-day bin after a local M≥5.5 had 0/12 against 604/804 beyond seven days. We include two post-origin coda times (+180 and +270 seconds) in the injection backgrounds. In all, 43/96 packets were recovered there versus 261/336 before the anchors and 300/384 in previous-day recordings.

The initial windows contained zero trials two to seven days after M≥5.5. We then wrote a [separate exploratory plan](lag-plan.md) and fetched records 72 hours after the three qualifying anchors. At M4.3 the detector recovered 37 of 48 packets within 200 km, with zero of 48 no-signal triggers. The 1993 mask recovered 9/48, the 1995 mask 14/48 and the four common stations 8/48. The other site supplied 48 simultaneous checks beyond seven days, with 30/48 recovered. The [additional 1,248 trials](results/lag.json) draw on only three sequences. Their full-network central 95% recovery range across sequence resamples spans 31% to 100% in the days 2–7 bin. The comparison cannot resolve a recovery time course.

The wavelets omit correlated radiation patterns, scattering, phase conversion, mislocation and variable attenuation. A peak in a noisy search can inflate the amplitude estimate and calibration uses five already cataloged cases. We give the detector the correct travel-time model for every packet. Simulations are consequently optimistic for unknown real events. The two recoveries among five real predecessors are the direct empirical check. None of these injection probabilities is a catalog completeness estimate.

## How much do M4 labels move?

[Label results](results/labels.json) preserve the original 80 targets and recompute all nearby labels with one draw per distinct origin. The gate requires a preceding event 10 minutes to 7 days earlier (open at 10 minutes), within 50 km horizontally and 25 km vertically, with 4.0 ≤ M < 4.75. The source tables omit 4.75 ≤ M < 4.8. We included 441 candidate pairs within 350 km using either target definition, allowing two minutes of timing margin near both boundaries. We only perturb cataloged M≥4 rows. Lower reported magnitudes cannot scatter into the sample.

| Scenario | Mean labeled of 80 | Mean among five | All five retain a label | Paired change in local contrast, central 95% |
| --- | ---: | ---: | ---: | ---: |
| Centroid fixed | 6.08 | 2.97 | 4.2% | −0.256 to +0.014 |
| Both USGS origins perturbed | 7.06 | 3.12 | 4.8% | −0.305 to +0.125 |
| Centroid fixed, errors doubled | 4.91 | 2.07 | 0.7% | −0.275 to +0.070 |
| Both USGS origins, errors doubled | 5.41 | 2.09 | 0.4% | −0.272 to +0.180 |
| Centroid fixed, 50% reporting | 13.27 | 3.31 | 9.2% | −0.470 to +0.233 |

The unperturbed counts are eight with centroid targets or seven with USGS origins, including all five recent opposing cases under both choices. The change removes **every labeled target**, redistributes the original cell weights and subtracts the reference M2 cosine contrast of +0.0684. This differs from removing only the selected five. The contrast measures the early-to-late change during reinforcement minus the change during opposition. The ranges are simulations conditional on the chosen errors, without resampling target years.

For 4,096 Gaussian trials, we use reported horizontal error as RMS radius, reported depth and magnitude errors as standard deviations, and 2 seconds for origin time. Missing or zero errors use 15 km, 20 km and 0.20 before 2014 and 10 km, 10 km and 0.12 thereafter. Of 517 distinct sources, 299, 117 and 280 needed horizontal, depth and magnitude defaults. These independent error scenarios cannot capture correlated errors, alternative magnitude scales or systematic location bias. With fixed centroids the five case retention fractions were 29.6%, 29.6%, 78.7%, 59.6% and 99.5%.

**Missing earthquakes stay probabilistic.** The two sites provided 960 earlier comparison weeks, overlapping in calendar time. We use the twelve preceding seven-day blocks per target, without an additional quiet screen. For each cell and era we draw recorded intensity from a Gamma distribution with shape observed count plus ½ and rate equal to the number of weeks. Under assumed reporting fraction q, the missing intensity is that draw times (1/q − 1). A binary missing-neighbor draw can add a label. It creates no event, location, phase or magnitude in a catalog.

As a check we assumed a Gutenberg–Richter size law and complete reporting above M4.8 within 350 km of the nearest site and depths over 70 through 150 km. With slope 1, the observed/expected ratios for M4.0–4.3 were 0.11, 0.26 and 0.72 across 1990–99, 2000–13 and 2014–25. For M4.4–4.7 they were 0.57, 1.20 and 2.20. Values above one reveal a failed assumption. We retain the uncapped ratios, yearly resampling ranges and joint support counts by site, depth, solar hour and lag. The sensitivity exercise caps pooled reporting at one, tries slopes 0.8, 1 and 1.2, and checks fixed 50% and 90% reporting. With the centroid fixed, expected labels vary from 7.45 to 15.26 across the slope choices. None identifies which earthquakes went unreported.

The observations show that this detector depends on network composition and that the five-case grouping depends on uncertain catalog cutoffs. They cannot identify the cause of the tidal contrast. Independent continuous recordings, historical analyst and telemetry logs, additional early cases and external calibration of magnitude-dependent detection could change this interpretation.
