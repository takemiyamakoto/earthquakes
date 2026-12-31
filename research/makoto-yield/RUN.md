# Reproduce

`python3 -B figure.py` redraws the figure from the published results alone.

The rest needs the hourly study's cache ([its guide](../makoto-refresh/RUN.md)), which is
read and never written. Files go to `.cache/makoto-yield/v1`. The correction rows in
`rows/` take 4 GB. They were deleted after scoring and can be rebuilt.

```sh
export PYTHONDONTWRITEBYTECODE=1 VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1
p=../../.cache/loading/py/bin/python
for y in $(seq 2000 2 2026); do $p places.py $y; done
for t in Inputs Rates Learners; do $p -m unittest test_yield.$t; done
```

Each command below takes a year and a scenario, `prompt` or `ideal`. Run several at once,
but keep to nine or fewer: the stacks take 3 GB of memory each.

```sh
$p run.py develop 2012 prompt 100      # one cell of the grid on 2008-13
$p run.py choose lines                 # then: choose folds
$p run.py fit 2014 prompt              # 2004 to 2026. From 2014 on it checks the lock
$p run.py score 2014 prompt            # 2014 to 2026
$p stack.py rows 2014 prompt makoto    # 2004 to 2026, for ridge, cart and makoto
$p stack.py score 2014 prompt makoto   # 2014 to 2026
$p groups.py 2014 prompt record        # one refit without a group, or older, or shuffled
$p report.py && $p report.py groups && $p look.py && $p figure.py
```
