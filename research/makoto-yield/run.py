"""Develop on 2008-13, lock, then fit and score later years once.

    run.py develop YEAR MODE PENALTY | choose lines | choose folds | lock
    run.py fit YEAR MODE | score YEAR MODE
"""

import hashlib
import json
import sys
from datetime import datetime, timezone

import numpy as np

import places as pl
import regional as rg
import tally
from places import HERE, OUT, ROOT, TMP, ev  # isort: skip
import seal  # noqa: E402

YEARS = (2008, 2010, 2012)
LOCK = OUT / "choice.json"
CODE = ("PLAN.md", "AMENDMENT.md", "AMENDMENT-2.md", "AMENDMENT-3.md", "places.py", "regional.py", "tally.py", "stack.py", "groups.py", "report.py", "run.py", "test_yield.py")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=1) + "\n")


def develop(y, mode, penalty):
    """One penalty for depth and ridge, or for the folds beside the chosen lines."""
    assert y in YEARS
    kinds = [k for k in rg.KINDS if penalty in rg.PENALTIES[k]]
    lines = dict(ridge=penalty)
    if folds := (TMP / "dev/lines.json").exists() and {"cart", "makoto"} & set(kinds):
        lines = json.loads((TMP / "dev/lines.json").read_text())[mode]
        kinds = ["ridge", "cart", "makoto"]
    m = rg.train(y, mode, dict.fromkeys(rg.KINDS, penalty) | lines, kinds)
    q, (x, _) = tally.base(y, mode), pl.load(y, mode)
    law, extra = tally.score(q, 0.0, np.zeros(len(x)))
    out = dict(events=len(law), law=float(law.sum() - extra.sum()))
    for k in kinds:
        gain, extra = tally.score(q, *rg.yields(m, x, k))
        out[k] = float(gain.sum() - extra.sum()) - out["law"]
    write(TMP / f"dev/{'folds' if folds else 'lines'}-{mode}-{y}-{penalty:g}.json", out)
    print(y, mode, penalty, {k: round(out[k] / out["events"], 5) for k in kinds}, flush=True)


def choose(part):
    """Lines first, then the folds beside them."""
    table, best = {}, {}
    if part == "folds":
        old = json.loads((OUT / "develop.json").read_text())
        table, best = old["gain_over_one_law"], old["choice"]
    for mode in ev.MODES:
        for k in ("cart", "makoto") if part == "folds" else ("depth", "ridge"):
            by = {}
            for p in rg.PENALTIES[k]:
                got = [json.loads((TMP / f"dev/{part}-{mode}-{y}-{p:g}.json").read_text()) for y in YEARS]
                n = sum(g["events"] for g in got)
                by[f"{p:g}"] = dict(gain=sum(g[k] for g in got) / n, years=[g[k] / g["events"] for g in got])
            table.setdefault(mode, {})[k] = by
            pick = max(by, key=lambda p: by[p]["gain"])
            best.setdefault(mode, {})[k] = float(pick)
            print(mode, k, {p: round(v["gain"], 5) for p, v in by.items()}, "->", pick, [round(v, 4) for v in by[pick]["years"]])
    write(OUT / "develop.json", dict(years=YEARS, gain_over_one_law=table, choice=best))
    write(TMP / "dev/lines.json", {m: dict(ridge=best[m]["ridge"]) for m in best})


def state():
    files = [HERE / n for n in CODE] + ev.CATALOGS[:3]
    files += [ROOT / ".cache/soon/old.csv", ROOT / "data/reference/slab2.csv", ROOT / ".cache/sources/crust1/depthtomoho.xyz.zip"]
    files += sorted((OUT / "fits").glob("*-20[01][02468].json"))
    files = [f for f in files if not f.name.endswith(("2014.json", "2016.json", "2018.json"))]
    files += [OUT / "develop.json"] + [pl.path(y, m) for y in range(2000, 2014, 2) for m in ev.MODES]
    return {str(f.relative_to(ROOT)): digest(f) for f in files}


def verify():
    kept = json.loads(LOCK.read_text())
    changed = [k for k, v in state().items() if kept["files"][k] != v]
    if changed or kept["choice"] != rg.choice():
        raise ValueError(f"changed since the lock: {changed}")
    seal.verify()
    return kept


def lock():
    assert not LOCK.exists() and not (OUT / "fits/prompt-2014.json").exists()
    now = datetime.now(timezone.utc).isoformat(timespec="seconds")
    write(LOCK, dict(at=now, candidate="makoto", choice=rg.choice(), eighth=digest(seal.LOCK), files=state()))
    verify()
    print("locked", now, digest(LOCK))


def fit(y, mode):
    if y >= 2014:
        verify()
    m = rg.save(y, mode)
    print("fit", y, mode, {k: m[k]["terms"] for k in ("cart", "makoto")}, flush=True)


def score(y, mode):
    verify()
    assert y >= 2014
    q, (x, _), m = tally.base(y, mode), pl.load(y, mode), rg.saved(y, mode)
    got = [tally.score(q, 0.0, np.zeros(len(x)))] + [tally.score(q, *rg.yields(m, x, k)) for k in rg.KINDS]
    ev.write(TMP / f"score-{mode}-{y}.npz", **tally.pack(q["b"], *zip(*got)))
    print("scored", y, mode, flush=True)


if __name__ == "__main__":
    job, *args = sys.argv[1:]
    if job in ("fit", "score"):
        globals()[job](int(args[0]), args[1])
    elif job == "develop":
        develop(int(args[0]), args[1], float(args[2]))
    elif job == "choose":
        choose(args[0])
    else:
        lock()
