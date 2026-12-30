"""A test on 2027. Drafted, and frozen only once the project owner approves it.

    prospective.py rehearse   the whole run on 2026, from the model of before 2026
    prospective.py power      the same claims on every single year since 1998
    prospective.py freeze     before 2027, once protocol-2027.json says "final"
    prospective.py run        from March 2028, after the 2027 depth test
"""

import csv
import io
import json
import platform
import sys
from datetime import datetime, timezone

import numpy as np
import scipy

import checks
import forecast as fc
import report as rp
import study
import watch as wt
from watch import HERE, OUT, ROOT, TMP, ev, pl  # isort: skip

PROTOCOL = HERE / "protocol-2027.json"
FOLDER = HERE / "2027"
MODEL, LOCK, RESERVED = (FOLDER / n for n in ("model.json", "lock.json", "reserved.csv"))
RESULT = OUT / "confirmation-2027.json"
KINDS = ("size", "watch", "depth", "makoto")
YEARS = (*study.EARLY, *study.LATE)


def moment(text):
    return datetime.fromisoformat(text.replace("Z", "+00:00"))


def day(text):
    return (moment(text) - ev.EPOCH).total_seconds() / 86400


def past():
    """Out-of-sample forecasts of every block, with the law that knows depth alone."""
    a, more = rp.load(YEARS), []
    for y in YEARS:
        with np.load(TMP / f"check-{y}.npz") as z:
            more.append(z["depth both"])
    return a | dict(depth=np.concatenate(more))


def fit(end):
    """Everything the test needs, from sequences that closed before a day."""
    pick = json.loads((OUT / "develop.json").read_text())["choice"]
    r = wt.table()
    r = wt.take(r, r["t"] + wt.ISSUES[-1] + wt.SPAN < end)
    m = fc.fit_learners(r, fc.fit_laws(r), pick["ridge"], pick["folds"])
    m["depth"] = fc.fit_laws(checks.variant(r, "depth"))
    a = past()
    use = a["t"] + wt.ISSUES[-1] + wt.SPAN < end
    m["lines"] = {k: rp.straighten(1 - fc.none(*a[k][use].T), a["y"][use] > 0).tolist() for k in KINDS}
    return m | dict(rows=len(r["t"]), last=float(r["t"].max()))


def issue(q, m, start, end):
    """Forecasts for main shocks from a day on. q is the whole table."""
    kept, wt.END = wt.END, end
    try:
        r = wt.rows(q, pl.parents(q), start=start)
    finally:
        wt.END = kept
    p = fc.predict(r, m, ("size", "watch", "makoto"))
    d = m["depth"]
    p["depth"] = np.column_stack(fc.law(np.array(d["laws"]["both"]), fc.ready(checks.variant(r, "depth"), d), "both"))
    return {k: r[k] for k in ("id", "t", "issue", "m", "n", "y", "y6")} | p


def join(old, text):
    """Older earthquakes and the rows of a USGS table after them."""
    new = []
    for r in csv.DictReader(io.StringIO(text)):
        if r.get("type", "earthquake") == "earthquake" and float(r["mag"]) >= 4.8 - 1e-9:
            new.append((day(r["time"]), float(r["latitude"]), float(r["longitude"]), max(float(r["depth"] or 10), 0), float(r["mag"])))
    new = np.array(sorted(new))
    assert new[0, 0] > old[-1, 0]
    return np.concatenate((old, new))


def judge(q, f, lines):
    where = (np.floor((q[f["id"], 1] + 90) / 20) * 18 + np.floor((q[f["id"], 2] + 180) / 20)).astype(int)
    row = np.unique(where, return_inverse=True)[1]
    n = row.max() + 1
    rng = np.random.default_rng(12)
    w = row, n, np.array([np.bincount(rng.integers(n, size=n), minlength=n) for _ in range(rp.DRAWS)], np.float32)
    hit, one = f["y"] > 0, np.ones(len(f["y"]))
    p = {k: 1 / (1 + np.exp(-(lines[k][0] + lines[k][1] * rp.logit(1 - fc.none(*f[k].T))))) for k in KINDS}
    said = {k: rp.said(v, hit, w) for k, v in p.items()}
    spoke = {k: ((v >= rp.SURE) | (v <= 1 - rp.SURE)) * one for k, v in p.items()}
    gain = {k: rp.ratio(fc.score(f["y"], *f["makoto"].T) - fc.score(f["y"], *f[k].T), one, w) for k in KINDS[:3]}
    more = rp.ratio(spoke["makoto"], spoke["size"], w)
    right = said["makoto"]["right"]
    enough = said["makoto"]["spoke"] >= 80
    met = dict(R1=right["value"] >= 0.9 and right["low"] >= 0.8, R2=more["value"] >= 1.25 and more["low"] > 1, R3=gain["watch"]["low"] > 0, R4=gain["depth"]["low"] > 0)
    return dict(verdicts={k: ("pass" if v else "fail") if enough else "inconclusive" for k, v in met.items()}, right=right, more=more, gain=gain, said=said)


def brief(v):
    s = v["said"]["makoto"]
    return f"{s['spoke']}/{s['forecasts']} right {v['right']['value']:.3f} [{v['right']['low']:.3f}, {v['right']['high']:.3f}] yes {s['yes']['true']}/{s['yes']['said']} no {s['no']['true']}/{s['no']['said']} {v['verdicts']}"


def rehearse():
    """2026 as if it were 2027: read from a table, forecast from an older fit."""
    start = ev.a.daynum(2026)
    m, q = fit(start), pl.quakes()
    kept = json.loads((OUT / "fits/2026.json").read_text())
    assert all(json.dumps(m[k]) == json.dumps(kept[k]) for k in kept)
    q2 = join(q[q[:, 0] < start], (ROOT / "data/confirm-2026.csv").read_text())
    np.testing.assert_array_equal(q, q2)
    f = issue(q2, json.loads(json.dumps(m)), start, wt.END)
    with np.load(TMP / "block-2026.npz") as z:
        # Sums run in other batches here, so the last digit may differ.
        for k in ("id", "y", "size", "watch", "makoto"):
            np.testing.assert_allclose(f[k], z[k], rtol=1e-12, atol=0)
    v = judge(q2, f, m["lines"])
    study.write(OUT / "rehearsal-2026.json", v)
    print("2026", brief(v))


def power():
    a, q, out = past(), pl.quakes(), {}
    year = wt.year(a["t"])
    for y in range(1998, 2027):
        use = a["t"] + wt.ISSUES[-1] + wt.SPAN < ev.a.daynum(y - y % 2)
        lines = {k: rp.straighten(1 - fc.none(*a[k][use].T), a["y"][use] > 0).tolist() if use.any() else [0.0, 1.0] for k in KINDS}
        out[y] = judge(q, {k: v[year == y] for k, v in a.items()}, lines)
        print(y, brief(out[y]), flush=True)
    won = {k: sum(v["verdicts"][k] == "pass" for v in out.values()) for k in ("R1", "R2", "R3", "R4")}
    late = {k: sum(v["verdicts"][k] == "pass" for y, v in out.items() if y >= 2014) for k in won}
    study.write(OUT / "power.json", dict(years=len(out), passed=won, passed_2014_2026=late, by_year=out))
    print(len(out), "years passed", won, "of 13 since 2014", late)


def digests():
    """The protocol, model, code and data that decide the result."""
    code = {m.__file__ for m in list(sys.modules.values()) if (getattr(m, "__file__", None) or "").startswith(str(ROOT)) and "/.cache/" not in m.__file__}
    data = [ROOT / ".cache/soon/old.csv", *ev.CATALOGS[:3], ROOT / "data/reference/slab2.csv"]
    files = sorted({PROTOCOL, MODEL, HERE / "prospective.py", *data, *(ROOT / c for c in code)})
    return {str(f.relative_to(ROOT)): study.digest(f) for f in files}


def freeze():
    protocol = json.loads(PROTOCOL.read_text())
    if protocol["status"] != "final":
        sys.exit('Still a draft. The project owner sets "status" to "final".')
    if LOCK.exists():
        sys.exit("Already frozen.")
    study.write(MODEL, fit(wt.END))
    now = datetime.now(timezone.utc)
    if now >= moment(protocol["window"]["start"]):
        sys.exit("The window has opened. A freeze now would prove nothing.")
    study.write(LOCK, dict(frozen_at=now.isoformat(timespec="seconds"), python=platform.python_version(), numpy=np.__version__, scipy=scipy.__version__, files=digests()))
    print("frozen", now.isoformat(timespec="seconds"), study.digest(LOCK))


def run():
    if not LOCK.exists():
        sys.exit("Freeze the protocol first.")
    protocol, lock = json.loads(PROTOCOL.read_text()), json.loads(LOCK.read_text())
    if RESULT.exists():
        sys.exit("The run already happened.")
    if datetime.now(timezone.utc) < moment(protocol["run_from"]):
        sys.exit(f"Wait until {protocol['run_from'][:10]}. There are no interim looks.")
    if not (ROOT / protocol["after"]).exists():
        sys.exit("The 2027 depth test comes first, because this one reads depths.")
    if changed := [k for k, v in digests().items() if lock["files"].get(k) != v]:
        sys.exit("Changed since the freeze, so run from the frozen commit: " + ", ".join(changed))
    if not RESERVED.exists():
        sys.path.insert(0, str(ROOT))
        from scripts.sources import download

        RESERVED.write_bytes(download(protocol["source"]))
    m = json.loads(MODEL.read_text())
    q = join(pl.quakes(), RESERVED.read_text())
    v = judge(q, issue(q, m, *(day(protocol["window"][k]) for k in ("start", "end"))), m["lines"])
    study.write(RESULT, dict(frozen_at=lock["frozen_at"], reserved=study.digest(RESERVED)) | v)
    print("2027", brief(v))


if __name__ == "__main__":
    dict(rehearse=rehearse, power=power, freeze=freeze, run=run)[sys.argv[1]]()
