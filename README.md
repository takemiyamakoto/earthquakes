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
  You can also use the sliders under **Subsurface**. Change the density level to
  see where concentrations merge or separate. Select a historical event and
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
- **2024–25 test.** Inspect the [forecast-trained geometry](docs/discovery.md)
  and every hit and miss on the same globe. The highest-ranked 5% of Earth
  captured 5,570 of 6,382 M4.8+ epicenters, compared with 5,533 for the
  [first fit](docs/footprint.md) and 5,585 for history alone. Select an event
  to see how the five inputs changed its cell's probability. Compare the
  3D volumes in place with `#backtest?compare=original&cut=tonga`.

**Findings** and **Data** open over the globe. Links such as `#backtest`, `#live`,
`#lab/japan`, `#findings/kamchatka`, `#antarctica`, `#tonga` and `#results`
open the relevant controls, location or study directly.

### Trackpad twist in Chrome

Zoom in or choose **Tonga in 3D**. With the pointer over the globe, slide
both fingers slightly, then hold one still and curve the other around it
without lifting. Keep the distance between your fingers steady to avoid
zooming. Lift both fingers before sliding up or down to tilt.

Chrome doesn't provide the [angle of a trackpad twist](https://developer.mozilla.org/en-US/docs/Web/API/GestureEvent).
The globe estimates the turn from the curve of the reported scroll movement,
allowing for rounded steps and display scaling. Small arcs can look straight.
If that happens, use **Subsurface → Tune trackpad**. Move the pointer back
over the globe, place one finger above the other, and hold the lower one
still. Sweep the upper finger clockwise from 12 to 1 o’clock and lift both.
This sets the direction and sensitivity for mostly horizontal sweeps. The
browser saves just that setting locally. **Reset trackpad** clears it.

Some trackpads send no scroll movement during a twist. Try circling both
fingers together or sliding them sideways. For exact 1° steps, focus **Turn**
and press ← or →. No installation is needed.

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
| [research/soon](research/soon) | [Experiments](docs/soon.md) toward a better forecast for the first week |
| [research/first-week](research/first-week) | Writes that design in the form the site reads |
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
[ODC-By 1.0](https://opendatacommons.org/licenses/by/1-0/). See
[third-party licenses](public/licenses/) for Geist, IBM Plex Mono and Lucide.
