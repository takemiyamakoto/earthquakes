"""Occupancy-specific Fisher steps and residual search on prior score sums."""

import json
from pathlib import Path
import subprocess
import sys

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
OLD = ROOT / "research/makoto-first"
CACHE = ROOT / ".cache/makoto-local/v1/occurrence"
sys.path.insert(0, str(OLD))
import observations as obs  # noqa: E402
import fit  # noqa: E402

SHAPE = (24, 12, 5, 9, 3)
SIZE = int(np.prod(SHAPE))
HORIZONS = (1, 7, 30)
GROUPS = [
    (0, 1, 2, 3),
    (0, 2, 5, 8),
    (1, 2, 4, 6),
    (1, 3, 5, 7),
    (0, 1, 8, 9),
    (2, 3, 6, 8),
]
FAMILIES = ("ridge", "cart", "makoto")
PERIODS = {
    "dev": (2010, 2012),
    "replay": tuple(range(2014, 2026, 2)),
    "extension": (2026,),
}
SAVE = obs.SAVE
READ = obs.READ
digest = obs.a.digest


def features(h):
    k, r, a, p, d = np.unravel_index(np.arange(SIZE), SHAPE)
    span = np.full(SIZE, np.log2(h))
    return np.column_stack(
        [k - 23, span, r - 3, a, p // 3, p % 3, a > 0, a >= 3, d - 1, k - 23 - span]
    ).astype(float)


def design(x, record):
    z = obs.previous.standard(x, record["center"], record["sd"])
    return np.column_stack([np.ones(len(x)), z])


def training(stats):
    # Each horizon contributes one sixth per scenario.
    info = stats[:, :, 1].ravel()
    score = stats[:, :, 0].ravel()
    ok = info > 0
    raw = np.vstack([features(h) for h in HORIZONS])[ok]
    w = info[ok]
    g = score[ok]
    center = w @ raw / w.sum()
    sd = np.sqrt(np.maximum(w @ (raw * raw) / w.sum() - center**2, 0.01))
    rec = dict(
        task="binary",
        center=center.tolist(),
        sd=sd.tolist(),
        rows=len(g),
        info=float(w.sum()),
    )
    x = design(raw, rec)
    lam = np.full(x.shape[1], 650.0)
    lam[0] = 1100.0
    beta = np.linalg.solve(x.T @ (w[:, None] * x) + np.diag(lam), g @ x)
    rec["beta"] = beta.tolist()
    residual = g - w * (x @ beta)
    return rec, x, residual, w


def learn(y, history):
    assert list(history) == list(range(2010, y, 2))
    if y == 2010:
        return None
    total = np.zeros((3, SIZE, 2))
    for t, stats in history.items():
        assert t + 2 <= y and all(
            obs.a.ledger(h, t)[-1]["ends"] <= obs.a.daynum(y) for h in HORIZONS
        )
        total = 0.68 * total + stats / 6
    rec, x, g, w = training(total)
    blocks = [fit.compressed(x[:, np.array(axes) + 1], w, g, "mark") for axes in GROUPS]
    rules = json.loads(
        subprocess.check_output([fit.ENGINE], input=json.dumps(blocks).encode())
    )
    rec.update(year=y, last=y - 2, groups=GROUPS, rules=rules)
    for key in FAMILIES[1:]:
        rec[key] = fit.solve(rec, x, w, g, key)
    return rec


def movement(h, rec):
    if rec is None:
        return np.zeros((SIZE, 3))
    x = design(features(h), rec)
    linear = x @ rec["beta"]
    parts = [linear]
    for kind in FAMILIES[1:]:
        r = rec[kind]
        unit = fit.basis(rec["rules"], rec["groups"], x, kind)
        parts.append(linear + np.clip(unit @ r["alpha"] - x @ r["remove"], -0.20, 0.20))
    return np.ascontiguousarray(
        np.expm1(0.80 * np.clip(np.column_stack(parts), -0.40, 0.40))
    )
