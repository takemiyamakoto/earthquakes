"""Full daily-grid decomposition for 2026, after setup by diagnose.py."""

from datetime import date, timedelta
from functools import cache
import math
import subprocess

import numpy as np
from independent import N, SHOWCASE, require, rings
from explain import center

EPOCH = date(1970, 1, 1)
RADIUS = 6371.0
CUTOFF = math.cos(300.0 / RADIUS)


def rates(ledger):
    for start in range(0, len(ledger), 24):
        sub = ledger[start : start + 24]
        m = len(sub)
        path = SHOWCASE / f"world-1-2026-{start:03d}.zst"
        raw = subprocess.check_output(["zstd", "-dcq", path])
        encoded = np.frombuffer(raw, dtype="<u4").reshape(5, N, m)[4]
        grids = np.bitwise_xor.accumulate(encoded, axis=1).view("<f4").T
        for d, g in zip(sub, grids, strict=True):
            mu = g.astype(float) * d["level"][1]
            require(
                np.min(mu) > 0 and abs(mu.sum() - d["level"][1] * d["due"][1]) < 1e-9,
                "Grid mismatch",
            )
            yield d, mu


@cache
def geography():
    w = rings(320)
    first = np.cumsum(w) - w
    lat = np.repeat(np.arcsin((2 * first + w) / N - 1.0), w)
    lon = np.concatenate([np.pi * (2 * (np.arange(n) + 0.5) / n - 1) for n in w])
    vectors = np.column_stack(
        [np.cos(lat) * np.cos(lon), np.cos(lat) * np.sin(lon), np.sin(lat)]
    )
    return lat, vectors


def disc(c):
    lat, vectors = geography()
    left, right = lat.searchsorted(lat[c] + np.array([-1, 1]) * 300.0 / RADIUS)
    return np.flatnonzero(vectors[left:right] @ vectors[c] >= CUTOFF) + left


def windows(ledger, truth):
    span = [[] for _ in ledger]
    cases = []
    for i, d in enumerate(ledger):
        if i + 7 > len(ledger):
            break
        for c in sorted(truth.get(d["t"], {})):
            cells = disc(c)
            cases.append(
                dict(
                    start=str(EPOCH + timedelta(days=d["t"])),
                    cell=c,
                    latLon=center(c),
                    cellIssues=7 * len(cells),
                    events=0,
                    maxMagnitude=0.0,
                    largestId=None,
                    ordinary=0.0,
                    delayed=0.0,
                )
            )
            for k in range(i, i + 7):
                span[k].append((cases[-1], cells))
    return span, cases


def omit(total, events, removed, count):
    n = events - count
    return dict(
        removedGain=removed,
        removedEvents=count,
        remaining=total - removed,
        events=n,
        perEvent=(total - removed) / n if n > 0 else None,
    )


def summary(days, cases, mode):
    total = sum(d["gain"] for d in days)
    events = sum(d["events"] for d in days)
    months = {}
    for d in days:
        key = d["date"][:7]
        a = months.setdefault(
            key, dict(gain=0.0, events=0, countTerm=0.0, placement=0.0)
        )
        for k in a:
            a[k] += d[k]
    weeks = [days[t : t + 7] for t in range(0, len(days), 7)]
    w = np.array(
        [
            [sum(d["gain"] for d in group), sum(d["events"] for d in group)]
            for group in weeks
        ]
    )
    draws = np.random.default_rng(3).integers(
        0, len(w), size=(20000, len(w)), dtype=np.int64
    )
    sums = w[draws].sum(axis=1)
    paired = np.quantile(sums[:, 0] / sums[:, 1], [0.025, 0.975])
    without = (total - w[:, 0]) / (events - w[:, 1])
    busiest = sorted(days, key=lambda d: -d["events"])[:10]
    skip = omit(
        total,
        events,
        sum(d["gain"] for d in busiest),
        sum(d["events"] for d in busiest),
    )
    highlights = {}
    for name, case in [
        ("busiest", max(cases, key=lambda v: v["events"])),
        ("cart", max(cases, key=lambda v: v[mode])),
        ("deep", min(cases, key=lambda v: v[mode])),
    ]:
        highlights[name] = dict(
            **case, omit=omit(total, events, case[mode], case["events"])
        )
    return dict(
        events=events,
        gain=total,
        perEvent=total / events,
        countTerm=sum(d["countTerm"] for d in days),
        placement=sum(d["placement"] for d in days),
        firstLog=sum(d["firstLog"] for d in days),
        repeatLog=sum(d["repeatLog"] for d in days),
        penalty=sum(d["penalty"] for d in days),
        emptyPenalty=sum(d["emptyPenalty"] for d in days),
        positiveDays=sum(1 for d in days if d["gain"] > 0),
        positiveWeeks=int((w[:, 0] > 0).sum()),
        positiveMonths=sum(1 for m in months.values() if m["gain"] > 0),
        months=months,
        weeks=len(w),
        weeklyRange=paired.tolist(),
        omitWeekRange=[float(without.min()), float(without.max())],
        omitBusiestTenDays=skip,
        busiestDates=[d["date"] for d in busiest],
        windows=len(cases),
        highlights=highlights,
        days=days,
    )


def census(ledger, truth, arrays, fixed, reconstructed):
    span, cases = windows(ledger, truth)
    out = {mode: [] for mode in arrays}
    baseline = {k: np.exp(v) for k, v in fixed.items() if k != "ridge"}
    for i, (d, mu) in enumerate(rates(ledger)):
        t = d["t"]
        y = np.zeros(N, dtype=int)
        obs = truth.get(t, {})
        for c, hits in obs.items():
            y[c] = len(hits)
        occupied = y > 0
        require(int(y.sum()) == d["n"], "Incorrect labels")
        for case, cells in span[i]:
            case["events"] += int(y[cells].sum())
            for c in cells[occupied[cells]]:
                for ident, mag in obs[c]:
                    if mag > case["maxMagnitude"]:
                        case["maxMagnitude"] = mag
                        case["largestId"] = ident
        for mode, (rows, delta) in arrays.items():
            a, b = rows["day"].searchsorted([t, t + 1])
            piece = rows[a:b]
            c = piece["cell"]
            require(
                np.max(np.abs(mu[c] - piece["mu"])) < 1e-10
                and np.array_equal(y[c], piece["y"]),
                "Incorrect active table",
            )
            cart = mu * baseline["cart"]
            deep = mu * baseline["deep"]
            cart[c] = mu[c] * np.exp(delta["cart"][a:b])
            deep[c] = mu[c] * np.exp(delta["deep"][a:b])
            term = deep - cart
            extra = np.log(cart[occupied] / deep[occupied])
            point = term.copy()
            point[occupied] += extra * y[occupied]
            gain = float(point.sum())
            A, B = float(cart.sum()), float(deep.sum())
            count = d["n"] * math.log(A / B) - (A - B)
            for case, cells in span[i]:
                case[mode] += float(point[cells].sum())
            out[mode].append(
                dict(
                    date=str(EPOCH + timedelta(days=t)),
                    events=d["n"],
                    cart=A,
                    deep=B,
                    firstLog=float(extra.sum()),
                    repeatLog=float(extra @ (y[occupied] - 1)),
                    penalty=float(term.sum()),
                    emptyPenalty=float(term.sum() - term[occupied].sum()),
                    gain=gain,
                    countTerm=count,
                    placement=gain - count,
                )
            )
    summary_by_mode = {mode: summary(days, cases, mode) for mode, days in out.items()}
    for mode, stats in summary_by_mode.items():
        checks = reconstructed[mode]["total"]
        for key in ["firstLog", "repeatLog", "penalty", "events", "gain"]:
            require(
                abs(stats[key] - checks["cartMinusDeep" if key == "gain" else key])
                < 1e-7,
                "Full grid reconciliation failed",
            )
        for k in ["cart", "deep"]:
            require(
                abs(sum(d[k] for d in stats["days"]) - checks[k + "Expected"]) < 1e-7,
                "Worldwide count mismatch",
            )
    return summary_by_mode
