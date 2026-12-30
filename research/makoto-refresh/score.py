"""Score every forecast on every cell and hour of one block."""

import json
import sys

import numpy as np

import events as ev
import hourly
import learners as le
import physics as ph
import rows
from events import HOURS, MODES, NR, OUT, REGION, TMP, N

SLOWER = (3, 6, 12)
MODELS = ("updated", *le.KINDS, *(f"updated-{h}h" for h in SLOWER))
AREAS = (130, 1304, 6520)
RANKED = ("midnight", "updated", "ridge", "makoto")
EDGES = np.array([1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 0.03, 0.1, 0.3, 1.0])


def path(y, mode):
    return TMP / f"score-{mode}-{y}.npz"


def corrected(y, mode, strength):
    """Each learner's factor on every row where it may act."""
    r, m = rows.load(y, mode), json.loads(le.modelpath(y, mode).read_text())
    parts = np.array_split(r["x"].astype(float), 24)
    move = np.vstack([le.moves(m, x) for x in parts])
    up = np.column_stack([le.factor(move[:, j], strength[k]) for j, k in enumerate(le.KINDS)])
    return r, up


def match(r, day, cell, hour):
    """Row of each event, or -1 where no learner acts."""
    key = (r["day"].astype(np.int64) * N + r["cell"]) * HOURS + r["hour"]
    order = np.argsort(key)
    want = (day.astype(np.int64) * N + cell) * HOURS + hour
    at = np.minimum(np.searchsorted(key[order], want), len(key) - 1)
    return np.where(key[order][at] == want, order[at], -1)


def ranks(y, mode, b, fit, r, up):
    """How many cells had a higher rate in each event's hour, and its rate."""
    v = np.array(fit["v"])
    c, p, level = np.exp(v[2]), v[3], np.exp(v[7])
    trig, i = b[f"{mode}_trig"], b[f"{mode}_i"]
    cell = b["spots"][b[f"{mode}_spot"]] % N
    t_day = np.floor(trig[:, 0]).astype(int)
    k0 = ev.first_hour(trig[:, 5], t_day)
    pair_day = t_day[i]
    e_spot = b["spots"][b["event"]]
    e_day, e_cell = e_spot // N, e_spot % N
    above = np.empty((len(e_day), len(RANKED)), int)
    rate = np.empty((len(e_day), len(RANKED)))
    everywhere = np.arange(N)
    for d, m in ev.records.source(1, y):
        mine = np.flatnonzero(e_day == d["t"])
        if not len(mine):
            continue
        total, hours = ev.shapes(d["t"], everywhere)
        recent = total / (total + fit["eta"] * m)
        pairs = np.flatnonzero(pair_day == d["t"])
        lo, hi = np.searchsorted(r["day"][r["by"]], [d["t"], d["t"] + 1])
        today = r["by"][lo:hi]
        for k in np.unique(b["e_hour"][mine]):
            part = hours[:, k] / np.where(total > 0, total, 1)
            still = m * ((1 - recent) / HOURS + recent * part)
            grid = level * still
            q = pairs[k0[i[pairs]] <= k]
            if len(q):
                j = i[q]
                x0 = d["t"] + k / HOURS - trig[j, 0]
                box = ev.offsets(trig[j, 1], trig[j, 2], cell[q])
                new = ph.yields(trig[j, 4], v) * ev.mass(box, ph.scale2(trig[j, 4], v))
                new *= ph.omori(x0 + 1 / HOURS, c, p) - ph.omori(x0, c, p)
                np.add.at(grid, cell[q], new)
            now = today[r["hour"][today] == k]
            grids = [still, grid]
            for name in RANKED[2:]:
                g = grid.copy()
                g[r["cell"][now]] *= up[now, le.KINDS.index(name)]
                grids.append(g)
            for e in mine[b["e_hour"][mine] == k]:
                for j, g in enumerate(grids):
                    rate[e, j] = g[e_cell[e]]
                    above[e, j] = np.count_nonzero(g > rate[e, j])
    return above, rate


def run(y, mode, strength):
    b, fit = ev.block(y), ph.model(y, mode)
    e_spot = b["spots"][b["event"]]
    day0 = b["days"][0]
    e_day, e_cell = e_spot // N, e_spot % N
    main = hourly.compare(y, mode)
    r, up = corrected(y, mode, strength)
    r["by"] = np.argsort(r["day"], kind="stable")
    at = match(r, e_day, e_cell, b["e_hour"])
    np.testing.assert_allclose(main["rate"][at >= 0], r["rate"][at[at >= 0]], rtol=1e-6)
    assert np.count_nonzero(at >= 0) == r["n"].sum()
    gain, extra = [main["gain"]], [main["extra"]]
    place = (r["day"] - day0) * NR + REGION[r["cell"]]
    size = len(b["days"]) * NR
    for j in range(len(le.KINDS)):
        gain.append(main["gain"] + np.where(at >= 0, np.log(up[at, j]), 0))
        more = np.bincount(place, r["rate"] * (up[:, j] - 1), minlength=size)
        extra.append(main["extra"] + more.reshape(-1, NR))
    for every in SLOWER:
        s = hourly.compare(y, mode, every)
        gain.append(s["gain"])
        extra.append(s["extra"])
    above, rate = ranks(y, mode, b, fit, r, up)
    np.testing.assert_allclose(rate[:, 0], main["still"], rtol=1e-6)
    np.testing.assert_allclose(rate[:, 1], main["rate"], rtol=1e-6)
    np.testing.assert_allclose(rate[:, 3], main["still"] * np.exp(gain[3]), rtol=1e-6)
    bands = []
    for f in (np.ones(len(up)), *up.T):
        mu = r["rate"] * f
        band = np.searchsorted(EDGES, mu, side="right")
        bands.append([np.bincount(band, w, minlength=len(EDGES) + 1) for w in (np.ones(len(mu)), mu, r["n"])])
    ev.write(
        path(y, mode),
        gain=np.array(gain),
        extra=np.array(extra),
        base=b["region"],
        days=b["days"],
        e_day=e_day,
        e_region=REGION[e_cell],
        e_mag=b["e_mag"],
        e_hour=b["e_hour"],
        e_cell=e_cell,
        e_time=b["e_time"],
        new=main["new"] > 0,
        inside=at >= 0,
        still=main["still"],
        above=above,
        bands=np.array(bands),
    )
    print("scored", y, mode, len(e_day), flush=True)


if __name__ == "__main__":
    phase, y = sys.argv[1], int(sys.argv[2])
    if phase == "dev":
        assert y < 2014
        strength = {m: json.loads((OUT / "develop.json").read_text())[m]["choice"] for m in MODES}
    else:
        import seal

        strength = seal.verify()["strength"]
        assert phase == ("extension" if y == 2026 else "replay") and y >= 2014
        assert y < 2026 or (OUT / "replay.json").exists()
    for mode in sys.argv[3:] or MODES:
        run(y, mode, strength[mode])
