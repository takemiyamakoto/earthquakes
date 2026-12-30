"""Immutable forecasts and same-origin time contrasts. No targets enter features."""

from pathlib import Path
from functools import cache
from concurrent.futures import ProcessPoolExecutor
import io
import sys
import ctypes as ct
import ctypes.util
import shutil
import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CACHE = ROOT / ".cache/makoto-first/v1/adaptive"
OUT = HERE / "results"
LOCK = OUT / "choice.json"
OLD = ROOT / "research/makoto-horizons"
sys.path[:0] = [str(HERE), str(OLD)]
import common as c  # noqa: E402
import learn as earlier  # noqa: E402

if Path(earlier.__file__).resolve() != OLD / "learn.py":
    raise ImportError("Wrong version of the archived learner")
sys.path.insert(0, str(HERE))
RELEASE = c.a.HOME
H = (1, 7, 30)
PHASES = dict(dev=(2010, 2012), replay=tuple(range(2014, 2026, 2)), extension=(2026,))
SCENARIOS = c.MODES
REGION = c.a.regions().astype(np.int16)
NR = int(REGION.max()) + 1
DT = np.dtype(
    [
        ("mass", "f8"),
        ("y", "u2"),
        ("day", "u2"),
        ("region", "i2"),
        ("bin", "u2"),
        ("g", "i1", 4),
    ]
)
BINS = 16**4


def path(h, y, s):
    return CACHE / f"records-{h}-{y}-{s}.npy"


def get(h, y, s):
    return np.load(path(h, y, s), mmap_mode="r", allow_pickle=False)


def previous(h, y):
    return c.CACHE / f"replay-{h}-{y}.npz"


def write(path, **data):
    file = io.BytesIO()
    np.savez_compressed(file, **data)
    c.a.exact(path, file.getvalue())


@cache
def decoder():
    name = ctypes.util.find_library("zstd")
    if not name:
        name = Path(shutil.which("zstd")).resolve().parents[1] / "lib/libzstd.dylib"
    fn = ct.CDLL(str(name)).ZSTD_decompress
    fn.restype = ct.c_size_t
    fn.argtypes = [ct.c_void_p, ct.c_size_t, ct.c_char_p, ct.c_size_t]
    return fn


def source(h, y):
    days = c.a.ledger(h, y)
    for j in range(0, len(days), 24):
        chunk = days[j : j + 24]
        raw = np.empty((5, c.N, len(chunk)), dtype="<u4")
        data = (c.a.SHOWCASE / f"world-{h}-{y}-{j:03d}.zst").read_bytes()
        if decoder()(raw.ctypes.data, raw.nbytes, data, len(data)) != raw.nbytes:
            raise ValueError("Grid frame length changed")
        np.bitwise_xor.accumulate(raw[4], axis=1, out=raw[4], dtype="<u4")
        for k, d in enumerate(chunk):
            m = raw[4, :, k].view("<f4").astype(float)
            if abs(m.sum() - d["due"][1]) > 1e-9 or not np.all(m > 0):
                raise ValueError("Forecast frame changed")
            yield d, m * d["level"][1]


def contrast(h, day, m, daily, m1, cells, region=REGION):
    if (
        h not in (7, 30)
        or day["t"] != daily["t"]
        or daily["ends"] != day["t"] + 1
        or day["ends"] != day["t"] + h
    ):
        raise ValueError("Use exactly the same midnight")
    local = m1[cells] / m[cells]
    total1 = np.bincount(region, m1)
    total = np.bincount(region, m)
    ii = region[cells]
    return np.log(local * total[ii] / total1[ii])


def clipg(v):
    return np.rint(np.asarray(v) * 64).clip(-127, 127).astype(np.int8)


def times(y, sources):
    prev = {h: iter(source(h, y)) for h in H[1:]}
    schedules = {h: {d["t"] for d in c.a.ledger(h, y)} for h in H[1:]}
    out = {key: np.empty(len(v), dtype=np.int8) for key, v in sources.items()}
    used = {k: 0 for k in out}
    for daily, m1 in source(1, y):
        t = daily["t"]
        for h, days in schedules.items():
            if t not in days:
                continue
            d, m = next(prev[h])
            for s in range(2):
                key = (h, s)
                r = sources[key]
                i, j = r["day"].searchsorted((t, t + 1))
                assert i == used[key]
                ix = r["cell"][i:j]
                assert np.array_equal(r["mu"][i:j], m[ix])
                out[key][i:j] = clipg(contrast(h, d, m, daily, m1, ix))
                used[key] = j
    assert all(used[k] == len(v) for k, v in out.items())
    return out


def context(z):
    q = z[:, [0, 4, 21, 23]].astype(float) / 32
    q[:, 2] *= 2.5
    level = np.floor(8 + 2 * q).clip(0, 15).astype(np.int32)
    return (level @ np.array([4096, 256, 16, 1])).astype(np.uint16)


def construct(h, y, s, r, ratio, temporal):
    model = c.read(c.a.OUT / f"models/{h}-{y}-dynamic.json")
    pars = c.curves(h, y)[s]
    assert model["year"] == y and model["lastBlock"] == y - 2
    result = np.empty(len(r), DT)
    result["day"] = r["day"] - c.a.daynum(y)
    assert (result["day"] % h == 0).all()
    result["day"] //= h
    result["region"] = REGION[r["cell"]]
    result["y"] = r["n"]
    for start in range(0, len(r), 65536):
        sl = slice(start, start + 65536)
        z = r["z"][sl]
        u = c.oldfit.standardized(z.astype(float) / 32, model)
        log = 0.8 * (c.oldfit.design(u) @ model["beta"]).clip(-0.8, 0.8)
        if h > 1:
            log *= 0.25
        anchor = r["mu"][sl] * np.exp(log)
        p = c.p0(h, anchor, pars)
        ratio_sl = ratio[r["cell"][sl]]
        rate = p + p * (1 - p) * (ratio_sl[:, 2] - 1) + (anchor - p) * ratio_sl[:, 5]
        direct = anchor * ratio_sl[:, 8]
        assert np.all(rate > 0)
        result["mass"][sl] = rate
        result["bin"][sl] = context(z)
        g = result["g"][sl]
        g[:, 0] = clipg(1.5 * z[:, 22].astype(float) / 32) if h == 1 else temporal[sl]
        g[:, 1] = clipg(2 * np.log(rate / r["mu"][sl]))
        g[:, 2] = clipg(2 * np.log(rate / direct))
        g[:, 3] = clipg(z[:, 20].astype(float) / 32)
    return result


def prepare(y):
    assert y in (2008, *sum(PHASES.values(), ())) and (y < 2014 or LOCK.exists())
    ratio = earlier.ratios(y)
    long = {(h, s): c.a.dynamic(h, y, s) for h in H[1:] for s in range(2)}
    shifts = times(y, long)
    for h in H:
        for s in (0, 1):
            r = c.a.dynamic(h, y, s) if h == 1 else long[h, s]
            rows = construct(h, y, s, r, ratio, shifts.get((h, s)))
            assert int(rows["day"].max()) < len(c.a.ledger(h, y))
            assert np.all(rows["day"][1:] >= rows["day"][:-1])
            out = io.BytesIO()
            np.save(out, rows, allow_pickle=False)
            c.a.exact(path(h, y, s), out.getvalue())
            print("rows", h, y, s, len(rows), flush=True)


if __name__ == "__main__":
    phase = sys.argv[1]
    if phase != "dev":
        import lock

        lock.check()
    CACHE.mkdir(exist_ok=True, parents=True)
    years = (2008,) + PHASES[phase] if phase == "dev" else PHASES[phase]
    with ProcessPoolExecutor(3) as pool:
        list(pool.map(prepare, years))
