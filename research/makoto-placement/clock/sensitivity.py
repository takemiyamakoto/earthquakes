"""Check delayed inference under one timestamp arithmetic change. No retraining."""

from collections import defaultdict
from datetime import datetime, timezone
from hashlib import sha256
from math import floor, isclose, fsum
from pathlib import Path
import csv
import json
import sys

HERE = Path(__file__).resolve().parent
PARENT = HERE.parent
sys.path[:0] = [str(PARENT), str(PARENT / "verification")]
EPOCH = datetime(1970, 1, 1, tzinfo=timezone.utc)
PHASES = {"replay": tuple(range(2014, 2026, 2)), "extension": (2026,)}
HORIZONS = (1, 7, 30)
K = (130, 1304, 6520)
METHODS = ("ridge", "cart", "makoto", "isotropic", "noSmall", "rotated")
PLAN = "cf8bcfd975fd0ec6f5e6141a470c3c9903d944e3f767d1d531dc0ec826947b32"


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def check(test, label):
    if not test:
        raise ValueError(label)


def clocks(raw):
    """Placement's full timestamp conversion and the Rust day-plus-fraction value."""
    dt = datetime.fromisoformat(raw.replace("Z", "+00:00"))
    start = dt.replace(hour=0, minute=0, second=0, microsecond=0)
    sec = dt.hour * 3600 + dt.minute * 60 + float(raw[17:].rstrip("Z"))
    return (dt - EPOCH).total_seconds() / 86400, (start - EPOCH).days + sec / 86400


def affected():
    """Discover pair changes using only catalogs and the calendar."""
    import clock_check as audit

    slots, _ = audit.schedule()
    ref = audit.compare()["bySchedule"]
    by_key = {k: defaultdict(list) for k in ref}
    lo, hi = audit.day(2012) - 2, audit.day(2026, 12, 22)
    for path in audit.FILES:
        with path.open() as f:
            for row in csv.DictReader(f):
                m = float(row["mag"])
                if m < 4:
                    continue
                t, u = clocks(row["time"])
                if not lo < t < hi:
                    continue
                a, b = audit.jitters(t), audit.jitters(u)
                check(a[0] == b[0], "latitude clock")
                if a[1] == b[1]:
                    continue
                for d in (floor(t) + 1, floor(t) + 2):
                    old = audit.visible(t, m, d, a[1], False)
                    new = audit.visible(t, m, d, b[1], False)
                    if old != new:
                        for k in slots.get(d, ()):
                            by_key[k][d].append((t, m, a[1], b[1], None in (old, new)))
    counts = {}
    for k, changes in by_key.items():
        gate = sum(pair[-1] for group in changes.values() for pair in group)
        size = sum(map(len, changes.values())) - gate
        counts[k] = dict(affected=len(changes), gate=gate, size=size)
        check(all(ref[k][j] == v for j, v in counts[k].items()), (k, counts[k], ref[k]))
    return by_key, counts


def corrected(provisional, cases):
    """Independent copy with just the provisional magnitude corrected for each origin."""
    import numpy as np

    alt = provisional.copy()
    seen = {}
    for t, m, a, b, _ in cases:
        check(a in (-1, 1) and b == -a, "sign")
        if (t, m) in seen:
            check(seen[t, m] == b, "inconsistent correction")
            continue
        seen[t, m] = b
        lo, hi = (
            np.searchsorted(provisional[:, 0], t, side="left"),
            np.searchsorted(provisional[:, 0], t, side="right"),
        )
        index = lo + np.flatnonzero(provisional[lo:hi, 3] == m + 0.2 * a)
        check(len(index) > 0, "missing origin")
        alt[index, 3] = m + 0.2 * b
    return alt


def replay_one(score, model, state, h, day, table, steady, n):
    import numpy as np

    r = score.g.headings(state, h, 1, day, table, steady)
    rates = np.column_stack((r["mean"], score.m.predict(model, r)))
    check(np.isfinite(rates).all() and (rates > 0).all(), "rate")
    if len(r):
        grouped = np.add.reduceat(rates, score.g.groups(r), axis=0)
        check(np.max(np.abs(grouped - grouped[:, [0]])) <= 1e-10, "groups")
    r["n"] = n[r["cell"]]
    tape, _ = score.tally(state, n, r, rates)
    check(np.max(np.abs(tape[:, 0])) < 1e-9, "mass")
    return tape


def difference(a, b):
    return (a - b)[..., [1, 4, 5, 6, 7, 8, 9, 10, 11]] * [1, -1, 1, 1, 1, 1, 1, 1, 1]


def replay(job):
    import numpy as np
    import score_place as score

    h, y, changes = job
    check(score.NEW == ("sequence", *METHODS) and score.LIMITS == K, "methods")
    with np.load(score.path(h, y)) as data:
        archive = data["daily"][1]
        days = data["days"]
    np.testing.assert_array_equal(days, [d["t"] for d in score.a.ledger(h, y)])
    block = dict(
        h=h,
        year=y,
        issues=len(days),
        sha256=score.o.digest(score.path(h, y)),
        original=difference(archive[:, 1:], archive[:, [0]]).sum(0).tolist(),
        effects=[],
        error=0.0,
    )
    if not changes:
        return block
    model = score.read(score.m.modelpath(y))
    check(model["through"] == y - 1 and model["year"] == y, "fit year")
    steady, _ = score.t.o.state(score.t.o.previous.load(y))
    table = score.g.table_for(y)
    alt = dict(
        table,
        provisional=corrected(
            table["provisional"], [pair for group in changes.values() for pair in group]
        ),
    )
    for j, (d, _, n, scenarios) in enumerate(score.o.frames(h, y)):
        day = d["t"]
        check(days[j] == day, "schedule")
        if day not in changes:
            continue
        fixed = scenarios[1]
        old = replay_one(score, model, fixed, h, day, table, steady, n)
        error = float(np.abs(archive[j] - old).max())
        check(error < 1e-9, ("archive", error))
        np.testing.assert_array_equal(archive[j, :, 6:12], old[:, 6:12])
        block["error"] = max(block["error"], error)
        new = replay_one(score, model, fixed, h, day, alt, steady, n)
        np.testing.assert_allclose(old[0], new[0], atol=1e-9, rtol=0)
        gate = sum(x[-1] for x in changes[day])
        block["effects"].append(
            dict(
                day=int(day),
                gate=gate,
                size=len(changes[day]) - gate,
                delta=difference(new[1:], old[1:]).tolist(),
            )
        )
        if day == max(changes):
            break
    check(len(block["effects"]) == len(changes), "missing issue")
    print(h, y, len(changes), "affected issues", flush=True)
    return block


def write_json(name, obj):
    p = HERE / name
    text = json.dumps(obj, allow_nan=False, separators=(",", ":")) + "\n"
    if p.exists():
        check(p.read_text() == text, name)
    else:
        with p.open("x") as f:
            f.write(text)


def scan():
    changes, counts = affected()
    keep = {k: v for k, v in changes.items() if not k.startswith("development")}
    write_json(
        "changes.json", dict(counts={k: counts[k] for k in keep}, schedules=keep)
    )
    print({k: counts[k] for k in keep}, flush=True)


def read(path):
    return json.loads(path.read_bytes())


def jobs(cases):
    for phase, blocks in PHASES.items():
        for h in HORIZONS:
            for y in blocks:
                start = (datetime(y, 1, 1, tzinfo=timezone.utc) - EPOCH).days
                stop = (datetime(y + 2, 1, 1, tzinfo=timezone.utc) - EPOCH).days
                changed = {
                    int(d): v
                    for d, v in cases["schedules"][f"{phase}-{h}"].items()
                    if start <= int(d) < stop
                }
                yield h, y, changed


def totals(rows, index, scale):
    sums = [fsum(r[index][j] for r in rows) / unit for j, unit in enumerate(scale)]
    check(all(x.is_integer() for x in sums[3:]), "captures")
    return {
        name: val
        for name, val in zip(
            ("gain", "brierSaved", "logGain", "hits"),
            (*sums[:3], [int(x) for x in sums[3:]]),
            strict=True,
        )
    }


def check_previous(previous, name, recomputed):
    base = previous["methods"]["sequence"]
    target = previous["methods"][name]
    for key, a, b in (
        ("gain", target["gain"], base["gain"]),
        ("brierSaved", base["brier"], target["brier"]),
        ("logGain", target["binary"], base["binary"]),
    ):
        check(
            isclose(a - b, recomputed[key], abs_tol=1e-10),
            (name, key, a, b, recomputed[key]),
        )
    check(
        recomputed["hits"]
        == [
            base[k][str(n)] - target[k][str(n)]
            for n in K
            for k in ("misses", "occupiedMisses")
        ],
        "archived captures",
    )


def summary(record, changes):
    report = {}
    for phase, years in PHASES.items():
        src = PARENT / "results" / f"{phase}.json"
        check(digest(src) == record["input"][src.name], "main results")
        data = read(src)
        for h in HORIZONS:
            k = f"{phase}-{h}"
            before = data[str(h)]["delayed"]
            blocks = [b for b in record["blocks"] if b["h"] == h and b["year"] in years]
            check([b["year"] for b in blocks] == list(years), k)
            check(sum(b["issues"] for b in blocks) == before["issues"], "issues")
            check(max(b["error"] for b in blocks) < 1e-9, "archive error")
            effects = [e for b in blocks for e in b["effects"]]
            counts = dict(
                affected=len(effects),
                gate=sum(x["gate"] for x in effects),
                size=sum(x["size"] for x in effects),
            )
            check(counts == changes["counts"][k], "affected count")
            check(
                sorted(e["day"] for e in effects)
                == sorted(map(int, changes["schedules"][k])),
                "days",
            )
            for e in effects:
                days = changes["schedules"][k][str(e["day"])]
                check(
                    e["gate"] == sum(v[-1] for v in days)
                    and len(days) == e["gate"] + e["size"],
                    "gates",
                )
            scale = (
                before["events"],
                before["cells"] / 1e6,
                before["occupied"],
                1,
                1,
                1,
                1,
                1,
                1,
            )
            methods = {}
            orig = [b["original"] for b in blocks]
            delta = [e["delta"] for e in effects]
            for i, name in enumerate(METHODS):
                old = totals(orig, i, scale)
                check_previous(before, name, old)
                methods[name] = dict(
                    original=old,
                    change=totals(delta, i, scale),
                    alternative=totals(orig + delta, i, scale),
                )
            report[k] = dict(**counts, issues=before["issues"], methods=methods)
    return report


def inputs():
    paths = [
        PARENT / "results" / name
        for name in ("replay.json", "extension.json", "choice.json")
    ]
    paths += [PARENT / "results" / "fits" / f"{y}.json" for y in range(2014, 2027, 2)]
    paths += [HERE / name for name in ("sensitivity.py", "PLAN.md", "changes.json")]
    paths += [PARENT / "verification" / "clock_check.py", PARENT / "score_place.py"]
    return {p.name: digest(p) for p in paths}


def run():
    import score_place as score

    score.seal.verify()
    changes = read(HERE / "changes.json")
    record = dict(input=inputs())
    record["blocks"] = score.t.c.parallel(replay, list(jobs(changes)), 3)
    record["summary"] = summary(record, changes)
    write_json("effects.json", record)


def review():
    cases = read(HERE / "changes.json")
    record = read(HERE / "effects.json")
    check(inputs() == record["input"], "source changes")
    check(record["summary"] == summary(record, cases), "summary differs")
    for k, item in record["summary"].items():
        r = item["methods"]["makoto"]
        print(
            k,
            item["affected"],
            "issues",
            *[
                f"{r['original'][j]:+.9f} -> {r['alternative'][j]:+.9f}"
                for j in ("gain", "brierSaved", "logGain")
            ],
            r["change"]["hits"],
        )
    print(
        "Verified all six delayed comparisons, fitted model files and archive summaries."
    )


if __name__ == "__main__":
    check(digest(HERE / "PLAN.md") == PLAN, "plan")
    if sys.argv[1:] == ["scan"]:
        scan()
    elif sys.argv[1:] == ["run"]:
        run()
        review()
    elif sys.argv[1:] in ([], ["review"]):
        review()
    else:
        sys.exit("Choose scan, run or review")
