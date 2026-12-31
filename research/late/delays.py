"""When each report since 1990 was listed, and the share listed at each age.

    nice -n 10 python -B delays.py    # about a minute, in the Python of ../makoto-arrivals/RUN.md

Real histories are used where they exist. Other reports get a real delay of
another one, chosen by size, region and whether a large earthquake had just
struck nearby. Nothing later than the report itself enters its draw.
"""

import csv
import json
from collections import Counter
from functools import cache
from hashlib import blake2b
from math import inf

import numpy as np
from scipy.special import ndtr, ndtri

import sample
from sample import HERE, ROOT, TMP

DAY = 86_400_000  # milliseconds
RECENT = ROOT / ".cache/makoto-arrivals/v1/histories.jsonl"
ARRIVALS = ROOT / "research/makoto-arrivals/results/arrivals.csv"
TABLES = ("data/history.csv", "data/catalog.csv", "data/confirm-2026.csv", ".cache/soon/small.csv")
RESULT = HERE / "results/delays.json"
SEEDS = (1, 2)
#: USGS indexed everything again up to this day. Before it, a version counts
#: from the time its sender gave it. After it, from when it was indexed.
REINDEXED = "2021-01-21"
#: The tables of 2026 were fetched on this day, so no report in them came later.
FETCHED = "2026-12-24"
#: Later reports of 2026 are in the tables only if their delay was short.
WHOLE = "2026-11-01"
#: Classes of the share tables, and finer ones for draws, by least magnitude.
CLASSES = (4.0, 4.45, 4.75, 4.95)
FINE = (4.0, 4.45, 4.75, 4.95, 5.45, 5.95, 6.95)
#: More than this many days is late.
LATE = 1.0
#: A report is behind a large earthquake if it struck near and soon after one. The
#: first hour is stage 1 and the next five are stage 2. All others are stage 0.
LARGE = dict(least_mag=5.95, km=300.0)
STAGES = (1 / 24, 6 / 24)
AGES = np.round(np.geomspace(0.01, 120, 40), 5)
#: Centers of regions. Each square of five degrees belongs to that of the nearest.
REGIONS = {
    "US networks": [(52, 173), (52, -175), (55, -160), (61, -150), (65, -148), (58, -137), (50, -129), (44, -126), (47, -120), (38, -120), (39, -110), (33, -115), (32, -103), (37, -97), (19.5, -155.5), (18.5, -66)],
    "Middle America": [(24, -109), (18, -105), (16, -97), (13, -90), (9, -83), (17, -83), (18, -73), (14, -60)],
    "South America": [(5, -76), (-3, -79), (-10, -76), (-17, -71), (-24, -68), (-31, -70), (-38, -73), (-45, -74)],
    "Ridges and far south": [(80, 0), (70, -10), (62, -28), (52, -32), (40, -29), (28, -44), (12, -42), (0, -25), (-15, -13), (-32, -14), (-47, -10), (-57, -26), (-60, -50), (-55, 5), (-50, 30), (-35, 55), (-20, 67), (-5, 68), (8, 58), (-40, 80), (-48, 100), (-60, 150), (-58, -145), (-52, -120), (-35, -110), (-15, -112), (4, -104), (-42, -88), (-75, 0), (-75, 180), (75, 120)],
    "Europe and Middle East": [(36, -8), (43, 12), (38, 22), (37, 30), (39, 42), (32, 49), (28, 56), (32, 58), (42, 47), (12, 44), (15, 52), (0, 32), (-15, 35)],
    "Central Asia": [(36, 71), (40, 77), (30, 68), (30, 81), (28, 95), (22, 95), (31, 103), (36, 90), (47, 90), (55, 110), (40, 118)],
    "Japan and Kurils": [(54, 160), (48, 154), (44, 147), (40, 142), (36, 140), (31, 141), (25, 142), (32, 131), (27, 129), (24, 122)],
    "Indonesia and Philippines": [(18, 146), (12, 143), (18, 121), (12, 125), (6, 126), (0, 124), (-3, 129), (-7, 129), (-7, 122), (-9, 116), (-9, 108), (-4, 102), (2, 97), (8, 93), (13, 93), (-1, 134)],
    "Melanesia": [(-3, 142), (-6, 147), (-5, 153), (-10, 161), (-14, 167), (-20, 169), (-22, 172)],
    "Tonga to New Zealand": [(-16, -173), (-18, -178), (-24, -177), (-31, -178), (-38, 178), (-44, 170)],
}
NAMES = tuple(REGIONS)


def when(s):
    """Milliseconds since 1970."""
    at = np.datetime64(s.rstrip("Z"), "ms")
    return int(at.astype(np.int64))


def stamp(ms):
    return np.datetime_as_string(np.asarray(ms).astype("datetime64[ms]"), unit="ms") + "Z"


def stamps(ms):
    return [v + "Z" for v in np.datetime_as_string(ms.astype("datetime64[ms]"), unit="ms").tolist()]


def unit(lat, lon):
    b, c = np.radians(lat), np.radians(lon)
    return np.stack((np.cos(b) * np.cos(c), np.cos(b) * np.sin(c), np.sin(b)), -1)


#: Squares end just off whole degrees, where no epicenter lies.
SQUARE, OFF = 5, 0.00005


@cache
def squares():
    """Region of every square, from south to north and from 180 W to the east."""
    at = np.concatenate([np.full(len(v), j) for j, v in enumerate(REGIONS.values())])
    centers = unit(*np.array([c for v in REGIONS.values() for c in v], float).T)
    lat, lon = (np.arange(-end + SQUARE / 2, end, SQUARE) for end in (90, 180))
    return at[(unit(*np.meshgrid(lat, lon, indexing="ij")) @ centers.T).argmax(-1)]


def region(lat, lon):
    """Index of the region of a place."""
    g = squares()
    i, j = (np.ceil((x + end - OFF) / SQUARE).astype(int) - 1 for x, end in ((lat, 90), ((lon + 180) % 360 - 180, 180)))
    return g[np.clip(i, 0, g.shape[0] - 1), np.clip(j, 0, g.shape[1] - 1)]


@cache
def boxes():
    """The same regions as boxes [south, north, west, east] that share only edges."""
    g, out, open_ = squares(), [[] for _ in NAMES], {}

    def edge(k, end):
        return float(np.clip(k * SQUARE - end + OFF, -end, end)) if 0 < k < 2 * end // SQUARE else float(k * SQUARE - end)

    for i in range(len(g) + 1):
        cut = np.flatnonzero(np.diff(g[i])) + 1 if i < len(g) else []
        runs = {(a, b, int(g[i, a])) for a, b in zip([0, *cut], [*cut, g.shape[1]])} if i < len(g) else set()
        for (a, b, r), south in list(open_.items()):
            if (a, b, r) not in runs:
                out[r].append([edge(south, 90), edge(i, 90), edge(a, 180), edge(b, 180)])
                del open_[a, b, r]
        for run in runs:
            open_.setdefault(run, i)
    return [sorted(v) for v in out]


def order(x):
    return np.argsort(x, kind="stable")


@cache
def reports():
    """Every M4+ report of the tables, oldest first."""
    ids, rows = [], []
    for name in TABLES:
        with (ROOT / name).open() as f:
            for r in csv.DictReader(f):
                sample.allowed(r["time"])
                if float(r["mag"]) >= 4 - 1e-9:
                    ids.append(r["id"])
                    rows.append((when(r["time"]), float(r["latitude"]), float(r["longitude"]), float(r["mag"])))
    ids, x = np.array(ids), np.array(rows)
    o = np.lexsort((ids, x[:, 0]))
    assert len(set(ids.tolist())) == len(ids)
    return dict(id=ids[o], time=x[o, 0].astype(np.int64), lat=x[o, 1], lon=x[o, 2], mag=x[o, 3])


def within(r, days):
    """Whether a large earthquake had struck nearby in the last days."""
    out, u = np.zeros(len(r["time"]), bool), unit(r["lat"], r["lon"])
    near = np.cos(LARGE["km"] / 6371)
    for j in np.flatnonzero(r["mag"] >= LARGE["least_mag"]):
        a = np.searchsorted(r["time"], r["time"][j], side="right")
        b = np.searchsorted(r["time"], r["time"][j] + days * DAY, side="right")
        out[a:b] |= u[a:b] @ u[j] >= near
    return out


def behind(r):
    """Stage after a large earthquake nearby."""
    first, later = (within(r, d) for d in STAGES)
    return np.where(first, 1, np.where(later, 2, 0))


def listed(h):
    """When the first version with a magnitude was listed, or None."""
    if "origins" not in h:
        return None
    since = when(REINDEXED)
    at = [q["index"] if q["index"] >= since else q["update"] for q in h["origins"] if q["magnitude"] not in (None, "") and q["status"] != "DELETE"]
    return min(at) if at else None


@cache
def histories():
    """Real listing times, and which sample each is from."""
    out, why = {}, {}
    drawn = json.loads(sample.WHY.read_text()) if sample.WHY.exists() else {}
    for path, name in ((RECENT, "2026"), (sample.PROBE, "random"), (sample.KEPT, "random")):
        for line in path.read_text().splitlines() if path.exists() else ():
            h = json.loads(line)
            at = listed(h)
            if at is not None and h["time"] >= when(f"{sample.YEARS[0]}-01-01"):
                sample.allowed(stamp(h["time"]))
                out[h["id"]], why[h["id"]] = at, drawn.get(h["id"], name)
    return out, why


def table(r=None):
    """Reports with their class, region, year, and real delay in days if known."""
    r = reports() if r is None else r
    known, why = histories()
    wait = np.array([known.get(k, -1) for k in r["id"].tolist()], float)
    wait = np.where(wait < 0, np.nan, np.maximum(wait - r["time"], 0) / DAY)
    return r | dict(
        wait=wait, why=np.array([why.get(k, "") for k in r["id"].tolist()]),
        year=r["time"].astype("datetime64[ms]").astype("datetime64[Y]").astype(int) + 1970,
        cls=np.searchsorted(CLASSES, r["mag"], side="right") - 1,
        fine=np.searchsorted(FINE, r["mag"], side="right") - 1,
        region=region(r["lat"], r["lon"]), behind=behind(r),
        loaded=np.char.startswith(r["id"], sample.LOADED),
    )


def pick(t, w):
    return {k: v[w] for k, v in t.items()}


def sources(t, largest=False):
    """Reports with a real delay that stand for others of their class.

    Those of late 2026 are left out, because the tables lack the ones still due.
    Of the sample after large earthquakes, only those behind one count. Reports
    loaded with a historical catalog years later do not.
    """
    ok = np.isfinite(t["wait"]) & (t["time"] < when(WHOLE)) & ~t["loaded"]
    ok &= (t["why"] != "after") | (t["behind"] > 0)
    return pick(t, ok & (largest | (t["why"] != "largest")))


def design(cls, reg, hidden, classes):
    """Steps up through the classes, then regions, then stages behind a large one."""
    steps = cls[:, None] >= np.arange(classes)
    return np.column_stack((steps, reg[:, None] == np.arange(len(NAMES)), hidden[:, None] == [1, 2])).astype(float)


def fit(x, y, strength):
    """Logistic regression with a separate ridge for each column."""
    b = np.zeros(x.shape[1])
    for _ in range(60):
        p = 1 / (1 + np.exp(-x @ b))
        step = np.linalg.solve(x.T * (p * (1 - p)) @ x + np.diag(strength), x.T @ (y - p) - strength * b)
        b += step
        if np.abs(step).max() < 1e-9:
            break
    return b


#: Ridge on class steps, on regions and on being behind a large earthquake, and
#: the weight in cases of this smooth estimate against a cell's own share.
RIDGE, WEIGHT = dict(first=1e-6, step=0.05, region=0.5, behind=0.05), 25


def late_share(s, cls="cls", classes=len(CLASSES)):
    """Chance of being late, by region, class and stage behind a large one."""
    y = (s["wait"] > LATE).astype(float)
    ridge = np.r_[RIDGE["first"], np.full(classes - 1, RIDGE["step"]), np.full(len(NAMES), RIDGE["region"]), np.full(2, RIDGE["behind"])]
    b = fit(design(s[cls], s["region"], s["behind"], classes), y, ridge)
    r, c, h = (v.ravel() for v in np.meshgrid(range(len(NAMES)), range(classes), range(3), indexing="ij"))
    smooth = 1 / (1 + np.exp(-design(c, r, h, classes) @ b))
    at = (s["region"] * classes + s[cls]) * 3 + s["behind"]
    n, k = np.bincount(at, minlength=len(r)), np.bincount(at, y, minlength=len(r))
    return ((k + WEIGHT * smooth) / (n + WEIGHT)).reshape(len(NAMES), classes, 3)


#: Late reports waited longer up to 2020 than since.
BEFORE, SINCE = (2016, 2020), (2021, 2025)


def curve(waits):
    return np.searchsorted(np.sort(waits), AGES, side="right") / max(len(waits), 1)


def blend(own, wide):
    """A group's own curve, pulled toward a wider group's when it has few cases."""
    n = len(own)
    return (n * curve(own) + 2 * WEIGHT * wide) / (n + 2 * WEIGHT)


def shares(s, waits):
    """Share listed at each age by stage behind a large one, region and class.

    The chance of being late uses all of `s`. How long the late ones wait changed
    over the years but not with region, so it comes from the years `waits`.
    """
    p, y = late_share(s), s["wait"] > LATE
    span = y & (s["year"] >= waits[0]) & (s["year"] <= waits[1])
    out = np.empty((3, len(NAMES), len(CLASSES), len(AGES)))
    for c in range(len(CLASSES)):
        late = blend(s["wait"][span & (s["cls"] == c)], curve(s["wait"][span]))
        soon = curve(s["wait"][~y & (s["cls"] == c)])
        for h in range(3):
            for r in range(len(NAMES)):
                w = ~y & (s["cls"] == c) & (s["region"] == r) & (s["behind"] == h)
                out[h, r, c] = (1 - p[r, c, h]) * blend(s["wait"][w], soon) + p[r, c, h] * late
    return out


def noise(names, seed):
    """Two uniform numbers for each name."""
    raw = b"".join(blake2b(f"{seed} {k}".encode(), digest_size=16).digest() for k in names.tolist())
    return (((np.frombuffer(raw, "<u8").reshape(-1, 2) >> np.uint64(11)) + 0.5) / 2.0**53).T


#: Late reports of the same two hours, wherever they struck, wait similarly long.
#: This is how much of a wait they share, as a correlation of normal scores.
BATCH = dict(hours=2, shared=0.5)


def chances(t, seed):
    """For each report, a number to decide if it is late and one for how long.

    Both depend only on its identifier and on the two hours in which it struck.
    """
    u, v = noise(t["id"], seed)
    block, at = np.unique(t["time"] // (BATCH["hours"] * DAY // 24), return_inverse=True)
    common = ndtri(noise(block, f"{seed} batch")[0])[at]
    v = ndtr(np.sqrt(BATCH["shared"]) * common + np.sqrt(1 - BATCH["shared"]) * ndtri(v))
    return u, np.minimum(v, 1 - 2.0**-53)


#: Fewest donors to draw from.
DONORS = 40


def donors(s, fine, late, reg, year):
    """Real delays of the same size and kind, those of the nearest years first.

    Prompt ones are also of the same region if it has enough. How long a late one
    waits does not depend on region but on the period: up to 2020, 2021-2025 or 2026.
    """
    w = (s["fine"] == fine) & ((s["wait"] > LATE) == late)
    if late and fine in (4, 5):  # late ones of M5.5 to 6.9 are few
        w = (s["fine"] >= 4) & (s["fine"] <= 5) & (s["wait"] > LATE)
    near = w & (s["region"] == reg)
    w = near if not late and near.sum() >= DONORS else w
    far = np.abs(s["year"][w] - year)
    if late:
        period = np.searchsorted((SINCE[0], 2026), [year, *s["year"][w]], side="right")
        far = np.where(period[1:] == period[0], 0, far)
    if len(far) == 0:
        return np.empty(0)
    return np.sort(s["wait"][w][far <= np.sort(far)[min(DONORS, len(far)) - 1]])


def draw(t, s, seed):
    """Days until each report was listed: real where known, otherwise drawn.

    `s` holds the real ones to draw from, the largest included.
    """
    p = late_share(s, "fine", len(FINE))
    for c in (-2, -1):  # M6 and M7 are late only where a real one was
        for h in (0, 1, 2):
            real = (s["fine"] == len(FINE) + c) & (s["behind"] == h)
            p[:, c, h] *= bool((s["wait"][real] > LATE).any())
    p = p[t["region"], t["fine"], t["behind"]]
    u, v = chances(t, seed)
    left = np.where(t["time"] >= when(WHOLE), (when(FETCHED) - t["time"]) / DAY, inf)
    need, out = np.isnan(t["wait"]), t["wait"].copy()
    key = (t["fine"] * len(NAMES) + t["region"]) * 100 + t["year"] - 1950
    o = order(key)
    o = o[need[o]]
    for i in np.split(o, np.flatnonzero(np.diff(key[o])) + 1):
        one = {k: int(t[k][i[0]]) for k in ("fine", "region", "year")}
        soon, late = (donors(s, one["fine"], k, one["region"], one["year"]) for k in (False, True))
        # A report of late 2026 is in the tables only if it had been listed by then.
        n = np.searchsorted(late, left[i], side="right")
        q = p[i] * n / max(len(late), 1)
        q = q / (q + 1 - p[i])
        is_late = (u[i] < q) & (n > 0)
        got = np.empty(len(i))
        got[is_late] = late[(v[i] * n).astype(int)[is_late]]
        got[~is_late] = soon[(v[i][~is_late] * len(soon)).astype(int)]
        out[i] = got
    # A historical catalog was unknown until USGS loaded it.
    w = need & t["loaded"]
    out[w] = (loading() - t["time"][w]) / DAY
    return out


@cache
def loading():
    """When USGS listed the reports of the historical catalog."""
    known, _ = histories()
    return int(np.median([v for k, v in known.items() if k.startswith(sample.LOADED)]))


def told(t, wait, known):
    """Listing times in milliseconds. Real ones exactly as USGS gave them."""
    at = t["time"] + np.round(np.nan_to_num(wait) * DAY).astype(np.int64)
    real = np.array([known.get(k, -1) for k in t["id"].tolist()])
    return np.where(real >= 0, np.maximum(real, t["time"]), at)


def rule(p, n):
    """A share with its 95% range (Wilson)."""
    if not n:
        return None
    z, a = 1.96, p + 1.92 / n
    e = z * np.sqrt(p * (1 - p) / n + 0.9604 / n**2)
    return [round(float(v), 3) for v in (p, (a - e) / (1 + z * z / n), (a + e) / (1 + z * z / n))]


SHOWN = {"1 h": 1 / 24, "1 d": 1.0, "7 d": 7.0, "30 d": 30.0}
NAMED = ("4.0-4.4", "4.5-4.7", "4.8-4.9", "5.0+")
NAMED_FINE = ("4.0-4.4", "4.5-4.7", "4.8-4.9", "5.0-5.4", "5.5-5.9", "6.0-6.9", "7.0+")


def spread(s, names=NAMED, cls="cls"):
    """Cases and shares listed by some ages, with ranges, by class."""
    out = {}
    for c, name in enumerate(names):
        w = s["wait"][s[cls] == c]
        if len(w):
            out[name] = dict(cases=len(w)) | {k: rule((w <= a).mean(), len(w)) for k, a in SHOWN.items()}
            late = w[w > LATE]
            out[name]["days_if_late"] = np.round(np.quantile(late, [0.1, 0.5, 0.9]), 1).tolist() if len(late) else None
    return out


def loss(p, y):
    return -(y * np.log(p) + (1 - y) * np.log(1 - p))


def years_apart(s, rng, times=400):
    """Whether years differ once class, region and large earthquakes are allowed for."""
    p = late_share(s)[s["region"], s["cls"], s["behind"]]
    y = (s["wait"] > LATE).astype(float)
    years, at = np.unique(s["year"], return_inverse=True)

    def off(at):
        gap = np.bincount(at, y - p)
        return gap, gap**2 / np.bincount(at, p * (1 - p))

    gap, chi = off(at)
    order_in = [np.flatnonzero(s["cls"] == c) for c in range(len(CLASSES))]
    more = 0
    for _ in range(times):
        mixed = at.copy()
        for w in order_in:
            mixed[w] = at[rng.permutation(w)]
        more += off(mixed)[1].sum() >= chi.sum()
    n = np.bincount(at)
    sd = np.sqrt(np.bincount(at, p * (1 - p)))
    return dict(
        late_minus_expected={str(k): [round(float(v), 3) for v in (g / m, (g - 1.96 * e) / m, (g + 1.96 * e) / m)] for k, g, m, e in zip(years, gap, n, sd)},
        chance_of_such_differences_if_years_are_alike=round((more + 1) / (times + 1), 4),
    )


def held_out(s):
    """Log loss of late or not in years left out of the fit, per report."""
    y, total = (s["wait"] > LATE).astype(float), {}
    for name in ("class", "class, region", "class, region, large"):
        out = np.empty(len(y))
        x = s | (dict(region=np.zeros_like(s["region"])) if name == "class" else {}) | ({} if "large" in name else dict(behind=np.zeros_like(s["behind"])))
        for one in np.unique(s["year"]):
            w = s["year"] == one
            q = late_share(pick(x, ~w))[x["region"][w], x["cls"][w], x["behind"][w]]
            out[w] = loss(q, y[w])
        total[name] = out
    size = {k: round(float(v.mean()), 4) for k, v in total.items()}
    return size


def together(s, p):
    """How alike neighbours are, beyond what class, region and `behind` explain."""
    y = s["wait"] > LATE
    z = (y - p) / np.sqrt(p * (1 - p))
    u, day = unit(s["lat"], s["lon"]), s["time"] / DAY
    late = np.flatnonzero(y)
    rank = np.argsort(np.argsort(s["wait"][late])) + 0.5
    g = np.full(len(y), np.nan)
    g[late] = (rank / len(late) - 0.5) * np.sqrt(12)
    out = {}
    for name, km, days in (("100 km, 1 h", (0, 100), (0, 1 / 24)), ("100 km, 1 h to 1 d", (0, 100), (1 / 24, 1)), ("100 km, 1 to 7 d", (0, 100), (1, 7)), ("100 to 500 km, 1 d", (100, 500), (0, 1)), ("over 500 km, 2 h", (500, 21000), (0, 1 / 12)), ("over 500 km, 2 h to 1 d", (500, 21000), (1 / 12, 1)), ("over 500 km, 1 to 7 d", (500, 21000), (1, 7))):
        a, b = [], []
        for i in range(len(day)):
            j = np.arange(np.searchsorted(day, day[i] + days[0], side="right"), np.searchsorted(day, day[i] + days[1], side="right"))
            j = j[j > i]
            far = 6371 * np.arccos(np.clip(u[j] @ u[i], -1, 1))
            j = j[(far >= km[0]) & (far < km[1])]
            a.append(np.full(len(j), i))
            b.append(j)
        a, b = np.concatenate(a), np.concatenate(b)
        both = y[a] & y[b]
        out[name] = dict(
            pairs=len(a), late=round(float((z[a] * z[b]).mean()), 3) if len(a) else None,
            pairs_both_late=int(both.sum()), days_if_both_late=round(float((g[a] * g[b])[both].mean()), 3) if both.any() else None,
        )
    return out


def book(s, about, weight, waits, swap=False):
    """The share tables in the form the forecast reads."""
    x = shares(s, waits)
    if swap:
        x = x[:, :, ::-1]
    ends = [*CLASSES[1:], 99]
    near, soon, later = ({n: np.round(v, 4).tolist() for n, v in zip(NAMES, h)} for h in x)
    return dict(
        about=about, cases=len(s["id"]), waits_from=list(waits), classes=[list(v) for v in zip(CLASSES, ends)], ages_days=AGES.tolist(),
        assign="Boxes are [south, north, west, east] in degrees. They cover the globe and share only edges, on which no epicenter lies. The weight is the region's part of all M4+ reports of 2000-2013.",
        regions={k: dict(boxes=v, weight=w) for k, v, w in zip(NAMES, boxes(), weight)},
        share=near,
        after_large_rule=LARGE | dict(from_days=0.0, to_days=STAGES[0], note="Use after_large for reports that struck this many days and up to this many km after an earthquake of at least this size, after_large_later by its own rule for the hours that follow, and share for all others."),
        after_large=soon,
        after_large_later_rule=LARGE | dict(from_days=STAGES[0], to_days=STAGES[1]),
        after_large_later=later,
    )


def weights(t):
    """Each region's part of all M4+ reports of 2000-2013."""
    w = (t["year"] >= 2000) & (t["year"] < 2014)
    return np.round(np.bincount(t["region"][w], minlength=len(NAMES)) / w.sum(), 4).tolist()


def save(path, text):
    part = path.with_suffix(".part")
    part.write_text(text)
    part.replace(path)


def largest_late(t):
    """Every real M5.5+ that was first listed more than six hours late, and what hid it."""
    out = []
    u = unit(t["lat"], t["lon"])
    for i in np.flatnonzero((t["wait"] > 0.25) & (t["mag"] >= 5.45) & ~t["loaded"]):
        a = np.searchsorted(t["time"], t["time"][i] - DAY)
        km = 6371 * np.arccos(np.clip(u[a:i] @ u[i], -1, 1))
        near = np.flatnonzero(km <= LARGE["km"]) + a
        j = near[np.argmax(t["mag"][near])] if len(near) else None
        out.append(dict(
            id=str(t["id"][i]), mag=float(t["mag"][i]), time=stamp(t["time"][i])[:19], days=round(float(t["wait"][i]), 2), stage=int(t["behind"][i]),
            largest_within_300_km_in_the_day_before=None if j is None else dict(mag=float(t["mag"][j]), minutes=round(float(t["time"][i] - t["time"][j]) / 6e4, 1), km=round(float(km[j - a]))),
        ))
    return sorted(out, key=lambda v: -v["mag"])


def against(x, t, w, wait):
    """Reports listed by some ages over the number a table expects, by class."""
    keys = ("share", "after_large", "after_large_later")
    v = np.array([[x[k][n] for n in NAMES] for k in keys])[t["behind"][w], t["region"][w], t["cls"][w]]
    out = {}
    for c, name in enumerate(NAMED):
        on = t["cls"][w] == c
        out[name] = {}
        for age in (1, 7, 14, 21, 30, 45):
            k = np.searchsorted(AGES, age)
            f = np.log(age / AGES[k - 1]) / np.log(AGES[k] / AGES[k - 1])
            due = (v[on, k - 1] * (1 - f) + v[on, k] * f).sum()
            out[name][f"{age} d"] = round(float((wait[w][on] <= age).sum() / due), 3)
    return out


def summary(t, s, every, waits, tables):
    rng = np.random.default_rng(1)
    p = late_share(s)[s["region"], s["cls"], s["behind"]]
    earlier = s["year"] < 2026
    spans = {"2016-2020": (2016, 2020), "2021-2025": (2021, 2025), "2026": (2026, 2026)}
    plain = s["behind"] == 0
    hours = {}
    big = {k: within(t, k / 24) for k in (0.25, 0.5, 1, 2, 6, 24)}
    ok = np.isfinite(t["wait"]) & (t["time"] < when(WHOLE)) & (t["why"] != "largest") & ~t["loaded"]
    for a, b in ((0, 0.25), (0.25, 0.5), (0.5, 1), (1, 2), (2, 6), (6, 24)):
        w = ok & big[b] & (~big[a] if a else True)
        hours[f"{a} to {b} h"] = {n: [int((t["wait"][w & (t["cls"] == c)] > LATE).sum()), int((w & (t["cls"] == c)).sum())] for c, n in enumerate(NAMED)}
    top = every["fine"] == len(FINE) - 1
    bound = float(every["wait"][top].max())
    need = np.isnan(t["wait"]) & ~t["loaded"]
    old = {k: stamp(v)[:19] for k, v in histories()[0].items() if k.startswith(sample.LOADED)}
    drawn = {}
    for c, n in enumerate(NAMED_FINE):
        w, real = need & (t["fine"] == c), every["fine"] == c
        drawn[n] = dict(real=[int(real.sum()), round(float((every["wait"][real] > LATE).mean()), 4)], drawn=[[int(w.sum()), round(float((x[w] > LATE).mean()), 4)] for x in waits])
    return dict(
        about="Days from an earthquake to its first listing by USGS with a magnitude. Shares are [value, low, high] with 95% ranges, within each size class. The classes were sampled at different rates, so never pool them unweighted.",
        times="From 21 January 2021 on, when the first version was indexed. Before, when its sender issued it, because USGS indexed all older reports again between November 2020 and January 2021.",
        reports=dict(all=len(t["id"]), real=int(np.isfinite(t["wait"]).sum()), drawn=int(need.sum()), loaded=int(t["loaded"].sum())),
        cases={str(y): {n: int(((s["year"] == y) & (s["cls"] == c)).sum()) for c, n in enumerate(NAMED)} for y in np.unique(s["year"])},
        by_size=spread(pick(every, every["behind"] == 0), NAMED_FINE, "fine"),
        by_period={k: spread(pick(s, plain & (s["year"] >= a) & (s["year"] <= b))) for k, (a, b) in spans.items()},
        by_region={n: {k: v["1 d"] + [v["cases"]] for k, v in spread(pick(s, plain & (s["region"] == r))).items()} for r, n in enumerate(NAMES)},
        years=dict(all=years_apart(s, rng), without_2026=years_apart(pick(s, earlier), rng)),
        log_loss_in_years_left_out=held_out(s),
        after_large=dict(rule=LARGE, first_hour=spread(pick(s, s["behind"] == 1)), next_five_hours=spread(pick(s, s["behind"] == 2)), late_and_all_by_time_since=hours, share_of_all_reports=[round(float((t["behind"] == k).mean()), 4) for k in (1, 2)]),
        neighbours=together(s, p),
        late_m55=dict(
            note="Every real M5.5+ first listed more than six hours late. None was changed.",
            cases=largest_late(t),
        ),
        loaded=dict(
            note="Reports of the ISC-GEM catalog, all M4.9+ and nearly all far from land. USGS added them years later, so they count as listed on that day and give no delay to others.",
            reports=int(t["loaded"].sum()), listed=old, day_for_the_rest=stamp(loading())[:19],
        ),
        m7=dict(real=int(top.sum()), longest_real_days=round(bound, 4), longest_drawn_days=[round(float(x[need & (t["fine"] == len(FINE) - 1)].max()), 4) for x in waits]),
        drawn_against_real=drawn,
        listed_over_expected=dict(
            note="1 is a perfect table. 2026 uses real delays only. The others use the first draw with its real delays.",
            **{"2026": against(tables["2026"], s, s["year"] == 2026, s["wait"])},
            **{f"{a}-{b}": against(tables["2000"], t, (t["year"] >= a) & (t["year"] <= b) & ~t["loaded"], waits[0]) for a, b in ((2000, 2013), (2014, 2020), (2021, 2025))},
            **{"2021-2025 with shares-2021": against(tables["2021"], t, (t["year"] >= 2021) & (t["year"] <= 2025) & ~t["loaded"], waits[0])},
        ),
    )


def main():
    t = table()
    s, every = sources(t), sources(t, largest=True)
    known, _ = histories()
    waits = []
    for seed in SEEDS:
        waits.append(draw(t, every, seed))
        at = told(t, waits[-1], known)
        assert (at >= t["time"]).all()
        save(TMP / f"listed-{seed}.csv", "id,listed\n" + "".join(f"{k},{v}\n" for k, v in zip(t["id"].tolist(), stamps(at))))
    tables = {}
    past, part = pick(s, s["year"] < 2026), weights(t)
    for name, x in (
        ("2000", book(s, "Share of M4+ reports listed by age, for forecasts up to 2025. The chance of being late is from real delays of 2016-2026, the wait of late ones from 2016-2020.", part, BEFORE)),
        ("2021", book(s, "OPTIONAL, for forecasts of 2021-2025: as shares-2000.json, but with the wait of late ones from 2021-2025, when it was shorter.", part, SINCE)),
        ("2026", book(past, "Share of M4+ reports listed by age, for forecasts of 2026. The chance of being late is from real delays of 2016-2025, the wait of late ones from 2021-2025.", part, SINCE)),
        ("wrong", book(s, "WRONG on purpose, for a check: as shares-2000.json with the size classes in reverse order.", part, BEFORE, swap=True)),
    ):
        tables[name] = x
        save(TMP / f"shares-{name}.json", json.dumps(x) + "\n")
    w = np.flatnonzero(np.isfinite(t["wait"]) & (t["why"] != "2026"))
    at = stamps(told(t, t["wait"], known)[w])
    rows = [f"{t['id'][i]},{stamp(t['time'][i])},{t['mag'][i]:g},{a},{t['wait'][i]:.5f},{t['why'][i]}\n" for i, a in zip(w, at)]
    RESULT.parent.mkdir(exist_ok=True)
    save(RESULT.with_name("delays-sample.csv"), "id,time,mag,listed,days_late,sample\n" + "".join(rows))
    save(RESULT, json.dumps(summary(t, s, every, waits, tables), indent=1) + "\n")
    print(Counter(t["why"].tolist()))


if __name__ == "__main__":
    main()
