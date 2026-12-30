"""Replay M5+ forecasts in a 150 km circle at a completed 2026 issue."""

import argparse
from datetime import date, timedelta
from functools import lru_cache
from hashlib import sha256
from itertools import islice
import json
from math import asin, cos, fsum, radians, sin, sqrt
from pathlib import Path
import sys

import numpy as np

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
STUDY = HERE.parent
START = date(2026, 1, 1)
STOP = date(2026, 12, 22)
EPOCH = date(1970, 1, 1)
RADIUS = 150
EARTH = 6371.0
METHODS = ("soon", "sequence", "ridge", "cart", "placement")
MODES = ("revised", "delayed")
LABELS = (
    "Soon",
    "Sequence Makoto",
    "Placement ridge",
    "Placement CART",
    "Placement Makoto",
)
NOTES = (
    "Exploratory historical replay only. No inference about local shaking, safety or event timing.",
    "The placement model missed the study's promotion criteria at every horizon.",
    "Circle estimates sum grid cells by center. Recorded circle counts use exact epicenters.",
    "The chance of at least one M5+ assumes independent cells. This circle conversion has no independent validation.",
    "Both modes use revised upstream Soon forecasts. Reporting delays and provisional revisions are simulated from origin times.",
)


def resolve(lat, lon, h, requested, previous):
    if not (-90 <= lat <= 90 and -180 <= lon <= 180):
        raise ValueError(
            "Latitude must be between −90 and 90 and longitude between −180 and 180 degrees"
        )
    if h not in (1, 7, 30):
        raise ValueError("Use 1, 7 or 30 days")
    when = date.fromisoformat(requested)
    if str(when) != requested or not START <= when < STOP:
        raise ValueError(
            "Use a date in 2026 from January 1 through December 21 in YYYY-MM-DD form"
        )
    k = min((when - START).days // h, (STOP - START).days // h - 1)
    issue = START + timedelta(days=h * k)
    if not previous and when != issue:
        raise ValueError(
            f"No completed {h}-day interval starting {when}. Use --issue {issue} or --previous"
        )
    return issue


def distance(lat, lon, a, b):
    chord = (
        sin(radians(lat - a) * 0.5) ** 2
        + cos(radians(lat)) * cos(radians(a)) * sin(radians(lon - b) * 0.5) ** 2
    )
    return 2 * EARTH * asin(sqrt(min(1, max(0, chord))))


def circle(lat, lon, widths):
    n = int(sum(widths))
    cells = {}
    start = 0
    for width in map(int, widths):
        a = float(np.rad2deg(asin((2 * start + width) / n - 1)))
        if abs(radians(a - lat)) * EARTH <= RADIUS + 1e-9:
            for col in range(width):
                b = 360 * (col + 0.5) / width - 180
                km = distance(lat, lon, a, b)
                if km <= RADIUS:
                    cells[start + col] = (a, b, km)
        start += width
    if not cells:
        raise ValueError("Missing grid centers")
    return cells


def labels(rows, lat, lon, issue, end):
    if not START <= issue < end <= STOP:
        raise ValueError("Invalid interval")
    matched = 0
    for iso, a, b, m in rows:
        if (
            str(issue) <= iso[:10] < str(end)
            and m >= 5
            and distance(lat, lon, a, b) <= RADIUS
        ):
            matched += 1
    return matched


def archived(path, root):
    manifest = root / "SHA256SUMS"
    data = path.read_bytes()
    if manifest.is_file():
        hashes = {
            k.removeprefix("./"): v
            for v, k in (
                entry.split("  ", 1) for entry in manifest.read_text().splitlines()
            )
        }
        if hashes.get(path.relative_to(root).as_posix()) != sha256(data).hexdigest():
            raise ValueError("Archived content mismatch in " + path.name)
    return json.loads(data)


@lru_cache(maxsize=1)
def modules():
    lock = archived(STUDY / "results/choice.json", STUDY)["state"]
    if lock["selected"] != "makoto" or lock["training"] != [2012, 2013]:
        raise ValueError("Unrecognized study design")
    verdict = archived(STUDY / "results/verdict.json", STUDY)
    if verdict["promote"] or verdict["passed"] != {"1": False, "7": False, "30": False}:
        raise ValueError("Unexpected placement verdict")
    for filename in ("origins.py", "allocation.py", "learn_place.py", "neighbors.py"):
        p = STUDY / filename
        key = p.relative_to(STUDY.parents[1]).as_posix()
        if lock["digests"][key] != sha256(p.read_bytes()).hexdigest():
            raise ValueError("Model code mismatch in " + filename)
    sys.path.insert(0, str(STUDY))
    import origins
    import allocation
    import learn_place
    import neighbors

    for m in (origins, allocation, learn_place, neighbors):
        if Path(m.__file__).resolve().parent != STUDY:
            raise ImportError(m.__name__)
    return origins, allocation, learn_place, neighbors


def prefix(table, t):
    # Truncate before calling either assignment or provisional-report logic.
    result = {
        k: rows[rows[:, 0].searchsorted(t - 7) : rows[:, 0].searchsorted(t)]
        for k, rows in table.items()
    }
    if any(not np.all((t - 7 <= a[:, 0]) & (a[:, 0] < t)) for a in result.values()):
        raise ValueError("Out-of-window origin")
    return result


def log_void(means, factor):
    if not (
        np.isfinite(means).all()
        and np.all(means > 0)
        and np.isfinite(factor).all()
        and np.all(factor > 0)
    ):
        raise ValueError("Invalid mean or clustering conversion")
    log0 = -means * factor
    over = -np.expm1(log0) > means
    log0[over] = np.log1p(-means[over])
    return log0


def probability(log0):
    return float(-np.expm1(fsum(log0)))


def clipping(raw, ratio):
    """A common log shift cancels inside a group unless joint clipping differs."""
    lower, upper = float(raw.min()), float(raw.max())
    return dict(
        rawNonlinearRange=(lower, upper),
        clipped=int(np.count_nonzero(np.abs(raw) >= 0.5)),
        sharedLimit="lower" if upper <= -0.5 else "upper" if lower >= 0.5 else None,
        matchesRidge=bool(np.max(np.abs(np.log(ratio))) < 1e-12),
    )


def effect(forecasts, inputs, h, s, t, table, steady, model, modules_):
    _, allocation, learner, neighbors = modules_
    r = allocation.headings(inputs, h, s, t, table, steady)
    ix = r["cell"]
    if len(ix) != len(np.unique(ix)) or np.any(r["n"]):
        raise ValueError("Overlapping support or label inputs")
    shifted = learner.predict(model, r)
    means = dict(soon=forecasts, sequence=inputs["sequence"])
    starts, sizes = learner.intervals(r)
    for key in METHODS[2:]:
        col = learner.METHODS.index("makoto" if key == "placement" else key)
        x = means["sequence"].copy()
        x[ix] = shifted[:, col]
        if len(ix):
            old = np.add.reduceat(means["sequence"][ix], starts)
            new = np.add.reduceat(x[ix], starts)
            if not np.allclose(old, new, atol=1e-14, rtol=1e-12):
                raise ValueError("Group count drift")
        means[key] = x
    z, _ = neighbors.reported(table, t, s)
    if (z[:, 0] >= t).any() or (z[:, 0] < t - 7).any():
        raise ValueError("Out-of-window origin")
    groups = {
        j: ix[a : a + n] for j, (a, n) in enumerate(zip(starts, sizes, strict=True), 1)
    }
    group_ix = {int(owner): j for j, owner in enumerate(z[:, 2])}
    meta = {}
    if groups:
        raw = learner.terms(r["x"].astype(float) / 8, model["full"], "makoto")
    for j, a in enumerate(starts, 1):
        report = z[group_ix[int(r["group"][a])]]
        ids = groups[j]
        meta[j] = dict(
            hoursBeforeIssue=24 * float(t - report[0]),
            reportedMagnitude=float(report[3]),
            **clipping(
                raw[a : a + len(ids)], means["placement"][ids] / means["ridge"][ids]
            ),
        )
    bycell = {int(c): j for j, cells in groups.items() for c in cells}
    factors = -np.log1p(-np.minimum(inputs["p"], 1 - 1e-15)) / inputs["two"]
    return dict(means=means, groups=groups, bycell=bycell, meta=meta, factors=factors)


def summarize(data, locations, soon_factor):
    ids = np.array(list(locations), int)
    means = data["means"]
    local = {}
    for key in METHODS:
        m = means[key][ids]
        f = soon_factor if key == "soon" else data["factors"][ids]
        v = log_void(m, f)
        local[key] = dict(expected=fsum(m), chance=probability(v))
    contributions = []
    info = []
    for cell, (a, b, km) in locations.items():
        group = data["bycell"].get(cell)
        info.append(
            dict(
                cell=cell,
                lat=a,
                lon=b,
                distanceKm=km,
                sourceGroup=group,
                expected={k: float(means[k][cell]) for k in METHODS},
            )
        )
    assigned = {i["sourceGroup"] for i in info if i["sourceGroup"] is not None}
    for group in sorted(assigned):
        allcells = data["groups"][group]
        inside = np.intersect1d(ids, allcells)
        b, m, r = (fsum(means[k][inside]) for k in ("sequence", "placement", "ridge"))
        contributions.append(
            dict(
                group=group,
                **data["meta"][group],
                inside=len(inside),
                size=len(allcells),
                sequenceInside=b,
                placementInside=m,
                totalExpected=fsum(means["sequence"][allcells]),
                change=m - b,
                linearChange=r - b,
                nonlinearChange=m - r,
            )
        )
    contributions.sort(key=lambda x: -abs(x["change"]))
    net = local["placement"]["expected"] - local["sequence"]["expected"]
    if abs(net - fsum(g["change"] for g in contributions)) > 1e-10:
        raise ValueError("Circle attribution")
    return dict(
        forecasts=local,
        change=net,
        supported=sum(g["inside"] for g in contributions),
        groups=contributions,
        cells=info,
    )


@lru_cache(maxsize=1)
def frame(h, issue):
    parts = modules()
    o, allocation, learner, _ = parts
    model = archived(learner.modelpath(2026), STUDY)
    if (
        model["year"] != 2026
        or model["through"] != 2025
        or list(model["fields"]) != list(allocation.NAMES)
    ):
        raise ValueError("Wrong model vintage")
    k = (issue - START).days // h
    # Upstream frame reconstruction validates its own scores against archived
    # labels. Never forward observations or the input ledger to the learner.
    d, soon, _, pair = next(islice(o.frames(h, 2026), k, k + 1))
    t = (issue - EPOCH).days
    if d["t"] != t or d["ends"] != t + h:
        raise ValueError("Invalid archived clock")
    table = prefix(allocation.table_for(2026), t)
    steady, _ = o.t.o.state(o.t.o.previous.load(2026))
    theta = o.t.c.curves(h, 2026)
    both = {}
    for s, key in enumerate(MODES):
        x = {k: pair[s][k] for k in ("sequence", "p", "two")}
        both[key] = (
            effect(soon, x, h, s, t, table, steady, model, parts),
            float(theta[s, 0]),
        )
    return o.a.WIDTH, both


def query(lat, lon, days, requested, previous=False, observed=False):
    issue = resolve(lat, lon, days, requested, previous)
    end = issue + timedelta(days=days)
    widths, grids = frame(days, issue)
    centers = circle(lat, lon, widths)
    cases = {s: summarize(data, centers, factor) for s, (data, factor) in grids.items()}
    r = dict(
        lat=lat,
        lon=lon,
        radiusKm=RADIUS,
        cells=len(centers),
        magnitudeAtLeast=5,
        days=days,
        issue=str(issue),
        endExclusive=str(end),
        timeZone="UTC",
        requested=requested,
        priorIssue=str(issue) != requested,
        scenarios=cases,
        notes=NOTES,
    )
    if observed:
        src = STUDY.parent / "makoto-local"
        catalog = archived(src / "results/epicenters.json", src)
        r["observed"] = dict(epicenters=labels(catalog, lat, lon, issue, end))
    return r


def percent(x):
    return ">99.99%" if x > 0.99995 else f"{100 * x:.3g}%" if x < 0.0001 else f"{x:.2%}"


def describe(r):
    print(
        f"Reported M5+ within {RADIUS} km of ({r['lat']}, {r['lon']}) · {r['cells']} grid centers"
    )
    if r["priorIssue"]:
        print(f"Using the previous complete issue for {r['requested']}.")
    print(f"{r['issue']} to {r['endExclusive']} · midnight UTC, end excluded")
    print("\nExpected count and exploratory chance of at least one event")
    print(f"{'Model':<20} {'Revised':>21} {'Simulated delay':>21}")
    for k, name in zip(METHODS, LABELS, strict=True):
        v = [r["scenarios"][s]["forecasts"][k] for s in MODES]
        print(
            f"{name:<20}"
            + "".join(f" {x['expected']:>11.6g} {percent(x['chance']):>9}" for x in v)
        )
    for key, c in r["scenarios"].items():
        print(
            f"\n{key.title()} · {c['supported']} of {r['cells']} centers supported · mean change {c['change']:+.6g}"
        )
        if not c["groups"]:
            print(
                "No eligible M4+ sources near these centers. Placement retains sequence estimates."
            )
            continue
        for g in c["groups"]:
            if g["size"] == 1:
                contrast = "one center, no redistribution"
            elif g["sharedLimit"] and g["matchesRidge"]:
                contrast = (
                    f"all nonlinear terms hit the {g['sharedLimit']} limit and cancel"
                )
            elif g["matchesRidge"]:
                contrast = "matches ridge"
            else:
                contrast = f"{g['nonlinearChange']:+.5g} vs ridge inside"
            print(
                f"Group {g['group']} · M{g['reportedMagnitude']:.1f} · {g['hoursBeforeIssue']:.1f} h earlier · {g['inside']}/{g['size']} centers inside · {g['change']:+.5g} events · {contrast}"
            )
    print(
        "\nPlacement preserves each source group's total. Boundary-crossing groups can move expected events into or out of the circle."
    )
    if "observed" in r:
        print(
            f"Recorded M5+ epicenters inside the circle — {r['observed']['epicenters']}"
        )
    for v in NOTES:
        print(v)


def main():
    p = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    p.add_argument("--lat", type=float, required=True, help="Degrees north")
    p.add_argument("--lon", type=float, required=True, help="Degrees east")
    p.add_argument("--days", type=int, choices=(1, 7, 30), required=True)
    p.add_argument(
        "--issue", required=True, help="2026-01-01 through 2026-12-21, midnight UTC"
    )
    p.add_argument(
        "--previous", action="store_true", help="Allow preceding complete issue"
    )
    p.add_argument(
        "--observed",
        action="store_true",
        help="Reveal interval outcome using exact epicenters",
    )
    p.add_argument(
        "--json",
        action="store_true",
        help="Export all cells, group effects and probabilities as fractions",
    )
    args = p.parse_args()
    try:
        r = query(
            args.lat, args.lon, args.days, args.issue, args.previous, args.observed
        )
    except (
        ValueError,
        OSError,
        KeyError,
        IndexError,
        ImportError,
        AssertionError,
        StopIteration,
    ) as exc:
        p.error(f"Replay unavailable. {str(exc) or type(exc).__name__}")
    if args.json:
        print(json.dumps(r, allow_nan=False, ensure_ascii=False))
    else:
        describe(r)


if __name__ == "__main__":
    main()
