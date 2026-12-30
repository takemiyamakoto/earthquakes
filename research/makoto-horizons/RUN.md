# Reproducing the multi-horizon study

## Portable checks

Open [index.html](index.html) directly in a browser. It has no network
dependencies. From the study folder, the following needs only Python
3.12 and the standard library. It works in the unpacked archive.

```sh
python3 -B release.py
python3 -B ridge/checks.py
python3 -B scale/tables.py
shasum -a 256 -c SHA256SUMS
```

The verifier checks the recorded files and regenerates the viewer
and the main score tables in memory. The ZIP includes the scripts,
42 fitted model records across the two experiments, separate control
refits, choices, plans, score summaries, tests and demonstration.
To make a new copy, run `python3 -B release.py --zip ../study-copy.zip`
with an unused destination outside the study. Cross-study links refer
to sibling directories in the original repository.

## Required archives for refitting

Start from the project root for everything below. The portable record
and a fresh Git clone lack the large historical archives. Use the
[preceding study's complete inputs and caches](../reliability-next/RUN.md),
including daily compressed flat Outlook grids, historical cell ledgers,
out-of-fold predictions, past fitted coefficients, the [original pinned
checkout](../showcase/PREPARE.md) and the five [input tables](spatial.py).
The Makoto Learn source at
`34c6addbe54fd512d2ae5daaf1976ceb3d33be471ddd9072ca2253d37d636da5`
is addressed via [Cargo.toml](shapes/Cargo.toml). The compiled
two-input search in the previous study serves the cross-horizon run.
No fresh catalog, live feed or rebuild of a frozen experiment is needed.

Match the reference toolchain for byte comparisons. This run used ARM
macOS, Python 3.12.16, NumPy 2.2.6, SciPy 1.15.3, zstd 1.6.0,
Apple clang++ 21 with C++17, Rust 1.95.0 and cached Cargo dependencies.
Keep assertions enabled. Use a clean Python environment with no other
research folder on the import path. Keep the existing locks. A mismatch
should be investigated in a scratch copy before interpreting any scores.

```sh
set -e
unset PYTHONPATH
export PYTHONDONTWRITEBYTECODE=1 JOBS=3
export VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1
export MKL_NUM_THREADS=1 OMP_NUM_THREADS=1
w=research/makoto-horizons
r=research/reliability-next
python3 "$r"/release.py
python3 "$r"/study.py inputs
python3 "$r"/study.py check
(cd "$r"/directions && cargo build --release --locked --offline)
(
  cd "$w"/shapes
  cargo fmt --check
  cargo build --release --locked --offline
  cargo test --release --locked --offline
  cargo clippy --release --locked --offline --all-targets -- -D warnings
)
for dir in . references ridge scale guard audit explain
do
  (cd "$w"/"$dir" && shasum -a 256 -c *.sha256)
done
python3 "$w"/references/census.py
python3 "$w"/references/subset.py
python3 "$w"/references/area.py
```

The [census](references/METHODS.md) checks the timing, eligible events
and previous scores. The main cache is `.cache/makoto-horizons/v1`.
Inputs from other studies are read separately. A failed check never
licenses replacing a prior record or choosing another model.

## First events and repeats

The original development run sealed the [choice](results/choice.json)
once. Use its verification command below. Rebuilding existing results
requires numerical agreement. Each two-year fit reads only preceding
completed blocks. The native scoring library is built by `replay.py`.

```sh
for phase in dev replay extension
do
  for step in common spatial learn replay judge
  do
    python3 "$w"/"$step".py "$phase"
  done
  python3 "$w"/freeze.py check
  python3 "$w"/guard/guarded.py "$phase"
done
python3 "$w"/judge.py verdict
python3 "$w"/guard/guarded.py verdict
python3 "$w"/sensitivity.py
python3 "$w"/tables.py
python3 "$w"/clean.py
```

The [clean check](clean.py) creates an empty temporary tree, links
previous inputs and training records, and reuses the compiled search.
It reconstructs features, exposures, all three 2026 fits, three
complete score tapes, the extension summary and the decision. All ten
files agreed byte for byte. This step took 97.01 seconds on the study
machine. The system reported a maximum resident size of 2,025,881,600
bytes, which does not measure combined memory across concurrent workers.
The 30 main component records occupy 442,023 bytes. Searches are
deterministic. There was no choice over seeds. The main region-quarter
resampling uses seed 3. Whole-window resampling is exhaustive.

## Companion experiments and verification

Follow the commands in each companion directory from the project root
in a separate shell or subshell, since those instructions redefine `w`.

1. [Ridge diagnostics](ridge/METHODS.md) include full and restricted
   refits, a flat Outlook substitution and the gain decomposition.
   Use `REFIT_RIDGE=1` on the two documented commands to recompute.
2. [Cross-horizon experiment](scale/METHODS.md) includes both
   conservation policies, the verification census, the locked choice
   and the refits without same-midnight information. Include the final
   `example.py` and `control.py` checks before rebuilding the demonstration.
3. [Independent audit](audit/README.md) checks first-issue grids,
   every period aggregate, future-row deletion and the batch-size test.
4. [Component attribution](explain/README.md) recovers spatial
   contributions and checks that they sum to the original scores.

```sh
w=research/makoto-horizons
for dir in . references ridge scale guard audit
do
  python3 -B -m unittest discover -s "$w"/"$dir"
done
python3 "$w"/maps.py
python3 "$w"/trace.py
python3 "$w"/view.py
python3 "$w"/release.py
```

## Browser

The browser checks used Node 24, Chrome, Playwright and its CLI. Put
`playwright-cli` on PATH or set `PLAYWRIGHT_CLI` to the executable.
Make the `playwright` package available to Node or set `PLAYWRIGHT_MODULE`
to its installed directory. The first test serves a local subdirectory
at `/atlas/makoto-horizons/`. The second opens the file offline using
a touch viewport. The main website has no dependency on these files.

```sh
python3 "$w"/check-view.py
node "$w"/check-file.cjs
```
