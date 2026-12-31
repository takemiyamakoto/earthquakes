# Reproduce

Open [index.html](index.html) directly. It needs no server or network.

To check the published files with the standard library alone, run this from here:

```sh
python3 -B release.py
```

The numerical work needs the local archives of the earlier studies (see
[their guide](../makoto-local/RUN.md)) and the Makoto search built for study
seven. Its digest is checked. The recorded run used Python 3.12, NumPy 2.2.6 and
SciPy 1.15.3 on macOS arm64.

```sh
export PYTHONDONTWRITEBYTECODE=1 VECLIB_MAXIMUM_THREADS=1 OPENBLAS_NUM_THREADS=1
p=../../.cache/loading/py/bin/python
$p -m unittest test_hourly && $p -m unittest test_learners
$p seal.py                                                      # nothing changed since the lock
for y in $(seq 2000 2 2026); do $p events.py $y; done           # 11 s each
for y in $(seq 2004 2 2026); do $p physics.py $y; done          # 10 to 30 s
for y in $(seq 2004 2 2026); do $p rows.py $y; done             # 5 s
for y in $(seq 2008 2 2026); do $p learners.py $y; done         # 5 to 40 s
$p develop.py
for y in $(seq 2014 2 2024); do $p score.py replay $y; done     # 40 s
$p assess.py replay
$p score.py extension 2026 && $p assess.py extension && $p assess.py verdict
$p cadence.py                                                   # 2 minutes on six cores
$p cases.py && $p viewer.py
```

Files go to `.cache/makoto-refresh/v1`, about 3 GB. `reissue.py` runs Soon at four
hours of the day for 2026. It needs a scratch build of `research/soon` under
`.cache/makoto-refresh/v1/shift` with the same sources, and takes about an hour.
`reissue.py against` then compares it with the simple updates in three minutes.
Never edit `research/soon` for it.
