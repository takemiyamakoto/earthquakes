"""Record the flow across a fixed area cutoff, without fitting any model."""

from datetime import timedelta
from hashlib import sha256
from pathlib import Path
import json
import sys

import numpy as np

HERE = Path(__file__).resolve().parent
SOURCE = HERE.parent.parent / "makoto-local"
sys.path.insert(0, str(SOURCE / "weekly"))
import export_weekly as weekly  # noqa: E402

PLAN = "8b7a7e9eebafca1ddae8e9096f9cf310f496bcf7d395160492ae4fb8a0da37d9"
N = 130392
MODELS = ("Soon", "activity", "sequence")
ARCHIVE = ("Soon", weekly.BASE, weekly.TARGET)
PAIRS = {"sequence-activity": (1, 2), "sequence-Soon": (0, 2), "activity-Soon": (0, 1)}
K = 6520
FIELDS = (
    "cells",
    "dynamic",
    "events",
    "occupied",
    "baseExpected",
    "newExpected",
    "firstLog",
    "repeatLog",
    "penalty",
    "score",
)
BINS = ("neither", "exit", "entrant", "both")


def record(name, data):
    raw = json.dumps(data, allow_nan=False, separators=(",", ":")).encode() + b"\n"
    file = HERE / (name + ".json")
    if file.exists():
        if raw != file.read_bytes():
            raise ValueError(file.name + " differs")
    else:
        with file.open("xb") as f:
            f.write(raw)


def rank(m):
    if not np.isfinite(m).all() or not (m > 0).all():
        raise ValueError("Expected positive finite means")
    ids = np.argsort(-m, kind="stable")
    r = np.empty(len(ids), np.int32)
    r[ids] = np.arange(1, len(ids) + 1)
    return r


def flow(y, before, after, eligible, cutoff):
    b, rb = before
    m, rm = after
    group = (rb <= cutoff).astype(np.int32) + 2 * (rm <= cutoff).astype(np.int32)
    z = (y > 0).astype(float)
    eta = np.log(m / b)

    def by(x):
        return np.bincount(group, weights=x, minlength=4)

    data = [
        by(None),
        by(eligible),
        by(y),
        by(z),
        by(b),
        by(m),
        by(z * eta),
        by((y - z) * eta),
        by(b - m),
        by(y * eta + b - m),
    ]
    return [
        [int(q) if i < 4 else float(q) for i, q in enumerate(row)]
        for row in zip(*data, strict=True)
    ]


def audit(x, d, k, scenario):
    if (x["t"], x["ends"]) != (d["t"], d["t"] + 7) or d["ends"] != x["ends"]:
        raise ValueError("Issue clock")
    active = np.zeros(N, bool)
    active[x["cells"]] = True
    y = x["observed"].astype(np.int64)
    if y.shape != (N,) or (y < 0).any() or not np.array_equal(y, x["observed"]):
        raise ValueError("Observed grid")
    z = y > 0
    ranks = []
    means = []
    _, _, _, scores, _, _ = weekly.ex.sr.load(7, 2026, scenario)
    for name in ARCHIVE:
        m = x["forecasts"][name]
        if m.shape != (N,):
            raise ValueError("Incomplete grid")
        ranks.append(rank(m))
        means.append(m)
        score = scores[k, weekly.ex.sr.NAMES.index(name)]
        soon = means[0]
        gain = float((y * np.log(m / soon) - m + soon).sum())
        np.testing.assert_allclose([m.sum(), gain], score[:2], atol=1e-8, rtol=0)
    np.testing.assert_array_equal(means[1][~active], means[2][~active])
    current = list(zip(means, ranks, strict=True))
    cells = np.flatnonzero(z)
    population = np.column_stack([cells, y[z], *(r[z] for r in ranks)]).tolist()
    parts = {
        label: flow(y, current[j], current[end], active, K)
        for label, (j, end) in PAIRS.items()
    }
    return (
        population,
        parts,
        [[float(m.sum()), float((y * np.log(m) - m).sum())] for m in means],
        int(y[active].sum()),
    )


def identity(path):
    return sha256(path.read_bytes()).hexdigest()


def collect():
    if (
        identity(HERE / "PLAN.md") != PLAN
        or (HERE / "PLAN.sha256").read_text().split()[0] != PLAN
    ):
        raise ValueError("Diagnostic plan changed")
    weekly.seal_sequence.check()
    paths = [
        "weekly/export_weekly.py",
        "sequence/example.py",
        "sequence/results/model-2026.json",
        "sequence/results/coverage.json",
        "sequence/results/extension.json",
        "sequence/results/choice.json",
    ]
    sealed = {
        name: digest
        for digest, name in (
            line.split("  ", 1)
            for line in (SOURCE / "SHA256SUMS").read_text().splitlines()
        )
    }
    hashes = {name: identity(SOURCE / name) for name in paths}
    if any(sealed[k] != v for k, v in hashes.items()):
        raise ValueError("Historical records changed")
    ext = weekly.t.c.read(SOURCE / paths[4])
    cov = weekly.t.c.read(SOURCE / paths[3])["extension"]
    ledger = weekly.t.a.ledger(7, 2026)
    weeks = [str(weekly.EPOCH + timedelta(days=d["t"])) for d in ledger]
    if len(weeks) != 50 or weeks[0] != "2026-01-01" or weeks[-1] != "2026-12-10":
        raise ValueError("Incomplete year")
    ranks = dict(methods=MODELS, fields=("cell", "count", *MODELS), days=weeks)
    output = dict(
        source=hashes,
        plan=PLAN,
        budget=K,
        grid=N,
        fields=FIELDS,
        partitions=BINS,
        pairs=PAIRS,
    )
    with weekly.immutable_tapes():
        for i, s in enumerate(("revised", "delayed")):
            frame = []
            rows = []
            totals = []
            active = 0
            for k, d in enumerate(ledger):
                x = weekly.ex.frame(k, 7, i)
                occ, parts, raw, dyn = audit(x, d, k, i)
                frame.append(occ)
                rows.append(parts)
                totals.append(raw)
                active += dyn
                if i and [a[:2] for a in ranks["revised"][k]] != [a[:2] for a in occ]:
                    raise ValueError("Different outcomes across scenarios")
                if k % 10 == 0:
                    print(s, k, flush=True)
            baseline = ext[s]["7"]
            coverage = cov[s]["7"]
            pop = np.asarray([a for row in frame for a in row])
            if not (
                len(pop) == baseline["occupied"]
                and baseline["events"] == pop[:, 1].sum() == 1949
                and active == baseline["dynamicEvents"]
                and coverage["areaCells"] == K
            ):
                raise ValueError("Reference population")
            reference = {}
            for j, name in enumerate(ARCHIVE):
                measured = np.asarray(totals).sum(0)[j]
                original = baseline["methods"][name]
                np.testing.assert_allclose(
                    measured,
                    [original["expected"], original["score"]],
                    atol=1e-7,
                    rtol=0,
                )
                z = pop[pop[:, j + 2] <= K]
                cap = coverage["methods"][name]
                if cap["hits"] != z[:, 1].sum() or cap["occupiedHits"] != len(z):
                    raise ValueError("Reference coverage")
                reference[MODELS[j]] = {
                    k: original[k] for k in ["score", "expected", "first", "repeat"]
                }
                reference[MODELS[j]].update(
                    {k: cap[k] for k in ["hits", "occupiedHits"]}
                )
            ranks[s] = frame
            output[s] = dict(reference=reference, activeEvents=active, issues=rows)
    record("ranks", ranks)
    record("flows", output)


if __name__ == "__main__":
    collect()
