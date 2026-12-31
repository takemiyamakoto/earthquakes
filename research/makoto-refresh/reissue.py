"""Soon itself, issued again at 06, 12 and 18 UTC in 2026.

The saved program only accepts midnight. A scratch build of the same source
reads copies of the tables with every origin moved back by the same hours, so
its midnight is the wanted hour. The forecast saved before 2026 is not refitted.
"""

import csv
import json
import shutil
import subprocess
import sys
from datetime import datetime, timedelta

import numpy as np

import events as ev
import physics as ph
from events import HOURS, NR, OUT, REGION, ROOT, TMP, N

SCRATCH = TMP / "shift"
SAVED = ROOT / ".cache/soon/2026"
TABLES = ("data/history.csv", "data/catalog.csv", "data/confirm-2026.csv")
SHIFTS = (0, 6, 12, 18)
DAYS = 355


def moved(source, target, hours):
    target.parent.mkdir(parents=True, exist_ok=True)
    with source.open() as f, target.open("w", newline="") as g:
        rows = csv.DictReader(f)
        out = csv.DictWriter(g, rows.fieldnames, lineterminator="\n")
        out.writeheader()
        for r in rows:
            at = datetime.fromisoformat(r["time"].replace("Z", "+00:00")) - timedelta(hours=hours)
            r["time"] = at.isoformat(timespec="milliseconds").replace("+00:00", "Z")
            out.writerow(r)


def issue(hours):
    """Counts for the 24 hours after each issue, by day and cell."""
    root = SCRATCH / f"at-{hours}"
    kept = root / "counts.npy"
    if kept.exists():
        return np.load(kept, mmap_mode="r")
    code = SCRATCH / "research"
    here = SCRATCH / "data"
    for t in TABLES:
        moved(ROOT / t, SCRATCH / t, hours)
    folder = SCRATCH / "saved"
    folder.mkdir(exist_ok=True)
    for name in ("1.json", "maps.bin"):
        shutil.copy(SAVED / name, folder / name)
    for name in ("small.csv", "old.csv"):
        moved(SAVED / name, folder / name, hours)
    shutil.rmtree(SCRATCH / ".cache", ignore_errors=True)
    assert here.exists() and code.exists()
    root.mkdir(exist_ok=True)
    tool = SCRATCH / "target/release/soon"
    args = ["issue", "saved", "1", "2026-01-01", "2026-12-22", "-", f"at-{hours}/out"]
    subprocess.run(["nice", str(tool), *args], cwd=SCRATCH, check=True)
    about = json.loads((root / "out.json").read_text())
    raw = np.memmap(root / "out.bin", "<f4", mode="r").reshape(len(about["starts"]), 2, N)
    np.save(kept, np.array(raw[:, 0]))
    (root / "out.bin").unlink()
    return np.load(kept, mmap_mode="r")


def score():
    b = ev.block(2026)
    day0 = b["days"][0]
    spot = b["spots"][b["event"]]
    e_day, e_cell, e_hour = spot // N - day0, spot % N, b["e_hour"]
    out = {}
    counts = [issue(h) for h in SHIFTS]
    base = np.array([m for _, m in ev.records.source(1, 2026)])
    worst = float(np.abs(counts[0][:DAYS] / base - 1).max())
    print("largest relative difference from the archived midnight grids", worst, flush=True)
    eta = ph.model(2026, "ideal")["eta"]
    everywhere = np.arange(N)
    rate = np.empty((2, len(spot)))
    due = np.zeros((2, DAYS, NR))
    for d in range(DAYS):
        for j, h in enumerate(SHIFTS):
            total, hours = ev.shapes(day0 + d + h / HOURS, everywhere)
            for kind, m in enumerate((base[d], counts[j][d].astype(float))):
                if kind == 0:
                    if j:
                        continue
                    span, first = HOURS, 0
                else:
                    span, first = 6, h
                share = ph.shares(m, total, hours, eta)[:, :span]
                due[kind, d] += np.bincount(REGION, m * share.sum(1), minlength=NR)
                e = np.flatnonzero((e_day == d) & (e_hour >= first) & (e_hour < first + span))
                rate[kind, e] = (m[:, None] * share)[e_cell[e], e_hour[e] - first]
    gain = np.log(rate[1] / rate[0])
    n = len(gain)
    quarter = ((b["days"] / 91.3125).astype(int) - int(day0 / 91.3125))[e_day]
    size = 5 * NR
    g = np.bincount(quarter * NR + REGION[e_cell], gain, minlength=size)
    q = np.repeat((b["days"] / 91.3125).astype(int) - int(day0 / 91.3125), NR) * NR + np.tile(np.arange(NR), DAYS)
    g -= np.bincount(q, (due[1] - due[0]).ravel(), minlength=size)
    c = np.bincount(quarter * NR + REGION[e_cell], minlength=size)
    keep = np.repeat(np.bincount(q // NR, minlength=5) > 0, NR)
    g, c = g[keep], c[keep]
    rng = np.random.default_rng(3)
    draws = []
    for _ in range(2000):
        w = np.bincount(rng.integers(len(g), size=len(g)), minlength=len(g))
        draws.append(w @ g / (w @ c))
    out = dict(
        events=n,
        every_hours=6,
        reports="ideal",
        gain=float(g.sum() / n),
        region_quarter=np.quantile(draws, [0.025, 0.975]).tolist(),
        expected=dict(midnight=float(due[0].sum()), reissued=float(due[1].sum())),
        archive_difference=worst,
    )
    (OUT / "reissued.json").write_text(json.dumps(out, indent=1) + "\n")
    ev.write(TMP / "reissued.npz", gain=gain, rate=rate, due=due)
    print(json.dumps(out, indent=1))


def against():
    """Soon every six hours minus the simple updates every six hours.

    The simple updates get their own fit for that interval, as in cadence.py.
    """
    import assess
    import hourly

    b, every = ev.block(2026), 6
    causes, left = ph.causes, ph.left
    ph.causes, ph.left = (lambda b, m, e=every: causes(b, m, e)), (lambda t, e=every: left(t, e))
    fit = ph.fit(range(2000, 2026, 2), "ideal")
    ph.model = lambda *_: fit
    simple = hourly.compare(2026, "ideal", every)
    with np.load(TMP / "reissued.npz") as z:
        gain, due = z["gain"], z["due"]
    spot = b["spots"][b["event"]]
    quarter, row = np.unique((b["days"] / assess.QUARTER).astype(int), return_inverse=True)
    at = row[spot // N - b["days"][0]] * NR + REGION[spot % N]
    size = (len(quarter), NR)
    d = np.bincount(at, gain - simple["gain"], minlength=size[0] * NR).reshape(size)
    np.subtract.at(d, row, (due[1] - due[0]) - simple["extra"])
    n = np.bincount(at, minlength=size[0] * NR).reshape(size)
    seen = simple["new"] > 0
    path = OUT / "reissued.json"
    out = json.loads(path.read_text())
    out["over_simple_updates"] = dict(
        gain=float(d.sum() / n.sum()),
        **assess.ranges([d], [n]),
        log_gain={
            name: dict(events=int(w.sum()), soon=float(gain[w].mean()), simple=float(simple["gain"][w].mean()))
            for name, w in (("a report nearby", seen), ("no report nearby", ~seen))
        },
    )
    path.write_text(json.dumps(out, indent=1) + "\n")
    print(json.dumps(out["over_simple_updates"], indent=1))


if __name__ == "__main__":
    if sys.argv[1:] == ["against"]:
        against()
    elif len(sys.argv) > 1:
        issue(int(sys.argv[1]))
    else:
        score()
