# Seismic Atlas

Do earthquakes trace curved sheets underground? Do bends and crossings in those
sheets help explain where and when earthquakes occur? Seismic Atlas tests both
questions on 104,292 earthquakes from 1990 through 2025, then once more on 3,367 from
2026. You can turn the results around in 3D.

[Run it](#look-around) · [Findings](docs/findings.md) · [Methods](docs/methods.md) · [Data](data/README.md)

![A globe of earthquakes with live marks, places with raised odds and layer controls](docs/explorer.png)

## What we found

| Question | Answer |
| --- | --- |
| Do earthquakes trace sheets? | **Yes.** Adding fitted sheets to a map of past earthquakes placed later ones better. A test on 2026 earthquakes, written down before we downloaded them, confirmed it. |
| Are the sheets bent? | **Probably.** Bending improved 3D locations in 2024–25 and 2026. Its gain in depth was unclear in 2026, so our full claim did not pass. |
| Are they known structures? | **Mostly.** 210 of 243 sheets lie on slabs already mapped by USGS. None points to an unknown structure. |
| Do larger sheets guide smaller ones? | **Not measurably.** |
| Do the sheets really cross? | **Not shown.** Crossings seldom reappear in a separate fit. Most in the first model lie near 10 km, a default depth. |
| Do bends and crossings help say where? | **Barely, if at all.** A map of past earthquakes already holds nearly all the information. |
| Do they help say when? | **No.** They add nothing to a standard aftershock model. |
| Can we forecast the next earthquakes? | **Only as odds.** Folds that makoto-learn finds in an eleven-dimensional description of recent activity improve on the standard aftershock model a little. Sheets add nothing there. The size of the next one stays unpredictable. |
| Do sheets help say how deep? | **A little.** They improve depth forecasts for earthquakes that do not follow others, in every year since 2002. We will test this on 2027. |
| Why did Kamchatka lead the first result? | One 2025 sequence struck where the first baseline remembered little activity. Leaving it out removes the gain, and a longer memory cuts it by two thirds. |
| What about Antarctica? | Station coverage explains most of the pattern. Events under one ice stream follow the tides. We found no support for bending stress as a cause of deep events. |

The [findings](docs/findings.md) give numbers, ranges, failed ideas and open
questions. Nobody can name the time, place and size of the next earthquake. The live
[forecast](docs/outlook.md) gives odds, and is no substitute for official warnings
or hazard assessments.

![Fitted density beneath the Tonga region on the globe, with a dashed line from a selected epicenter to its reported depth](docs/tonga.png)

## Look around

Use Node 24 to run the site locally. History and the learned geometry work
offline. The Live card, weekly notice and forecast ask USGS for recent events.
If USGS is unreachable at startup, a dated archive shows the last bundled
forecast.

```sh
npm ci --ignore-scripts
npm run dev
```

One globe shows all three layers. The dates differ because the layers answer
different questions.

- **History.** Filter 2015–2025 by month, depth and magnitude. Select a dot to
  compare its reported depth with the full fitted depth profile at its location.
  Green marks show recent USGS epicenters. **Replay week** shows them in order.
- **Learned geometry.** Scroll or pinch over a place to zoom in, or choose
  **Tonga in 3D**. The globe tilts to reveal fitted concentrations of
  earthquakes at depths of up to 700 km. Drag with one finger to pan.
  Twist two fingers on a touchscreen or on a Mac trackpad in Safari to
  turn around the map center. On a Mac, check **System Settings → Trackpad
  → Scroll & Zoom → Rotate** if twisting has no effect. In any browser,
  slide two fingers sideways to turn, up or down to tilt, or pinch to zoom.
  In Chrome, try [sweeping one finger around the other](#trackpad-twist-in-chrome)
  on the trackpad to turn the globe.
  With a mouse or keyboard, hold **Shift** while dragging or pressing the
  arrow keys to turn and tilt the view.
  You can also use the sliders under **Subsurface**. Three shells of rising
  density are drawn one inside another. Choose one under **Density** to see where
  concentrations merge or separate, or slide **Cut** to slice the near side away
  and look at the density inside. Select a historical event and
  choose **Zoom to this event in 3D** to follow it at its reported depth.
  On a phone, tap the magnitude and depth to reopen the event details.
  The [learned volume](docs/methods.md#learned-volume-on-the-globe) stays fixed
  as you filter the catalog. **Comparison layers** can add independent Slab2
  contours and the first study's curves.
- **Forecast odds.** Red and orange shade the cells containing 90% of expected
  events in the next day, week or month from issue time. Circles summarize
  odds within 300 km. Zoom in to see the live M5+ odds around the center
  of the map. Events can occur elsewhere. The [weekly notice](docs/outlook.md#the-notice-on-the-main-page)
  and [experimental first-week design](docs/soon.md#on-the-website) have
  separate checks.
- **Forecast lab.** [Daily learning](docs/learning.md) updates four weights
  from completed UTC days. Open `#backtest?compare=learning` and move
  the date to inspect each forecast. The learner uses earlier USGS
  epicenters and magnitudes to adapt how much it trusts Makoto's fitted
  3D volume. During 2024–25 it gained 0.0324 nats/event and lost one
  hit against daily activity with fixed weights. The gain depended on
  repeats. The experimental page catches up when reopened and pauses
  before using 2027 reports. The registered forecasts stay separate.
- **[Learning to move 3D patches](docs/warp.md)** tests whether a change
  in the fitted geometry can improve both scores while holding the
  activity and reporting model fixed. In the exploratory 2024–25
  replay, the rule selected on earlier years tied movement off at
  **2,265** hits. A planned comparison omitting two historical error
  maps caught 2,266. A follow-up using just the six shifts learned
  from earlier depth, reporting and activity patterns caught **2,267
  of 2,348** first events away from 10 km and scored **−7.394126**.
  This version keeps the adjusted shape fixed while activity updates
  daily. Its lead emerged after inspection. Both paired ranges include
  zero. Open
  `#backtest?compare=learning&arm=novel&fit=six&ref=off&day=2024-01-19&cell=69575`
  to inspect the gain near Salcha and compare weekly movement.
- **[When to move the fitted geometry](docs/gate.md)** compares the
  changes suggested by two magnitude bands on each patch. On 2,348
  first events away from 10 km, gated 3D caught **2,265** with a mean
  log probability of **−7.394261**. Both scores beat every earlier
  comparison. The new movement-off control caught exactly the same
  events and scored −7.394398. The small log difference is uncertain.
  Open `#backtest?compare=learning&arm=novel&fit=gate&ref=earlier&day=2024-08-26&cell=47683`
  to inspect a gain, a miss and the [earlier audit](docs/motion-audit.md)
  on one globe. The 2024–25 replay is exploratory.
- **[Weekly 3D updates](docs/support.md)** recovered the Azerbaijan miss
  and scored 2,261 hits on 2,348 first events away from 10 km. The
  earlier fixed refit caught one more. Disabling the new geometry updates
  kept every hit and improved mean log from −7.398724 to −7.397030.
  Open `#backtest?compare=learning&arm=novel&fit=support&ref=off&day=2024-01-19&cell=60347`
  for the [Azerbaijan trace](docs/az-trace.md), [rolling audit](docs/rolling-audit.md)
  and paired comparisons on the globe. This 2024–25 replay is exploratory.
- **[First events without 10 km](docs/clean.md)** trains Makoto Learn on
  29,507 earlier reports. Open
  `#backtest?compare=learning&arm=novel&fit=clean&day=2025-05-05&cell=47193`
  to inspect a gain in Mexico. In the exploratory 2024–25 replay, moving
  the fitted patches caught 2,261 of 2,348 first reports at other depths.
  A retrained fixed model caught one more. A calibrated follow-up led on
  mean log probability but caught fewer events. The [earlier audit](docs/clean-audit.md)
  explains why the previous gains depended on exact 10 km reports.
- **[Adaptive field](docs/novel.md)** uses daily M4.0+ activity and
  updates 4,048 fitted 3D patches every 14 days. Open
  `#backtest?compare=learning&arm=novel&fit=joint&first=1&day=2024-05-12&cell=43961`
  to inspect a gain off Colombia. Joint training caught 5,893 of 6,382
  M4.8+ events in the 2024–25 replay and 3,741 of 4,175 first events
  per cell per month. Movement alone added four first-event hits and
  lowered first-event log score. The separate test that reranked
  eligible cells favored joint training on both measures.
- **[Learned response](docs/response.md)** learns a shape change for
  each recent epicenter from 65,251 earlier forecast outcomes. Open
  `#backtest?compare=learning&arm=response&day=2025-06-14&cell=14804` to inspect
  all four extra hits over the retrained fixed shape. They share one
  cell and one date. The 2024–25 replay caught 5,852 of 6,382 events,
  six more than fixed weights, with a mean log score of −7.280970. Disabling
  the shape step at forecast time tied the hits.
- **[Evolving 3D](docs/deform.md)** updates the fitted shapes from
  location errors each Monday. Open
  `#backtest?compare=learning&arm=flex&day=2026-10-03` and select the
  rank change. Hold the shapes fixed to compare the same local rates.
  In 2024–25 shape alone improved mean log score by 0.000057 nats/event
  and changed no hits. Two of three extra hits in the 2026 replay came
  from the cutoff moving elsewhere.
- **Fixed replay.** [Stable 3D](docs/stable.md) learns from the errors of
  earlier two-year forecasts and compares fitted depths at two scales.
  It caught 5,700 of 6,382 earthquakes in the top 5% of Earth. Combined
  caught 13 more. Stable beat all 49 earlier maps on mean log probability
  and 30 on both scores. Muting the new geometry terms tied hits and
  slightly improved log score. Open `#backtest` for this exploratory replay.
- **Directional features.** [Residual 3D](docs/residual.md) uses Makoto Learn to
  correct the Combined forecast using activity, depth and fitted 3D
  geometry. It caught 5,710 of 6,382 earthquakes, three fewer than
  Combined, and improved mean log probability by 0.000465 nats/event.
  It beat 35 of 41 earlier forecasts on both scores. Neither difference
  from Combined was clear. Open `#backtest?compare=residual` for that replay
  or `#backtest?compare=transport` for the [direction check](docs/direction-diagnosis.md).
- **Activity and repeats.** [Frontier](docs/frontier.md) caught 5,712.
  A single Kamchatka cell cost it more log probability than the entire
  net loss to Combined. Open `#backtest?compare=frontier-initial` for
  that comparison or `#backtest?compare=leaders` for the earlier leaders.
- **Local weighting.** [Makoto's local mixture](docs/mixture.md) learns how much
  weight to give activity, depth statistics and Density 3D in each cell.
  It caught 5,655 of 6,382 events, 70 more than history and 26 fewer than
  its matched 30 km control. Removing the 3D map gave six more hits and
  a slightly better log score. This replay is exploratory. Open
  `#backtest?compare=mix&weight=on` to map the largest weights or
  `#backtest/us7000patf?compare=mix-fixed` to inspect 27 misses near Amorgós.
- **Density study.** [Density 3D](docs/density.md) learns from recurring
  activity, local depths and 4,048 fitted components. It caught 5,652
  of 6,382 events, 67 more than original history and 29 fewer than its
  matched 30 km control. The fitted surfaces added no clear skill over depth
  summaries alone. Open `#backtest/us7000patf?compare=density-fixed` to
  inspect a cell near Amorgós that accounted for 27 misses.
- **Earlier weighting study.** [Adaptive 3D](docs/trust.md) learns how much of a 3D
  adjustment to apply to history in each cell. It improved the log score
  over history and the separately trained 30 km control. It caught 5,573
  of 6,382 epicenters in the top 5% of Earth, against 5,585 and 5,582
  respectively. The replay is exploratory. Open `#backtest?weight=on` to
  map the weights and select any event to see the reasons. Open
  `#backtest?compare=ungated&case=kamchatka&weight=on` for the
  [Kamchatka diagnosis](docs/kamchatka-diagnosis.md). The
  [Direct 3D fit](docs/direct.md), [earlier search](docs/discovery.md)
  and [first fit](docs/footprint.md) remain on the same globe.
- **Research follow-up.** [Activity on connected structures](docs/network.md)
  raised the 2024–25 hit count to 5,700. Richer activity history alone
  caught 5,699 and the new 30 km control caught 5,710. A separate depth
  correction caught 5,713, but its three-hit lead disappeared when counting
  one event per cell per month. These experiments are separate from the globe.
- **[Matched depth comparison](docs/robust.md).** With the same learning
  budget and forecasts made from earlier years, reported depths caught
  5,703 events, history caught 5,691 and fixed depth caught 5,701.
  Reported depths lost to both in 2024 and failed the consistency test
  across areas. Seven of nine regional depth shuffles caught more events.

**Findings** and **Data** open over the globe. Links such as `#backtest`, `#live`,
`#lab/japan`, `#findings/kamchatka`, `#antarctica`, `#tonga` and `#results`
open the relevant controls, location or study directly.

### Trackpad twist in Chrome

Zoom in or choose **Tonga in 3D**. With the pointer over the globe, place
one finger above the other on the trackpad. Hold the lower finger still
and sweep the upper one left or right in a small arc. Keep the distance
between them steady to avoid zooming. No setup is needed.

Chrome reports [scroll movement](https://github.com/chromium/chromium/blob/main/third_party/blink/renderer/core/events/wheel_event.idl)
without a trackpad twist angle. The globe follows the curve when it can.
If a small arc comes through as a sideways slide, the first pixel turns
the view about 1°. The direction then follows your scroll settings.
If the globe stays still, start with a short sideways slide using both
fingers, then curve one around the other without lifting. For exact 1°
steps, focus **Turn** and press ← or →.

To customize the direction and sensitivity of sideways sweeps, choose
**Subsurface → Tune trackpad**. With the pointer over the globe, sweep
the upper finger clockwise from 12 to 1 o’clock and lift both. The browser
saves just that setting locally. **Reset trackpad** restores the default.

## How it works

Each sheet has a position, a tilt, a bend and a thickness. The model finds the
mixture of sheets that makes recorded locations most probable, and
[makoto-learn](https://github.com/soramitsu/makoto/tree/master/crates/makoto-learn)
fits the bends. We then score the sheets on later earthquakes, against a map of
past activity, and compare them with evidence they never saw.

Earthquake catalogs often assign a default depth such as 10 km when they cannot
measure one. Those depths draw false layers, so the revised model leaves them out.

[Methods](docs/methods.md) defines every equation. The
[first model](docs/first-model.md) and [first study](docs/occurrence.md) remain
available, with frozen outputs in [baselines/v1](baselines/v1).

## Reproduce it

Checks run offline with Node 24 and Python 3.

```sh
python3 scripts/catalog.py
python3 -m unittest discover -s scripts
npm test
npm run build
```

Refitting also needs Git with SHA-256 support and Rust 1.94 or newer. All
random seeds are fixed.

```sh
npm run fit
npm run experiments
```

`npm run fit` repeats the first model. `npm run experiments` repeats the
revised studies, which can take a few hours, and writes one JSON file for each.
To run one, name it: `sh scripts/experiments.sh depths`. To rebuild the input
tables from their public sources, run `npm run data`.

`npm run outlook` refits the live forecast and replays 2026 through it, in about
20 minutes.

The 2026 test ran once under a protocol fixed beforehand. A
[second protocol](research/protocol-2027.json), frozen in December 2026, will test
the depth forecast on 2027 earthquakes. A [third](research/protocol-outlook-2027.json),
frozen the same month, asks whether the live forecast beats the standard aftershock
model that year. A [fourth](research/protocol-next-2027.json), also frozen that month, asks
whether a [new design](docs/next.md) beats the live forecast. A
[fifth](research/protocol-soon-2027.json), frozen that month too, asks whether the
[first-week design](docs/soon.md) beats that new design. Check all five with
`npm run confirm:check`.

| Path | Contents |
| --- | --- |
| [data](data) | Input tables, sources, licenses and digests |
| [model](model) | First model, in Rust |
| [research/patches](research/patches) | Reusable curved-sheet fitting, independent of earthquakes |
| [research/atlas](research/atlas) | Experiments |
| [research/outlook](research/outlook) | Live forecast model and its tests |
| [research/next](research/next) | [Experiments](docs/next.md) toward a better forecast |
| [research/latent](research/latent) | [Test](docs/latent.md) of learned latent features in the forecast |
| [research/sky](research/sky) | [Test](docs/sky.md) of the Sun, tides and orbits in the forecast |
| [research/loading](research/loading) | [Timing study](docs/loading.md) of Earth’s ringing, tides and weather, with [ocean loading, thermal expansion and pore pressure](docs/coupled.md) |
| [Ocean loading in other years](docs/ocean-loading.md) | Repeat the ocean timing test on 6,696 earthquakes and compare depths, coast distances and fault mechanisms |
| [Ocean stress at depth](docs/reversal.md) | Test the apparent sign reversal with bathymetry, layered elasticity and fluid diffusion |
| [Depth or location?](docs/slab-loading.md) | Compare the same places and depths with Slab2 geometry, stiffness contrasts and local stress directions |
| [Tectonic history and ocean timing](docs/loading-cycle.md) | Test whether prior stress regimes and local recurrence explain changes across years in the same places |
| [GPS strain and ocean timing](docs/geodesy.md) | Compare the same 17 locations with GPS displacement, plate coupling and slow-slip records |
| [Historical strain at the eleven locations](docs/transfer.md) | Reconstruct stress changes from earlier earthquakes and check historical surveys and seafloor motion against the ocean timing reversal |
| [Fault friction and ocean timing](docs/state.md) | Test how healing, evolving pore pressure and aseismic creep affect tidal timing at the same eleven locations |
| [Heat and water in subducting slabs](docs/petrology.md) | Test mineral dehydration, temperature-dependent creep and thermal runaway against the same timing reversal |
| [Changing fault populations](docs/receivers.md) | Hold locations and mechanisms fixed, match earthquakes across eras and separate four tidal contributions |
| [M2 phase and timing](docs/m2.md) | Compare lunar tidal phase, concentration and delays across eras in the same eleven locations |
| [Fault pressure and tidal frequency](docs/hydraulics.md) | Test whether permeability, drainage and changing effective compression account for the M2 reversal and the other three tides |
| [Spring–neap interactions](docs/beats.md) | Separate M2–S2 interference from nonlinear fault response and test whether either explains the reversal |
| [Opposing tides in a larger sample](docs/opposition.md) | Compare 553 earthquakes at the same eleven locations and isolate the 341 added events |
| [Tidal stress rate and direction](docs/stress-rate.md) | Test whether rising stress and shear relative to slip explain the larger M2 reversal during opposition |
| [Magnitude and effective normal stress](docs/magnitude.md) | Compare the M2 reversal after accounting for fault orientation, location, depth and earthquake magnitude |
| [Earthquake sequences and opposing tides](docs/clusters.md) | Test the M2 reversal with a rolling aftershock model, linked sequences and smaller nearby earthquakes |
| [Smaller earthquakes and historical reporting](docs/m4.md) | Separate changes in M4.0–4.7 reporting from local fault activity in the eleven-cell tidal comparison |
| [Seven earthquakes during opposing tides](docs/seven.md) | Examine the individual mechanisms, slab positions and prior stress changes behind the M2 phase comparison |
| [Down-dip extension on other slabs](docs/downdip.md) | Test the seven-case pattern in distant slab systems and check the influence of 2016 |
| [Two cells at 127° E](docs/east.md) | Compare local ocean resonance, 3D stress transmission and station records for the five nearby sequences |
| [research/soon](research/soon) | [Experiments](docs/soon.md) toward a better forecast for the first week |
| [research/first-week](research/first-week) | Writes that design in the form the site reads |
| [research/transfer](research/transfer) | [Static maps and active sequences](docs/transfer.md) with smaller-event pretraining and 999 depth shuffles |
| [research/transport](research/transport) | [Oriented geometry and earthquake displacement](docs/transport.md) on static maps and active sequences with 999 retrained depth shuffles |
| [research/partition](research/partition) | [Regional and local probabilities](docs/partition.md) with separate distance and direction fits and 999 retrained depth shuffles |
| [research/boundary](research/boundary) | [Cluster weighting and geometry near the 5% cutoff](docs/boundary.md) with fixed distance probabilities for the direction test and 999 matched depth shuffles |
| [research/reliability](research/reliability) | [Learning when to use geometry](docs/reliability.md) with annual validation, conditional distance and direction, neighbor transfer, and two sets of 999 depth shuffles |
| [research/contrastive](research/contrastive) | [What finer depth geometry adds](docs/contrastive.md) with shared reliability, location-specific surfaces, separate quiet and clustered rates, and both sets of 999 shuffles |
| [research/replication](research/replication) | [Can fine depth geometry win on both location tasks?](docs/replication.md) Competing follow-ups, directional stability, companion destinations and training against independent depth permutations |
| [research/consistency](research/consistency) | [Does fine depth geometry win year after year?](research/consistency/README.md) The same models on ten earlier years, and why counting beaten shuffles overstates certainty |
| [public/data](public/data) | Published results, also used by the site |
| [src](src) | Website, in TypeScript |

## Publish a copy

In your fork's **Settings → Pages**, choose **GitHub Actions** as the source. The
[workflow](.github/workflows/pages.yml) tests, builds and publishes the site
from the default branch. It works from any project URL and needs no server or
keys.

## Contribute

Failed replications are as useful as new results. Start with
[CONTRIBUTING.md](CONTRIBUTING.md).

## Credits

Code is [Apache 2.0](LICENSE). Earthquakes come from
[USGS ComCat](https://doi.org/10.5066/F7MS3QZH) and its contributing networks.
[The data page](data/README.md) lists every source and its terms. Display layers
use [NOAA NCEI ETOPO 2022](public/earth/README.md) and
[Peter Bird's PB2002 boundaries](public/plates/README.md) via Hugo Ahlenius,
Nordpil and csterling under
[ODC-By 1.0](https://opendatacommons.org/licenses/by/1-0/).
The interface and map labels use the [Sora 2.100 variable webfont](https://github.com/sora-xor/sora-font/blob/8ac36e43b0010acb2f1b2e7cb57442d0cfbee528/fonts/woff2/Sora%5Bwght%5D.woff2),
bundled locally as [Sora.woff2](src/fonts/Sora.woff2).
See [third-party licenses](public/licenses/) for Sora, IBM Plex Mono and Lucide.
