"""Soon as it could really have been issued in 2026, from reports already listed.

Runs a scratch copy of Soon with as-known.patch applied. It hides each report
until USGS listed it. `research/soon` is not touched.
"""

import csv
import json
import os
import shutil
import subprocess
import sys

import numpy as np

import arrivals as ar
import reissue
from arrivals import HOURS, REGION, TMP, N, collect, ev

SCRATCH = TMP / "scratch"
TOOL = SCRATCH / "research/soon/target/release/soon"
SHIFTS = (0, 6, 12, 18)
START, END = "2026-01-01", "2026-12-22"
# Days since 1 January to rebuild exactly. The later four follow the M7.5 of
# 24 March, a quiet spell, the M7.8 of 14 August and the M6.8 of 24 October.
CHECKS = (20, 83, 150, 226, 297)
EARLY = "2025-09-01"


def stamp(day):
    at = ev.EPOCH + ev.datetime.resolution * int(round(day * 86400e3)) * 1000
    return at.isoformat(timespec="milliseconds").replace("+00:00", "Z")


def listing():
    """When each report was listed. Small ones of late 2025 have drawn delays."""
    ids, x = ar.table()
    out = dict(zip(ids, (x[:, 0] + ar.delays()).tolist()))
    known = ar.histories()
    waits = [[], []]
    for j, k in enumerate(ids):
        if k in known and x[j, 4] < collect.ALL_FROM - 1e-9:
            waits[int(x[j, 4] >= 4.5 - 1e-9)].append((REGION[ev.cell(x[j : j + 1, 1], x[j : j + 1, 2])][0], ar.delay(known[k])))
    rng = np.random.default_rng(ar.SEED + 1)
    with (reissue.SAVED / "small.csv").open() as f:
        for r in csv.DictReader(f):
            if EARLY <= r["time"] < collect.START:
                mine = waits[int(float(r["mag"]) >= 4.5 - 1e-9)]
                home = REGION[ev.cell(np.array([float(r["latitude"])]), np.array([float(r["longitude"])]))][0]
                near = [w for g, w in mine if g == home]
                pool = near if len(near) >= 10 else [w for _, w in mine]
                at = (ev.datetime.fromisoformat(r["time"].replace("Z", "+00:00")) - ev.EPOCH).total_seconds() / 86400
                out[r["id"]] = at + pool[rng.integers(len(pool))]
    return out


def folder(hours):
    """Each issue time has its own tables, so that they can run side by side."""
    return SCRATCH / f"at-{hours}"


def tables(hours):
    """Tables and listing times with every time moved back by some hours."""
    at = folder(hours)
    mark = at / "hours"
    if mark.exists() and mark.read_text() == str(hours):
        return
    mark.unlink(missing_ok=True)
    for t in reissue.TABLES:
        reissue.moved(collect.ROOT / t, at / t, hours)
    for name in ("small.csv", "old.csv"):
        reissue.moved(reissue.SAVED / name, at / "saved" / name, hours)
    for name in ("1.json", "maps.bin"):
        shutil.copy(reissue.SAVED / name, at / "saved" / name)
    with (at / "data/listed.csv").open("w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(("id", "listed"))
        w.writerows((k, stamp(t - hours / HOURS)) for k, t in listing().items())
    (at / "data/nothing.csv").write_text("id,listed\n")
    mark.write_text(str(hours))


def tool(hours, out, *more, end=END):
    args = ["nice", str(TOOL), "issue", "saved", "1", START, end, "-", str(SCRATCH / out), *more]
    subprocess.run(args, env=os.environ | dict(SOON_ROOT=str(folder(hours).resolve())), check=True)


def counts(out):
    about = json.loads((SCRATCH / f"{out}.json").read_text())
    raw = np.memmap(SCRATCH / f"{out}.bin", "<f4", mode="r").reshape(len(about["starts"]), 2, N)
    return np.array(raw[:, 0]), np.array(about["level"])


def issue(hours):
    kept = SCRATCH / f"known-{hours}.npz"
    if not kept.exists():
        tables(hours)
        tool(hours, f"known-{hours}", "data/listed.csv")
        c, level = counts(f"known-{hours}")
        ev.write(kept, counts=c, level=level)
        (SCRATCH / f"known-{hours}.bin").unlink()
    with np.load(kept) as z:
        return z["counts"], z["level"]


def plain():
    """With no delays, January must come back exactly as the unchanged program gave it."""
    tables(0)
    tool(0, "plain", "data/nothing.csv", end="2026-02-01")
    c, _ = counts("plain")
    old = np.load(reissue.SCRATCH / "at-0/counts.npy", mmap_mode="r")[: len(c)]
    out = dict(no_delay=dict(days=len(c), largest_difference=float(np.abs(c / old - 1).max()), identical=bool(np.array_equal(c, old))))
    (SCRATCH / "check.json").write_text(json.dumps(out))
    print(out)


def exact():
    """Midnight issues of a few days by the unchanged code, from only what was listed."""
    tables(0)
    tool(0, "exact", "data/listed.csv", ",".join(map(str, CHECKS)))
    np.save(SCRATCH / "exact.npy", np.fromfile(SCRATCH / "exact.check", "<f4").reshape(len(CHECKS), N).astype(float))


def days():
    """Only the days of CHECKS, set against the exact rebuilds. Quick enough to repeat."""
    tables(0)
    os.environ["SOON_ONLY"] = ",".join(map(str, CHECKS))
    tool(0, "days", "data/listed.csv")
    del os.environ["SOON_ONLY"]
    c, level = counts("days")
    exact = np.load(SCRATCH / "exact.npy")
    for d, x, y in zip(CHECKS, c / level[:, None], exact, strict=True):
        q = np.log(x / y)
        print(d, dict(total=float(x.sum() / y.sum()), mean_change=float(y @ np.abs(q) / y.sum()), largest=float(np.abs(q).max())))


if __name__ == "__main__":
    {"plain": plain, "exact": exact, "days": days, "tables": lambda: tables(0)}.get(sys.argv[1], lambda: issue(int(sys.argv[1])))()
