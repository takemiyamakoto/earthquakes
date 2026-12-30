"""Rolling probability validation, immutable record and paired comparisons."""

import sys
from datetime import datetime, timezone
from itertools import product
from time import monotonic
import numpy as np
import coherent as c

OUT = c.HERE
LOCK = OUT / "lock.json"
SOURCES = [
    "PLAN.md",
    "PLAN.sha256",
    "score.cc",
    "coherent.py",
    "evaluate_chance.py",
    "test_chance.py",
    "fits/2014-activity.json",
    "fits/2014-sequence.json",
]
OLD = ["Soon", "oldMakoto", "halfMakoto", "binaryMakoto"]


def sources():
    if c.digest(OUT / "PLAN.md") != (OUT / "PLAN.sha256").read_text().split()[0]:
        raise ValueError("Plan")
    files = [
        *(OUT / f for f in SOURCES),
        c.o.HERE / "origins.py",
        c.fit.ENGINE,
        c.CACHE / "score.so",
        c.OLD.parent / "SHA256SUMS",
        c.fit.HERE / "SHA256SUMS",
        c.CACHE / "stats-2012.npz",
        c.CACHE / "weekly-2012.npz",
    ]
    files.extend(
        c.o.storage(y) / c.t.path(7, y, s).name
        for y in range(2012, 2027, 2)
        for s in range(2)
    )
    return {str(f.relative_to(c.ROOT)): c.digest(f) for f in files}


def verify():
    if sources() != c.read(LOCK)["inputs"]:
        raise ValueError("Lock changed")
    print("Verified", c.digest(LOCK), flush=True)


def resample(scores, den, draw):
    k = scores.shape[1]
    total = (draw @ scores.reshape(len(scores), 2 * k)).reshape(len(draw), k, 2)
    d = draw @ den
    return (total - total[:, [-1]]) / d[:, None, :] * [1e6, -1]


def compare(scores, den):
    change = resample(scores, den, np.ones((1, len(scores))))[0]
    years = resample(scores, den, np.eye(len(scores)))
    out = []
    for j, row in enumerate(change):
        out.append(dict(gain=row.tolist(), wins=(years[:, j] > 0).sum(0).tolist()))
    if len(scores) == 12:
        for tag, data in [
            ("years", np.random.default_rng(3401).integers(12, size=(20000, 12))),
            ("blocks", np.array(list(product(range(6), repeat=6)))),
        ]:
            draw = np.eye(data.shape[1])[data].sum(1)
            if tag == "blocks":
                draw = np.repeat(draw, 2, axis=1)
            diff = resample(scores, den, draw)
            interval = np.quantile(diff, [0.025, 0.975], axis=0).transpose(1, 2, 0)
            for j, row in enumerate(out):
                row[tag] = interval[j].tolist()
    return out


def metrics(x, den):
    d, z = den
    bands = x[3:33].reshape(10, 3)
    if sum(bands[:, 0]) != d or sum(bands[:, 2]) != z:
        raise ValueError("Population")
    return dict(
        brier=float(x[0] / d * 1e6),
        log=float(x[1] / z),
        totals=x[:2].tolist(),
        expected=float(sum(bands[:, 1])),
        aboveSequence=int(x[2]),
        bands=bands.tolist(),
        high=x[33:42].reshape(3, 3).tolist(),
        hits=x[42:].reshape(3, 2).astype(int).tolist(),
    )


def summarize(phase):
    prev = c.read(c.OLD / f"{phase}-scores.json")
    oldnames = prev["orderedModels"]
    archive = prev["results"]["7"]
    values = []
    annual = []
    audit = {}
    for b in c.PERIODS[phase]:
        path = c.CACHE / f"weekly-{b}.npz"
        with np.load(path) as x:
            t = x["inputs"]
            audit[b] = dict(
                priorError=float(x["errors"][0]),
                numpyError=float(x["errors"][1]),
                sha256=c.digest(path),
            )
            for y in range(b, min(b + 2, 2027)):
                mask = (t[:, 0] >= c.t.a.daynum(y)) & (t[:, 0] < c.t.a.daynum(y + 1))
                values.append(x["tape"][:, mask].sum(1))
                annual.append(
                    [
                        int(mask.sum() * c.N),
                        int(t[mask, 2].sum()),
                        int(t[mask, 1].sum()),
                    ]
                )
    den = np.array(annual)[:, :2]
    np.testing.assert_array_equal(den, archive["annual"])
    pop = np.sum(annual, axis=0)
    np.testing.assert_array_equal(
        pop, [archive["cells"], archive["occupied"], archive["events"]]
    )
    info = dict(
        phase=phase,
        models=c.METHODS,
        audit=audit,
        annual=annual,
        edges=c.EDGES,
        cutoffs=[6520, 652, 65],
        older=oldnames,
    )
    for i, s in enumerate(("revised", "delayed")):
        streams = np.array(values)[:, i]
        before = np.array(archive[s]["annualScores"])
        np.testing.assert_allclose(
            streams[:, :4, :2],
            before[:, [oldnames.index(x) for x in OLD]],
            rtol=0,
            atol=1e-7,
        )
        previous = np.concatenate([before, streams[:, :, :2]], axis=1)
        pairs = compare(previous, den)
        report = {
            k: metrics(x, pop[:2])
            for k, x in zip(c.METHODS, streams.sum(0), strict=True)
        }
        item = dict(
            scores=report,
            annualScores=previous.tolist(),
            pairs=dict(zip(c.METHODS[:-1], pairs[len(oldnames) : -1], strict=True)),
            prior=dict(zip(oldnames, pairs[: len(oldnames)], strict=True)),
        )
        info[s] = item
        print(
            phase,
            s,
            "change over twoPart, binary, cart, ridge, noSequence",
            *[
                np.round(item["pairs"][k]["gain"], 6)
                for k in ["twoPart", "binary", "cart", "ridge", "noSequence"]
            ],
            flush=True,
        )
    c.save(OUT / f"{phase}.json", info)


def decision():
    d, e = [c.read(OUT / f"{phase}.json") for phase in c.PERIODS]
    checks = {}
    z = sum(row[1] for row in d["annual"])
    for s in ("revised", "delayed"):
        pairs = d[s]["pairs"]
        scores = d[s]["scores"]
        comparisons = {
            name: min(
                v["years"][0][0],
                v["years"][1][0],
                v["blocks"][0][0],
                v["blocks"][1][0],
                *e[s]["pairs"][name]["gain"],
            )
            > 0
            for name, v in pairs.items()
        }
        checks[s] = dict(
            material=pairs["twoPart"]["gain"][0] >= 0.01,
            years=pairs["twoPart"]["wins"][0] >= 8,
            calibration=abs(scores["makoto"]["expected"] / z - 1) <= 0.05,
            capture=scores["makoto"]["hits"][1][0] >= scores["twoPart"]["hits"][1][0],
            **comparisons,
        )
    result = dict(passed=all(all(m.values()) for m in checks.values()), checks=checks)
    c.save(OUT / "decision.json", result)
    print(result, flush=True)


def run(phase):
    if phase == "seal":
        if LOCK.exists() or (c.CACHE / "weekly-2014.npz").exists():
            raise ValueError("Already started")
        c.save(LOCK, dict(utc=datetime.now(timezone.utc).isoformat(), inputs=sources()))
    verify()
    if phase == "extension" and not (OUT / "replay.json").exists():
        raise ValueError("Replay first")
    if phase in c.PERIODS:
        for b in c.PERIODS[phase]:
            start = monotonic()
            tables = c.train(b)
            c.run(b, tables)
            print(b, round(monotonic() - start, 2), flush=True)
        summarize(phase)
        if phase == "extension":
            decision()
    elif phase not in ("check", "seal"):
        raise ValueError(phase)


if __name__ == "__main__":
    run(sys.argv[1])
