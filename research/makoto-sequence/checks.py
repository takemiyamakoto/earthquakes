"""Checks made after the scores: is it only depth, only chance, only a few sequences?

    checks.py fit YEAR     laws that know depth alone, or places dealt at random
    checks.py again YEAR   refit one locked block and compare every byte
    checks.py show
"""

import json
import sys

import numpy as np

import forecast as fc
import report as rp
import study
import watch as wt
from watch import OUT, TMP  # isort: skip

DEPTH = [wt.PLACE.index(k) for k in wt.PLACE if k in ("own depth", "depth")]


def variant(r, name):
    place = r["place"].copy()
    if name == "depth":
        keep = np.zeros(place.shape[1], bool)
        keep[DEPTH] = True
        place[:, ~keep] = 0
    else:
        # Each main shock gets the place of another, the same at every issue time.
        ids, at = np.unique(r["id"], return_inverse=True)
        first = np.array([np.flatnonzero(at == k)[0] for k in range(len(ids))])
        place = place[first[np.random.default_rng(3).permutation(len(ids))][at]]
    return r | dict(place=place)


def fit(y):
    assert len(DEPTH) == 1, wt.PLACE
    out = {}
    for name in ("depth", "dealt"):
        old, new = study.split(y, variant(wt.table(), name))
        m = fc.fit_laws(old)
        new = fc.ready(new, m)
        out |= {f"{name} {k}": np.column_stack(fc.law(np.array(m["laws"][k]), new, k)) for k in ("place", "both")}
    wt.ev.write(TMP / f"check-{y}.npz", **out)


def again(y):
    study.verify()
    pick = json.loads((OUT / "develop.json").read_text())["choice"]
    old, new = study.split(y)
    m = fc.fit_learners(old, fc.fit_laws(old), pick["ridge"], pick["folds"])
    same = json.dumps(m, indent=1) + "\n" == (OUT / f"fits/{y}.json").read_text()
    p = fc.predict(new, m)
    with np.load(TMP / f"block-{y}.npz") as z:
        print(y, "fit", same, "forecasts", all(np.array_equal(p[k], z[k]) for k in p))


def show():
    years = (*study.EARLY, *study.LATE)
    parts = []
    for y in years:
        with np.load(TMP / f"check-{y}.npz") as z:
            parts.append({k: z[k] for k in z.files})
    A = rp.load(years)
    A |= {k: np.concatenate([p[k] for p in parts]) for k in parts[0]}
    late = {k: v[A["block"] >= 2014] for k, v in A.items()}
    w, one, hit = rp.weights(late), np.ones(len(late["y"])), late["y"] > 0
    out = dict(pairs={}, spoke={})
    for a, b in (("depth place", "size"), ("place", "depth place"), ("depth both", "watch"), ("both", "depth both"), ("makoto", "depth both"), ("dealt place", "size"), ("dealt both", "watch")):
        d = fc.score(late["y"], *late[a].T) - fc.score(late["y"], *late[b].T)
        out["pairs"][f"{a} - {b}"] = v = rp.ratio(d, one, w)
        print(f"{a} - {b}".ljust(26), {k: round(x, 4) for k, x in v.items()}, " by issue", [round(float(d[late["issue"] == i].mean()), 4) for i in wt.ISSUES])
    p = {k: rp.chances(late, k, A) for k in ("size", "watch", "depth place", "depth both", "both", "makoto")}
    spoke = {k: ((v >= rp.SURE) | (v <= 1 - rp.SURE)) * one for k, v in p.items()}
    for k, v in p.items():
        s = rp.said(v, hit, w)
        out["spoke"][k] = dict(spoke=s["spoke"], right=s["right"], yes=[s["yes"]["true"], s["yes"]["said"]], no=[s["no"]["true"], s["no"]["said"]], makoto_over_it=rp.ratio(spoke["makoto"], spoke[k], w))
        print(k.ljust(12), s["spoke"], round(s["right"]["value"], 3), out["spoke"][k]["yes"], out["spoke"][k]["no"], "makoto speaks", {a: round(b, 3) for a, b in out["spoke"][k]["makoto_over_it"].items()})
    # Distinct main shocks behind the statements, and those in quiet zones.
    r = wt.table()
    lately = dict(zip(zip(r["id"], r["issue"]), r["lately"]))
    quiet = np.array([lately[k] == 0 for k in zip(late["id"], late["issue"])])
    yes, no = p["makoto"] >= rp.SURE, p["makoto"] <= 1 - rp.SURE
    out["distinct"] = {}
    for name, j in (("all", one > 0), ("quiet zone", quiet), ("zone active in the past 30 days", ~quiet)):
        out["distinct"][name] = v = dict(yes=[int(hit[yes & j].sum()), int((yes & j).sum())], yes_main_shocks=len(np.unique(late["id"][yes & j])), no=[int((~hit[no & j]).sum()), int((no & j).sum())], no_main_shocks=len(np.unique(late["id"][no & j])))
        print(name, v)
    # A "yes" is most useful once it says more than "a great earthquake just happened".
    big = late["m"] >= 6.95
    out["yes_by_size"] = {k: [int(hit[yes & j].sum()), int((yes & j).sum()), len(np.unique(late["id"][yes & j]))] for k, j in (("M7+", big), ("below M7", ~big))}
    print(out["yes_by_size"])
    study.write(OUT / "checks.json", out)


if __name__ == "__main__":
    job, *args = sys.argv[1:]
    dict(fit=fit, again=again, show=show)[job](*map(int, args))
