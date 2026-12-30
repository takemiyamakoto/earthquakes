# ruff: noqa: E402
"""What changes outside Soon's top 5%? Keep every issue, label and penalty."""

from pathlib import Path
import sys
import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from common import (
    a,
    CACHE,
    OUT,
    LOCK,
    digest,
    read,
    save,
    years,
    parallel,
    pack,
    MODES,
    curves,
    p0,
    old,
    factor,
)
from judge import bootstrap
from learn import ratios
from replay import NAMES, REGION, path

HITS = 6520


def top(m, count=HITS):
    threshold = np.partition(m, len(m) - count)[-count]
    above = np.flatnonzero(m > threshold)
    ties = np.flatnonzero(m == threshold)
    ix = np.r_[above, ties[: count - len(above)]]
    if len(ix) != count:
        raise ValueError("ranking")
    return ix


def selected(y):
    if y >= 2014 and not LOCK.exists():
        raise ValueError("Missing choice")
    choice = read(LOCK)["winner"]
    return (
        "priorRidge",
        "priorCart",
        "priorMix",
        "anchor",
        choice + "-ridge",
        choice + "-cart",
        choice + "-makoto",
    )


def update(m, r, p, choice):
    if choice == "direct":
        return m[:, None] * r[:, 6:]
    return (
        p[:, None]
        + (p * (1 - p))[:, None] * (r[:, :3] - 1)
        + (m - p)[:, None] * r[:, 3:6]
    )


def compute(key):
    h, y = key
    names = selected(y)
    idx = [NAMES.index(k) for k in names]
    choice = read(LOCK)["winner"]
    with np.load(path(h, y)) as data:
        raw = data["daily"][:, :, idx, 0]
        full = data["areas"][:, :, :, [0] + [j + 1 for j in idx]]
        quarters = data["quarters"]
    targets = np.zeros_like(full)
    source = [old(h, y, s, True) for s in range(2)]
    params = curves(h, y)
    ratios0 = ratios(y)
    counts = np.zeros((2, len(names) + 1))
    for j, (d, m, _) in enumerate(a.grids(h, y, False)):
        ix = top(m)
        if j == 0:
            np.testing.assert_array_equal(
                np.sort(ix), np.sort(np.argsort(-m, kind="stable")[:HITS])
            )
        region = REGION[ix]
        q = quarters.searchsorted(int(d["t"] / 91.3125))
        n = a.actual(d)[ix]
        for s in range(2):
            before = factor(source[s], d["t"])[ix] * m[ix, None]
            p = p0(h, before[:, 3], params[s])
            changed = update(before[:, 3], ratios0[ix], p, choice)
            rates = np.column_stack([before, changed])
            deltas = n[:, None] * np.log(rates / m[ix, None]) + m[ix, None] - rates
            np.add.at(targets[s, q], region, np.column_stack([n, deltas]))
            counts[s, 0] += m[ix].sum()
            counts[s, 1:] += rates.sum(0)
    assert np.array_equal(targets[0, :, :, 0], targets[1, :, :, 0])
    pack(
        CACHE / f"guard-{h}-{y}.npz",
        full=full,
        inside=targets,
        exposure=counts,
        globalRate=raw.sum(1),
        quarters=quarters,
    )
    print("verified ranking", h, y, flush=True)


def summarize(batches, h, s, phase):
    allq = np.unique(np.concatenate([b["quarters"] for b in batches]))

    def row(b):
        full = b["full"][s]
        inside = b["inside"][s]
        return np.concatenate((full, full[:, :, 1:] - inside[:, :, 1:]), axis=2)

    names = selected(2008)
    columns = (*names, *["guard-" + k for k in names])
    byq = np.zeros((len(allq), int(REGION.max()) + 1, len(columns) + 1))
    for b in batches:
        byq[allq.searchsorted(b["quarters"])] += row(b)
    q = byq.reshape(-1, len(columns) + 1)
    totals = q.sum(0)
    n = totals[0]
    hi = sum(b["inside"][s, :, :, 0].sum() for b in batches)
    exposure = sum(b["exposure"][s] for b in batches)
    world = sum(b["globalRate"][s] for b in batches)
    idx = len(columns) - 1
    blocks = np.array([row(b).sum(axis=(0, 1)) for b in batches])
    stats = read(OUT / f"{phase}.json")[MODES[s]][str(h)]
    assert stats["events"] == n
    labels = ("Soon", *columns)
    q = np.column_stack((q[:, 0], np.zeros(len(q)), q[:, 1:]))
    blocks = np.column_stack((blocks[:, 0], np.zeros(len(blocks)), blocks[:, 1:]))
    region = bootstrap(q, idx + 1)
    time = bootstrap(blocks, idx + 1, True)
    gains = np.r_[0.0, totals[1:] / n]
    outcome = {}
    for j, k in enumerate(labels):
        outcome[k] = dict(
            gain=float(gains[j]),
            choiceMinus=float(gains[-1] - gains[j]),
            interval=region[0][j].tolist(),
            paired=region[1][j].tolist(),
            window=time[1][j].tolist() if time is not None else None,
        )
    for j, k in enumerate(names):
        record = stats["methods"][k]
        assert abs(record["gain"] - outcome[k]["gain"]) < 1e-8
        assert abs(world[j] - record["expected"]) < 1e-6
        inside = outcome[k]["gain"] - outcome["guard-" + k]["gain"]
        outcome[k].update(
            inside=inside,
            expectedInside=float(exposure[j + 1]),
            expectedOutside=float(world[j] - exposure[j + 1]),
        )
        if phase != "dev" and j < 3:
            earlier = read(HERE.parent / "references/area.json")[phase][str(h)][
                MODES[s]
            ][("ridge", "cart", "mix")[j]]
            assert abs(earlier["inside"] - inside) < 1e-8
    outcome["Soon"].update(
        expectedInside=float(exposure[0]),
        expectedOutside=stats["methods"]["Soon"]["expected"] - float(exposure[0]),
    )
    return dict(
        events=int(n),
        insideEvents=int(hi),
        outsideEvents=int(n - hi),
        candidate=labels[-1],
        models=outcome,
    )


def run(phase):
    if digest(HERE / "PLAN.md") != (HERE / "PLAN.sha256").read_text().split()[0]:
        raise ValueError("Plan changed")
    blocks = years(phase)
    parallel(compute, [(h, y) for h in (7, 30) for y in blocks], 2)
    results = {}
    for h in (7, 30):
        data = []
        for y in blocks:
            with np.load(CACHE / f"guard-{h}-{y}.npz") as block:
                data.append(dict(block))
        records = {s: summarize(data, h, i, phase) for i, s in enumerate(MODES)}
        results[str(h)] = records
        for name, d in records.items():
            print(
                phase,
                h,
                name,
                d["candidate"],
                d["models"][d["candidate"]]["gain"],
                flush=True,
            )
    save(HERE / f"{phase}.json", results)


def judge():
    current = read(HERE / "replay.json")
    extra = read(HERE / "extension.json")
    choice = read(LOCK)["winner"]
    ans = {}
    for h in ("7", "30"):
        ans[h] = {}
        for s in MODES:
            tests = {}
            for k in (
                "Soon",
                "priorRidge",
                "priorCart",
                f"guard-{choice}-ridge",
                f"guard-{choice}-cart",
            ):
                d = current[h][s]["models"][k]
                tests[k] = [
                    d["paired"][0] > 0,
                    d["window"][0] > 0,
                    extra[h][s]["models"][k]["choiceMinus"] > 0,
                ]
            ans[h][s] = dict(passed=all(all(v) for v in tests.values()), tests=tests)
    save(HERE / "verdict.json", ans)


if __name__ == "__main__":
    judge() if sys.argv[1] == "verdict" else run(sys.argv[1])
