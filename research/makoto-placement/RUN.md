# Reproduce the placement study

## Offline review

Open [index.html](index.html) directly. All scores, the 24 city
examples, 100 paired map examples, calibration bands, residual
contributions and occupied ranks used by the page are embedded.
The maps can also be operated by keyboard using the cell selector.
The outcome switch controls the displayed cell counts. Weekly gain
ranks and summary scores always use outcomes. No external service is
called. A ZIP made with the commands below includes the whole study,
except build artifacts and caches. Cross-study links and the
[arbitrary coordinate tool](query/README.md) need the repository.

With Python 3.12 or later and assertions enabled, from this folder
or an extracted copy, run

```sh
python3 -B release.py
shasum -a 256 -c SHA256SUMS
python3 -B release.py --zip ../placement-copy.zip
```

Only the standard library is needed for these checks. The ZIP command
requires a new path outside the study. The verifier checks digests,
regenerates the page and tables in memory, compares the text report
with machine-readable scores, checks the subset decomposition,
clipping and city totals, and runs the portable verification scripts.
It supplies the aggregate audit with two unchanged study six
score tables from [reference](reference) through a temporary directory.
Run the top-level verifier in an extracted ZIP. Direct invocation
of the aggregate audit expects study six in a sibling folder.
Checksums identify this release. They are not an external time stamp
or signature. The portable review checks recorded computations.
It cannot reconstruct the historical input grid.

For the optional browser test, install Playwright and Google Chrome.
From this folder run `node check-file.cjs` with Node 24. Set
`PLAYWRIGHT_MODULE` to a local Playwright package if necessary.
Set `CAPTURE` to an existing directory for screenshots. Chrome runs
offline at desktop and phone sizes from a file, then on a local HTTP
server under a project subdirectory. Controls, outcomes, ranks,
budgets, mode switches, calibrated tables, mobile widths, console
errors and unintended external requests are checked. No site build
or web deployment is needed.

## Numerical replay

Use the repository and the original, local [study six inputs](../makoto-local/RUN.md),
including the regional controls, 2012 and 2026 sequence rows,
archived daily and weekly controls, paired area ledgers, historical
ComCat subsets and sequence forecasts. The earlier studies have
their own preparation guides. A fresh checkout or a ZIP alone
does not contain the historical observations and caches needed here.
No downloads were made for this study. The static input catalog and
geographic references retain the project's terms. The four M4+
sources, filtered M3 archive, model executable, development inputs,
settings and source digests appear in [choice.json](results/choice.json).
The Slab2 evaluation digest is in [profiles.json](results/profiles.json).
The earlier catalogs' content and known magnitude gap are described
in [the spatial model](../makoto-horizons/spatial.py) and [study six](../makoto-local/RUN.md).
Relief is copied unchanged for display only. See its [credit](results/terrain.md).

The recorded environment was macOS arm64, Python 3.12.16, NumPy 2.2.6,
SciPy 1.15.3, Rust 1.95 and Node 24. The isolated Rust workspace
reads the existing public source prepared by [the first study](../showcase/PREPARE.md)
using the Makoto pin
`34c6addbe54fd512d2ae5daaf1976ceb3d33be471ddd9072ca2253d37d636da5`.
The original executable's exact digest is checked. Toolchain, math
library or machine differences may change hashes. Investigate any
discrepancy in a separate scratch directory. Never change the
historical lock to accept a different build.

Start at the repository root. The first commands check the existing
evidence, build the new executable only and run synthetic tests.

```sh
set -e
unset PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1 VECLIB_MAXIMUM_THREADS=1
export OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1 OMP_NUM_THREADS=1
p="$PWD/.cache/loading/py/bin/python"
w="$PWD/research/makoto-placement"
for folder in showcase residual reliability-next makoto-horizons makoto-first makoto-local
do
  "$p" "research/$folder/release.py"
done
"$p" research/reliability-next/study.py inputs
(
  cd "$w/search"
  cargo fmt --check
  cargo build --release --offline --locked
  cargo test --release --offline --locked
  cargo clippy --release --locked --offline --all-targets -- -D warnings
)
cd "$w"
for d in . verification threshold chance query clock
do
  "$p" -m unittest discover -s "$d"
done
```

Remain in the study directory. Each process starts with the study
directory first on the Python path. Use fresh processes to avoid
short module names colliding across studies. The first fit is the
only fit used at lock time. The following commands require equality
to any already recorded numerical result. New derived arrays go
under `.cache/makoto-placement/v1` at repository root.

```sh
"$p" origins.py prepare
"$p" origins.py check
"$p" neighbors.py
"$p" allocation.py dev
"$p" learn_place.py
"$p" seal.py verify
shasum -a 256 -c SCORING.sha256
JOBS=6 "$p" allocation.py replay
"$p" -c 'import learn_place as m; m.t.c.parallel(m.fit,range(2016,2026,2),3)'
JOBS=6 "$p" score_place.py replay
"$p" assessment.py replay
JOBS=3 "$p" score_place.py extension
"$p" assessment.py extension
"$p" assessment.py verdict
JOBS=4 "$p" profiles.py
"$p" clipping.py
"$p" offsets.py
"$p" examples.py
"$p" cities.py
"$p" verification/verify_grids.py
"$p" query/verify_query.py | diff - query/checks.json
"$p" recheck.py
"$p" release.py
```

The scratch replay reconstructs the 2014 upstream rows, three blocks
of geometry, the complete development populations, all seven fitted
models and the weekly grids and score archives for 2014–15 and
partial 2026. It copies the already generated 2014–25 training rows
when fitting the later models. The earlier archived forecasts are
shared read-only. Each comparison requires byte equality.
The partial 2026 grouped examples created by the clipping audit
are diagnostic only. No model trains on those labels.

The [threshold](threshold/README.md), [first-event](chance/METHODS.md),
[clock sensitivity](clock/METHODS.md), [independent implementation](verification/README.md)
and [coordinate query](query/README.md) records have separate
numerical reproduction commands. To regenerate the two derived
presentation files in a scratch copy run `python3 -B ledger.py`
and `python3 -B viewer.py`. The portable release check already
compares both without writing.

## Resources

The release Rust build took 30.85 s. With six workers generating the
2014–25 training archives took 79.63 s. The subsequent locked grid
replay took 235.06 s and the separate 2026 fit and replay 96.08 s
with three workers. These timings exclude earlier prerequisites,
model fitting for the first six blocks, summaries and diagnostics.
Peak resident set sizes reported by macOS time for the two score
commands were 1,519,779,840 and 2,894,888,960 bytes. These are not
sums across concurrent workers. The seven fit JSON files total
211,355 bytes. The deterministic engine uses no random training
seed. [The full ledger](results/summary.md) varies the resampling seed.
