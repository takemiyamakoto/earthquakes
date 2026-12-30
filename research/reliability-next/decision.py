"""Prespecified tests. One development choice, all cases count."""

from itertools import product
import numpy as np


def draws(n, mode="ordinary"):
    if n < 2:
        raise ValueError("Too few blocks")
    if mode == "windows":
        if n > 6:
            raise ValueError("Too many windows")
        return np.asarray(list(product(range(n), repeat=n)), dtype=int)
    return np.random.default_rng(3).integers(0, n, (2000, n), dtype=np.int32)


def paired(rows, mode="ordinary"):
    # Columns: events, change over Soon for each method. Same indices for all methods.
    if len(rows) < 2:
        return None
    if len(rows) > 500:
        rng = np.random.default_rng(3)
        result = []
        for _ in range(100):
            indices = rng.integers(0, len(rows), (20, len(rows)), dtype=np.int32)
            mult = np.bincount(
                (indices + np.arange(20)[:, None] * len(rows)).ravel(),
                minlength=20 * len(rows),
            ).reshape(20, -1)
            result.append(mult @ rows)
        total = np.vstack(result)
    else:
        total = rows[draws(len(rows), mode)].sum(1)
    if total[:, 0].min() <= 0:
        raise ValueError("Empty draw")
    relative = total[:, 1:] / total[:, 0, None]
    diff = relative[:, 2, None] - relative
    return np.quantile(relative, [0.025, 0.975], axis=0).T, np.quantile(
        diff, [0.025, 0.975], axis=0
    ).T


def assess(d, w, m):
    g = d["methods"]
    a = g["selected"]
    return {
        "daily": a["gain"] >= 0.005,
        "lowerSoon": a["regionRange"][0] > 0,
        **{"lower" + k.title(): g[k]["pairedRange"][0] > 0 for k in ("ridge", "cart")},
        **{"beats" + k: g[k]["selectedMinus"] > 0 for k in ("oldRidge", "oldCart")},
        "years": sum(v["selected"] > 0 for v in d["years"].values()) >= 8,
        "sectors": sum(v["selected"] > 0 for v in d["sectors"]) >= 3,
        "omit": a["withoutLargest"] > 0,
        "week": w["methods"]["selected"]["gain"] >= 0,
        "month": m["methods"]["selected"]["gain"] >= -0.005,
        "expected": abs(a["expected"] / d["events"] - 1) <= 0.05,
        "windowRidge": g["ridge"]["pairedWindow"][0] > 0,
        "windowCART": g["cart"]["pairedWindow"][0] > 0,
    }


def calibration(d):
    p = d["probabilities"]
    return {
        k: sign * (p["selected"][k] - p["original"][k]) > 0
        for k, sign in [("brier", -1), ("log", 1), ("error", -1)]
    }


def judge(result):
    out = {}
    for s in ("revised", "delayed"):
        main = result["replay"][s]
        extra = result["extension"][s]["1"]
        g = extra["methods"]
        out[s] = {
            "gates": assess(*(main[str(h)] for h in (1, 7, 30))),
            "extension": {
                "Soon": g["selected"]["gain"] > 0,
                **{k: g[k]["selectedMinus"] > 0 for k in ("ridge", "cart")},
            },
            "calibration": calibration(main["1"]),
            "extraCalibration": calibration(extra),
        }
    passes = all(all(o["gates"].values()) for o in out.values())
    replication = all(all(o["extension"].values()) for o in out.values())
    return dict(
        scenarios=out,
        rolling=passes,
        replicates=replication,
        reliable=passes and replication,
        delayImprovement=all(out["delayed"]["calibration"].values()),
        delayExtension=all(out["delayed"]["extraCalibration"].values()),
    )
