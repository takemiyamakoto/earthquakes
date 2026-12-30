"""Paired worldwide quarter draws for count and occurrence performance."""

import numpy as np
from common import OUT, HERE, PERIOD, MODES, DAYS, N, digest, read, save, a
from replay import NAMES, path


def metric(d):
    return np.column_stack(
        (d[:, 3] / d[:, 0], 1.0e6 * d[:, 4] / d[:, 2], d[:, 5] / d[:, 1], d[:, 6])
    )


def measure(h, phase, s):
    index = NAMES.index(read(OUT / "choice.json")["winner"] + "-makoto")
    times = []
    daily = []
    labels = []
    for b in PERIOD[phase]:
        with np.load(path(h, b)) as f:
            times.append(f["t"])
            daily.append(f["daily"][s])
            labels.append(f["labels"])
    t = np.concatenate(times)
    d = np.concatenate(daily)
    n = np.concatenate(labels)
    r = read(OUT / f"{phase}.json")[MODES[s]][str(h)]["methods"]
    q, indices = np.unique(np.floor(t / 91.3125).astype(int), return_inverse=True)
    rng = np.random.default_rng(3)
    draws = rng.integers(0, len(q), size=(10000, len(q)))
    omitted = (
        t
        if phase == "extension"
        else np.searchsorted([a.daynum(y) for y in range(2014, 2027)], t, side="right")
    )
    out = {}
    for key in ("Soon", "separate-ridge", "separate-cart"):
        j = NAMES.index(key)
        diff = d[:, index] - d[:, j]
        z = np.column_stack(
            (
                n[:, :2],
                np.full(len(n), N),
                diff[:, 1],
                -diff[:, 4],
                diff[:, 5],
                diff[:, 6],
            )
        )
        byq = np.zeros((len(q), 7))
        np.add.at(byq, indices, z)
        total = byq.sum(0)
        assert byq[:, 0].min() > 0
        values = metric(total[None, :])[0]
        baseline = r[key]
        trial = r[NAMES[index]]
        np.testing.assert_allclose(
            values,
            [
                baseline["choiceMinus"],
                baseline["brier"] - trial["brier"],
                (trial["log"] - baseline["log"]) / total[1],
                baseline["misses"] - trial["misses"],
            ],
            atol=1e-8,
            rtol=0,
        )
        boot = metric(byq[draws].sum(1))
        lo, hi = np.quantile(boot, [0.025, 0.975], axis=0)
        point = metric(
            np.stack([total - z[omitted == b].sum(0) for b in np.unique(omitted)])
        )[:, 0]
        out[key] = dict(
            zip(
                ("gain", "brier", "log", "misses"),
                np.column_stack([values, lo, hi]).tolist(),
                strict=True,
            )
        )
        out[key]["omit"] = [float(point.min()), float(point.max())]
    return dict(quarters=len(q), models=out)


if __name__ == "__main__":
    assert (
        digest(HERE / "SENSITIVITY.md")
        == (HERE / "SENSITIVITY.sha256").read_text().split()[0]
    )
    result = {
        k: {
            mode: {str(h): measure(h, k, s) for h in DAYS}
            for s, mode in enumerate(MODES)
        }
        for k in ("replay", "extension")
    }
    save(OUT / "sensitivity.json", result)
