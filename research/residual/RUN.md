# Reproduce the second Makoto study

Open [index.html](index.html) in a browser with JavaScript enabled for a
standalone, offline comparison. The [diagnosis](diagnosis/README.md)
and [main methods](METHODS.md) describe the two experiments. The study
does not import or change production website code.

## Prerequisites

Use a checkout that includes this directory and the complete earlier
[showcase](../showcase/README.md), with the original archives. The git
revision by itself does not include all of the local work. The earlier
[preparation notes](../showcase/PREPARE.md) and [replay commands](../showcase/RUN.md)
explain the upstream dependencies and their limitations. The new workspace
reads the same isolated Makoto pin and original Rust modules by path.
Only archived historical data are used. No download, refreeze or live
forecast generation belongs to this study.

Run from the project root. Use Rust 1.95.0, zstd 1.6.0, Python 3.12 and
NumPy 2.2.6 for the original numerical environment, with a populated Cargo
cache. The original machine was ARM macOS. Decimal round trips are
required. Other platforms can differ at tree boundaries and in checksums.
Allow about 3 GB additional disk space for derived census tables as well
as the original showcase cache, compilation and scratch space. The
`ATLAS_THREADS` variable limits jobs. Reduce it for limited RAM.

```sh
set -eu
export ATLAS_THREADS=4 VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1
export PYTHONDONTWRITEBYTECODE=1
(cd research/residual && shasum -a 256 -c PLAN.sha256)
(cd research/residual/diagnosis && shasum -a 256 -c PLAN.sha256 HINGES.sha256)
python3 research/residual/verify_inputs.py
(cd research/residual && cargo fmt --check)
cargo build --release --offline --locked --manifest-path research/residual/Cargo.toml
cargo clippy --release --offline --locked --manifest-path research/residual/Cargo.toml --all-targets -- -D warnings
cargo test --release --offline --locked --manifest-path research/residual/Cargo.toml
python3 -m unittest research.residual.test_decision research.residual.test_independent
python3 -m unittest discover -s research/residual/diagnosis
```

The [648-file manifest](inputs.json) includes the 500 original full-grid
chunks, 126 ledgers and data files, 14 steady maps, six input tables
and two verification records. The first study's release and development
choice are checked before the second run. If bytes differ, resolve the
difference before proceeding. Do not replace the manifest.

## Historical investigation and chronological replay

```sh
python3 research/residual/diagnosis/decompose.py
python3 research/residual/diagnosis/hinges.py develop
python3 research/residual/study.py dev
python3 research/residual/study.py seal
python3 research/residual/study.py dev score
python3 research/residual/study.py replay
python3 research/residual/study.py extension
python3 research/residual/audit.py
python3 research/residual/decision.py
python3 research/residual/explain.py
python3 research/residual/allocation.py
python3 research/residual/delays.py
python3 research/residual/scenes.py
python3 research/residual/tables.py
python3 research/residual/view.py
```

A regular run reuses existing feature tables and fits. To recompute them
as well, prefix the three study commands for dev, replay and extension
with `REBUILD_INPUTS=1 REFIT=1`. The binary refuses to replace mismatched
outputs. To start with a fresh cache use a separate checkout with the
original historical inputs but no `.cache/residual/v1`. The dev command
rebuilds its tables first. The seal verifies [choice.json](results/choice.json)
against the source, previous study, development cache, independent
scores and archived decisions. This requires the original dev cache
or a byte-identical reconstruction. With no existing choice a seal can
only be created before any subsequent forecasts. The existing choice
must stay intact. The historical script evaluates each design from the
original decision and never promotes a favorable extension.

The main runner accepts individual phases such as
`python3 research/residual/study.py replay independent`. The steps are
`build`, `fit`, `independent`, `diagnose` and `score`. The diagnostic
refits only the old features. Its development version is a separate
prerequisite above. The original run parallelized independent horizons
and some checks. The commands here run them in order. The
[future deletion test](audit.py) compiles a temporary copy of the
verified sources plus [audit-only code](audit.rs) against the release
libraries. The temporary executable and extra entry points are never
used in any fit.

## Checking the display

Node 24, Playwright CLI and its installed browser are required only for
browser tests. Set `PLAYWRIGHT_CLI` to the executable if it is outside
PATH. The check starts a local server restricted to the one-page
comparison under a non-root path and closes the browser at the end.

```sh
python3 research/residual/check-view.py
```

## Output keys

* `results/models/<days>/<block>/<part>.json` contains standardization,
  training counts, linear slopes and the objective trace. The extra terms
  run in order CART, Makoto axis, Makoto geometry, Makoto deep. Each has
  two partitions. See [SEARCH.md](SEARCH.md).
* `gains-<days>-<block>.json` records **total** nats over Soon for each
  variant and each population separately. A block starting in 2026 ends
  before 22 December. The issue files record UTC day since the epoch,
  observed count and total paired gain.
* `scores-<period>-<days>.json` reports nats **per event** for comparisons,
  raw scores, calibration bands, misses, subgroups, individual years,
  sectors and resampled ranges. The keys ending in `-only` give the
  contribution to the full-population gain. Within-group rates use the
  separate group denominators. `chosenMinus` and `pairedRange` compare
  the chosen method directly with that row.
* `independent-<period>.json` reconstructs all methods with NumPy,
  compares their scores and checks standardization against training
  histories. [verdict.json](results/verdict.json) contains the gates,
  matched control tests and extension. [examples.json](results/examples.json)
  traces actual learned rules. Individual examples cannot establish skill.

## Performance and packaging

The two daily 2026 component fits, including all search families and
controls, used 77.54 seconds elapsed and 1.75 GiB peak resident memory
on the original shared machine with two threads. This excludes the
creation of input features, production of Soon grids and the separate
global census. The 2026 daily parameter files total 26,323 bytes, and
the entire set of 72 fit files is 955,130 bytes. The timing command
recomputes the fits and checks existing outputs.

```sh
ATLAS_THREADS=2 REFIT=1 /usr/bin/time -l research/residual/target/release/residual fit 1 2026
```

For an independent mobile check with networking disabled, set
`PLAYWRIGHT_MODULE` to the installed Playwright package directory if
it is not on the module search path. Chrome is used by default.
The last command below requires a new ZIP path. The release checker
is independent of Rust, NumPy and the earlier archives.

```sh
node research/residual/check-file.cjs
python3 research/residual/release.py
python3 research/residual/release.py --zip /tmp/Makoto-Residual.zip
```

The package contains this research directory, source, saved fits, score
tables, documentation and the standalone HTML. The original catalog,
baseline grids, feature caches and earlier workspaces are external. Links
to those sources resolve in a complete project checkout. Within the
extracted directory, `python3 release.py` checks the archived files and
regenerates the embedded page in memory for comparison.
