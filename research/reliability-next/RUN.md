# Reproduce the forecast comparison

## Open and verify the record

Open [index.html](index.html) locally. All charts, maps and comparisons
are embedded. No web server, credentials or catalog access is needed.
From this directory in the original or extracted release, use Python
3.12 and the standard library to verify every recorded file, the
embedded numbers and the generated tables.

```sh
python3 -B release.py
shasum -a 256 -c SHA256SUMS
```

The ZIP contains source, the locked choices, all 72 fitted component
models, scores, audits, tests and viewer. It excludes the input catalogs,
upstream research directories, compiled binaries and temporary grids.
Links to earlier studies resolve in a complete checkout. Do not use
the record to reconstruct a prior release in place.

## Numerical environment

For the commands below start at the project root. Use the matching
[earlier residual archive](../residual/RUN.md), including its background,
active and delayed cell tables, the [first study’s prepared historical
grids and Makoto checkout](../showcase/PREPARE.md), its ledgers and
the historical project CSVs. The original checkout contains local files
outside Git. A clone or the portable ZIP alone cannot refit the models.
Do not fetch more events or rebuild a frozen forecast. The input verifier
checks the previous release and its input manifest, then [130 input
digests](inputs.json) specific to this study.

The reference machine used ARM macOS, Python 3.12.16, NumPy 2.2.6,
SciPy 1.15.3, zstd 1.6.0, Apple clang++ 21 with C++17, Rust 1.95.0 and
a populated Cargo cache. For exact replay match the toolchain and
numerical libraries. The [pinned dependency](directions/Cargo.toml)
is the public Makoto source at
`34c6addbe54fd512d2ae5daaf1976ceb3d33be471ddd9072ca2253d37d636da5`.
Keep Python assertions enabled. Use a virtual environment with the
versions above. Commands assume that its interpreter is `python3`.

```sh
set -e
w=research/reliability-next
export VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1
export MKL_NUM_THREADS=1 OMP_NUM_THREADS=1 PYTHONDONTWRITEBYTECODE=1
export JOBS=3
python3 "$w"/study.py inputs
(cd "$w"/directions && cargo fmt --check &&
 cargo build --release --offline --locked &&
 cargo test --release --offline --locked &&
 cargo clippy --release --locked --offline --all-targets -- -D warnings)
for dir in . diagnosis calibration transfer capture pairs
do
  python3 -m unittest discover -s "$w/$dir"
done
```

The main cache uses roughly 1.2 GiB in `.cache/reliability-next/v1`.
Each daily refit can take several GiB of working memory. Reduce `JOBS`
to one for the feature and fitting phases if needed. Score compilation
uses `clang++`, writes a shared library into that cache and starts one
process per horizon. Run the score phases in order. The C++ kernel sees
every cell in every issue, checks positive exposure and computes
probability bands without dropping zeros.

## Recompute in order

Keep every original result in place. The sessions that first recorded
the main and transfer choices used their one-time seal commands before
later scoring. Today the check commands verify those records. Existing
numerical results are compared in place. A different result fails the
comparison. Use a separate copy for any investigation of differences.

```sh
export REFIT=1
for phase in dev replay extension
do
  python3 "$w"/archive.py "$phase"
  python3 "$w"/model.py "$phase"
  python3 "$w"/verify.py "$phase" --check
  python3 "$w"/study.py check
  python3 "$w"/score.py "$phase"
  python3 "$w"/report.py "$phase"
done
python3 "$w"/report.py verdict
python3 "$w"/tables.py
python3 "$w"/audit.py
python3 "$w"/probes/probe.py
python3 "$w"/placement.py
python3 "$w"/scenes.py
python3 "$w"/capture/capture.py
python3 "$w"/pairs/effects.py
python3 "$w"/clean.py
```

Unset `REFIT` to reuse saved coefficients. The [audit](audit.py)
compares an independent NumPy evaluation with the native summaries on
the first issue of each block for each horizon and scenario. This
shares the forecast inputs and multipliers. [verify.py](VERIFY.md)
independently evaluates the exported learned rules for every issue.
The future deletion [probe](probes/README.md) checks predictions on
a sample of the development period. The [clean replay](clean.py) uses
a temporary directory on the same filesystem. It rebuilds all 2026
feature files, six fits, scores and decision from the prior histories,
original inputs, sealed choice and compiled search. It requires the
earlier phases. It checks 30 files by content before removing its
temporary copies.

The [CART diagnosis](diagnosis/README.md), [monotone calibration](calibration/METHODS.md)
and [transfer](transfer/METHODS.md) are separate analyses with detailed
instructions. The compact command sequence after the main one is

```sh
python3 "$w"/diagnosis/diagnose.py
python3 "$w"/diagnosis/occurrence.py
python3 "$w"/calibration/run.py --rebuild
for step in report replay_check tail verify
do
  python3 "$w"/calibration/"$step".py
done
for phase in dev check replay extension
do
  python3 "$w"/transfer/study_transfer.py "$phase"
done
python3 "$w"/transfer/check.py extension
python3 "$w"/transfer/tables.py
python3 "$w"/transfer/focal.py
```

## Viewer and local package

Node 24, Playwright, its CLI and Chrome are needed for browser tests
only. Set `PLAYWRIGHT_CLI` to the local CLI executable and
`PLAYWRIGHT_MODULE` to the installed Playwright module if they are
not already resolvable. Neither test requests live earthquake data.

```sh
python3 "$w"/view.py
python3 "$w"/check-view.py
node "$w"/check-file.cjs
python3 "$w"/release.py
python3 "$w"/release.py --zip .cache/reliability-next/v1/verified-copy.zip
```

The last command needs a new destination. It reopens the ZIP and
compares every entry with the release manifest. The original manifest
is a one-time record. Scripts verify it without updating it.

## Cost and reproducibility

The 72 model files use 1,318,998 bytes of JSON, including 36,110 bytes
for the two daily 2026 files. The recorded 2026 dynamic daily fit used
31,055,419 training rows and took 159.9 seconds on the shared machine.
The corresponding fixed part took 4.6 seconds. A separate full 2014
weekly refit of both parts used 1,045,250,048 bytes peak resident
memory and 18.63 seconds elapsed. Times include contention and are
indicative only. [Rust checks](directions/README.md) give the isolated
search workload. The crate's search and group ordering are deterministic.
No best-of-seed selection is used. Exact reruns check computational
repeatability. The statistical resampling seeds and units are specified
in the respective plans.

The isolated 2026 reconstruction took 215.04 seconds with three
requested fitting workers. The operating system reported a maximum
resident set size of 5,476,728,832 bytes for this command. This is not
a measurement of concurrent aggregate memory across all workers. All
30 checked files matched exactly, including the development-locked
procedure's six refits and both reporting conditions at each horizon.
