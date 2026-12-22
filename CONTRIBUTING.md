# Contributing

Corrections, failed replications and negative results are as welcome as new
features.

## Set up

You need Node 24 and Python 3. Refitting also needs Git and Rust 1.94 or newer.

```sh
npm ci --ignore-scripts
npm run dev
```

The site and its tests run offline from committed files. See the
[README](README.md) for the full list of commands and [AGENTS.md](AGENTS.md)
for the project map.

## Before you open a pull request

1. Run `npm test`, `python3 -m unittest discover -s scripts` and `npm run build`.
2. If you touched Rust, run `cargo fmt --check`, `cargo clippy -- -D warnings`
   and `cargo test --release` for the crate you changed.
3. If results changed, commit the regenerated JSON with the code and explain
   the difference.
4. Look at the page you changed at phone and desktop sizes.

## Research rules

- **Fit before you score.** Never train, tune or choose centers on events you
  score. Never pick a sheet by looking at the depth it should predict.
- **Say what you have already seen.** Results on inspected years are
  exploratory. Write the test down before downloading data to confirm it.
- **Keep the frozen test frozen.** [The 2026 protocol](research/protocol.json)
  has been run. A changed model needs new data, not a second run.
- **Compare with a strong baseline.** Include past earthquakes, clusters and
  station coverage.
- **Report the sample.** Give coordinates, dates, counts and a range.
- **Separate three things.** Catalog values, fitted geometry and geological
  interpretation should never blur together.
- **Check the license.** Add new inputs to
  [scripts/sources.py](scripts/sources.py) with terms and a citation. Commit
  derived tables only where the terms allow it.

## Good places to start

- Rerun the crossing test with relocated regional catalogs.
- Add per-event location errors to the global fits.
- Test Antarctic events with moment tensors or known source types.
- Improve the first model's comparison in regions where the baseline wins.

By contributing you agree to license your work under
[Apache 2.0](LICENSE).
