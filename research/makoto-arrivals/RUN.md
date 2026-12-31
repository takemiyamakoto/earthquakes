# Reproduce

Check the published files with the standard library alone, from here:

```sh
python3 -B release.py
```

The scores need the caches of the [eighth study](../makoto-refresh/RUN.md) and its
Python.

```sh
export PYTHONDONTWRITEBYTECODE=1 VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1
p=../../.cache/loading/py/bin/python
python3 -B collect.py                                # 4,767 requests to USGS, about 80 minutes
$p -m unittest test_arrivals                         # 6 minutes
$p judge.py && $p publish.py && $p pace.py           # 2 minutes
```

`collect.py` keeps what it has and carries on where it stopped. It asks once a second
at most. USGS refuses faster use, so do not add workers. It never asks for
an earthquake after 21 December 2026. Histories can grow when USGS revises a report,
but the first index times should stay the same. They are in
[results/arrivals.csv](results/arrivals.csv).

## Soon as really known

This runs a patched copy of Soon, never `research/soon` itself. Copy `model/` and
`research/{atlas,outlook,soon}` without their `target` folders to
`.cache/makoto-arrivals/v1/scratch/`, keeping those paths. Apply the patch there and build:

```sh
patch -p0 < ../../../../research/makoto-arrivals/as-known.patch
(cd research/soon && cargo test --release --locked && cargo build --release --locked)
```

Then, from this folder:

```sh
$p soon_known.py days                                # five days against the exact rebuilds, once `exact` has run
$p soon_known.py plain & $p soon_known.py exact & wait
for h in 0 6 12 18; do $p soon_known.py $h; done     # 10 to 30 minutes each. Two or three can run together
(cd ../.. && mkdir -p .cache/makoto-arrivals/v1/earlier && research/next/target/release/next issue \
  .cache/next/2026 1 2026-01-01 2026-12-22 - $PWD/.cache/makoto-arrivals/v1/earlier/1)
$p known.py                                          # 3 minutes
```

The scratch copy finds its tables through the variable `SOON_ROOT`, which
`soon_known.py` sets.
