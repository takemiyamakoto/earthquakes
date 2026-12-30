# Reproduce Makoto Local

## Portable checks

Open [index.html](index.html) in a browser. All maps and controls
work from a local file. From the extracted folder use Python 3.12
or newer with standard assertions enabled. The tools below use
only the standard library.

```sh
python3 -B release.py
shasum -a 256 -c SHA256SUMS
python3 -B snapshot.py --lat 35.6762 --lon 139.6503 --days 7
python3 -B snapshot.py --lat -17.75 --lon 179.9 --days 30 --json
```

The release check authenticates file contents against the bundled
inventory, regenerates the ledger and HTML in memory, checks the
snapshot, and invokes the sequence, weekly, neighborhood, binary
and M3 audit verifiers. A bundled digest detects changes relative
to this record. It is not an external signature. Use
`python3 -B release.py --zip ../copy.zip` to produce another copy
at a path that does not exist.

The archive excludes executables, temporary arrays, raw historical
USGS responses and the five earlier studies. Links to them need the
repository. The separate [historical point CLI](point/README.md)
also needs those archives, plus zstd. The offline snapshot CLI works
with the ZIP alone. Snapshot input times are UTC, magnitudes are
reported preferred magnitudes and latitude and longitude are in
degrees north and east. Its output gives the issue and exclusive end.

## Numerical environment

Start from the repository root with the [fifth study](../makoto-first/RUN.md)
and its read-only dependencies, including all rolling grids and
controls and the [regional extension](../makoto-first/adaptive/METHODS.md).
A clean checkout lacks these inputs. The search workspace reads the
existing Makoto source pinned at
`34c6addbe54fd512d2ae5daaf1976ceb3d33be471ddd9072ca2253d37d636da5`
from `.cache/showcase/v1/pin/.deps/makoto`. No source pin or
earlier workspace changed. Use the earlier [preparation instructions](../showcase/PREPARE.md).
Reference environment is ARM macOS with Python 3.12.16, NumPy
2.2.6, SciPy 1.15.3, Node 24, Rust 1.95, Apple clang++ and zstd.
Different compilers, floating point libraries or file encodings can
change hashes. Investigate mismatches in a scratch copy. Do not
replace archived results.

```sh
set -e
unset PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1 VECLIB_MAXIMUM_THREADS=1
export OPENBLAS_NUM_THREADS=1 OMP_NUM_THREADS=1 MKL_NUM_THREADS=1
p="$PWD/.cache/loading/py/bin/python"
w="$PWD/research/makoto-local"
c="$PWD/.cache/makoto-local/v1"
for d in showcase residual reliability-next makoto-horizons makoto-first
do
  "$p" "research/$d/release.py"
done
"$p" research/reliability-next/study.py inputs
"$p" research/makoto-first/seal.py check
(
  cd "$w/search"
  cargo fmt --check
  cargo build --locked --offline --release
  cargo test --locked --offline --release
  cargo clippy --locked --offline --release --all-targets -- -D warnings
)
```

## Smaller reports

[All 148 ComCat responses](sources.json) came from the
[USGS event service](https://earthquake.usgs.gov/fdsnws/event/1/).
The data are public domain. The archived CSV digests are the input
identity. `micro.py fetch` is the optional original acquisition
command for missing files under `$c/raw`. It limits dates and checks
digests. USGS may revise old records. The exact historical inputs
can require the original local copies. `check` uses only local data.

With the original cache, run the clean reproduction below. It creates
a separate temporary folder, processes raw reports again, regenerates
neighborhoods, exposures, all nine models and all cell score ledgers,
and requires byte equality against the originals. It shares the
immutable earlier forecast grids and controls.

```sh
"$p" "$w/micro.py" check
"$p" "$w/decide.py" check
JOBS=7 "$p" "$w/clean.py"
"$p" "$w/decide.py" verdict
"$p" "$w/regional.py"
"$p" "$w/ledger.py"
"$p" "$w/audit/review.py" tapes
```

To reconstruct the main cache from the original raw data and earlier
studies, use the following order in a separate working copy retaining
the original choice file. Its original creation occurred exactly once
between the development and replay phases. Existing numerical files
are checked for equality.

```sh
export JOBS=6
"$p" "$w/localdata.py" catalog
"$p" "$w/localdata.py" dev
"$p" "$w/drive.py" dev
"$p" "$w/decide.py" dev
"$p" "$w/decide.py" check
for phase in replay extension
do
  "$p" "$w/drive.py" "$phase"
  "$p" "$w/decide.py" "$phase"
done
"$p" "$w/decide.py" verdict
```

The original 2014–25 drive took 266.75 seconds and the separate 2026
drive 82.09 seconds. The macOS time utility reported maximum resident
sets of 2,297,970,688 and 1,517,699,072 bytes. These are process
measurements, not simultaneous memory across workers. They exclude
earlier studies, download and final inference. The 2026 M3 fit is
9,262 bytes. The 2026 sequence fit is 18,821 bytes. Both include
controls. Search is deterministic. Seed 3 defines primary resampling.
[Weekly sensitivity](STABILITY.md) also uses seeds 19 and 107.

## Companion studies

Use each documented procedure independently. Preserve each development
lock. Follow the [sequence steps](sequence/METHODS.md) including
the example export, then [weekly maps](weekly/README.md) and
`"$p" "$w/stability.py"`. Also see the [binary likelihood](occurrence/README.md),
[neighborhood](neighborhood/README.md) and [independent grid audit](audit/README.md).
The city panel must exist before checking weekly joins. The script
`regional.py` compares the primary model with the earlier adaptive
controls by calendar year and period. It verifies population and
two-part reference gains before subtracting.

## Reproduce the unscored snapshot

The [recorded receipt](results/receipt.json) contains 1,683 earthquake
reports without depth from a separate 31-day USGS ComCat request, plus
the original response digest and acquisition metadata. The feed ends
at 2026-12-29 23:02:11 UTC, exclusive. It did not enter historical
fits or scores. The engine keeps 492 earlier reports in its update
table and refreshes 921 reports of M4 or above. The saved model and
its four binaries are read only. A new issue must use a new output
folder. `capture.py` documents the original bounded request and refuses
dates outside the designated December 2026 period. It is unnecessary
for replay. Do not obtain observations to score these windows.

```sh
scratch=$(mktemp -d "$c/base.XXXXXX")
node "$w/base.mjs" "$w/results/receipt.json" "$scratch"
"$p" "$w/adjust.py" "$w/results/receipt.json" "$scratch" "$scratch/snapshot.json"
cmp "$scratch/snapshot.json" "$w/results/snapshot.json"
```

For another admissible base, copy the schema of `base.json` made by
`base.mjs`. Supply positive little-endian Float64 means at all 130,392
centers for each duration, checksums and the matching timestamped
receipt. `adjust.py` checks the model vintage, locked choice, upstream
hashes, time ordering, input ages and support. It uses full precision
for the correction. The browser stores original means as Float32
and sparse replacements at full precision. That copy is checked
against the originals. The illustration uses the 2026 scalar
clustering conversion on the circle sum. Its model vintage and
catalog differ from those tested in the replay.

## Tests and display

The snapshot test expects the three base grids under `$c/run`,
the original directory made by `base.mjs`. With a rebuilt cache,
generate them in that directory once before running the tests.

```sh
for folder in "$w" "$w/sequence" "$w/weekly" "$w/point" "$w/neighborhood" "$w/audit" "$w/occurrence"
do
  "$p" -m unittest discover -s "$folder"
done
"$p" "$w/viewer.py"
"$p" "$w/check-view.py"
node "$w/check-file.cjs"
```

`viewer.py` reads the historical epicenter file and recreates only
the new study's page. For the HTTP test use Playwright CLI on PATH or
set `PLAYWRIGHT_CLI` to its executable. The touch test needs Chrome
and the Playwright module, or `PLAYWRIGHT_MODULE` pointing to it.
Tests exercise a non-root URL, file mode with the network disabled,
the expiry label, keyboard dates, width 320 through desktop, city
and point queries, exact cells, selected cases, exports and hidden
outcomes. An independent haversine calculation checks 84 queries
against both browser calculations. The relief grid is for orientation
only. See [NOAA NCEI ETOPO 2022 credits](results/terrain.md).

## Worldwide weekly maps

The optional [worldwide build](results/world.json) is a standalone
169 MB HTML file. Use a recent desktop browser with gzip stream
support. It adds worldwide coordinate entry to Weekly counts while
retaining the compact probability views. The 24-city examples and
their rankings remain unchanged. The larger file is deliberately
outside the compact archive and the production website.

After recreating the sequence and weekly inputs, start with the
environment defined above and use new destinations.

```sh
scratch=$(mktemp -d "$c/world.XXXXXX")
"$p" "$w/wide.py" "$scratch/rings.json"
"$p" "$w/world.py" "$scratch/rings.json" "$scratch/Makoto-Worldwide.html"
node "$w/check-wide.cjs" "$scratch/Makoto-Worldwide.html"
shasum -a 256 "$scratch/Makoto-Worldwide.html"
```

The [exporter](wide.py) walks every cell of all 50 issues for both
scenarios and verifies nine mean grids each time. Each latitude ring
is compressed independently. A weekly record holds observed counts,
then nine means and eight signed terms per scenario. Zeros for an
inactive adjustment fall back to the positive starting mean. Soon
is shared between the two conditions. Browser calculations decompress
only rings touching the selected disk. The [browser check](check-wide.cjs)
checks the date line and both reporting cases against the compact
panel, using full cell indices and outcomes. It compares 21,600
summed forecasts, 88,000 mapped means and 19,200 contributions.
The maximum absolute difference was 1.15 × 10⁻⁸ or less. The exported
means use Float32, while historical scores retain original precision.
