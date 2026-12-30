"""Rebuild all 2026 30-day means and compare the locked path through the blend."""

from datetime import date, timedelta
from pathlib import Path
import sys
import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "audit"))
import issues as audit  # noqa: E402
from aggregate import SEAL, NAMES  # noqa: E402

o = audit.o
PLAN = "421be1e964da390f789669d1a88218abc66c4f56b5f7eed01038a7b6185ac806"
REFERENCES = ("priorRidge", "oldRidge", "halfRidge", "oldMakoto", "blend")
CHOICE = "halfMakoto"
ORDER = ("priorRidge", "oldRidge", "oldMakoto", "blend", "halfRidge", CHOICE)
INDEX = [NAMES.index(k) for k in ORDER]
ISSUE = "2026-09-28"
CELL = 49330


def gain(n, x, y):
    return n * np.log(y / x) + x - y


def rebuild():
    audit.verify("extension")
    assert o.a.digest(HERE / "PLAN.md") == PLAN
    assert o.a.digest(o.LOCK) == SEAL and o.READ(o.LOCK)["choice"] == "half"
    with np.load(o.CACHE / "scores-30-2026.npz") as f:
        t, labels, daily = (f[k] for k in ("t", "labels", "daily"))
    assert len(t) == 11
    effects, _ = audit.coefficients(2026)
    rows = [[], []]
    cell = [None, None]
    errors = [0.0, 0.0]
    for j, (s, d, mu, factors, ratio, blend, hot, rel, _, _) in enumerate(
        o.grids(30, 2026)
    ):
        day = str(date(1970, 1, 1) + timedelta(days=int(d["t"])))
        k = j // 2
        assert d["t"] == t[k] and d["ends"] == t[k] + 30 and s == j % 2
        n = o.a.actual(d)
        assert n.sum() == labels[k, 0]
        prev, _ = audit.previous_models(30, 2026, s, mu, factors, ratio)
        base = np.exp(0.6 * np.log(prev[7][0]) + 0.4 * np.log(prev[1][0]))
        audit.compare(blend, base, 1e-11)
        ridge = base * np.exp(0.5 * np.where(hot, effects[:, 3], effects[:, 0]))
        makoto = base * np.exp(0.5 * np.where(hot, effects[:, 5], effects[:, 2]))
        means = [prev[1][0], prev[5][0], prev[7][0], base, ridge, makoto]
        gains = [float(gain(n, mu, m).sum()) for m in means]
        errors[s] = max(
            errors[s],
            audit.compare(gains, daily[s, k, INDEX, 1]),
            audit.compare([m.sum() for m in means], daily[s, k, INDEX, 0]),
        )
        rows[s].append(
            dict(
                issue=day,
                events=int(n.sum()),
                gains=dict(zip(ORDER, gains, strict=True)),
            )
        )
        if day == ISSUE:
            cell[s] = dict(
                issue=day,
                id=CELL,
                events=int(n[CELL]),
                soon=float(mu[CELL]),
                relativeToSteady=float(rel[CELL]),
                elevated=bool(hot[CELL]),
                means={k: float(m[CELL]) for k, m in zip(ORDER, means, strict=True)},
            )
    return rows, cell, errors


def step(path, values):
    return {b: values[b] - values[a] for a, b in zip(path, path[1:])}


def pair(ref, rows, cell):
    n = sum(r["events"] for r in rows)
    path = [ref]
    if ref not in ("halfRidge", "blend"):
        path.append("blend")
    if ref != "halfRidge":
        path.append("halfRidge")
    path.append(CHOICE)
    totals = {name: sum(r["gains"][name] for r in rows) for name in path}
    contributions = [r["gains"][CHOICE] - r["gains"][ref] for r in rows]
    overall = sum(contributions)
    assert abs(totals[CHOICE] - totals[ref] - overall) < 1e-8
    local = {
        k: float(gain(cell["events"], cell["soon"], cell["means"][k])) for k in path
    }

    def omit(key, count, delta):
        return dict(
            issue=key,
            events=count,
            contribution=delta,
            remainingTotal=overall - delta,
            remainingPerEvent=(overall - delta) / (n - count),
        )

    def without(j):
        r = rows[j]
        return omit(r["issue"], r["events"], contributions[j])

    september = next(j for j, r in enumerate(rows) if r["issue"] == ISSUE)
    return dict(
        path=path,
        steps=step(path, totals),
        total=overall,
        perEvent=overall / n,
        positiveIssues=sum(g > 0 for g in contributions),
        cellSteps=step(path, local),
        omitCell=omit(ISSUE, cell["events"], local[CHOICE] - local[ref]),
        omitSeptember=without(september),
        omitMostInfluential=without(int(np.argmax(np.abs(contributions)))),
        omitLargestWin=without(int(np.argmax(contributions))),
        omitLargestLoss=without(int(np.argmin(contributions))),
    )


def run():
    raw = o.READ(o.OUT / "extension.json")["30"]
    old = o.READ(HERE.parent / "why/results.json")["extension"]
    rows, cells, errors = rebuild()
    out = dict(
        choice=CHOICE,
        events=1839,
        issues=11,
        days=30,
        seal=SEAL,
        units="Total nats. Issue gains are relative to Soon. Steps are increments from the preceding model in path. Per-event fields use remaining events.",
    )
    for s, mode in enumerate(o.MODES):
        methods = raw[mode]["methods"]
        cell = cells[s]
        assert (
            len(rows[s]) == 11
            and sum(r["events"] for r in rows[s])
            == out["events"]
            == raw[mode]["events"]
        )
        prior = old[mode]["comparisons"]["matched"]["influences"]["worst"]["cell"]
        assert (
            prior["cell"] == cell["id"]
            and prior["n"] == cell["events"]
            and prior["issue"] == cell["issue"]
        )
        for key, k in (
            ("priorRidge", "prior"),
            ("oldRidge", "matched"),
            ("oldMakoto", "makoto"),
        ):
            audit.compare(cell["means"][key], prior["values"][k][0], 1e-13)
        diff = {k: pair(k, rows[s], cell) for k in REFERENCES}
        for name in ORDER:
            g = sum(r["gains"][name] for r in rows[s])
            errors[s] = max(
                errors[s], audit.compare(g, methods[name]["gain"] * out["events"])
            )
        for key, r in diff.items():
            errors[s] = max(
                errors[s],
                audit.compare(r["total"], methods[key]["change"] * out["events"]),
            )
            print(
                mode,
                key,
                round(r["total"], 5),
                r["positiveIssues"],
                r["steps"],
                r["omitMostInfluential"],
                flush=True,
            )
        out[mode] = dict(maxError=errors[s], rows=rows[s], cell=cell, comparisons=diff)
    o.SAVE(HERE / "results.json", out)


if __name__ == "__main__":
    run()
