"""Develop on 1998-2013, lock, then forecast every later block once.

    study.py develop YEAR | choose | lock | block YEAR
"""

import hashlib
import json
import sys
from datetime import datetime, timezone

import numpy as np

import forecast as fc
import watch as wt
from watch import HERE, OUT, ROOT, TMP, ev  # isort: skip

EARLY = tuple(range(1998, 2014, 2))
LATE = tuple(range(2014, 2028, 2))
RIDGE = (3.0, 10.0, 30.0, 100.0, 300.0)
FOLDS = (30.0, 100.0, 300.0, 1000.0, 3000.0)
LOCK = OUT / "choice.json"
CODE = ("PLAN.md", "watch.py", "forecast.py", "study.py", "report.py", "test_sequence.py")


def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=1) + "\n")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def split(y, r=None):
    """Main shocks whose last window closed before the block, and those in it."""
    r = r or wt.table()
    years = wt.year(r["t"])
    last = r["t"] + wt.ISSUES[-1] + wt.SPAN < ev.a.daynum(y)
    return wt.take(r, last), wt.take(r, (years >= y) & (years < y + 2))


def develop(y):
    assert y in EARLY
    old, new = split(y)
    laws, out = fc.fit_laws(old), dict(rows=len(new["y"]))
    for ridge in RIDGE:
        for folds in FOLDS:
            m = fc.fit_learners(old, laws, ridge, dict(cart=folds, makoto=folds))
            got = {k: float(fc.score(new["y"], *v.T).sum()) for k, v in fc.predict(new, m).items()}
            out |= {k: got[k] for k in (*fc.LAWS,)} | {f"ridge {ridge:g}": got["ridge"]}
            out |= {f"{k} {ridge:g} {folds:g}": got[k] for k in ("cart", "makoto")}
    write(TMP / f"dev/{y}.json", out)
    print(y, len(old["y"]), "->", len(new["y"]), {k: round(out[k] / out["rows"], 4) for k in fc.LAWS}, flush=True)


def choose():
    got = [json.loads((TMP / f"dev/{y}.json").read_text()) for y in EARLY]
    n = sum(g["rows"] for g in got)
    table = {k: sum(g[k] for g in got) / n for k in got[0] if k != "rows"}
    ridge = max(RIDGE, key=lambda p: table[f"ridge {p:g}"])
    folds = {k: max(FOLDS, key=lambda p: table[f"{k} {ridge:g} {p:g}"]) for k in ("cart", "makoto")}
    write(OUT / "develop.json", dict(years=EARLY, rows=n, score=table, choice=dict(ridge=ridge, folds=folds)))
    for k in fc.LAWS:
        print(k, round(table[k], 5))
    print("ridge", {p: round(table[f"ridge {p:g}"], 5) for p in RIDGE}, "->", ridge)
    for k in folds:
        print(k, {p: round(table[f"{k} {ridge:g} {p:g}"], 5) for p in FOLDS}, "->", folds[k])


def state():
    files = [HERE / n for n in CODE] + [OUT / "develop.json", TMP / "rows.npz", ROOT / "research/makoto-yield/places.py"]
    files += [*ev.CATALOGS[:3], ROOT / ".cache/soon/old.csv", ROOT / "data/reference/slab2.csv"]
    return {str(f.relative_to(ROOT)): digest(f) for f in files}


def verify():
    kept, now = json.loads(LOCK.read_text()), state()
    changed = [k for k, v in now.items() if kept["files"].get(k) != v]
    if changed:
        raise ValueError(f"changed since the lock: {changed}")
    return kept


def lock():
    assert not LOCK.exists() and not list(TMP.glob("block-201[4-9]*")) + list(TMP.glob("block-202*"))
    now = datetime.now(timezone.utc).isoformat(timespec="seconds")
    write(LOCK, dict(at=now, candidate="makoto", choice=json.loads((OUT / "develop.json").read_text())["choice"], files=state()))
    verify()
    print("locked", now, digest(LOCK))


def block(y):
    """Forecasts for one block with the locked choices, and with other reports."""
    if y >= 2014:
        verify()
    pick = json.loads((OUT / "develop.json").read_text())["choice"]
    old, new = split(y)
    m = fc.fit_learners(old, fc.fit_laws(old), pick["ridge"], pick["folds"])
    write(OUT / f"fits/{y}.json", m)
    keep = {k: new[k] for k in ("id", "t", "issue", "m", "n", "y", "y6")}
    ev.write(TMP / f"block-{y}.npz", **keep, six=np.array(m["six"]), **fc.predict(new, m))
    if y >= 2014:
        q = wt.pl.quakes()
        p = wt.pl.parents(q)
        other = dict(provisional=wt.provisional) | (dict(recorded=wt.recorded) if y == 2026 else {})
        for name, how in other.items():
            r = split(y, wt.rows(q, p, how(q), ev.a.daynum(y)))[1]
            ev.write(TMP / f"block-{name}-{y}.npz", **{k: r[k] for k in keep}, six=np.array(m["six"]), **fc.predict(r, m))
    print("block", y, len(old["y"]), "->", len(new["y"]), flush=True)


if __name__ == "__main__":
    job, *args = sys.argv[1:]
    if job in ("develop", "block"):
        globals()[job](int(args[0]))
    elif job in ("choose", "lock"):
        globals()[job]()
    else:
        raise SystemExit(__doc__)
