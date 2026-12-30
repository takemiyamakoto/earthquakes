"""Supplementary checks on the weekly results after inspecting scores."""

from pathlib import Path
import json
import sys
import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "sequence"))
import sequence_report as sr  # noqa: E402

TARGET = "sequence-half-makoto"
REF = [
    "Soon",
    "sequence-half-ridge",
    "sequence-half-cart",
    "sequence-half-noHistory",
    "halfMakoto",
    "adaptiveRegional",
]
T = sr.NAMES.index(TARGET)
J = [sr.NAMES.index(k) for k in REF]


def intervals(rows, seed):
    rng = np.random.default_rng(seed)
    out = []
    n = len(rows)
    for _ in range(100):
        sample = rng.integers(0, n, (20, n), dtype=np.int32)
        weights = np.bincount(
            (sample + n * np.arange(20)[:, None]).ravel(), minlength=n * 20
        ).reshape(20, n)
        sums = weights @ rows
        if sums[:, 0].min() <= 0:
            raise ValueError("Draw with no events")
        out.append(sums[:, 1:] / sums[:, [0]])
    return np.quantile(np.vstack(out), [0.025, 0.975], axis=0).T


def paired(y, r):
    return np.concatenate((y[..., None], r[..., [T]] - r[..., J]), axis=-1)


def inspect(phase, mode, index):
    report = json.loads((HERE / f"sequence/results/{phase}.json").read_bytes())[mode][
        "7"
    ]
    a = {}
    issues = []
    for y in sr.t.PHASES[phase]:
        _, q, labels, daily, blocks, _ = sr.load(7, y, index)
        issues.extend(paired(labels[:, 0], daily[:, :, 1]))
        for j, quarter in enumerate(q):
            a[int(quarter)] = a.get(int(quarter), 0) + blocks[j]
    x = np.array(list(a.values()))
    cube = paired(x[:, :, 0], x[:, :, 1:])
    total = cube.sum((0, 1))
    area = cube.sum(0)
    time = cube.sum(1)
    if (
        len(area) != 412
        or len(issues) != report["issues"]
        or total[0] != report["events"]
    ):
        raise ValueError("Population")
    terms = {"region": area, "quarter": time, "issue": np.array(issues)}
    leave = {}
    for label, rows in terms.items():
        np.testing.assert_allclose(rows.sum(0), total, rtol=0, atol=1e-7)
        kept = total - rows
        delta = kept[:, 1:] / kept[:, [0]]
        leave[label] = delta.min(axis=0)
    limits = {}
    if phase == "replay":
        for seed in (3, 19, 107):
            limits[f"joint{seed}"] = intervals(cube.reshape(-1, 1 + len(J)), seed)
        for name in ("region", "quarter"):
            limits[name] = intervals(terms[name], 3)
    checks = {}
    for j, name in enumerate(REF):
        change = float(total[j + 1] / total[0])
        np.testing.assert_allclose(
            change, report["methods"][name]["difference"], atol=1e-12, rtol=0
        )
        if limits:
            np.testing.assert_allclose(
                limits["joint3"][j],
                report["methods"][name]["regionQuarter"],
                atol=1e-11,
                rtol=0,
            )
        checks[name] = dict(
            change=change,
            minimum={k: float(v[j]) for k, v in leave.items()},
            ranges={k: v[j].tolist() for k, v in limits.items()},
        )
        print(
            phase,
            mode,
            name,
            "minima",
            np.round([v[j] for v in leave.values()], 6),
            "low",
            np.round([v[j, 0] for v in limits.values()], 6),
        )
    return dict(
        issues=len(issues), regions=len(area), quarters=len(time), methods=checks
    )


if __name__ == "__main__":
    report = {
        phase: {s: inspect(phase, s, i) for i, s in enumerate(("revised", "delayed"))}
        for phase in ("replay", "extension")
    }
    path = HERE / "results/stability.json"
    if path.exists():
        if json.loads(path.read_bytes()) != report:
            raise ValueError("Changed reproduction")
    else:
        with path.open("x") as f:
            json.dump(report, f, indent=2)
