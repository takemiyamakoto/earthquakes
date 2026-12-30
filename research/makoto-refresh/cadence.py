"""How often should a forecast be updated? A check made after the main scores.

score.py reuses parameters fitted for hourly updates at slower rates, which is
unfair to those. Here each rate gets its own fit to earlier blocks.
"""

import json
from concurrent.futures import ProcessPoolExecutor

import numpy as np

import events as ev
import hourly
import physics as ph
from events import MODES, OUT

EVERY = (1, 3, 6, 12)
YEARS = tuple(range(2014, 2028, 2))
causes, left = ph.causes, ph.left


def one(job):
    y, mode, every = job
    ph.causes = lambda b, m, e=every: causes(b, m, e)
    ph.left = lambda t, e=every: left(t, e)
    fit = ph.fit(range(2000, y, 2), mode)
    ph.model = lambda *_: fit
    c = hourly.compare(y, mode, every)
    day = np.floor(ev.block(y)["e_time"]).astype(int)
    return float(c["gain"].sum() - c["extra"].sum()), len(day), float(c["extra"].sum())


if __name__ == "__main__":
    jobs = [(y, m, e) for y in YEARS for m in MODES for e in EVERY]
    with ProcessPoolExecutor(6) as pool:
        got = dict(zip(jobs, pool.map(one, jobs)))
    out = {}
    for m in MODES:
        for name, years in (("2014-25", YEARS[:-1]), ("2026", YEARS[-1:])):
            out.setdefault(m, {})[name] = {
                str(e): sum(got[y, m, e][0] for y in years) / sum(got[y, m, e][1] for y in years) for e in EVERY
            }
    (OUT / "cadence.json").write_text(json.dumps(out, indent=1) + "\n")
    print(json.dumps(out, indent=1))
