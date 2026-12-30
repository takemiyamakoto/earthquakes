# Reproduce the showcase

The [replay](replay/index.html) opens from the repository with JavaScript
enabled, including over `file://`. It reads the shipped local export, script,
style and Sora font. There are no API calls or live earthquakes. Opening the
explanatory source links is optional. No Rust toolchain or data download is
needed to view the results. The production site and its build do not import
this workspace.

## Recheck the evidence offline

To verify the distributed folder without an upstream checkout or a cache,
open a terminal in that folder and run `python3 release.py` with Python
3.11+. It checks the supplied SHA-256 list and compares every embedded
score table and verdict with its JSON source. To package a verified copy,
use `python3 release.py --zip ../atlas.zip`. After extracting it, open
`Seismic Atlas/replay/index.html`. Keep the subdirectories together.
The code for the historical research projects and their caches resides
in the full project. Some method references point into that tree.

In the **full repository**, run these checks in order from its root.

```sh
(cd research/showcase && shasum -a 256 -c PLAN.sha256)
python3 research/showcase/test_decision.py
python3 research/showcase/lock.py check
python3 research/showcase/decision.py
python3 research/showcase/tables.py
```

The choice file covers the forecast code and development rules. The decision
check recomputes totals and decision gates from the scores. The tables
script renders the summary and figure from the machine-readable data.
Historical runs are **exploratory**. A matching checksum does not make the
data unseen.

To check behavior through the browser, use Node 24, the Playwright CLI with
its local browser installed and Python 3.11+. Set `PLAYWRIGHT_CLI` to the
executable if it is outside PATH. The script starts and stops an isolated
loopback server under a project prefix and saves screenshots under
`.cache/showcase/v1/ui-check/output/playwright/`.

```sh
python3 research/showcase/verify-ui.py
```

For the second test install the Playwright library locally or set
`PLAYWRIGHT_MODULE` to its directory. With Chrome installed, run
`node research/showcase/check-file.cjs`. It launches an offline browser
context, opens both pages over file URLs, tests touch and reduced motion,
and checks that neither page requests remote resources. Pass a folder
argument to test an extracted release instead.

## Rebuild the forecast study

Use the recorded ARM macOS toolchain for byte comparisons. This project
uses Rust 1.95.0, Git supporting SHA-256 repositories and the `zstd` CLI.
Linux is also a target for the Rust code, but floating-point library
differences can change tree thresholds and file digests. The Python runtime
measurement assumes macOS or Linux RSS units.

**Prepare the historical archives first.** [PREPARE.md](PREPARE.md)
lists the 879 inputs, the original sources, the separate working copy
procedure and limits of reconstruction. A plain source checkout lacks several
gigabytes of upstream data and fits. Rebuilds with a different
catalog vintage, updated ocean records or a different Makoto pin are not
the same experiment. The code loads only the specified past tables. Nothing
in this workflow uses a future earthquake feed or a production forecast
generator.

The study's [setup](setup.sh) clones the pinned objects in an isolated
directory and runs the repository's own pin script there. A modified working
copy of Makoto stays intact and contributes no code to the build. The
original analysis modules are read by path. Both the analysis workspace
and its result directory are separate.

```sh
set -eu
export ATLAS_THREADS=8
python3 scripts/catalog.py
sh research/showcase/setup.sh
python3 research/showcase/prereqs.py --check
sh research/showcase/build.sh
(cd research/showcase && cargo fmt --check)
cargo clippy --release --locked --all-targets --manifest-path research/showcase/Cargo.toml -- -D warnings
cargo test --release --locked --manifest-path research/showcase/Cargo.toml -- --test-threads=2
python3 research/showcase/pipeline.py reproduce
python3 research/showcase/pipeline.py develop
python3 research/showcase/pipeline.py seal
python3 research/showcase/pipeline.py replay
python3 research/showcase/pipeline.py extension
python3 research/showcase/decision.py
python3 research/showcase/tables.py
python3 research/showcase/bundle.py --measure
research/showcase/target/release/showcase display
python3 research/showcase/bundle.py
```

The order matters. The first stage recovers the original six- and
sixty-control estimates. Development uses earlier years and fits the
eighteen specified variants at each horizon. Sealing checks the archived
choice on a published run. For a fresh experiment without a choice, it
creates one only when all development models are present and later models
are absent. The scorer checks the seal before the subsequent replays.

A regular run recovers old immutable results if they exist. To refit every
incremental model using the cached out-of-fold grids and feature rows and
compare it with every saved rule, use the more expensive check below.
For a complete reconstruction of the downstream files in a separate
working copy, retain the upstream archive and versioned pin, and start
without generated `world-*`, `trees-*`, `steady-*`, `cells-*` or `ledger-*`
files in the new showcase cache. These caches are trusted intermediates.
Never mix altered model code or data with old cache files. No prior study
needs to be erased or overwritten.

```sh
python3 research/showcase/pipeline.py check
```

## Clean forecast replay

This separate check starts with an empty feature and exposure cache. It
requires the exhaustive baseline grids, archived forecast inputs, fitted
rules and original results. It recomputes the per-cell archive comparisons,
as-of ledgers, history summaries, physical fields and disrupted histories,
checks every regenerated file against its original bytes, repeats the
selection calculation and scores every issue again. It reads the published
choice and model coefficients. It does not re-estimate the baseline physics.
The separate benchmark refits the selected daily correction for 2024 from
all earlier blocks, checks exact bytes and verifies its 2024–25 score.

```sh
python3 research/showcase/clean.py
python3 research/showcase/parents.py --check
python3 research/showcase/parents.py --all-grids --check
node research/showcase/check-rates.mjs
python3 research/showcase/causality.py
python3 research/showcase/causality.py --boundaries
python3 research/showcase/verify_split.py | diff - research/showcase/results/split.json
```

The parent audit reconstructs the effect of the two historical parent
cutoffs. The Node 24 check reads the unmodified feature rows and reconstructs
the rolling levels, training support, moments, validation strengths and
count and Brier changes for the selected fit and two controls. It checks
every issue's gain against the Rust scorer. It does not require a refit.
Each causality command builds one extra Rust test in a temporary directory from
the sealed source and the release libraries. Run it on the same toolchain
with one build of each dependency in the release directory. The default test
removes future observations for an actual issue. It checks the fitted
corrections at fixed baseline, separately from the older forecast's own
future-deletion tests. The second command checks the 2006–07 monthly
discrepancies by direct tree traversal. The last command verifies a
possible alternate split in the earlier Next trees. These checks are
descriptive and cannot alter the rate grids.

The long commands can be restarted from completed windows. For concurrency
use one `showcase census FIRST LAST 0` worker per **disjoint** even-year
range after running `showcase trees LAST` for the relevant archival forests.
The final argument 0 means all three horizons. `pipeline.py develop --follow`,
`replay --follow` and `extension --follow` wait for the corresponding grids
instead of generating them. `clean.py --follow` waits on completed original
files. Do not run an unattended follower without an active producer.
Timings under contention include idle CPU time. The timing log records
wall time, user and kernel seconds and the cumulative maximum child RSS.
The separate benchmark uses one child and measures a single fit and replay.

## Companion experiments

The companion analyses also require the historical loading workspace and
Python modules available to the study. Some of these files were local to
the original working tree. The base Git revision alone omits them.
Use `shasum -a 256 -c research/showcase/companion-snapshot.sha256` in the
full repository to check those source and reference files. The forecast
reconstruction has its own [monthly CMT verifier](receivers.py) and does
not require those loading scripts.

The independent [tidal study](tides/README.md), [station study](detection/reproducibility.md)
and [ocean study](ocean/README.md) each document their own cache, software
and input licenses. Once those inputs are present, the replay commands are

```sh
sh research/showcase/tides/replay.sh full
sh research/showcase/detection/replay.sh
sh research/showcase/ocean/replay.sh
```

The experiments have different denominators. Station recoveries, model
stress perturbations and conditional timing scores do not add to a global
count log score.
