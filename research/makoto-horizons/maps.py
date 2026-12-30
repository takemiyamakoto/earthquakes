"""Visualize the fixed cross-horizon experiment. Never selects a model."""

from pathlib import Path
import sys
from datetime import date, timedelta
import numpy as np

HOME = Path(__file__).resolve().parent
sys.path.insert(0, str(HOME / "scale"))
import fields as f  # noqa: E402
import learn as scale  # noqa: E402

a = f.data


def neighbors(c):
    ring = int(a.START.searchsorted(c, side="right") - 1)
    rows = []
    for i in range(ring + 4, ring - 5, -1):
        w = int(a.WIDTH[i])
        lat = np.rad2deg(np.arcsin((2 * a.START[i] + w) / a.N - 1))
        ix = int((a.LONG[c] + 180) / 360 * w)
        for j in range(-5, 6):
            k = int(a.START[i]) + (ix + j) % w
            rows.append([k, round(float(lat), 3), round(float(a.LONG[k]), 3)])
    assert c == rows[49][0] and len(set(x[0] for x in rows)) == 99
    return rows


def get(h):
    inputs = scale.daily(a.read(f.OUT / "model-2026.json"))
    first = a.read(f.OUT / "example.json")[str(h)]
    records = []
    for d, m, z, ix, changed in f.samples(h, 2026):
        modes = []
        for j in range(2):
            if j:
                z[ix] = changed
            log = scale.forecast(z, *inputs)
            rates = m[:, None] * scale.normalize(m, np.exp(log), f.REGIONS)
            assert np.allclose(rates.sum(0), m.sum(), atol=1e-8, rtol=0)
            modes.append(rates)
        n = a.actual(d)
        v = []
        for rate in modes:
            new, old = rate[:, 0], rate[:, 3]
            v.append(n * np.log(new / old) + old - new)
        records.append((str(date(1970, 1, 1) + timedelta(days=d["t"])), m, n, modes, v))
    for j, mode in enumerate(("revised", "delayed")):
        target = a.read(f.OUT / "extension.json")[str(h)][mode]
        gain = sum(t[4][j].sum() for t in records) / target["events"]
        assert (
            abs(
                gain - target["normalizations"]["local"]["contrasts"]["noDaily"]["gain"]
            )
            < 1e-9
        )
        np.testing.assert_allclose(
            records[0][3][j][first["cell"]],
            [first[mode]["counts"][k] for k in scale.METHODS],
            rtol=0,
            atol=1e-9,
        )
    g = [t[4][0].sum() for t in records]
    order = np.argsort(g, kind="stable")
    out = {}
    for name, u in (
        ("best", np.argmax(g)),
        ("median", order[(len(order) - 1) // 2]),
        ("worst", order[0]),
        ("january", 0),
    ):
        pos = int(u)
        center = (
            first["cell"]
            if name == "january"
            else int(np.argmax(abs(records[pos][4][0])))
        )
        cells = neighbors(center)
        frames = []
        for day, m, n, r, v in records[max(pos - 2, 0) : pos + 3]:
            grid = [
                [int(n[k]), float(m[k]), *r[0][k].tolist(), *r[1][k].tolist()]
                for k, _, _ in cells
            ]
            frames.append(dict(date=day, world=[float(t.sum()) for t in v], grid=grid))
        out[name] = dict(cells=cells, start=min(2, pos), frames=frames)
        print(
            h,
            name,
            records[pos][0],
            center,
            round(float(g[pos]), 6),
            int(records[pos][2][center]),
            flush=True,
        )
    return out


if __name__ == "__main__":
    assert a.read(f.LOCK)["choice"] == "local"
    assert a.digest(HOME / "VIEW.md") == (HOME / "VIEW.sha256").read_text().split()[0]
    a.save(HOME / "results/scenes.json", {str(h): get(h) for h in f.H})
