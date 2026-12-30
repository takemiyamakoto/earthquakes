"""Strictly historical inputs, adjusted for missing reports without changing Soon."""

from datetime import date
from functools import cache
import csv
import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path
import numpy as np

HOME = Path(__file__).resolve().parent
ROOT = HOME.parents[1]
C = ROOT / ".cache/reliability-next/v1"
OUT = HOME / "results"
OLD = ROOT / "research/residual"
sys.path.append(str(OLD))
import independent as previous  # noqa: E402, F401
from independent import N, ROW, SHOWCASE, daynum, rings, regions  # noqa: E402

SCENARIOS = ("revised", "delayed")
HORIZONS = (1, 7, 30)
TRIALS = ("ridge", "cart", "relu", "deep", "geometry", "mixed")
POOL = ("mixed", "deep", "relu", "geometry")
PHASES = dict(
    dev=tuple(range(2004, 2014, 2)),
    replay=tuple(range(2014, 2026, 2)),
    extension=(2026,),
)
BLOCKS = tuple(range(2000, 2027, 2))
RAW = ROOT / ".cache/residual/v1"
DECISION = OUT / "choice.json"


def read(p):
    return json.loads(p.read_bytes())


def digest(p):
    with open(p, "rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def exact(p, data):
    p.parent.mkdir(exist_ok=True, parents=True)
    if p.exists():
        if p.read_bytes() != data:
            raise ValueError(f"Existing result differs {p}")
    else:
        with p.open("xb") as f:
            f.write(data)


def save(p, d):
    exact(p, (json.dumps(d, allow_nan=False, separators=(",", ":")) + "\n").encode())


def table(part, h, y):
    assert h in HORIZONS and y in BLOCKS and part in ("active", "background", "delayed")
    return np.memmap(RAW / f"{part}-{h}-{y}.bin", mode="r", dtype=ROW)


@cache
def ledger(h, y):
    assert y in BLOCKS and h in HORIZONS
    days = read(SHOWCASE / f"ledger-{h}-{y}.json")
    assert len(days) == (min(daynum(y + 2), daynum(2026, 12, 22)) - daynum(y)) // h
    for j, d in enumerate(days):
        assert d["t"] == daynum(y) + h * j and d["ends"] == d["t"] + h
    return days


def grids(h, y, full=True):
    days = ledger(h, y)
    for j in range(0, len(days), 24):
        chunk = days[j : j + 24]
        buf = subprocess.check_output(
            ["zstd", "-dcq", SHOWCASE / f"world-{h}-{y}-{j:03d}.zst"]
        )
        allgrids = np.frombuffer(buf, dtype="<u4").reshape(5, N, len(chunk))

        def decode(k):
            raw = (
                np.bitwise_xor.accumulate(allgrids[k], axis=1, dtype="<u4")
                .view("<f4")
                .T
            )
            assert np.all(raw > 0)
            return np.ascontiguousarray(raw)

        soon = decode(4).astype(float)
        refs = [decode(k) for k in (1, 3)] if full else []
        for i, d in enumerate(chunk):
            assert abs(soon[i].sum() - d["due"][1]) < 1e-9
            yield d, soon[i] * d["level"][1], [a[i] for a in refs]


WIDTH = rings(320)
START = WIDTH.cumsum() - WIDTH
LONG = np.concatenate([360 * (np.arange(w) + 0.5) / w - 180 for w in WIDTH])


@cache
def labels():
    # The catalog is used only after forecasting, to score and train earlier windows.
    byday = {}
    for file in ["history", "catalog", "confirm-2026"]:
        with (ROOT / "data" / f"{file}.csv").open() as f:
            for r in csv.DictReader(f):
                if float(r["mag"]) < 5:
                    continue
                t = (date.fromisoformat(r["time"][:10]) - date(1970, 1, 1)).days
                assert t < daynum(2026, 12, 22)
                lat = np.deg2rad(float(r["latitude"]))
                k = (
                    int(
                        START.searchsorted(int(N * (1 + np.sin(lat)) / 2), side="right")
                    )
                    - 1
                )
                lon = (float(r["longitude"]) + 180) % 360
                i = int(START[k]) + min(int(WIDTH[k]) - 1, int(lon * WIDTH[k] / 360))
                byday.setdefault(t, []).append(i)
    return byday


def actual(d):
    ids = [i for t in range(d["t"], d["ends"]) for i in labels().get(t, ())]
    assert len(ids) == d["n"] and len(set(ids)) == d["occupied"]
    return np.bincount(np.asarray(ids, dtype=int), minlength=N).astype(np.int16)


# Fixed units for the compact feature tape. No fitting or clipping based on later data.
MID = np.array(
    [
        -6,
        0,
        3,
        5,
        1.5,
        0.5,
        -5,
        0,
        0.7,
        0.3,
        0.1,
        0,
        -0.5,
        -2,
        0,
        -2,
        -8,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ],
    float,
)
SCALE = np.array(
    [
        2,
        1,
        1.5,
        1.5,
        1.5,
        0.5,
        3,
        0.75,
        0.4,
        0.5,
        0.5,
        1,
        1,
        1,
        0.5,
        1.5,
        2,
        1,
        1,
        1,
        2,
        1,
        1.5,
        1.5,
        1,
        1,
        1,
        1,
    ],
    float,
)
DYN = np.dtype(
    [
        ("day", "<u2"),
        ("cell", "<u4"),
        ("n", "<u2"),
        ("mu", "<f8"),
        ("z", "i1", (len(MID),)),
    ]
)


def inputs(a, bx, soon, refs, last, d, h, delay):
    """Accept only predictors, never labels. Rows are in cell order."""
    high = np.flatnonzero(soon >= h * 0.001)
    idx = np.union1d(a["cell"], high)
    j = idx.searchsorted(a["cell"])
    v = np.zeros((len(idx), len(MID)))
    v[:, 0] = np.log(soon[idx] / h)
    v[:, 1] = np.log(soon[idx] / (refs[1][idx].astype(float) * d["level"][0]))
    v[:, 2:6] = [np.log(169), 4, 0, 1]
    v[:, 6] = np.log(1e-6)
    v[:, 13] = v[:, 15] = -np.log(8.0)
    if len(j):
        assert np.max(np.abs(v[j, :2] - a["x"][:, :2])) < 1e-5
        v[j, :16] = a["x"]
    v[:, 16:20] = bx[idx][:, [0, 1, 7, 15]]
    v[:, 20] = v[:, 0] - v[:, 16]
    v[:, 21] = np.log(soon[idx] / refs[0][idx])
    v[:, 22] = np.log(soon[idx] / last[idx]) if last is not None else 0.0
    reg = regions()
    mass = np.bincount(reg, weights=soon)
    v[:, 23] = np.log(soon[idx] / mass[reg[idx]]) + 4
    v[j, 24] = 1
    v[:, 25] = int(delay)
    v[:, 26] = v[:, 24] * int(delay)
    v[:, 27] = bx[idx, 13]
    z = np.rint(np.clip((v - MID) / SCALE, -3.96, 3.96) * 32).astype("i1")
    return idx, z


def path(h, y, s):
    return C / f"{h}-{y}-{s}.zst"


def pack(h, y, s, raw):
    buf = subprocess.run(
        ["zstd", "-1", "-cq"], input=raw, stdout=subprocess.PIPE, check=True
    ).stdout
    exact(path(h, y, s), buf)


def dynamic(h, y, s):
    return np.frombuffer(
        subprocess.check_output(["zstd", "-dcq", path(h, y, s)]), dtype=DYN
    )


def fixed(h, y, s):
    return np.load(C / f"fixed-{h}-{y}-{s}.npy", allow_pickle=False)


def prepare(h, y):
    import io

    assert y in BLOCKS and (y < 2014 or DECISION.exists())
    b = table("background", h, y)
    assert np.array_equal(b["cell"], np.arange(N))
    rows = [table(p, h, y) for p in ("active", "delayed")]
    records = [[], []]
    accum = np.zeros((2, N, 2))
    full = np.zeros((N, 2))
    last = None
    for day, soon, refs in grids(h, y):
        obs = actual(day)
        t = day["t"]
        full[:, 0] += soon
        full[:, 1] += obs
        for s, arr in enumerate(rows):
            lo, hi = arr["day"].searchsorted([t, t + 1])
            a = arr[lo:hi]
            assert len(a) == day[("modeled", "delayed")[s]]
            assert np.array_equal(a["y"], obs[a["cell"]])
            assert np.max(np.abs(a["mu"] - soon[a["cell"]]), initial=0) < 1e-10
            idx, z = inputs(a[["cell", "x"]], b["x"], soon, refs, last, day, h, s)
            v = np.empty(len(idx), dtype=DYN)
            v["day"], v["cell"], v["n"], v["mu"], v["z"] = (
                t,
                idx,
                obs[idx],
                soon[idx],
                z,
            )
            records[s].append(v)
            accum[s, idx, 0] += soon[idx]
            accum[s, idx, 1] += obs[idx]
        last = soon
    for f, k in [("mu", 0), ("y", 1)]:
        assert (
            np.max(
                np.abs(
                    full[:, k]
                    - np.bincount(rows[0]["cell"], weights=rows[0][f], minlength=N)
                    - b[f]
                )
            )
            < 1e-9
        )
    for s in range(2):
        static = full - accum[s]
        assert static.min() > -1e-10
        np.maximum(static, 0, out=static)
        buff = io.BytesIO()
        np.save(buff, static, allow_pickle=False)
        exact(C / f"fixed-{h}-{y}-{s}.npy", buff.getvalue())
        pack(h, y, s, np.concatenate(records[s]).tobytes())
    print("checked", h, y, [sum(map(len, v)) for v in records], flush=True)


if __name__ == "__main__":
    from concurrent.futures import ProcessPoolExecutor
    from itertools import product

    C.mkdir(exist_ok=True, parents=True)
    phase = sys.argv[1]
    years = ((2000, 2002) if phase == "dev" else ()) + PHASES[phase]
    if phase != "dev":
        subprocess.run([sys.executable, HOME / "study.py", "check"], check=True)
    with ProcessPoolExecutor(int(os.getenv("JOBS", 4))) as pool:
        jobs = [pool.submit(prepare, h, y) for h, y in product(HORIZONS, years)]
        for job in jobs:
            job.result()
