"""Choose a strength for each learner on 2008-13. Later years are not read."""

import json
from concurrent.futures import ProcessPoolExecutor

import numpy as np

import events as ev
import hourly
import learners as le
import rows
from events import MODES, OUT

YEARS = (2008, 2010, 2012)
STRENGTHS = (0.5, 1.0)


def one(job):
    y, mode = job
    r, m = rows.load(y, mode), json.loads(le.modelpath(y, mode).read_text())
    move = np.vstack([le.moves(m, x) for x in np.array_split(r["x"].astype(float), 24)])
    out = []
    for s in STRENGTHS:
        up = le.factor(move, s)
        out.append(r["n"] @ np.log(up) - r["rate"] @ (up - 1))
    c = hourly.compare(y, mode)
    return np.array(out), float(c["gain"].sum() - c["extra"].sum()), len(c["gain"])


if __name__ == "__main__":
    jobs = [(y, m) for m in MODES for y in YEARS]
    with ProcessPoolExecutor(3) as pool:
        got = dict(zip(jobs, pool.map(one, jobs)))
    result = {}
    for mode in MODES:
        part = [got[y, mode] for y in YEARS]
        n = sum(q[2] for q in part)
        gain = sum(q[0] for q in part) / n
        best = {k: STRENGTHS[int(gain[:, j].argmax())] for j, k in enumerate(le.KINDS)}
        by = {str(y): (got[y, mode][0] / got[y, mode][2]).round(6).tolist() for y in YEARS}
        result[mode] = dict(
            events=n,
            physics=sum(q[1] for q in part) / n,
            strengths=list(STRENGTHS),
            learners=list(le.KINDS),
            gain=gain.tolist(),
            blocks=by,
            choice=best,
        )
        print(mode, n, round(result[mode]["physics"], 4), gain.round(5).tolist(), best, by, flush=True)
    (OUT / "develop.json").write_text(json.dumps(result, indent=1) + "\n")
