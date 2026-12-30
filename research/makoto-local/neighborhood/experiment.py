"""Chronological neighborhood study, paired worldwide intervals and portable panel."""

from datetime import datetime, timezone, timedelta
from concurrent.futures import ProcessPoolExecutor
import sys
import numpy as np

import circles as c
import learner as l

read, save = c.o.READ, c.o.SAVE
GROUPS = ("global", "cities")


def digest():
    files = [
        c.HERE / name
        for name in (
            "PLAN.md",
            "PLAN.sha256",
            "cities.json",
            "circles.py",
            "learner.py",
            "experiment.py",
            "test_circles.py",
            "fits/2012.json",
            "dev.json",
        )
    ]
    files.extend([c.FIRST / "SHA256SUMS", c.o.LOCK, c.old.ENGINE])
    files.extend([c.path(y, h) for y in c.PERIOD["dev"] for h in c.DAYS])
    return {str(f.relative_to(c.ROOT)): c.o.a.digest(f) for f in files}


def seal():
    if not c.LOCK.exists():
        for y in (*c.PERIOD["replay"], 2026):
            assert not (c.HERE / f"fits/{y}.json").exists()
            assert not any(c.path(y, h).exists() for h in c.DAYS)
        save(
            c.LOCK,
            dict(
                utc=datetime.now(timezone.utc).isoformat(),
                choice="makoto",
                digests=digest(),
            ),
        )
    verify()


def verify():
    lock = read(c.LOCK)
    assert lock["choice"] == "makoto" and lock["digests"] == digest()
    print("Verified", c.o.a.digest(c.LOCK), flush=True)


def score(job):
    y, h = job
    model = read(c.HERE / f"fits/{y}.json")
    assert model["year"] == y and model["trainingBlocks"] == list(range(2010, y, 2))
    with np.load(c.path(y, h)) as f:
        lam = f["hazard"]
        n = f["n"]
        keys = f["keys"]
        base = f["base"]
        city = f["panel"]
        t = f["t"]
        error = float(f["maxError"])
    k, lookup = l.lookup(model, h, keys, lam)
    all_scores = np.empty((2, len(t), 2, 8, c.F))
    all_scores[:, :, :, :5] = base
    panel = np.empty((2, len(t), len(c.CITIES), 8))
    panel[:, :, :, :5] = city
    for s in range(2):
        for j in range(len(t)):
            rate = lam[s, j, :, None] * lookup[k[s, j]]
            panel[s, j, :, 5:] = -np.expm1(-rate[c.N :])
            for i in range(3):
                all_scores[s, j, :, 5 + i] = c.split(n[j] > 0, rate[:, i])
    assert np.isfinite(all_scores).all() and (panel > 0).all() and (panel <= 1).all()
    # Validate the exported probabilities independently on all city queries.
    b = np.sum(np.square(panel - (n[None, :, c.N :, None] > 0)), axis=2)
    np.testing.assert_allclose(all_scores[:, :, 1, :, 0], b, rtol=0, atol=1.0e-10)
    labels = np.stack([n[:, : c.N].sum(1), n[:, c.N :].sum(1)], axis=1)
    return dict(
        t=t, labels=labels, raw=all_scores, errors=error, city=n[:, c.N :], panel=panel
    )


def combined(folds):
    return {
        k: np.concatenate([f[k] for f in folds], axis=1 if k in ("raw", "panel") else 0)
        for k in ("t", "raw", "labels", "city", "panel")
    }


def report(row, s, g):
    count = c.N if g == 0 else len(c.CITIES)
    d = row["raw"][s, :, g]
    n = row["labels"][:, g]
    t = row["t"]
    size = len(t) * count
    occupied = d[:, 0, 4::3].sum(axis=1)
    total = int(occupied.sum())
    assert np.all(d[:, :, 2::3].sum(axis=2) == count)
    assert np.all(d[:, :, 4::3].sum(axis=2) == occupied[:, None])
    assert total > 0 and np.all(n >= occupied)
    delta = (d[:, [-1], :2] - d[:, :, :2]) * [-1, 1]
    group = np.floor(t / 91.3125).astype(int)
    ids = np.unique(group)
    q = np.stack([delta[group == j].sum(0) for j in ids])
    denominators = np.array(
        [[np.sum(group == j) * count / 1e6, occupied[group == j].sum()] for j in ids]
    )
    indices = np.random.default_rng(3).integers(len(ids), size=(2000, len(ids)))
    denomin = denominators[indices].sum(1)
    valid = np.all(denomin > 0, axis=1)
    draws = q[indices[valid]].sum(1) / denomin[valid, None, :]
    limits = np.percentile(draws, [2.5, 97.5], axis=0)
    gains = delta.sum(0) / [size / 1e6, total]
    methods = {}
    for i, name in enumerate(c.NAMES):
        v = d[:, i].sum(0)
        bands = v[2:].reshape(-1, 3)
        methods[name] = dict(
            expected=float(bands[:, 1].sum()),
            brier=float(1.0e6 * v[0] / size),
            binary=float(v[1] / total),
            error=float(abs(bands[:, 1] - bands[:, 2]).sum() / total),
            bands=bands.tolist(),
            brierGain=float(gains[i, 0]),
            logGain=float(gains[i, 1]),
            brierRange=limits[:, i, 0].tolist(),
            logRange=limits[:, i, 1].tolist(),
            betterBrierQuarters=int((q[:, i, 0] > 0).sum()),
            betterLogQuarters=int((q[:, i, 1] > 0).sum()),
        )
        np.testing.assert_allclose(
            gains[i],
            [
                (v[0] - d[:, -1, 0].sum()) * 1e6 / size,
                (d[:, -1, 1].sum() - v[1]) / total,
            ],
            atol=1.0e-8,
            rtol=0,
        )
    return dict(
        issues=len(t),
        queries=size,
        occupied=total,
        incidences=int(n.sum()),
        quarters=len(ids),
        acceptedDraws=int(valid.sum()),
        methods=methods,
    )


def panel_data(row):
    days = [str(c.EPOCH + timedelta(days=int(t))) for t in row["t"]]
    out = dict(dates=days, counts=row["city"].astype(int).tolist())
    for s, mode in enumerate(c.MODES):
        values = row["panel"][s]
        compact = np.array([float(f"{v:.8g}") for v in values.ravel()]).reshape(
            values.shape
        )
        assert np.max(np.abs(values - compact)) < 1.0e-8
        out[mode] = compact.tolist()
    return out


def verdict(out):
    main = read(c.HERE / "replay.json")
    flags = {}
    for h in main["days"]:
        tests = {}
        for mode in c.MODES:
            m = main["days"][h]["global"][mode]["methods"]
            e = out["days"][h]["global"][mode]["methods"]
            tests[mode] = {
                k: bool(
                    min(
                        m[k]["logRange"][0],
                        m[k]["brierRange"][0],
                        m[k]["logGain"],
                        m[k]["brierGain"],
                        e[k]["logGain"],
                        e[k]["brierGain"],
                    )
                    > 0
                )
                for k in c.NAMES[:-1]
            }
        flags[h] = dict(
            against=tests, robust=all(all(v.values()) for v in tests.values())
        )
    return flags


def run(phase):
    years = c.validate(phase)
    if phase == "dev":
        years = (2012,)
    training = {}
    for y in range(2010, max(years) + 1, 2):
        if y in years:
            l.train(y, training)
        if y < max(years):
            training[y] = l.group(y)
    tasks = [(y, h) for h in c.DAYS for y in years]
    with ProcessPoolExecutor(4) as pool:
        blocks = dict(zip(tasks, pool.map(score, tasks), strict=True))
    out = dict(
        radiusKm=150,
        globalQueries=c.N,
        cities=len(c.CITIES),
        probabilityCuts=c.BANDS,
        maxParentError=max(r["errors"] for r in blocks.values()),
        days={},
    )
    panel = dict(radiusKm=150, cities=c.CITIES, methods=c.NAMES, horizons={})
    for h in c.DAYS:
        row = combined([blocks[y, h] for y in years])
        d = out["days"][str(h)] = {}
        for g, group in enumerate(GROUPS):
            d[group] = {mode: report(row, s, g) for s, mode in enumerate(c.MODES)}
            print(phase, h, group, d[group]["revised"]["occupied"], flush=True)
        if phase == "extension":
            panel["horizons"][str(h)] = panel_data(row)
    if phase == "extension":
        out["decision"] = verdict(out)
        save(c.HERE / "panel.json", panel)
    save(c.HERE / f"{phase}.json", out)


if __name__ == "__main__":
    phase = sys.argv[1]
    if phase == "seal":
        seal()
    elif phase == "verify":
        verify()
    else:
        run(phase)
