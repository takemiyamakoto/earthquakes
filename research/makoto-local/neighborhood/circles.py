"""Generate 150-km probabilities, exact epicentral labels and sufficient statistics."""

from concurrent.futures import ProcessPoolExecutor
import csv
from datetime import date
from functools import cache
import io
from pathlib import Path
import sys
import numpy as np
from scipy.spatial import cKDTree

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CACHE = ROOT / ".cache/makoto-local/v1/neighborhood"
FIRST = ROOT / "research/makoto-first"
sys.path.insert(0, str(FIRST))
import observations as o  # noqa: E402
import fit as old  # noqa: E402
from evaluate import NAMES as OLD  # noqa: E402

RADIUS = 150.0
EARTH = 6371.0
R = 2 * np.sin(0.5 * RADIUS / EARTH)
N = 8192
CITIES = o.READ(HERE / "cities.json")
J = N + len(CITIES)
DAYS = (1, 7, 30)
EPOCH = date(1970, 1, 1)
PERIOD = dict(dev=(2010, 2012), replay=tuple(range(2014, 2026, 2)), extension=(2026,))
MODES = ("revised", "delayed")
NAMES = (
    "soonPoisson",
    "soon",
    "oldProduct",
    "statePoisson",
    "stateProduct",
    "ridge",
    "cart",
    "makoto",
)
BANDS = [0.001, 0.005, 0.01, 0.05, 0.1, 0.25, 0.5, 0.75]
F = 2 + 3 * (len(BANDS) + 1)
PLAN = "9c12380a92d1ada12eef6ce02efe32bf56d761a4efe06b54a049ba358ebc86be"
SEAL = "a809b93e337214debb233e9a5d971168d8bd35b4378173371bd0e9936e639ab4"
LOCK = HERE / "lock.json"


def validate(phase):
    assert __debug__ and o.a.digest(HERE / "PLAN.md") == PLAN
    for line in (HERE / "PLAN.sha256").read_text().splitlines():
        digest, name = line.split()
        assert o.a.digest(HERE / name) == digest
    assert o.a.digest(o.LOCK) == SEAL and o.READ(o.LOCK)["choice"] == "half"
    if phase != "dev":
        from experiment import verify

        verify()
    if phase == "extension":
        assert (HERE / "replay.json").is_file()
    return PERIOD[phase]


def path(y, h):
    return CACHE / f"circle-{y}-{h}.npz"


def coordinates():
    i = np.arange(N)
    lat = np.rad2deg(np.arcsin(1 - (2 * i + 1) / N))
    lon = (i * 180 * (3 - np.sqrt(5)) + 180) % 360 - 180
    return np.r_[lat, [c["lat"] for c in CITIES]], np.r_[
        lon, [c["lon"] for c in CITIES]
    ]


@cache
def members():
    lat = np.degrees(np.arcsin((2 * o.a.START + o.a.WIDTH) / o.N - 1))
    p = o.spatial.xyz(np.repeat(lat, o.a.WIDTH), o.a.LONG)
    tree = cKDTree(p)
    circles = tree.query_ball_point(
        o.spatial.xyz(*coordinates()), R, return_sorted=True
    )
    offsets = np.r_[0, np.cumsum([len(a) for a in circles])]
    assert len(offsets) == J + 1 and min(np.diff(offsets)) > 0
    ix = np.concatenate(circles)
    assert ix.size == offsets[-1]
    return ix, offsets[:-1]


def pool(x):
    ix, starts = members()
    return np.add.reduceat(x[ix], starts)


def peak(x):
    ix, starts = members()
    return np.maximum.reduceat(x[ix], starts)


@cache
def catalog(y):
    rows = []
    assert 2010 <= y <= 2026
    for name in ("history", "catalog", "confirm-2026"):
        with (ROOT / f"data/{name}.csv").open() as f:
            for r in csv.DictReader(f):
                s = r["time"][:10]
                if s < f"{y}-01-01" or s >= min(f"{y + 2}-01-01", "2026-12-22"):
                    continue
                if float(r["mag"]) >= 5:
                    rows.append(
                        (
                            (date.fromisoformat(s) - EPOCH).days,
                            float(r["latitude"]),
                            float(r["longitude"]),
                        )
                    )
    return np.asarray(rows).T


def outcomes(y, h, days):
    t, lat, lon = catalog(y)
    pos = ((t - days[0]["t"]) // h).astype(int)
    ix = pos < len(days)
    assert min(pos) >= 0
    np.testing.assert_array_equal(
        np.bincount(pos[ix], minlength=len(days)), [d["n"] for d in days]
    )
    tree = cKDTree(o.spatial.xyz(*coordinates()))
    slots = tree.query_ball_point(o.spatial.xyz(lat[ix], lon[ix]), R)
    targets = np.concatenate(slots).astype(int)
    rows = np.repeat(pos[ix], [len(z) for z in slots])
    result = np.zeros((len(days), J), np.uint16)
    np.add.at(result, (rows, targets), 1)
    assert result.sum() == len(targets)
    return result


def scores(z, lam):
    # Lambda is the aggregate negative log probability of no reports.
    assert len(z) == len(lam) and np.all(lam > 0)
    p = -np.expm1(-lam)
    bins = np.searchsorted(BANDS, p, side="right")
    groups = np.stack(
        [np.bincount(bins, weights=w, minlength=len(BANDS) + 1) for w in (None, p, z)],
        axis=1,
    )
    return np.r_[
        np.square(p - z).sum(), np.log(p[z]).sum() - lam[~z].sum(), groups.ravel()
    ]


def split(z, lam):
    return np.stack([scores(z[:N], lam[:N]), scores(z[N:], lam[N:])])


def code(m, mm, steady, lam, deep, report, hot):
    # Fixed, bounded quantization of features for the local residual learner.
    a = np.rint(np.log2(mm / steady)).astype(int).clip(-5, 10) + 5
    b = (8 * peak(m) / mm).astype(int).clip(0, 7)
    c = (8 * lam / mm).astype(int).clip(0, 7)
    e = peak(report)
    f = peak(hot)
    return (((((a * 8 + b) * 8 + c) * 4 + deep) * 8 + e) * 2 + f).astype(np.uint16)


def prepare(key):
    y, h = key
    if y >= 2014 and not LOCK.exists():
        raise ValueError("missing lock")
    days = o.a.ledger(h, y)
    t = np.asarray([d["t"] for d in days])
    n = outcomes(y, h, days)
    z = n > 0
    theta = o.c.curves(h, y)
    v, mark = old.tables(y, h)
    x = o.previous.load(y)
    steady = pool(np.exp(x[:, 0]) * h)
    deep = np.searchsorted([0.08, 0.2, 0.45], pool(x[:, 12]) / pool(np.ones(o.N)))
    hazard = np.empty((2, len(t), J), np.float32)
    keys = np.empty((2, len(t), J), np.uint16)
    base = np.empty((2, len(t), 2, 5, F))
    panel = np.empty((2, len(t), len(CITIES), 5))
    max_error = 0.0
    with np.load(o.CACHE / f"scores-{h}-{y}.npz") as prev:
        saved = prev["daily"]
        np.testing.assert_array_equal(t, prev["t"])
    for j, row in enumerate(o.grids(h, y)):
        s, d, mu, factors, ratio, anchor, hot, rel, report, profile = row
        k = j // 2
        assert t[k] == d["t"] and d["ends"] == d["t"] + h and j % 2 == s
        # Earlier separate-head model, using stable log survival.
        q, alpha, b = theta[s]
        m0 = mu * factors[:, 3]
        hazard0 = q * m0 if h == 30 else np.log1p(b * alpha * m0) / b
        p0 = -np.expm1(-hazard0)
        old_h = hazard0 - np.log1p(-p0 * (ratio[:, 2] - 1))
        # Locked fifth study used the half-strength count correction.
        m = anchor * np.exp(0.5 * np.where(hot, v[:, 5], v[:, 2]))
        ids = o.mark_code(m, rel, report, profile)
        p = -np.expm1(-m) * mark[ids, 2]
        hcell = -np.log1p(-p)
        if k % 20 == 0 or k == len(t) - 1:
            for name, chance, mean in (
                (
                    "oldMakoto",
                    -np.expm1(-old_h),
                    anchor * ((anchor / (mu * factors[:, 0])) ** (2 / 3)),
                ),
                ("halfMakoto", p, m),
            ):
                ref = saved[s, k, OLD.index(name)]
                err = max(abs(mean.sum() - ref[0]), abs(chance.sum() - ref[9::3].sum()))
                assert err < 1e-7, (key, j, name, err)
                max_error = max(max_error, float(err))
        ss = pool(mu)
        mm = pool(m)
        lam = pool(hcell)
        hazard[s, k] = lam
        keys[s, k] = code(m, mm, steady, lam, deep, report, hot)
        for i, vec in enumerate((ss, q * ss, pool(old_h), mm, lam)):
            base[s, k, :, i] = split(z[k], vec)
            panel[s, k, :, i] = -np.expm1(-vec[N:])
    assert j + 1 == 2 * len(t) and np.all(hazard > 0)
    out = io.BytesIO()
    np.savez(
        out,
        t=t,
        n=n,
        hazard=hazard,
        keys=keys,
        base=base,
        panel=panel,
        maxError=max_error,
    )
    o.a.exact(path(y, h), out.getvalue())
    assert sum(p.stat().st_size for p in CACHE.iterdir() if p.is_file()) < 1_000_000_000
    print(y, h, len(t), int(n.sum()), int(z.sum()), max_error, flush=True)


def run(phase):
    CACHE.mkdir(exist_ok=True, parents=True)
    with ProcessPoolExecutor(4) as pool:
        list(pool.map(prepare, [(y, h) for h in DAYS for y in validate(phase)]))


if __name__ == "__main__":
    run(sys.argv[1])
