"""Issue-time sequence memory built from fixed public research archives."""

from collections import deque
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
import io
import sys
import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
OUT = HERE / "results"
LOCK = OUT / "choice.json"
CACHE = ROOT / ".cache/makoto-local/v1/sequence"
FIRST = ROOT / "research/makoto-first"
sys.path.insert(0, str(FIRST))
import observations as o  # noqa: E402
import fit as activity  # noqa: E402

sys.path.insert(0, str(FIRST / "adaptive"))
import records as r  # noqa: E402

sys.path.insert(0, str(HERE))
for module, path in ((o, FIRST), (activity, FIRST), (r, FIRST / "adaptive")):
    if Path(module.__file__).resolve().parent != path:
        raise ImportError(module.__name__)
a = o.a
c = o.c
N = o.N
DAYS = o.DAYS
SCENARIOS = o.MODES
PHASES = dict(dev=(2012,), replay=tuple(range(2014, 2026, 2)), extension=(2026,))
HISTORY = 2010
K = 15
GROUPS = (
    (0, 1, 2, 3),
    (0, 2, 4, 5),
    (0, 1, 6, 7),
    (0, 7, 8, 9),
    (0, 3, 10, 11),
    (0, 2, 12, 13),
    (0, 3, 12, 14),
)
FIELDS = (
    "horizon",
    "daily vs issue",
    "relative to steady",
    "recent reports",
    "peak magnitude",
    "recency",
    "1d change",
    "7d change",
    "28d change",
    "84d change",
    "reports 8-28d",
    "reports 29-84d",
    "prior count residual",
    "recent vs older activity",
    "prior M5 count",
)
DT = np.dtype(
    [("mass", "<f8"), ("day", "<u2"), ("region", "<u2"), ("n", "<u2"), ("state", "<u8")]
)
BINS = 16**4


def path(h, y, s):
    return CACHE / f"rows-{h}-{y}-{s}.npz"


def inputs(h, y, s):
    with np.load(path(h, y, s), allow_pickle=False) as z:
        rows = z["rows"]
    if rows.dtype != DT:
        raise TypeError("Damaged row archive")
    return rows


def write(path, **arrays):
    f = io.BytesIO()
    np.savez_compressed(f, **arrays)
    a.exact(path, f.getvalue())


def encode(features):
    assert len(features) == K
    ids = np.zeros(len(features[0]), np.uint64)
    for j, x in enumerate(features):
        if not np.isfinite(x).all():
            raise ValueError("Nonfinite sequence state")
        v = (np.rint(2 * x) + 7).clip(0, 15).astype(np.uint64)
        ids |= v << (j * 4)
    return ids


def decode(ids):
    return np.column_stack(
        [((ids >> (4 * j)) & 15).astype(float) * 0.5 - 3.5 for j in range(K)]
    )


def index(ids, axes):
    out = np.zeros(len(ids), np.uint16)
    for j in axes:
        out = (out << 4) | ((ids >> (4 * j)) & 15).astype(np.uint16)
    return out


def slices(rows, t):
    i, j = rows["day"].searchsorted((t, t + 1))
    return slice(i, j)


def recent(rows):
    # Active reports count only. The existing transformation is log(1 + count).
    value = rows["z"][:, 4].astype(float) * (1.5 / 32) + 1.5
    return np.where(rows["z"][:, 24] > 0, np.rint(np.expm1(value)), 0.0)


def exposure(h, y, s, rows, effects, steady):
    old = r.get(h, y, s)
    np.testing.assert_array_equal(old["y"], rows["n"])
    np.testing.assert_array_equal(old["region"], r.REGION[rows["cell"]])
    np.testing.assert_array_equal(old["day"], (rows["day"] - a.daynum(y)) // h)
    fit = c.read(a.OUT / f"models/{h}-{y}-dynamic.json")
    assert fit["lastBlock"] == y - 2 and fit["year"] == y
    m = np.empty(len(rows), DT)
    for start in range(0, len(rows), 32768):
        sl = slice(start, start + 32768)
        z = rows["z"][sl].astype(float) / 32
        beta = c.oldfit.design(c.oldfit.standardized(z, fit)) @ fit["beta"]
        ridge = rows["mu"][sl] * np.exp(0.8 * beta.clip(-0.8, 0.8))
        two = old["mass"][sl]
        blend = two * (ridge / two) ** 0.4
        cells = rows["cell"][sl]
        hot = (rows["mu"][sl] / (h * steady[cells]) > 3).astype(int)
        m["mass"][sl] = blend * np.exp(effects[cells, 2 + 3 * hot] * 0.5)
    m["n"] = old["y"]
    m["region"] = old["region"]
    m["day"] = old["day"]
    return m


def daily(y, start):
    """Read only required zstd chunks, verifying the complete forecast sum."""
    days = a.ledger(1, y)
    for j in range((start // 24) * 24, len(days), 24):
        chunk = days[j : j + 24]
        raw = np.empty((5, N, len(chunk)), dtype="<u4")
        data = (a.SHOWCASE / f"world-1-{y}-{j:03d}.zst").read_bytes()
        if r.decoder()(raw.ctypes.data, raw.nbytes, data, len(data)) != raw.nbytes:
            raise ValueError("Grid frame changed")
        np.bitwise_xor.accumulate(raw[4], axis=1, out=raw[4], dtype="<u4")
        for k, d in enumerate(chunk):
            if k + j < start:
                continue
            u = raw[4, :, k].view("<f4").astype(float)
            if abs(u.sum() - d["due"][1]) > 1.0e-9 or not np.all(u > 0):
                raise ValueError("Grid changed")
            yield d, u * d["level"][1]


class Window:
    def __init__(self, size):
        self.t = None
        self.shapes = np.zeros((85, size), float)
        self.count = np.zeros((2, 85, size), np.uint16)
        self.mature = deque()
        self.expected = np.zeros(size)
        self.observed = np.zeros(size)
        self.pending = deque()
        self.steps = 0

    def push(self, d, forecast, reports, actual=a.actual):
        t = d["t"]
        if d["ends"] != t + 1 or (self.t is not None and t != self.t + 1):
            raise ValueError("Missing daily issue")
        self.t = t
        self.steps += 1
        self.shapes[t % 85] = forecast
        for s, rows in enumerate(reports):
            z = self.count[s, t % 85]
            z.fill(0)
            z[rows["cell"]] = recent(rows)
        self.pending.append(d)
        if len(self.pending) > 2:
            past = self.pending.popleft()
            assert past["ends"] == t - 1
            y = actual(past)
            self.observed += y
            self.expected += self.shapes[(t - 2) % 85]
            self.mature.append(y)
            if len(self.mature) > 28:
                self.observed -= self.mature.popleft()
                self.expected -= self.shapes[(t - 30) % 85]
        assert len(self.mature) <= 28

    def state(self, t, h, s, rows, steady):
        if self.t != t or self.steps < 85 or h not in DAYS:
            raise ValueError("Need twelve weeks ending on issue day")
        assert np.all(rows["day"] == t)
        cell = rows["cell"]

        def prior(j):
            return self.shapes[(t - j) % 85, cell]

        m = prior(0)
        avg = rows["mu"] / h
        if h == 1:
            np.testing.assert_array_equal(m, avg)
        levels = self.count[s, (t - 7 * np.arange(12)[:, None]) % 85, cell].astype(
            float
        )
        week = levels[0]
        np.testing.assert_array_equal(week, recent(rows))
        recent3 = levels[1:4].mean(0)
        earlier8 = levels[4:].mean(0)
        y = self.observed[cell]
        e = self.expected[cell]
        assert np.all(y >= 0) and np.all(e > 0)
        z = rows["z"].astype(float) / 32
        return encode(
            [
                np.full(len(cell), {1: -1.5, 7: 0.0, 30: 1.5}[h]),
                3.0 * np.log(m / avg),
                0.65 * np.log(avg / steady[cell]),
                np.log1p(week),
                np.maximum(0.0, 1.0 + 1.5 * z[:, 3]),
                z[:, 2],
                2.0 * np.log(m / prior(1)),
                1.5 * np.log(m / prior(7)),
                np.log(m / prior(28)),
                np.log(m / prior(84)),
                np.log1p(recent3),
                np.log1p(earlier8),
                np.log((y + 0.20) / (e + 0.20)),
                np.log((week + 0.5) / (0.5 + levels[1:].mean(0))),
                np.log1p(y),
            ]
        )


def prepare(y):
    assert y in (HISTORY, *sum(PHASES.values(), ())) and (y < 2014 or LOCK.exists())
    assert c.read(o.LOCK)["choice"] == "half"
    w = Window(N)
    old = [a.dynamic(1, y - 2, s) for s in (0, 1)]
    for d, m in daily(y - 2, len(a.ledger(1, y - 2)) - 84):
        w.push(d, m, [x[slices(x, d["t"])] for x in old])
    del old
    assert w.steps == 84
    effects, _ = activity.tables(y, 1)
    steady, _ = o.state(o.previous.load(y))
    archives = {(h, s): a.dynamic(h, y, s) for h in DAYS for s in (0, 1)}
    result = {
        key: exposure(key[0], y, key[1], x, effects, steady)
        for key, x in archives.items()
    }
    used = {key: 0 for key in archives}
    schedule = {h: {d["t"] for d in a.ledger(h, y)} for h in DAYS}
    for d, m in daily(y, 0):
        t = d["t"]
        w.push(d, m, [archives[1, s][slices(archives[1, s], t)] for s in (0, 1)])
        for key, x in archives.items():
            h, s = key
            if t in schedule[h]:
                sl = slices(x, t)
                assert sl.start == used[key]
                result[key]["state"][sl] = w.state(t, h, s, x[sl], steady)
                used[key] = sl.stop
    for (h, s), rows in result.items():
        assert used[h, s] == len(rows)
        write(path(h, y, s), rows=rows)
    print("prepared", y, sum(used.values()), flush=True)


if __name__ == "__main__":
    phase = sys.argv[1]
    if phase != "dev":
        import seal_sequence

        seal_sequence.check()
    CACHE.mkdir(exist_ok=True, parents=True)
    years = ((HISTORY,) if phase == "dev" else ()) + PHASES[phase]
    with ProcessPoolExecutor(4) as pool:
        list(pool.map(prepare, years))
