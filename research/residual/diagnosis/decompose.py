"""Independent, retrospective decomposition of the archived showcase fits."""

import argparse
import hashlib
import json
import math
from datetime import date, timedelta
from pathlib import Path
from statistics import mean
import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
PREVIOUS = ROOT / "research/showcase"
DATA = ROOT / ".cache/showcase/v1"
RIDGE, AFFINE, RECT = "ridge-history", "affine-history", "history"
NAMES = [RIDGE, AFFINE, RECT, "history-1731", "history-2731"]
PERIODS = {"replay": range(2014, 2026, 2), "extension": [2026]}
BINS = ["belowHalf", "halfToOne", "oneToTwo", "twoOrMore"]
ROW = np.dtype(
    [
        ("issue", "<u2"),
        ("cell", "<u4"),
        ("y", "<u2"),
        ("mu", "<f8"),
        ("inputs", "<f4", (16,)),
        ("shift", "<f4", (4,)),
        ("support", "<f4"),
    ]
)


def close(a, b, tol=1e-7):
    if not math.isclose(a, b, abs_tol=tol, rel_tol=1e-11):
        raise ValueError(f"Mismatch {a} and {b}")


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def read(path, expected):
    if sha(path) != expected:
        raise ValueError(f"Digest mismatch for {path}")
    return json.loads(path.read_text())


def basis(fit, z, support):
    """Reconstruct post-standardization basis including binary32 roundings."""
    cols = [support]
    if fit["rules"]:
        for r in fit["rules"]:
            v = np.full(len(support), r["bias"] / 512 if r["rectified"] else 0.0, float)
            for w, x in zip(r["weights"], z, strict=True):
                if w:
                    v += x.astype(float) * w
            if r["rectified"]:
                np.maximum(v, 0, out=v)
            cols.append(support * (v / r["norm"]).astype("f"))
    elif fit["name"] == RIDGE:
        cols.extend(support * x for x in z)
    if len(cols) != len(fit["beta"]) or fit["trees"]:
        raise ValueError("Unexpected design")
    return np.asarray(cols, dtype=float)


def projection(mu, base, target):
    """Weighted squared overlap, excluding common support, using no outcomes."""
    # Last column in the Gram matrix belongs to the ridge log adjustment.
    stack = np.vstack([base, target])
    gram = (stack * mu) @ stack.T
    ref = gram[-1, -1] - gram[0, -1] ** 2 / gram[0, 0]
    if ref <= 1e-12:
        raise ValueError("Target has no non-intercept variation")
    overlap = gram[:-1, -1] @ np.linalg.pinv(gram[:-1, :-1]) @ gram[:-1, -1]
    return float(1 - (gram[-1, -1] - overlap) / ref)


def cosine(a, b):
    return float((a @ b) / np.sqrt((a @ a) * (b @ b)))


def directions(fit):
    if fit["name"] == RIDGE:
        return [np.array(fit["beta"][1:])]
    return [
        np.array(rule["weights"]) * b
        for rule, b in zip(fit["rules"], fit["beta"][1:], strict=True)
        if not rule["rectified"]
    ]


def contrast(mu, y, issue_starts, full_mu, full_y, a, b):
    """Ridge minus rectified. Count and allocation split at issue level."""

    def grouped(v):
        return np.add.reduceat(v, issue_starts)

    support_mu = grouped(mu)
    eligible_y = grouped(y)
    ta = grouped(mu * np.exp(a))
    tb = grouped(mu * np.exp(b))
    all_log = full_y * np.log((full_mu - support_mu + ta) / (full_mu - support_mu + tb))
    elig_log = eligible_y * np.log(ta / tb)
    event = y * (a - b)
    row_gain = event - mu * (np.exp(a) - np.exp(b))
    count = (all_log - ta + tb).sum()
    gate = (elig_log - all_log).sum()
    within = event.sum() - elig_log.sum()
    close(count + gate + within, row_gain.sum())
    return dict(
        total=row_gain.sum(),
        globalCount=count,
        gateShare=gate,
        insideGate=within,
        firstLog=(a - b)[y > 0].sum(),
        repeatLog=((a - b) * np.maximum(0, y - 1)).sum(),
        penalty=(tb - ta).sum(),
    ), row_gain


def block(rows, ledger, fits, previous, h, year):
    sizes = np.array([d["modeled"] for d in ledger])
    days = np.array([d["t"] for d in ledger])
    if np.any(sizes <= 0) or not np.array_equal(np.repeat(days, sizes), rows["issue"]):
        raise ValueError("Receipt and row days differ")
    if not all(d["ends"] == d["t"] + h for d in ledger):
        raise ValueError("Horizon mismatch")
    if date(1970, 1, 1) + timedelta(days=ledger[-1]["ends"]) > date(2026, 12, 22):
        raise ValueError("Date boundary violated")
    start = np.cumsum(sizes) - sizes
    full_mu = np.array([d["due"][1] * d["level"][1] for d in ledger])
    full_y = np.array([d["n"] for d in ledger])
    events = int(full_y.sum())
    y = rows["y"].astype(float)
    mu = rows["mu"].copy()
    if np.any(np.add.reduceat(y, start) > full_y) or np.any(
        np.add.reduceat(mu, start) > full_mu
    ):
        raise ValueError("Eligible population exceeds global total")
    master = fits[RIDGE]
    if master["indices"] != list(range(12)) or any(
        f[k] != master[k]
        for k in ["indices", "center", "sd", "training_cells", "training_events"]
        for f in fits.values()
    ):
        raise ValueError("Competing inputs differ")
    affine = [r for r in fits[RECT]["rules"] if not r["rectified"]]
    if affine != fits[AFFINE]["rules"]:
        raise ValueError("Affine basis changed")
    z = np.asarray(
        [
            np.clip((rows["inputs"][:, i].astype(float) - m) / s, -4, 4)
            for i, (m, s) in enumerate(zip(master["center"], master["sd"], strict=True))
        ],
        dtype="f",
    )
    support = rows["support"].copy()
    block_info, applied, raw, unit = {}, {}, {}, {}
    for key, f in fits.items():
        cols = basis(f, z, support)
        beta = np.array(f["beta"])
        eta = sum(w * x for w, x in zip(beta, cols, strict=True))
        raw[key] = np.clip(eta, -0.8, 0.8)
        if key == RIDGE:
            target = eta
        applied[key] = raw[key] * f["strength"]
        unit[key] = raw[key] * np.sqrt(mu)
        prev = None
        if previous:
            prev = [
                cosine(a, b)
                for a, b in zip(directions(f), directions(previous[key]), strict=True)
            ]
        objective = f["objective"][-1]
        train_gain = objective + 60 * np.sum(beta * beta)
        block_info[key] = dict(
            priorEvents=f["training_events"],
            trainingObjective=objective,
            trainingRaw=train_gain,
            strength=f["strength"],
            slopesAndHinges=len(cols) - 1,
            gain={
                label: float((y * e - mu * np.expm1(e)).sum())
                for label, e in [
                    ("issued", applied[key]),
                    ("half", raw[key] / 2),
                    ("full", raw[key]),
                ]
            },
            adjacentSlopeCosines=prev,
            correctionCosineWithRidge=cosine(unit[RIDGE], unit[key]),
            ridgeProjection=projection(mu, cols, target),
        )
        del cols
    comparisons = {}
    for label, factor in [("issued", None), ("half", 0.5), ("full", 1.0)]:
        a, b = [
            applied[k] if factor is None else raw[k] * factor for k in (RIDGE, RECT)
        ]
        diff, row_gain = contrast(mu, y, start, full_mu, full_y, a, b)
        close(
            diff["total"],
            block_info[RIDGE]["gain"][label] - block_info[RECT]["gain"][label],
        )
        diff["ridgeMinusAffine"] = (
            block_info[RIDGE]["gain"][label] - block_info[AFFINE]["gain"][label]
        )
        diff["affineMinusRectified"] = diff["total"] - diff["ridgeMinusAffine"]
        comparisons[label] = diff
        if factor is None:
            bin_ids = np.searchsorted(
                np.log([0.5, 1.0, 2.0]),
                rows["inputs"][:, 1].astype(float),
                side="right",
            )
            groups = {
                key: dict(
                    events=int(y[bin_ids == i].sum()),
                    expected=mu[bin_ids == i].sum(),
                    gap=row_gain[bin_ids == i].sum(),
                )
                for i, key in enumerate(BINS)
            }
            close(sum(d["gap"] for d in groups.values()), diff["total"])
    cosines = [cosine(unit[RECT], unit[key]) for key in NAMES[3:]]
    return dict(
        start=year,
        events=events,
        issues=len(ledger),
        eligible=int(y.sum()),
        eligibleRows=len(rows),
        expected=full_mu.sum(),
        fits=block_info,
        ridgeMinusMakoto=comparisons,
        bySoonOverNext=groups,
        seedCorrectionCosines=cosines,
    )


def combine(blocks, scores):
    events = sum(b["events"] for b in blocks)
    ref = scores["models"]["Soon"]
    close(events, ref["counts"]["events"])
    close(sum(b["eligible"] for b in blocks), scores["supportEvents"])
    close(sum(b["eligibleRows"] for b in blocks), scores["supportCells"])
    close(sum(b["expected"] for b in blocks), ref["counts"]["expected"])
    checks = {}
    for key in NAMES:
        gain = sum(b["fits"][key]["gain"]["issued"] for b in blocks)
        old = scores["trials"][key]
        close(gain, old["score"] - ref["score"], tol=1e-6)
        close(gain / events, old["gain"], tol=1e-10)
        checks[key] = gain / events
    intervals = [-x for x in reversed(scores["trials"][RIDGE]["candidateOverRange"])]
    by_strength = {}
    for k, terms in blocks[0]["ridgeMinusMakoto"].items():
        by_strength[k] = {
            term: sum(b["ridgeMinusMakoto"][k][term] for b in blocks) for term in terms
        }
    by_ratio = {
        k: {
            term: sum(b["bySoonOverNext"][k][term] for b in blocks)
            for term in ("events", "expected", "gap")
        }
        for k in BINS
    }
    ridge_train = sum(
        bool(b["fits"][RIDGE]["trainingRaw"] > b["fits"][RECT]["trainingRaw"])
        for b in blocks
    )
    ridge_wins = sum(bool(b["ridgeMinusMakoto"]["issued"]["total"] > 0) for b in blocks)
    overlap = {
        k: mean(b["fits"][k]["ridgeProjection"] for b in blocks) for k in (AFFINE, RECT)
    }
    adj = (
        {
            k: mean(
                c for b in blocks for c in (b["fits"][k]["adjacentSlopeCosines"] or [])
            )
            for k in (RIDGE, RECT)
        }
        if len(blocks) > 1
        else None
    )
    return dict(
        events=events,
        verifiedGainPerEvent=checks,
        ridgeMinusMakotoNats=by_strength,
        archivedGapRangePerEvent=intervals,
        bySoonOverNext=by_ratio,
        projectionMeans=overlap,
        adjacentSlopeCosineMeans=adj,
        alternateSeedCosineMean=mean(
            c for b in blocks for c in b["seedCorrectionCosines"]
        ),
        trainingBlocksRidgeAhead=ridge_train,
        issuedBlocksRidgeAhead=ridge_wins,
        blocks=blocks,
    )


def report():
    if not __debug__:
        raise RuntimeError("Use an ordinary Python interpreter")
    plan = sha(HERE / "PLAN.md")
    if plan != (HERE / "PLAN.sha256").read_text().split()[0]:
        raise ValueError("Plan differs")
    release = PREVIOUS / "SHA256SUMS"
    manifest = {s[66:]: s[:64] for s in release.read_text().splitlines()}

    def published(name):
        return read(PREVIOUS / name, manifest[name])

    derived = published("results/recheck.json")["derived"]
    output = {"plan": plan, "sourceManifest": sha(release)}
    for phase, windows in PERIODS.items():
        output[phase] = {}
        for h in (1, 7, 30):
            scores = published(f"results/scores-{phase}-{h}.json")
            blocks, previous = [], None
            for year in windows:
                fits = {
                    name: published(f"results/rules/{h}/{year}/{name}.json")
                    for name in NAMES
                }
                name = f"ledger-{h}-{year}.json"
                ledger = read(DATA / name, derived[name])
                path = DATA / f"cells-{h}-{year}-0.bin"
                if sha(path) != derived[path.name]:
                    raise ValueError("Cell cache mismatch")
                rows = np.memmap(path, dtype=ROW, mode="r")
                blocks.append(block(rows, ledger, fits, previous, h, year))
                previous = fits
            summary = combine(blocks, scores)
            output[phase][str(h)] = summary
            print(
                phase, h, "days", summary["ridgeMinusMakotoNats"]["issued"], flush=True
            )
    return output


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--record", action="store_true")
    args = parser.parse_args()
    output = HERE / "diagnosis.json"
    text = json.dumps(report(), indent=2, allow_nan=False) + "\n"
    if args.record:
        with output.open("x") as stream:
            stream.write(text)
    elif text != output.read_text():
        raise ValueError("Diagnosis changed")
