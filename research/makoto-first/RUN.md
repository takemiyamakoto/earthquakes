# Reproduce the fifth study

## Offline record

Open [index.html](index.html) directly in a browser. In the unpacked
folder these commands need Python 3.12 and its standard library.
They verify the compact study record and its embedded numbers without
a network connection.

```sh
python3 -B release.py
python3 -B why/checks.py
python3 -B calibration/review.py
python3 -B adaptive/verify.py
python3 -B audit/checks.py
python3 -B groups/check.py
python3 -B reversal/checks.py
shasum -a 256 -c SHA256SUMS
```

To make a separate copy use `python3 -B release.py --zip ../copy.zip`
with a destination that does not exist. The record includes research
code, the fitted models and controls, plans, choices, diagnostic tables,
tests and demonstration. It excludes compiled programs, intermediate
arrays, upstream research folders and full input catalogs. Cross-study
links require the repository.

## Numerical inputs

A new clone or ZIP alone cannot refit the models. Start from the
repository root with the [fourth study's read-only historical
inputs and outputs](../makoto-horizons/RUN.md). These include all
earlier caches for Soon grids, timing ledgers, past-only probability
curves, archived features, previous rolling predictions, spatial fields,
past exposure and score tapes. The five USGS ComCat tables and spatial
cutoff are the same as in [the reference](../makoto-horizons/spatial.py).
No new catalog or connection is needed. The [previous preparation
instructions](../showcase/PREPARE.md) document the public Makoto
checkout at `34c6addbe54fd512d2ae5daaf1976ceb3d33be471ddd9072ca2253d37d636da5`.
The new [Rust workspace](search/Cargo.toml) reads that copy. Reuse the
existing prior-study binaries for companion analyses.

The reference system used ARM macOS, Python 3.12.16, NumPy 2.2.6,
SciPy 1.15.3, zstd 1.6.0, Apple clang++ 21 with C++17 and Rust
1.95 with cached dependencies. Exact checks can fail across platforms,
BLAS implementations, compiler versions and library configurations.
Use standard Python assertions. Start with a clean import path.
Nothing in this study requires editing earlier files, fetching more
events or regenerating an operational forecast.

```sh
set -e
unset PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1 VECLIB_MAXIMUM_THREADS=1
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
w=research/makoto-first
for d in showcase residual reliability-next makoto-horizons
do
  python3 -B "research/$d/release.py"
done
python3 research/reliability-next/study.py inputs
python3 research/reliability-next/study.py check
python3 research/makoto-horizons/freeze.py check
(cd "$w" && shasum -a 256 -c *.sha256)
(
  cd "$w"/search
  cargo fmt --check
  cargo build --release --locked --offline
  cargo test --release --locked --offline
  cargo clippy --release --locked --offline --all-targets -- -D warnings
)
```

## Main experiment

All new cache paths are under `.cache/makoto-first/v1`. The original
development seal was created once after the development runs. Keep
it and use only the verification command. Existing numerical outputs
must reproduce exactly. Stop to investigate discrepancies in a
scratch directory. The later driver executes the same component
functions with a dependency graph. Each refit requires all earlier
training records. It never uses later spatial fields, labels or
scores to fit that block. The separate extension requires a completed
replay. Default concurrency is four. The study used up to seven
workers, depending on stage.

```sh
mkdir -p .cache/makoto-first/v1
for step in observations history fit evaluate evidence
do
  python3 "$w"/"$step".py dev
done
python3 "$w"/seal.py check
python3 "$w"/pipeline.py replay
python3 "$w"/pipeline.py extension
python3 "$w"/evidence.py verdict
python3 "$w"/deletion.py
python3 "$w"/clean.py
```

The [isolated check](clean.py) copies new source into a temporary
tree, links archived upstream inputs and the already compiled search,
and rebuilds all three spatial histories through 2012, six 2008–11
training tapes, three 2012 fits and the 2012–13 monthly score tape.
The thirteen regenerated files matched exactly. Wall time was 204.12 s
including parallel work on a busy system. The OS reported peak
resident size of 2,567,700,480 bytes. That is not the sum across
workers. Search and scoring are deterministic. No seed or repeated
run was selected. The [deletion check](DELETION.md) removes 227,197
later rows and tests issuance in the absence of outcomes.

## Supporting studies

Follow the commands linked below in separate shells from the project
root, since each uses a different working directory variable.

- [Loss diagnosis](why/README.md) and [multiplicity accounting](why/BRIDGE.md)
- [Conventional calibration](calibration/METHODS.md), with the
  [original probability groups](calibration/TAILS.md)
- [Adaptive study](adaptive/METHODS.md), including the required label
  correction and verification. Use its `results/corrected` comparisons.
- [Independent decoder and score audit](audit/README.md)
- [Fixed probability groups for the chosen forecast](groups/README.md)
- [Issue and cell contributions to the monthly reversal](reversal/README.md)

The following builds the compact exhibits after completing these
runs. The map reads only the [NOAA relief grid](../../public/earth/README.md)
and historical measured locations. Each map issue's forecasts and
worldwide scores are checked against the ledgers.

```sh
w=research/makoto-first
for dir in . why calibration adaptive audit
do
  python3 -B -m unittest discover -s "$w"/"$dir"
done
python3 "$w"/relief.py
python3 "$w"/scenes.py
python3 "$w"/explain.py
python3 "$w"/ledger.py
python3 "$w"/view.py
python3 -B "$w"/release.py
```

## Viewer checks

Use Node 24, Chrome and Playwright. Set `PLAYWRIGHT_CLI` to a
locally installed `playwright-cli` executable if it is absent from
PATH and `PLAYWRIGHT_MODULE` to an installed `playwright` package
if Node cannot resolve it. The first test serves the page locally
under `/atlas/makoto-first/` and checks every selector, keyboard
control, omissions of each of the eleven 2026 monthly issues and
seven viewport widths. The second opens the standalone
file on a phone-sized touch viewport with networking disabled.

```sh
python3 -B "$w"/check-view.py
node "$w"/check-file.cjs
```
