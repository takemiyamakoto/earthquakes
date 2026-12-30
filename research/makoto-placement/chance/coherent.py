"""Weekly first-event conversion with a sequence count ceiling."""

from pathlib import Path
import sys
import json
import io
import ctypes
import subprocess
import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CACHE = ROOT / ".cache/makoto-placement/v1/chance"
OLD = ROOT / "research/makoto-local/occurrence"
sys.path.insert(0, str(HERE.parent))
import origins as o  # noqa:E402

sys.path.insert(0, str(OLD))
import layers  # noqa:E402

for mod, path in [(o, HERE.parent), (layers, OLD)]:
    if Path(mod.__file__).resolve().parent != path:
        raise ImportError(mod.__name__)
t = o.t
obs = t.o
fit = t.activity
save, read, digest = t.c.save, t.c.read, t.c.digest
N = t.N
PERIODS = {"replay": tuple(range(2014, 2026, 2)), "extension": (2026,)}
METHODS = [
    "Soon",
    "twoPart",
    "activity",
    "binary",
    "poisson",
    "anchor",
    "ridge",
    "cart",
    "noSequence",
    "makoto",
]
EDGES = [1e-6, 1e-5, 0.0001, 0.001, 0.01, 0.05, 0.1, 0.25, 0.5]
SHAPE = (24, 8, 5, 5, 5, 5)
SIZE = int(np.prod(SHAPE))
LIMITS = np.array([-23, -2, -2, -2, -3, -2])
GROUPS = [(0, 1, 2, 3), (0, 2, 4, 5), (1, 2, 3, 4), (0, 1, 3, 5)]
F = 48


def code(raw):
    q = [
        np.rint(v).astype(int).clip(low, low + size - 1) - low
        for v, low, size in zip(raw, LIMITS, SHAPE, strict=True)
    ]
    return np.ravel_multi_index(q, SHAPE)


def features():
    return np.column_stack(np.unravel_index(np.arange(SIZE), SHAPE)) + LIMITS


def design(x, rec):
    return np.column_stack(
        [np.ones(len(x)), obs.previous.standard(x, rec["center"], rec["sd"])]
    )


def model(y, stats, kind):
    valid = stats[:, 1] > 0
    raw = features()[valid]
    grad, w = stats[valid].T
    center = w @ raw / w.sum()
    sd = np.sqrt(np.maximum(w @ np.square(raw - center) / w.sum(), 0.25))
    rec = dict(
        year=y,
        through=y - 1,
        task="binary",
        kind=kind,
        center=center.tolist(),
        sd=sd.tolist(),
        rows=len(raw),
        information=w.sum(),
        groups=GROUPS,
    )
    x = design(raw, rec)
    beta = np.linalg.solve(
        x.T @ (w[:, None] * x) + np.diag([900] + 6 * [450]), grad @ x
    )
    g = grad - w * (x @ beta)
    parts = [
        fit.compressed(x[:, np.array(group) + 1], w, g, "mark") for group in GROUPS
    ]
    rules = json.loads(
        subprocess.check_output([fit.ENGINE], input=json.dumps(parts).encode())
    )
    rec.update(beta=beta.tolist(), rules=rules)
    for method in ("cart", "makoto") if kind == "sequence" else ("makoto",):
        rec[method] = fit.solve(rec, x, w, g, method)
    return rec


def tables(rec):
    x = design(features(), rec)
    lin = x @ rec["beta"]

    def nonlinear(name):
        phi = fit.basis(rec["rules"], rec["groups"], x, name)
        effect = phi @ rec[name]["alpha"] - x @ rec[name]["remove"]
        return lin + effect.clip(-0.15, 0.15)

    result = (
        [lin, nonlinear("cart"), nonlinear("makoto")]
        if rec["kind"] == "sequence"
        else [nonlinear("makoto")]
    )
    return np.expm1(0.6 * np.array(result).clip(-0.30, 0.30))


def train(y):
    if y not in range(2014, 2027, 2):
        raise ValueError("Fit date")
    history = np.zeros((2, SIZE, 2))
    for b in range(2012, y, 2):
        if t.a.ledger(7, b)[-1]["ends"] > t.a.daynum(y):
            raise ValueError("overlap")
        with np.load(CACHE / f"stats-{b}.npz") as z:
            history += z["stats"] / 2
    result = []
    for j, name in enumerate(("sequence", "activity")):
        rec = model(y, history[j], name)
        save(HERE / f"fits/{y}-{name}.json", rec)
        result.append(tables(rec))
    return result


def adjust(p, q, ceiling):
    return np.minimum(ceiling, p * (1 + q) / (1 + p * q))


def anchor(p, new, old):
    return np.minimum(new, -np.expm1(np.log1p(-p) * np.sqrt(new / old)))


def convert(old, binary, relative, mean, activity, sequence, z, stats, moves):
    prior = old + 0.65 * (binary - old) / (1 + 10 * old)
    a = np.log2(old)
    b = np.log2(relative)
    d = 10 * np.log(old / -np.expm1(-mean))
    e = 12 * np.log(binary / old)
    out = []
    for i, new in enumerate((sequence, activity)):
        base = anchor(prior, new, mean)
        idx = code((a, b, 8 * np.log(new / mean), 30 * np.log(new / activity), d, e))
        weight = base * (1 - base)
        for j, val in enumerate((z - base, weight)):
            stats[i, :, j] += np.bincount(
                idx, weights=(1 + 30 * weight) * val, minlength=SIZE
            )
        if moves is not None:
            if i == 0:
                out.append(base)
            out.extend(adjust(base, arr[idx], new) for arr in moves[i])
    if moves is not None:
        out[-1], out[-2] = out[-2], out[-1]
    return out


def prior(y):
    steady, profile = obs.state(obs.previous.load(y))
    _, marks = fit.tables(y, 7)
    oldfit = read(OLD / f"fits/{y}.json")
    assert oldfit["year"] == y and oldfit["last"] == y - 2
    binary = layers.movement(7, oldfit)[:, 2]
    theta = t.c.curves(7, y)
    dyn = [t.a.dynamic(7, y, s) for s in (0, 1)]

    def issue(soon, r, s, day):
        old = r["p"]
        activity = r["activity"]
        relative = soon / (7 * steady)
        report = obs.reports(dyn[s], day)
        b = (
            -np.expm1(-activity)
            * marks[obs.mark_code(activity, relative, report, profile), 2]
        )
        level = np.floor(np.log2(old) + 0.5).astype(int).clip(-23, 0) + 23
        contrast = np.floor(np.log2(relative) + 0.5).astype(int).clip(-3, 8) + 3
        extra = np.where(b * 1.08 < old, 0, np.where(b > 1.08 * old, 2, 1))
        ix = np.ravel_multi_index(
            (level, contrast, report, profile, extra), layers.SHAPE
        )
        return theta[s, 0] * soon, b, adjust(old, binary[ix], 1.0), relative

    return issue


def engine():
    native = CACHE / "score.so"
    if not native.exists():
        subprocess.run(
            [
                "clang++",
                "-std=c++17",
                "-fno-modules",
                "-fPIC",
                "-shared",
                "-Wall",
                "-Werror",
                "-O3",
                HERE / "score.cc",
                "-o",
                native,
            ],
            check=True,
        )
    lib = ctypes.CDLL(str(native)).scores

    def arg(*shape):
        return np.ctypeslib.ndpointer(
            dtype=np.float64, shape=shape, flags="C_CONTIGUOUS,ALIGNED"
        )

    lib.argtypes = [arg(10, N), arg(N), arg(N), arg(N), arg(10, F)]
    lib.restype = ctypes.c_int
    return lib


def verify(p, n, scaled, seq):
    z = (n > 0).astype(float)
    result = []
    for i, x in enumerate(p):
        none = -scaled if i == 0 else -seq if i == 4 else np.log1p(-x)
        b = np.searchsorted(EDGES, x, side="right")
        bands = np.column_stack(
            [np.bincount(b, weights=w, minlength=10) for w in (None, x, z)]
        )
        high = [
            [int((x >= v).sum()), x[x >= v].sum(), z[x >= v].sum()]
            for v in (0.1, 0.5, 0.8)
        ]
        order = np.argsort(-x, kind="stable")
        hits = [[z[order[:k]].sum(), n[order[:k]].sum()] for k in (6520, 652, 65)]
        result.append(
            np.r_[
                np.sum((x - z) ** 2),
                np.where(z > 0, np.log(x), none).sum(),
                (x > seq).sum(),
                bands.ravel(),
                np.ravel(high),
                np.ravel(hits),
            ]
        )
    return np.array(result)


def pack(path, **kwargs):
    data = io.BytesIO()
    np.savez(data, **kwargs)
    t.a.exact(CACHE / path, data.getvalue())


def run(y, moves):
    generate = prior(y)
    dates = t.a.ledger(7, y)
    stats = np.zeros((2, SIZE, 2))
    scores = np.zeros((2, len(dates), 10, F))
    assert len(dates) == (50 if y == 2026 else 104)
    native = engine()
    error = 0.0
    inputs = []
    with np.load(layers.CACHE / f"score-7-{y}.npz") as original:
        ref = original["daily"][:, :, [0, 1, 2, 6]]
    for k, (d, soon, n, scenarios) in enumerate(o.frames(7, y)):
        if d != dates[k] or d["ends"] > min(
            t.a.daynum(y + 2), t.a.daynum(2026, 12, 22)
        ):
            raise ValueError("Issue order")
        inputs.append([d["t"], int(n.sum()), int((n > 0).sum())])
        for s, r in enumerate(scenarios):
            scaled, b, binary, relative = generate(soon, r, s, d["t"])
            new = convert(
                r["p"],
                binary,
                relative,
                r["two"],
                r["activity"],
                r["sequence"],
                (n > 0).astype(float),
                stats,
                moves,
            )
            baseline = [
                -np.expm1(-scaled),
                r["p"],
                b,
                binary,
                -np.expm1(-r["sequence"]),
            ]
            if moves is None:
                new = baseline
            p = np.stack(baseline + new)
            if moves is not None:
                assert np.all(p[[5, 6, 7, 9]] <= r["sequence"]) and np.all(
                    p[8] <= r["activity"]
                )
            out = scores[s, k]
            code_value = native(p, n, scaled, r["sequence"], out)
            if code_value != 0:
                raise ValueError((k, s, code_value))
            if k == 0:
                repeat = verify(p, n, scaled, r["sequence"])
                err = float(abs(repeat - out).max())
                if err > 1e-7:
                    raise ValueError(err)
                error = max(error, err)
    assert len(inputs) == len(dates)
    original = scores[:, :, :4]
    err = float(abs(original[..., :2] - ref[..., :2]).max())
    if err > 1e-7:
        raise ValueError(("prior score", err))
    np.testing.assert_allclose(original[..., 3:42], ref[..., 5:44], rtol=0, atol=1e-7)
    np.testing.assert_array_equal(original[..., 42:44], ref[..., 3:5])
    assert (scores[:, :, :, 3:33:3].sum(-1) == N).all()
    assert (scores[:, :, :, 5:33:3].sum(-1) == np.array(inputs)[None, :, [2]]).all()
    pack(f"stats-{y}.npz", stats=stats)
    pack(
        f"weekly-{y}.npz",
        tape=scores if moves is not None else original,
        inputs=inputs,
        errors=[err, error],
    )
    print("Verified", y, len(dates), "prior", err, "opening", error, flush=True)


if __name__ == "__main__" and sys.argv[1] == "train":
    CACHE.mkdir(parents=True, exist_ok=True)
    run(2012, None)
    train(2014)
