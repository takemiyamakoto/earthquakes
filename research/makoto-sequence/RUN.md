# Reproduce

Needs Python 3.12 with NumPy 2.2.6 and SciPy 1.15.3, and the search built for
[makoto-placement](../makoto-placement/README.md) from the pinned public Makoto Learn. It also reads
`.cache/soon/old.csv`, which equals the committed `research/soon/2027/old.csv`.

```sh
cd research/makoto-sequence
export PYTHONDONTWRITEBYTECODE=1 VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1
P=../../.cache/loading/py/bin/python

$P -m unittest test_sequence                               # leaks, arithmetic, planted effects
$P watch.py                                                # one row per main shock and issue time
seq 1998 2 2012 | xargs -P 8 -I{} $P study.py develop {}   # penalties, 1998-2013 only
$P study.py choose
seq 1998 2 2012 | xargs -P 8 -I{} $P study.py block {}
$P report.py early
$P study.py lock                                           # refuses if later blocks or a lock exist
seq 2014 2 2026 | xargs -P 7 -I{} $P study.py block {}
$P report.py                                               # scores.json, verdict.json, other-reports.json
$P look.py                                                 # groups and misses, after the scores
seq 1998 2 2026 | xargs -P 8 -I{} $P checks.py fit {}      # depth alone, and places at random
$P checks.py again 2026                                    # refit a locked block, compare every byte
$P checks.py show
python3 figure.py
$P prospective.py rehearse                                 # the frozen 2027 test, on 2026
$P prospective.py power
```

`prospective.py freeze` was run once, on 31 December 2026, and refuses to run again.

Each fit takes seconds. Building the rows takes about half a minute. Work files go to
`.cache/makoto-sequence/v1`.
