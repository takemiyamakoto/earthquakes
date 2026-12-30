"""Cells and hours where reports since midnight matter, with twelve inputs.

The physics behind each block was fitted to earlier blocks, so these rows show
its honest mistakes. No input reads an event at or after the start of its hour.
"""

import sys

import numpy as np

import events as ev
import physics as ph
from events import HOURS, MODES, NR, REGION, TMP, N

SHARE = 0.2
FIELDS = (
    "new over old rate",
    "midnight count",
    "size of main source",
    "age of main source",
    "distance to main source",
    "reports since midnight",
    "reports against decay",
    "share under three hours old",
    "past week against midnight",
    "hour share at midnight",
    "depth of main source",
    "regional record",
)


def path(y, mode):
    return TMP / f"rows-{mode}-{y}.npz"


def build(y, mode):
    b, fit = ev.block(y), ph.model(y, mode)
    v = np.array(fit["v"])
    c, p = np.exp(v[2]), v[3]
    trig, i, s = b[f"{mode}_trig"], b[f"{mode}_i"], b[f"{mode}_spot"]
    order = np.argsort(s, kind="stable")
    i, s = i[order], s[order]
    spots, first = np.unique(s, return_index=True)
    row = np.repeat(np.arange(len(spots)), np.diff(np.r_[first, len(s)]))
    day = np.floor(trig[:, 0])
    k0 = ev.first_hour(trig[:, 5], day)
    s2 = ph.scale2(trig[:, 4], v)
    size = ph.yields(trig[:, 4], v)
    box = ev.offsets(trig[i, 1], trig[i, 2], b["spots"][s] % N)
    r2 = ((box[:, 0] + box[:, 1]) / 2) ** 2 + ((box[:, 2] + box[:, 3]) / 2) ** 2
    weight = size[i] * ev.mass(box, s2[i])
    base, total = b["base"][spots], b["total"][spots]
    share = ph.shares(base, total, b["hours"][spots], fit["eta"])
    old = np.exp(v[7]) * base[:, None] * share
    counts = np.zeros((len(b["spots"]), HOURS), np.int16)
    np.add.at(counts, (b["event"], b["e_hour"]), 1)
    counts = counts[spots]
    age0 = day - trig[:, 0]
    out = []
    for k in range(1, HOURS):
        on = k0[i] <= k
        ii, rr = i[on], row[on]
        x0 = age0[ii] + k / HOURS
        part = weight[on] * (ph.omori(x0 + 1 / HOURS, c, p) - ph.omori(x0, c, p))
        new = np.bincount(rr, part, minlength=len(spots))
        rate = new + old[:, k]
        use = new > SHARE * rate
        if not use.any():
            continue
        # The main source gives the largest share. Ties go to the earliest.
        o2 = np.lexsort((np.arange(len(part)), -part, rr))
        head = np.unique(rr[o2], return_index=True)
        main = np.full(len(spots), -1)
        main[head[0]] = o2[head[1]]
        m = main[use]
        j = ii[m]
        since = trig[ii, 0] > trig[ii[np.maximum(main, 0)], 0][rr]
        later = np.bincount(rr[since], minlength=len(spots))[use]
        known = np.bincount(rr, minlength=len(spots))[use]
        fresh = np.bincount(rr, part * (x0 < 3 / 24), minlength=len(spots))[use]
        # Aftershocks of the main source that should be known by now.
        wait = trig[j, 5] - trig[j, 0]
        due = size[j] * ph.omori(np.maximum(x0[m] - wait, 0), c, p)
        depth = np.nan_to_num(trig[j, 3], nan=10.0)
        x = np.column_stack((
            np.log(new[use] / old[use, k]),
            np.log(base[use]),
            trig[j, 4] - 5,
            np.log(x0[m] * 24),
            np.log1p(r2[on][m] / s2[j]),
            np.log1p(known),
            np.log((later + 0.5) / (due + 0.5)),
            fresh / new[use],
            np.log((total[use] + 1e-6) / base[use]),
            np.log(share[use, k] * HOURS),
            np.log1p(np.maximum(depth, 0) / 30),
        ))
        cell = b["spots"][spots[use]]
        n = np.count_nonzero(use)
        out.append((x, rate[use], counts[use, k], cell // N, cell % N, np.full(n, k)))
    x, rate, n, days, cells, hour = (np.concatenate(z) for z in zip(*out))
    ev.write(path(y, mode), x=x.astype(np.float32), rate=rate, n=n.astype(np.int16), day=days.astype(np.int32), cell=cells.astype(np.int32), hour=hour.astype(np.int8))
    print(y, mode, len(rate), "rows", n.sum(), "events", round(rate.sum(), 1), "expected", flush=True)


def load(y, mode):
    """Rows with the regional record of earlier blocks as the last input."""
    with np.load(path(y, mode)) as z:
        r = {k: z[k] for k in z.files}
    got, due = np.zeros(NR), np.zeros(NR)
    for past in range(ph.FIRST_FIT, y, 2):
        with np.load(path(past, mode)) as z:
            g = REGION[z["cell"]]
            got += np.bincount(g, z["n"], minlength=NR)
            due += np.bincount(g, z["rate"], minlength=NR)
    r["x"] = np.column_stack((r["x"], np.log((got + 5) / (due + 5))[REGION[r["cell"]]]))
    return r


def sample(r):
    """Every row with an event, and points that each stand for equal expected counts.

    Rows are walked in order and one is taken each time the running total of
    the rate passes another step. This integrates the exposure for training
    without a random draw. Scores never use it.
    """
    points = 60_000
    end = np.cumsum(r["rate"])
    step = end[-1] / points
    at = np.searchsorted(end, (np.arange(points) + 0.5) * step)
    hit = np.flatnonzero(r["n"])
    return dict(
        x=np.concatenate((r["x"][hit], r["x"][at])).astype(float),
        rate=np.r_[np.full(len(hit), 1e-9), np.full(points, step)],
        n=np.r_[r["n"][hit], np.zeros(points)].astype(float),
    )


if __name__ == "__main__":
    for mode in MODES:
        build(int(sys.argv[1]), mode)
