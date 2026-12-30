"""Where statements hold and where they fail. Written after the scores. Fits nothing."""

import json

import numpy as np
from scipy.stats import nbinom

import forecast as fc
import report as rp
import study
import watch as wt
from watch import OUT  # isort: skip


def tell(p, hit, j, six):
    yes, no = j & (p >= rp.SURE), j & (p <= 1 - rp.SURE)
    n = int(yes.sum() + no.sum())
    return dict(
        forecasts=int(j.sum()),
        none_followed=round(float((~hit[j]).mean()), 3),
        spoke=n,
        right=round(float((hit[yes].sum() + (~hit[no]).sum()) / max(n, 1)), 3),
        yes=[int(hit[yes].sum()), int(yes.sum())],
        no=[int((~hit[no]).sum()), int(no.sum())],
        no_then_M6=int(six[no].sum()),
    )


if __name__ == "__main__":
    study.verify()
    past, late = rp.load(study.EARLY), rp.load(study.LATE)
    both = {k: np.concatenate((past[k], late[k])) for k in past}
    c = wt.pl.quakes()[late["id"]]
    hit, six, depth, m = late["y"] > 0, late["y6"] > 0, c[:, 3], late["m"]
    p, size = rp.chances(late, "makoto", both), rp.chances(late, "size", both)
    year = wt.year(late["t"])
    groups = {
        "all": np.ones(len(p), bool),
        "shallower than 70 km": depth < 70,
        "70 to 300 km": (depth >= 70) & (depth < 300),
        "deeper than 300 km": depth >= 300,
        "shallow, M6.0-6.4": (depth < 70) & (m < 6.45),
        "shallow, M6.5-6.9": (depth < 70) & (m >= 6.45) & (m < 6.95),
        "shallow, M7 and above": (depth < 70) & (m >= 6.95),
    }
    groups |= {f"{i * 24:g} h": late["issue"] == i for i in wt.ISSUES}
    groups |= {f"shallow, {i * 24:g} h": (depth < 70) & (late["issue"] == i) for i in wt.ISSUES}
    groups |= {str(y): year == y for y in np.unique(year)}
    out = dict(groups={k: dict(makoto=tell(p, hit, j, six), size=tell(size, hit, j, six)) for k, j in groups.items()})
    for k, v in out["groups"].items():
        print(k.ljust(24), v["makoto"], "| size spoke", v["size"]["spoke"], v["size"]["right"])
    print("\nstricter statements")
    out["levels"] = {}
    for level in (0.8, 0.9, 0.95, 0.98):
        yes, no = p >= level, p <= 1 - level
        out["levels"][str(level)] = dict(yes=[int(hit[yes].sum()), int(yes.sum())], no=[int((~hit[no]).sum()), int(no.sum())], share=round(float((yes | no).mean()), 3))
        print(level, out["levels"][str(level)])
    print("\nM6+ in the next week, stated and came true")
    out["six"] = rp.bands(rp.chances(late, "makoto", both, "y6"), six)
    for b in out["six"]:
        print(b)
    print("\n80% interval when at least five are expected")
    mean, shape = late["makoto"].T
    big = mean >= 5
    lo, hi = (nbinom.ppf(v, shape[big], shape[big] / (shape[big] + mean[big])) for v in (0.1, 0.9))
    y = late["y"][big]
    out["counts"] = dict(n=int(big.sum()), inside=float(((y >= lo) & (y <= hi)).mean()), median_width=float(np.median((hi + 1) / (lo + 1))), by_issue={})
    for i in wt.ISSUES:
        k = late["issue"][big] == i
        out["counts"]["by_issue"][f"{i * 24:g} h"] = dict(n=int(k.sum()), inside=float(((y >= lo) & (y <= hi))[k].mean()), width=float(np.median((hi[k] + 1) / (lo[k] + 1))))
    print(out["counts"])
    wrong = np.flatnonzero(((p >= rp.SURE) & ~hit) | ((p <= 1 - rp.SURE) & hit))
    order = wrong[np.argsort(-(late["y6"][wrong] * 100 + late["y"][wrong]))]
    out["misses"] = [dict(date=str(np.datetime64(int(late["t"][k]), "D")), lat=round(float(c[k, 1]), 1), lon=round(float(c[k, 2]), 1), depth=round(float(depth[k])), m=float(m[k]), issue=f"{late['issue'][k] * 24:g} h", said=round(float(p[k]), 3), seen=int(late["n"][k]), followed=int(late["y"][k]), m6=int(late["y6"][k])) for k in order]
    print("\nworst misses")
    for v in out["misses"][:14]:
        print(v)
    study.write(OUT / "look.json", json.loads(json.dumps(out, default=float)))
