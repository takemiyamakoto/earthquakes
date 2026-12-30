"""Post-replay diagnosis of nonlinear saturation in the conditional likelihood."""

import numpy as np
from score_place import o, g, m, K, path


def dimensions(r, unit):
    seg = m.intervals(r)
    x = r["x"].astype(float) / 8
    linear = 0.8 * (x @ unit["beta"]).clip(-0.7, 0.7)
    raw = m.terms(x, unit, "makoto")
    dev = m.centered(raw[:, None], r["mean"], seg)[:, 0]

    def bound(term):
        return (linear + 0.55 * term.clip(-0.5, 0.5)).clip(-0.72, 0.72)

    u = np.column_stack(
        (linear, bound(raw), bound(dev), linear + 0.55 * raw, linear + 0.55 * dev)
    )
    rates = m.scale(r, u)
    np.testing.assert_allclose(rates[:, 3], rates[:, 4], atol=1e-12, rtol=1e-12)
    return raw, dev, rates[:, :3]


def measure(h, y):
    r = np.load(g.training_path(h, y))
    unit = o.read(m.modelpath(y))["full"]
    raw, dev, rates = dimensions(r, unit)
    starts, sizes = m.intervals(r)
    assert sizes.min() > 1
    z = np.add.reduceat(r["n"], starts)
    assert z.min() > 0
    m0 = r["mean"][:, None]
    np.testing.assert_allclose(
        np.add.reduceat(rates, starts, axis=0),
        np.repeat(np.add.reduceat(m0, starts, axis=0), 3, axis=1),
        atol=1e-11,
        rtol=1e-12,
    )
    totals = (r["n"][:, None] * np.log(rates / m0) + m0 - rates).sum(0)
    with np.load(path(h, y)) as saved:
        summary = saved["daily"][:, :, [1, K], 1].sum((0, 1))
    np.testing.assert_allclose(totals[:2], summary, atol=1e-9, rtol=0)
    saturated = (np.minimum.reduceat(raw, starts) >= 0.5) | (
        np.maximum.reduceat(raw, starts) <= -0.5
    )
    unchanged = np.maximum.reduceat(abs(rates[:, 0] - rates[:, 1]), starts) <= 1e-12
    same_after = np.maximum.reduceat(abs(rates[:, 0] - rates[:, 2]), starts) <= 1e-12
    events = sum(d["n"] for d in o.a.ledger(h, y)) * 2
    return dict(
        events=int(events),
        informative=int(z.sum()),
        cells=len(r),
        clipped=int((abs(raw) >= 0.5).sum()),
        centeredClip=int((abs(dev) >= 0.5).sum()),
        groups=len(z),
        allClipped=int(saturated.sum()),
        same=int(unchanged.sum()),
        sameAfter=int(same_after.sum()),
        sameEvents=int(z[unchanged].sum()),
        ridge=float(totals[0]),
        makoto=float(totals[1]),
        centered=float(totals[2]),
    )


def run():
    assert (o.OUT / "verdict.json").exists()
    assert (
        o.digest(o.HERE / "CLIPPING.md")
        == (o.HERE / "CLIPPING.sha256").read_text().split()[0]
    )
    d = {}
    for phase in ("replay", "extension"):
        if phase == "extension":
            for h in o.DAYS:
                if not g.training_path(h, 2026).exists():
                    g.make_training((h, 2026))
        d[phase] = {}
        for h in o.DAYS:
            blocks = {str(y): measure(h, y) for y in o.PHASES[phase]}
            total = {
                k: sum(b[k] for b in blocks.values())
                for k in next(iter(blocks.values()))
            }
            print(phase, h, total, flush=True)
            d[phase][str(h)] = dict(blocks=blocks, total=total)
    o.save(o.OUT / "clipping.json", d)


if __name__ == "__main__":
    run()
