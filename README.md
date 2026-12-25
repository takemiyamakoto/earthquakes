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

![Fitted sheets and the independent Slab2 surface beneath Tonga](docs/tonga.png)

## Look around

You need Node 24 to run the site yourself. It works from the files in this
repository. Only the Live card, the high odds notice and the Forecast page use the
network, to ask USGS for recent earthquakes. Everything else works offline.

```sh
npm ci --ignore-scripts
npm run dev
```

- **Explorer.** Spin the globe, filter by time, depth and magnitude, and play the
  sequence. Green marks show what USGS recorded in the past week, checked every minute.
  Beams stand on those of M4.5 and above, and those from the past day pulse. A green ring
  crosses the globe at the true speed of surface waves, which need about 88 minutes to
  reach the far side. Red circles mark where the forecast stands well above its quiet
  level. The **Live** card says how far, and what was recorded there. **Fly to each**
  visits them, and **Replay the week** plays seven days in 30 seconds. Shading shows
  where it is night now. Turn on **See-through Earth** to see deep earthquakes, or
  choose a **Map fill** to see how well each region is recorded. **High odds this week**
  names places with at least an 80% chance of an M5+ in the next 7 days. These are odds,
  not warnings: [how such odds fared](docs/outlook.md#the-notice-on-the-main-page).
- **Forecast.** See where earthquakes of M5, M6 or M7 and above are most likely in
  the next day, week or month, from live USGS data. Flickers are random draws from the
  forecast, so they gather where chances are higher. Compare last week's forecast with
  what happened. Choose **First-week design** to try an
  [experimental forecast](docs/soon.md#on-the-website) that also learns from earthquakes
  down to M4.0.
- **Regions.** Rotate Tonga, Japan, Indonesia, Kamchatka, Mariana or the Andes.
  Color the sheets by curvature, dip or uncertainty, cut the volume open, and
  compare with USGS Slab2. **Copy link** saves the exact view.
- **Antarctica.** Compare events with bedrock, mantle temperature and the
  stations that recorded them.
- **Findings.** Read the results with charts, tables and plain explanations of
  the math.

Links such as `#live`, `#lab/japan?color=dip`, `#findings/kamchatka`, `#antarctica`,
`#tonga` and `#results` open a view directly.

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
