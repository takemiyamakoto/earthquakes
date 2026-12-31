# Working on Seismic Atlas

This public project explores whether earthquake locations and reported depths
trace a hierarchy of curved subsurface sheets. We also test whether curvature
and crossing proximity help explain where and when later events occur. Preserve the
distinction between measured catalog values, fitted geometry and geological
hypotheses. Neither the model nor a visualization establishes physical causes,
a unique fault surface, hazard or future event times.

## Project map

- `data/catalog.csv` and `data/catalog.meta.json` are the fixed USGS ComCat input
  and acquisition record. `scripts/catalog.py` verifies them offline by default.
- `model/` is the Rust analysis. `geometry.rs` fits nested spherical groups and
  constructs local coordinates. `plane.rs` and `surface.rs` call the pinned
  makoto-learn affine search on linear and lifted quadratic features.
  `surface.rs` handles the optional latent pair of sheets. `main.rs` manages
  time splitting, grouping, scoring and export.
- `scripts/setup-makoto.sh` fetches the pinned public Makoto source into the
  ignored `.deps/makoto`. No sibling checkout or locally modified compiler is
  needed. A pin change requires reviewing the API, rerunning tests, regenerating
  the fit and explaining differences in results.
- `public/data/model.json` holds the depth fits. `early.json` contains two
  earlier geometry fits. `scripts/occurrence.mjs` uses them to generate
  `occurrence.json`. Commit all three outputs with relevant source, catalog
  and lockfile changes. Keep normal site builds independent of Rust,
  network data sources, private paths, API keys and external services.
- `src/catalog.ts` mirrors projection, routing and prediction in the browser.
  `globe.ts` and `earth.ts` render the map. `filters.ts` handles the histogram
  and sliders. `sections.ts` shows the fitted geometry.
  `src/manifolds.ts` supplies the same analytic geometry to the browser and
  occurrence script. `curvature-map.ts` is a display raster only. `results.ts`
  shows the score comparisons and controls the study overlays.
- `baselines/v1/` holds the first study's outputs with checksums. Never edit it.
- `research/` is a second Rust workspace. `patches/` fits mixtures of curved
  sheets in Earth-centered coordinates and knows nothing about earthquakes.
  `atlas/` runs the experiments: `depths`, `structures`, `places`, `sequences`,
  `forecast`, `synthetic`, `antarctica` and `confirm`. Each writes one file in
  `public/data/`. Fits are cached in the ignored `.cache/worlds/`. Delete it
  after changing how patches are fitted.
- `scripts/sources.py` downloads third-party inputs with recorded digests,
  `derive.py` turns them into the committed tables in `data/`, and
  `observability.py`, `web.py` and `diagnose.mjs` write browser files.
  `scripts/experiments.sh` reruns every study.
- `research/protocol.json` and its lock describe the 2026 test, run once by
  `scripts/confirm.py`. The lock records a digest of the protocol, research code
  and training data. `confirm.py check` fails if the protocol, reserved events
  or verdicts change, and lists any code that has moved on since.
- `research/protocol-2027.json` tests the depth forecast in `forecast.rs`, through
  `scripts/confirm_2027.py`. The project owner approved it and it was frozen in
  December 2026. Never edit it, its lock or `forecast-2027.json`, and never look
  at the depths of 2027 earthquakes before the run date. The `#live` page and the
  Explorer's Live card may show their epicenters and magnitudes, because both read
  them through `feed.ts`, which discards depth on arrival. Never link either to USGS
  event pages, which show depth. Never use what they show to change a 2027 test,
  and never download 2027 earthquakes for analysis before the run date.
- `research/outlook/` is a third Rust workspace, separate so that the frozen 2027
  code stays untouched. It includes atlas modules by path and must never edit
  them. It refits ETAS as a forecast issued ahead of time, asks makoto-learn for
  creases in an eleven-dimensional space, and writes `outlook.json`,
  `outlook-model.json` and `outlook-maps.bin`. ETAS fits are cached in
  `.cache/outlook/`. `scripts/replay.mjs` then runs 2026 through the website's own
  code. `npm run outlook` does both. See [docs/outlook.md](docs/outlook.md).
- `research/protocol-outlook-2027.json` tests the live forecast on 2027, through
  `scripts/confirm_outlook_2027.py` and `scripts/score_outlook.mjs`. The project
  owner approved it and it was frozen in December 2026. Never edit the protocol, its
  lock, `outlook-flat-2027.json`, or the model it tests
  (`outlook-model.json`, `outlook-maps.bin` and `outlook-replay.json` in
  `public/data/`), so don't run `npm run outlook` in this checkout. The run drops
  depth before it saves or prints anything. Keep it that way, because the depth test
  may not have run yet. `cargo run --release --locked --manifest-path
  research/outlook/Cargo.toml -- past` rebuilds the model as it stood before each
  past window, and `node scripts/score_outlook.mjs past` scores each year since 2000
  into `outlook-years.json`.
- `globe.ts` runs one animation loop that stops when nothing moves. `sphere.ts` draws
  stars, Earth and earthquake dots with WebGL 2, and `earth.ts` is the software
  renderer for browsers without it. Keep both working. `sun.ts` places the night side.
  `ellipsoid.ts` holds Earth's shape for all of them. Points on the unit sphere are
  directions of up at a geodetic latitude, so pass them through `onEarth` or `screen`
  to draw them, and never scale them toward the center for depth. Its shader functions
  repeat its TypeScript ones, so change both together.
  `voxels.ts` packs the sampled density and `shells.ts` draws it by ray marching.
  Their interpolation and local coordinates are also repeated in the shader and in
  the dots of `sphere.ts`. `rock.ts` draws one level as a mesh without WebGL 2.
  Skip motion when the reader prefers less.
- In 3D, scrolling always zooms, dragging turns and Shift swaps turning for moving.
  Don't make one input mean different things at different zooms, or guess the device from
  its scroll events. Every gesture in `globe.ts` holds an `anchor`, a point with a depth
  that stays put on the page, and `centerOn` in `subsurface.ts` solves for the view.
  `strike` in `voxels.ts` finds the shell under the pointer with the shader's arithmetic,
  so change both together. `npm run check:card` drives these controls in Chrome.
- `src/realtime.ts` asks the USGS summary feed for the past week once a minute.
  `now.ts` shows it in the Live card and `pulses.ts` on the globe. The Explorer must
  work without an answer, and the card must say when USGS does not give one.
- `src/signals.ts` draws the globe's other moving marks: places with raised odds, surface
  waves at 3.8 km/s, random draws from the forecast and the 24-hour dial. Each stands for
  something measured or computed, so don't add motion there for decoration. Green means
  recorded, red and orange mean odds. Labels never cover each other. `motion.ts` holds the
  interface's small animations and `calm`, which says whether the reader prefers less.
- `research/next/` is a fourth Rust workspace, for experiments that try to beat the
  live forecast. It reads atlas and outlook modules by path and must never edit them.
  `next dev <days>` scores ideas on 2000-2013. `next final <days>` scores the chosen
  design through 2026 and writes `research/next/results/`. It needs the models that
  `outlook past` leaves in `.cache/outlook/windows`, and keeps slow steps in
  `.cache/next/`. Bump `VERSION` in `trial.rs` after changing how a step works. The
  website does not use any of it. See [docs/next.md](docs/next.md).
- `research/protocol-next-2027.json` tests that design against the live forecast in 2027,
  through `scripts/confirm_next_2027.py` and `scripts/score_next.mjs`. The project owner
  approved it and it was frozen in December 2026. Never edit the protocol, its lock or the
  forecast in `research/next/2027/`, so don't run `next freeze` in this checkout: it writes
  over that folder. `rehearse` runs every step on 2026. The run drops depth before it
  saves or prints anything. Keep it that way, because the depth test may not have run yet.
- `research/sky/` is a fifth Rust workspace, for signals from outside the Earth: the Sun's
  activity, the magnetic field, tides, rotation and orbits. It reads atlas, outlook and next
  modules by path and must never edit them. `scripts/sky.py` fetches the measured records,
  apart from `sources.py`, whose digest the 2027 locks record. `data/sky.csv` leaves out
  the sunspot number and Dst, whose terms bar commercial use. The study reads the full table
  in the ignored `.cache/sources/sky/`. `sky dev <days>` scores 2000-2013 from the rows in
  `.cache/next`. `sky final` opens later years and has been run once, so they are no longer
  held back for these signals. Signals and forests are kept in `.cache/sky/`. No signal
  passed. `sky lags <days>` scans delays on 2000-2013 only, and none passed either, nor did
  storms by place or the Earth's main field (`sky lags <days> storms` and `field`). See
  [docs/sky.md](docs/sky.md).
- `research/soon/` is a sixth Rust workspace, for the forecast's first week. It reads atlas
  and outlook modules by path and must never edit them. It reads the cells, fits and forests
  that `research/next` left in `.cache/next` and never writes there. `scripts/small.py`
  fetches M4.0+ earthquakes since 1990 and M4.8+ of 1973-1989, apart from `sources.py`,
  whose digest the 2027 locks record, and writes two tables to the ignored `.cache/soon/`.
  `soon dev <days>` and `soon mix <days>` score 2000-2013. `soon final <days>` scored one
  design through 2026 and has been run once, so later years are no longer held back for
  it, and it refuses to write over `research/soon/results/`. Slow steps are kept in
  `.cache/soon/` by name, so a changed variant needs a new name. The website offers
  the frozen design as an experimental choice, through `research/first-week/`. See
  [docs/soon.md](docs/soon.md). The seven `research/soon-*` folders beside it are the scratch
  copies in which single experiments ran, kept as a record with their notes. Nothing builds
  on them, and CI does not test them.
- `research/protocol-soon-2027.json` tests that design against the earlier design and the
  live forecast in 2027, through `scripts/confirm_soon_2027.py` and
  `scripts/score_soon.mjs`. The project owner approved it and it was frozen in December
  2026. Never edit the protocol, its lock or the forecast in `research/soon/2027/`, which
  holds the smaller and older earthquakes that it reads. Don't run `soon freeze`: it fitted
  that forecast, and refuses to run now that the lock exists. `rehearse` runs every step on
  2026, from the forecast as it stood before that year in `.cache/soon/2026/`. The run drops
  depth before it saves or prints anything. Keep it that way, because the depth test may
  not have run yet.
- `research/late/` is a Rust workspace of its own, for reports that reach USGS late. It reads
  atlas, outlook, next and soon modules by path and must never edit them. *Aware* is the
  first-week design with the aftershocks that should be on record multiplied by the share that
  should be listed by then. `late dev <days>` scores 2000-2013. `late final 1` scored 2014-2026
  and has been run once, so those years are no longer held back for it. `lock.json` records
  what that scoring depended on: never edit a file it names, and keep `lock.py check` at "all as
  locked" where the ignored tables in `.cache/late/delays` are present. See its
  [README](research/late/README.md).
- `research/protocol-late-2027.json` tests *aware* against the first-week design, the earlier
  design and the live forecast in 2027, on reports as USGS listed them, through
  `scripts/confirm_late_2027.py`, `scripts/score_late.mjs` and `research/late/src/bin/issue.rs`.
  The project owner approved it and it was frozen in December 2026. Never edit the protocol,
  its lock, `shares.json` or `ledger.json` in `research/late/2027/`, or the forecasts in
  `research/soon/2027/` and `research/next/2027/`, which it reads. `rehearse` runs every step on
  2026, from tables in `.cache`. The run starts on March 1, 2028 at the earliest and asks USGS
  for the listing history of about 21,000 reports, one at a time, which takes about seven hours.
  The run drops depth before it saves or prints anything. Keep it that way, because the depth
  test may not have run yet.
- `research/latent/` is a seventh Rust workspace, for features that a small neural net
  learns from the raw past. It reads atlas, outlook and next modules by path and must never
  edit them. It reads the rows and forests that `research/next` left in `.cache/next` and
  never writes there. `latent dev <days>` scores 2000-2013. `latent final <days>` scored one
  design through 2026, so later years are no longer held back for it. Slow steps are kept in
  `.cache/latent/`. Bump `VERSION` in `trial.rs` after changing how a net is fitted. Printed
  scores are in `research/latent/results/`. The gain was tiny, and the website does not use
  any of it. See [docs/latent.md](docs/latent.md).
- `src/live.ts` is the `#live` view. `feed.ts` asks USGS for recent earthquakes
  and discards their depth, and `outlook.ts` mirrors the Rust forecast. Keep the
  two in step. This is the only view that needs the network, and it must say so
  when USGS does not answer. Always show chances with their caveat, on short screens too.
- `src/source.ts` runs that forecast in `ahead.worker.ts` for both the `#live` view and the
  Explorer's Live card, so that they name the same places. `ahead.ts` holds the plain
  functions behind it: which places stand above their quiet level, what was recorded there,
  and how chances read. Say "raised odds", never "threat", "risk" or "warning".
- `src/notice.ts` names places on the main page whose 7-day chance of an M5+ is at
  least 80%, from the same `source.ts`. A place that already has a red circle gets no second
  outline. `scripts/notice.mjs` measures how such odds fared since 2000 and writes
  `public/data/notice.json`, which the card quotes. Call them odds, never alerts or
  predictions, and keep the missed M7+ count on the card. Do not add M6+ chances: those
  stated above a half came true too seldom.
- `src/first-week.ts` runs the frozen first-week design in the browser, as an experimental
  choice on the Forecast page. The live forecast stays the default, and the Explorer reads
  only that. `experiment.ts` loads it on demand and asks USGS for M4.0+ earthquakes, without
  depth. `first-week.worker.ts` runs it. It mirrors `research/soon`, so keep the two in step.
  `research/first-week/` is a small Rust crate that reads soon, atlas and outlook modules by
  path, must never edit them, and writes `public/data/first-week*`. It fits nothing.
  `scripts/check-first-week.mjs` compares the browser with the frozen code cell by cell, and
  `scripts/replay-first-week.mjs` replays 2026 through the page's own code. See the end of
  [docs/soon.md](docs/soon.md).
- There is one 3D globe. `#tonga`, `#lab/<region>` and `#antarctica` fly it to a
  place, and so do the region menu and the **Tonga** button. Don't give a place its
  own page, tab or renderer. `src/findings.ts` with `story.ts` is the view behind
  `#findings`, which opens over the globe. `patches.ts` holds the sheet geometry,
  `charts.ts` the charts and `overlays.ts` the globe layers. Nothing opens
  `antarctica.ts` any more. It is the earlier flat polar map.
- `public/earth/` and `public/plates/` contain display data with separate
  provenance and terms. Keep credits visible in the Data dialog.

## Local workflow

Use Node 24, Python 3 and, for refitting, Git with SHA-256 support and Rust
1.94 or newer. Run these commands from the repository root.

```sh
npm ci --ignore-scripts
python3 scripts/catalog.py
python3 -m unittest discover -s scripts
npm test
npm run build
npm run dev
```

For model changes, run the following before the JavaScript tests.

```sh
sh scripts/setup-makoto.sh
cargo fmt --check --manifest-path model/Cargo.toml
cargo test --release --locked --manifest-path model/Cargo.toml
cargo clippy --release --locked --manifest-path model/Cargo.toml --all-targets -- -D warnings
npm run fit
```

Review the generated diff and report held-out counts and errors against both
global and within-group median baselines. Check sensitivity to the many depths
reported at exactly 10 km. Never train, choose centers or tune a new method on
the designated holdout. If iterating after inspecting those results, label the
comparison exploratory and reserve new data for confirmation. Keep location
routing independent of the event's depth. Cover sign, units, clipping,
antimeridian geometry and small groups in tests.

For depth, use the through-2023 fit and score the pooled quadratic. Never
choose a sheet by comparing it to a held-out depth. The occurrence experiment
freezes geometry through 2020, estimates coefficients on 2021–2023 and scores
2024–2025. Use cell centers, include empty cells, freeze both months' lagged
activity before each pair, and keep counts identical across geometry variants.
Report the matched baseline, block resampling ranges and sensitivity to
clustered activity. Treat region exclusions chosen after inspection as
descriptive. See [docs/occurrence.md](docs/occurrence.md).

### The revised model

`docs/methods.md` defines every equation and score. External geology (Slab2,
mechanisms, plate boundaries, mantle models) never enters a geometry fit. It is
reserved for comparison. Exclude default depths from fits with `pinned`, and
keep the Python, Rust and TypeScript versions of that rule in step.

**Changing the revised model.** The 2026 result belongs to the frozen code.
Never edit `protocol.json`, its lock, `data/confirm-2026.csv` or
`confirmation.json`. Treat 2026 as inspected from now on. To confirm a new
version, write a second protocol for data no one has examined.

Run the checks for this workspace with

```sh
(cd research && cargo fmt --check)
cargo clippy --release --locked --workspace --all-targets --manifest-path research/Cargo.toml -- -D warnings
cargo test --release --locked --workspace --manifest-path research/Cargo.toml
```

Do the same in `research/outlook/`. Leave out `--all` from `cargo fmt`, because it
also reaches Makoto, which does not follow rustfmt. Running it without `--check`
rewrites `.deps/makoto`, and `setup-makoto.sh` then stops.

Refresh the catalog only when updating the data intentionally. Use
`python3 scripts/catalog.py --refresh`, review source changes, refit, and update
the README, source notes and UI statistics. The UI uses the 2015–2025 interval
and M4.8 threshold. Review those constants if changing the study window.

## Website and contributions

Use relative asset paths so a fork can run under its GitHub Pages project
directory. Test the production build at a non-root path. Check desktop and
phone layouts, keyboard navigation, globe rotation, layer controls, month and
depth filters, an event link, hierarchy switching and the 3D view. Check the
`#tonga`, `#results`, `#kamchatka`, `#model`, `#data`, `#lab/tonga`,
`#antarctica`, `#live` and `#findings/where` entry points, the exact-10 km switch, and
exiting the study. After changing the Live card or the notice, run
`npm run check:card` on a fresh build. It opens the site in Chrome with made-up
earthquakes, turns the screen and fails USGS. Exercise empty filters and groups where the baseline wins. Keep scientific caveats close
to the results. Prefer reproducible examples with coordinates, time ranges and
sample counts when discussing a discovery.
