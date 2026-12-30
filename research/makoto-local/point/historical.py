"""Decode only the archived predictors needed by a historical 150 km query."""

import ast
from bisect import bisect_left
from datetime import date
from functools import cache
from hashlib import sha256
import json
import math as m
from pathlib import Path
import struct
import subprocess
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[3]
CACHE = ROOT / ".cache"
LOCAL = "makoto-local/neighborhood"
FIRST = "makoto-first"
PAST = "makoto-horizons"
EARLY = "reliability-next"
MANIFEST = {
    LOCAL: "cfcac597e36cc69c247065df50768b536cf90f19710b7d0983d9afbb697806b1",
    FIRST: "ed16b6ae7443d4a44ad8163395eab27d4325c61d1e24790805d2d7ebc3e5aa0c",
    PAST: "00d0ea60ae336f722684bd2333ca4e7a5846781d4ebd2b6786c61ef19bfa5026",
    EARLY: "544cfabd85932231804376fb9ed0b07fd060bfdf0368e9c670d2c44d2cde9ea6",
}
N = 130392
RADIUS = 150.0
EARTH = 6371.0
EPOCH = date(1970, 1, 1)
GROUPS = (
    (0, 1, 2, 3),
    (0, 4, 5, 7),
    (0, 6, 8, 9),
    (0, 10, 11, 12),
    (0, 13, 14, 15),
    (0, 16, 17, 18),
    (1, 7, 12, 16),
    (5, 8, 17, 19),
)
METHODS = (
    "soonPoisson",
    "soon",
    "oldProduct",
    "statePoisson",
    "stateProduct",
    "ridge",
    "cart",
    "makoto",
)


def require(ok, msg):
    if not ok:
        raise ValueError(msg)


@cache
def manifest(study):
    data = (ROOT / "research" / study / "SHA256SUMS").read_bytes()
    require(
        sha256(data).hexdigest() == MANIFEST[study],
        f"Changed release manifest in {study}",
    )
    return {
        name.removeprefix("./"): h
        for h, name in (r.split("  ", 1) for r in data.decode().splitlines())
    }


@cache
def read(study, file):
    data = (ROOT / "research" / study / file).read_bytes()
    require(
        sha256(data).hexdigest() == manifest(study).get(file), f"Changed {study}/{file}"
    )
    return json.loads(data)


def inside(a, b, x, y):
    v = (
        m.sin(m.radians(x - a) / 2) ** 2
        + m.cos(m.radians(a)) * m.cos(m.radians(x)) * m.sin(m.radians(y - b) / 2) ** 2
    )
    return v <= m.sin(RADIUS / (2 * EARTH)) ** 2


def members(lat, lon):
    cols = []
    left = 0
    for j in range(320):
        width = round(640 * m.sin(m.pi * (j + 0.5) / 320))
        phi = m.degrees(m.asin((2 * left + width) / N - 1))
        if abs(phi - lat) <= m.degrees(RADIUS / EARTH):
            cols.extend(
                left + k
                for k in range(width)
                if inside(lat, lon, phi, 360 * (k + 0.5) / width - 180)
            )
        left += width
    require(left == N and cols, "Empty or invalid forecast grid")
    return cols


def decompress(path):
    require(path.is_file(), f"Missing local archive {path.name}")
    return subprocess.check_output(["zstd", "-dcq", str(path)], stderr=subprocess.PIPE)


def unpack(format, data, start):
    return struct.unpack_from("<" + format, data, start)[0]


def single(x):
    return struct.unpack("<f", struct.pack("<f", x))[0]


def soon(cells, h, y, t):
    folder = CACHE / "showcase/v1"
    rows = json.loads((folder / f"ledger-{h}-{y}.json").read_bytes())
    idx = (t - rows[0]["t"]) // h
    require(
        0 <= idx < len(rows) and (rows[idx]["t"], rows[idx]["ends"]) == (t, t + h),
        "Issue missing from grid ledger",
    )
    # Each chunk stores five grids. Decode the fifth (Soon) with a
    # per-cell XOR prefix up to this issue, then apply its historical level.
    start = 24 * (idx // 24)
    count = min(24, len(rows) - start)
    raw = decompress(folder / f"world-{h}-{y}-{start:03d}.zst")
    require(len(raw) == 5 * N * count * 4, "Incomplete Soon grid")
    values = []
    for cell in cells:
        word = 0
        for j in range(idx - start + 1):
            word ^= unpack("I", raw, 4 * ((4 * N + cell) * count + j))
        values.append(
            struct.unpack("<f", struct.pack("<I", word))[0] * rows[idx]["level"][1]
        )
    require(all(m.isfinite(v) and v > 0 for v in values), "Invalid Soon grid value")
    return values


def npy(data):
    require(data[:8] == b"\x93NUMPY\x01\x00", "Unsupported array header")
    offset = 10 + unpack("H", data, 8)
    require(offset < 4096, "Invalid array header")
    return ast.literal_eval(data[10:offset].decode("ascii").strip()), offset


def table(file, cells, y, cols):
    with ZipFile(CACHE / file) as z:
        last = z.read("last.npy")
        raw = z.read("x.npy")
    require(
        unpack("q", last, npy(last)[1]) < (date(y, 1, 1) - EPOCH).days - 2,
        "History cutoff violated",
    )
    info, offset = npy(raw)
    require(
        info["shape"] == (N, cols) and info["descr"] == "<f4",
        "Incompatible historical features",
    )
    if info["fortran_order"]:
        return [
            [unpack("f", raw, offset + 4 * (N * j + i)) for j in range(cols)]
            for i in cells
        ]
    return [
        list(struct.unpack_from(f"<{cols}f", raw, offset + 4 * cols * i)) for i in cells
    ]


def background(h, y, cells):
    rows = []
    with (CACHE / f"residual/v1/background-{h}-{y}.bin").open("rb") as f:
        for i in cells:
            f.seek(i * 84 + 20)
            rows.append(struct.unpack("<16f", f.read(64)))
    return rows


def recent(h, y, t, s, cells):
    # Records are ordered by issue and cell. Skip all count fields.
    data = decompress(CACHE / f"reliability-next/v1/{h}-{y}-{s}.zst")
    require(len(data) % 44 == 0, "Invalid dynamic predictor archive")
    rows = range(len(data) // 44)
    j = bisect_left(rows, t, key=lambda i: unpack("H", data, 44 * i))
    k = bisect_left(rows, t + 1, key=lambda i: unpack("H", data, 44 * i))
    target = set(cells)
    out = {}
    for i in range(j, k):
        cell = unpack("I", data, 44 * i + 2)
        if cell in target:
            out[cell] = struct.unpack_from("<28b", data, 44 * i + 16)
    return out


def clip(x, r):
    return max(-r, min(r, x))


def dot(coef, x):
    return m.fsum(w * v for w, v in zip(coef, x, strict=True))


def design(r, x):
    return [1.0] + [
        clip(round(32 * (v - u) / sd), 128) / 32
        for v, u, sd in zip(x, r["center"], r["sd"], strict=True)
    ]


def tree_size(node):
    if isinstance(node, int):
        return 1
    return tree_size(node["left"]) + tree_size(node["right"])


def expansion(r, x, method):
    def form(unit, values):
        return unit["b"] + dot(unit["w"], values)

    for axes, trial in zip(r.get("groups", GROUPS), r["rules"], strict=True):
        inputs = [x[j + 1] for j in axes]
        if method == "makoto":
            for family in ("relu", "deep"):
                v = inputs.copy()
                for unit in trial[family]["units"]:
                    v.append(max(0.0, form(unit, v)))
                    yield v[-1]
        node = trial["cart" if method == "cart" else "geometry"]["tree"]
        if node is None:
            continue
        size = tree_size(node)
        while not isinstance(node, int):
            left = all(
                form(node[k], inputs) <= node["cut"]
                for k in ("a", "b")
                if node[k] is not None
            )
            node = node["left" if left else "right"]
        for j in range(size):
            yield int(node == j)


def effect(record, raw, method="makoto"):
    """Evaluate the exported model with its original, task-specific clipping."""
    x = design(record, raw)
    linear = dot(record["beta"], x)
    task = record.get("task", "count")
    change = 0.0
    if method != "ridge":
        terms = record[method]
        change = dot(terms["alpha"], expansion(record, x, method)) - dot(
            terms["remove"], x
        )
    if task == "neighborhood":
        return m.exp(clip(linear, 0.85) + clip(change, 0.35))
    if task == "mark":
        return 1 / (1 + (0.08 / 0.92) * m.exp(-clip(linear + clip(change, 0.8), 4)))
    return m.exp(clip(0.65 * (clip(linear, 0.6) + clip(change, 0.32)), 0.47))


def report(v):
    if v is None or v[24] <= 0:
        return 0
    return 4 if v[3] >= 22 else 3 if v[3] >= 0 else 2 if v[4] >= -9 else 1


def probabilities(lat, lon, issue, h):
    y = issue.year - issue.year % 2
    require(2014 <= y <= 2026 and h in (1, 7, 30), "Outside the historical study")
    t = (issue - EPOCH).days
    ids = members(lat, lon)
    mu = soon(ids, h, y, t)
    spatial = table(f"makoto-horizons/v1/spatial-{y}.npz", ids, y, 20)
    history = table(f"makoto-first/v1/history-{y}.npz", ids, y, 22)
    # Time-independent features stop before this two-year block. Only
    # the archived recent predictors switch with the report simulation.
    fixed = background(h, y, ids)
    ridge = [
        read(EARLY, f"results/models/{h}-{y}-{k}.json") for k in ("fixed", "dynamic")
    ]
    previous = [read(PAST, f"results/fits/{y}-{k}.json") for k in ("first", "extra")]
    state, mark = [read(FIRST, f"results/fits/{y}-{k}.json") for k in ("state", "mark")]
    model = read(LOCAL, f"fits/{y}.json")
    require(
        model["trainingBlocks"] == list(range(2010, y, 2)), "Invalid training cutoff"
    )
    curves = read(
        EARLY, "results/extension.json" if y == 2026 else "results/replay.json"
    )
    steady = [m.exp(x[0]) for x in spatial]
    deep = bisect_left([0.08, 0.2, 0.45], m.fsum(x[12] for x in spatial) / len(ids))
    common = []
    for j, x in enumerate(spatial):
        rel = mu[j] / (steady[j] * h)
        high = rel > 3
        scale = m.sqrt(effect(state, history[j] + [int(high)]))
        profile = [
            bisect_left([0.00008, 0.0005], steady[j]),
            bisect_left([0.12, 0.45], x[12]),
        ]
        common.append(
            (rel, scale, profile, effect(previous[0], x), effect(previous[1], x))
        )
    out = {}
    for s, mode in enumerate(("revised", "delayed")):
        param = curves[mode][str(h)]["curves"][str(y)]
        q = param["q"]
        alpha, b = param["parameters"][0]
        recent_rows = recent(h, y, t, s, ids)
        old, means, current = [], [], []
        activity = 0
        for j, i in enumerate(ids):
            rel, scale, profile, first, extra = common[j]
            dyn = recent_rows.get(i)
            model0 = ridge[int(dyn is not None)]
            raw = fixed[j] if dyn is None else [v / 32 for v in dyn]
            # Recover the earlier ridge and its attenuated anchor.
            adj = 0.8 * clip(dot(model0["beta"], design(model0, raw)), 0.8)
            anchor = mu[j] * m.exp(
                adj * (0.25 if h == 30 or (h == 7 and dyn is not None) else 1.0)
            )
            a = q * anchor if h == 30 else m.log1p(b * alpha * anchor) / b
            p = -m.expm1(-a)
            old.append(a - m.log1p(-p * (first - 1)))
            mean = p + p * (1 - p) * (first - 1) + (anchor - p) * extra
            # The state fit adjusts a 60/40 geometric blend at half strength.
            rate = scale * mean * (mu[j] * m.exp(adj) / mean) ** 0.4
            means.append(rate)
            flag = report(dyn)
            activity = max(activity, flag)
            u = max(-36, min(12, m.floor(2 * m.log2(rate) + 0.5))) / 2
            v = max(-3, min(8, m.floor(m.log2(rel) + 0.5)))
            features = [
                u,
                m.log2(h),
                v,
                profile[0],
                flag > 0,
                flag >= 2,
                flag >= 3,
                flag >= 4,
                profile[1],
            ]
            current.append(-m.log1p(m.expm1(-rate) * effect(mark, features)))
        lam = m.fsum(current)
        total = m.fsum(means)
        # The regional study retained single precision for its stored
        # offset, while constructing predictor bins from the original sum.
        offset = single(lam)
        predictors = [
            max(-40, min(8, round(m.log2(offset)))),
            m.log2(h),
            max(-5, min(10, round(m.log2(total / (h * m.fsum(steady)))))),
            min(7, int(8 * max(means) / total)),
            min(7, int(8 * lam / total)),
            deep,
            activity,
            int(any(row[0] > 3 for row in common)),
        ]
        levels = [m.fsum(mu), q * m.fsum(mu), m.fsum(old), total, lam]
        levels.extend(offset * effect(model, predictors, k) for k in METHODS[-3:])
        require(
            all(0 < z and m.isfinite(z) for z in levels), "Invalid fitted probability"
        )
        out[mode] = {k: -m.expm1(-v) for k, v in zip(METHODS, levels, strict=True)}
    return len(ids), out
