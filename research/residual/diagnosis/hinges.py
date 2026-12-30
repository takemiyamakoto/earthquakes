"""Nested diagnostic. Keep every linear slope and add the archived Makoto bends."""

import argparse
from datetime import date
import json
from pathlib import Path
import subprocess
import numpy as np

from decompose import HERE, PREVIOUS, DATA, ROW, RECT, RIDGE, basis, close, read, sha

STAGES = {
    "develop": range(2004, 2014, 2),
    "replay": range(2014, 2026, 2),
    "extension": [2026],
}
PENALTY = 120.0
CAP = 0.8
CHUNK = 262144
SCHEDULES = ["ridge", "history", "half", "full"]
MODELS = ["ridge", "hinges", "history"]
COMPARISONS = [(1, 0, "overRidge"), (1, 2, "overHistory")]


def verify_hash(name):
    digest = sha(HERE / name)
    if digest != (HERE / Path(name).with_suffix(".sha256")).read_text().split()[0]:
        raise ValueError(f"Plan changed {name}")
    return digest


class Inputs:
    def __init__(self, stage):
        self.manifest = {
            s[66:]: s[:64] for s in (PREVIOUS / "SHA256SUMS").read_text().splitlines()
        }
        self.derived = self.archive("results/recheck.json")["derived"]
        self.last = STAGES[stage][-1]
        self.checked = set()

    def archive(self, name):
        return read(PREVIOUS / name, self.manifest[name])

    def guard(self, h, year):
        if h not in (1, 7, 30) or year not in range(2000, self.last + 1, 2):
            raise ValueError(f"Outside stage {h} {year}")

    def rows(self, h, year):
        self.guard(h, year)
        name = f"cells-{h}-{year}-0.bin"
        path = DATA / name
        if name not in self.checked:
            if sha(path) != self.derived[name]:
                raise ValueError("Exposure changed")
            self.checked.add(name)
        rows = np.memmap(path, dtype=ROW, mode="r")
        epoch = date(1970, 1, 1)
        first = (date(year, 1, 1) - epoch).days
        last = (min(date(year + 2, 1, 1), date(2026, 12, 22)) - epoch).days
        if rows["issue"].min() < first or int(rows["issue"].max()) + h > last:
            raise ValueError("Crossing label detected")
        return rows

    def fits(self, h, year):
        self.guard(h, year)
        r, m = [
            self.archive(f"results/rules/{h}/{year}/{k}.json") for k in (RIDGE, RECT)
        ]
        if any(
            r[k] != m[k]
            for k in (
                "indices",
                "center",
                "sd",
                "training_events",
                "training_cells",
                "training_due",
            )
        ):
            raise ValueError("Input mismatch")
        if (
            r["indices"] != list(range(12))
            or r["rules"]
            or r["name"] != RIDGE
            or m["name"] != RECT
        ):
            raise ValueError("Original basis changed")
        return r, m

    def issued(self, h, year):
        self.guard(h, year)
        name = f"ledger-{h}-{year}.json"
        return read(DATA / name, self.derived[name])


def columns(rows, r, m, original=False):
    z = np.asarray(
        [
            np.clip((rows["inputs"][:, i].astype(float) - center) / sd, -4, 4)
            for i, (center, sd) in enumerate(zip(r["center"], r["sd"], strict=True))
        ],
        dtype="f",
    )
    support = rows["support"].copy()
    slopes = basis(r, z, support)
    terms = basis(m, z, support)
    selected = [i + 1 for i, rule in enumerate(m["rules"]) if rule["rectified"]]
    aug = np.concatenate([slopes, terms[selected]])
    return (aug, terms) if original else aug


def newton(x, y, mu, hessian):
    """Match showcase/src/fit.rs, using NumPy reductions and matrix products."""
    beta = np.zeros(x.shape[1])
    best = -np.inf
    previous = beta.copy()
    objective = []
    for _ in range(15):
        eta = x @ beta
        ell = np.clip(eta, -CAP, CAP)
        due = mu * np.exp(ell)
        value = float(y @ ell - np.sum(due - mu) - PENALTY / 2 * (beta @ beta))
        if value < best:
            beta = 0.5 * (beta + previous)
            continue
        objective.append(value)
        previous = beta.copy()
        if value - best < 1e-6:
            break
        best = value
        grad = x.T @ ((y - due) * (eta == ell)) - PENALTY * beta
        beta += np.linalg.solve(hessian, grad)
    return previous, objective


def estimate(source, h, year, r, m):
    n = r["training_cells"]
    d = 13 + sum(int(item["rectified"]) for item in m["rules"])
    x = np.empty((n, d), order="F")
    y = np.empty(n)
    mu = np.empty(n)
    gram = PENALTY * np.eye(d)
    pos = 0
    for start in range(2000, year, 2):
        rows = source.rows(h, start)
        for i in range(0, len(rows), CHUNK):
            piece = rows[i : i + CHUNK]
            section = slice(pos, pos + len(piece))
            design = columns(piece, r, m)
            x[section] = design.T
            y[section] = piece["y"]
            mu[section] = piece["mu"]
            gram += (design * mu[section]) @ design.T
            pos += len(piece)
    close(pos, n)
    close(y.sum(), r["training_events"])
    close(mu.sum(), r["training_due"])
    check, trajectory = newton(x[:, :13], y, mu, gram[:13, :13])
    max_delta = float(np.max(np.abs(check - r["beta"])))
    close(max_delta, 0, 1e-7)
    close(trajectory[-1], r["objective"][-1], 1e-6)
    joint, curve = newton(x, y, mu, gram)
    return {
        "priorCells": pos,
        "priorEvents": r["training_events"],
        "ridgeBetaError": max_delta,
        "ridgeObjective": trajectory[-1],
        "linear": check.tolist(),
        "augmented": joint.tolist(),
        "objective": curve,
        "ruleIndices": [i for i, item in enumerate(m["rules"]) if item["rectified"]],
    }


def evaluate(source, h, year, r, m, fit):
    ledger = source.issued(h, year)
    rows = source.rows(h, year)
    n = len(rows)
    eta = np.empty((3, n))
    for i in range(0, n, CHUNK):
        chunk = rows[i : i + CHUNK]
        aug, base = columns(chunk, r, m, original=True)
        eta[:, i : i + len(chunk)] = np.stack(
            [fit["linear"] @ aug[:13], fit["augmented"] @ aug, m["beta"] @ base]
        )
    np.clip(eta, -CAP, CAP, out=eta)
    days = np.array([rec["t"] for rec in ledger])
    events = np.array([rec["n"] for rec in ledger])
    sizes = np.array([rec["modeled"] for rec in ledger])
    if np.any(sizes <= 0) or not np.array_equal(np.repeat(days, sizes), rows["issue"]):
        raise ValueError("Wrong forward data")
    starts = np.cumsum(sizes) - sizes
    mu = rows["mu"].copy()
    y = rows["y"].astype(float)
    records = np.empty((len(days), len(SCHEDULES), 3))
    summaries = {}
    for i, (label, strength) in enumerate(
        zip(SCHEDULES, [r["strength"], m["strength"], 0.5, 1.0], strict=True)
    ):
        v = eta * strength
        extra = mu * np.expm1(v)
        records[:, i, :] = np.add.reduceat(y * v - extra, starts, axis=1).T
        total = records[:, i, :].sum(axis=0)
        summaries[label] = {
            "strength": strength,
            "gainNats": dict(zip(MODELS, total.tolist(), strict=True)),
            "extraExpected": dict(
                zip(MODELS, np.sum(extra, axis=1).tolist(), strict=True)
            ),
        }
    info = {
        "start": year,
        "fit": fit,
        "schedules": summaries,
        "events": int(events.sum()),
        "rows": n,
    }
    return info, (days, events, records)


def paired(days, events, records):
    """Resample complete worldwide quarters. All models use the same draws."""
    quarters, idx = np.unique(np.floor(days / 91.3125).astype(int), return_inverse=True)
    q = len(quarters)
    numbers = np.bincount(idx, weights=events)
    scores = np.zeros((q, *records.shape[1:]))
    np.add.at(scores, idx, records)
    draws = np.random.default_rng(3).integers(0, q, (2000, q))
    mass = numbers[draws].sum(axis=1)
    if np.min(mass) <= 0:
        raise ValueError("No targets in draw")
    boot = scores[draws].sum(axis=1) / mass[:, None, None]
    point = scores.sum(axis=0) / numbers.sum()

    def summarize(mean, values):
        return {
            "estimate": float(mean),
            "timeRange": np.quantile(values, [0.025, 0.975]).tolist(),
        }

    stats = {}
    for i, schedule in enumerate(SCHEDULES):
        row = {m: summarize(point[i, j], boot[:, i, j]) for j, m in enumerate(MODELS)}
        for a, b, key in COMPARISONS:
            row[key] = summarize(
                point[i, a] - point[i, b], boot[:, i, a] - boot[:, i, b]
            )
        stats[schedule] = row
    return stats, q


def run_stage(stage):
    plan = verify_hash("HINGES.md")
    choice = None
    if stage != "develop":
        if not (HERE / "develop.json").is_file():
            raise ValueError("Complete development first")
        if stage == "extension" and not (HERE / "replay.json").is_file():
            raise ValueError("Complete replay first")
        subprocess.run(
            ["python3", "research/residual/study.py", "check"],
            cwd=HERE.parents[2],
            check=True,
        )
        choice = HERE.parent / "results/choice.json"
    source = Inputs(stage)
    result = {
        "stage": stage,
        "plan": plan,
        "choice": sha(choice) if choice else None,
        "archive": sha(PREVIOUS / "SHA256SUMS"),
        "days": {},
    }
    for h in (1, 7, 30):
        windows = []
        parts = []
        for year in STAGES[stage]:
            r, m = source.fits(h, year)
            fit = estimate(source, h, year, r, m)
            summary, days = evaluate(source, h, year, r, m, fit)
            parts.append(days)
            windows.append(summary)
            print(h, year, "checked linear fit", fit["ridgeBetaError"], flush=True)
        totals = [np.concatenate(x) for x in zip(*parts, strict=True)]
        stats, quarters = paired(*totals)
        phase = "dev" if stage == "develop" else stage
        prior = source.archive(f"results/scores-{phase}-{h}.json")
        old = prior["trials"]
        close(stats["ridge"]["ridge"]["estimate"], old[RIDGE]["gain"], tol=1e-9)
        close(stats["history"]["history"]["estimate"], old[RECT]["gain"], tol=1e-9)
        close(totals[1].sum(), prior["models"]["Soon"]["counts"]["events"])
        close(sum(w["rows"] for w in windows), prior["supportCells"])
        result["days"][str(h)] = dict(
            events=int(totals[1].sum()),
            timeBlocks=quarters,
            pairedGainPerEvent=stats,
            windows=windows,
        )
        print(h, "days", stats["ridge"], flush=True)
    return result


def compare(a, b):
    if isinstance(a, dict) and isinstance(b, dict) and a.keys() == b.keys():
        for k in a:
            compare(a[k], b[k])
    elif isinstance(a, list) and isinstance(b, list):
        for x, y in zip(a, b, strict=True):
            compare(x, y)
    elif isinstance(a, float) and isinstance(b, float):
        close(a, b, tol=1e-8)
    elif a != b:
        raise ValueError("Result changed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("stage", choices=list(STAGES))
    parser.add_argument("--record", action="store_true")
    args = parser.parse_args()
    summary = run_stage(args.stage)
    result_path = HERE / (args.stage + ".json")
    if args.record:
        with result_path.open("x") as stream:
            json.dump(summary, stream, indent=2, allow_nan=False)
            stream.write("\n")
    else:
        compare(summary, json.loads(result_path.read_text()))
        print("Verified", args.stage)
