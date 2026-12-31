"""Score both scenarios once and answer the plan's two questions."""

import json

import numpy as np

import arrivals as ar
import assess  # found through arrivals
from arrivals import HERE, NR, TIME, TMP, collect, ev

NAMES = ("midnight", "updated", "ridge", "cart", "makoto")
PAIRS = (
    ("updated", "midnight"), ("makoto", "midnight"), ("makoto", "updated"),
    ("makoto", "ridge"), ("makoto", "cart"),
)
OUT = HERE / "results"
BANDS = ((4.0, 4.5), (4.5, 4.8), (4.8, 5.0), (5.0, 6.0), (6.0, 10.0))


def summary(r):
    """Gains with the eighth study's region-quarter resampling."""
    quarter, row = np.unique((r["days"] / assess.QUARTER).astype(int), return_inverse=True)
    size = (len(quarter), NR)
    at = row[r["e_day"] - r["days"][0]] * NR + r["e_region"]
    n = np.bincount(at, minlength=size[0] * NR).reshape(size)
    g = np.zeros((len(NAMES), *size))
    for j in range(4):
        g[j + 1] = np.bincount(at, r["gain"][j], minlength=size[0] * NR).reshape(size)
        np.subtract.at(g[j + 1], row, r["extra"][j])
    total, top = int(n.sum()), int(np.argmax(n))
    base = float(r["base"].sum())
    out = dict(
        events=total,
        expected=dict(zip(NAMES, [base, *(base + float(x.sum()) for x in r["extra"])])),
        gain=dict(zip(NAMES, (g.sum((1, 2)) / total).tolist())),
        pairs={},
        groups={},
    )
    for a, b in PAIRS:
        d = g[NAMES.index(a)] - g[NAMES.index(b)]
        out["pairs"][f"{a} - {b}"] = dict(
            gain=float(d.sum() / total),
            **assess.ranges([d], [n]),
            without_busiest=float((d.sum() - d.ravel()[top]) / (total - n.ravel()[top])),
        )
    for name, w in {
        "a report nearby supplies at least a fifth of the rate": r["inside"],
        "a report nearby supplies less": r["new"] & ~r["inside"],
        "no report nearby since midnight": ~r["new"],
    }.items():
        out["groups"][name] = dict(events=int(w.sum()), log_gain={k: float(r["gain"][j][w].mean()) for j, k in enumerate(NAMES[1:])})
    return out


def timing():
    """How late reports came and how much they changed."""
    ids, x = ar.table()
    known = ar.histories()
    out = {}
    for low, high in BANDS:
        wait, size, move, time, final = [], [], [], [], []
        for j, k in enumerate(ids):
            if k not in known or not low - 1e-9 <= x[j, 4] < high - 1e-9:
                continue
            live = [v for v in ar.versions(known[k]) if v[4] is not None and v[2] != "DELETE"]
            if not live:
                continue
            first = live[0]
            wait.append(24 * 60 * ar.delay(known[k]))
            size.append(first[4] - x[j, 4])
            a, b = ev.xyz(np.array([first[5][0]]), np.array([first[5][1]])), ev.xyz(x[j : j + 1, 1], x[j : j + 1, 2])
            move.append(float(2 * ev.R * np.arcsin(np.linalg.norm(a - b) / 2)))
            q = min((q for q in known[k]["origins"] if q["eventtime"] and q["status"] != "DELETE"), key=lambda q: q["index"])
            at = ev.datetime.fromisoformat(q["eventtime"].replace("Z", "+00:00")) - ev.EPOCH
            time.append(abs(at.total_seconds() - x[j, 0] * 86400))
            final.append(first[4] >= 5 - 1e-9)
        out[f"M{low}-{high}"] = dict(
            reports=len(wait),
            minutes=dict(zip(("5%", "25%", "50%", "75%", "95%"), np.quantile(wait, [0.05, 0.25, 0.5, 0.75, 0.95]).tolist())),
            within_an_hour=float(np.mean(np.array(wait) <= 60)),
            magnitude_change=dict(mean=float(np.mean(size)), sd=float(np.std(size))),
            km_moved=dict(zip(("50%", "95%"), np.quantile(move, [0.5, 0.95]).tolist())),
            seconds_moved=dict(zip(("50%", "95%", "max"), np.quantile(time, [0.5, 0.95, 1]).tolist())),
            first_seen_at_5=float(np.mean(final)),
        )
    return out


def spurious():
    """M5+ reports that were later deleted, kept until the end of their day.

    USGS gives neither their first index time nor their history, so they are
    read from the next full hour. This is the worst case.
    """
    out = []
    for f in json.loads((TMP / "deleted.json").read_text()):
        t = f["properties"]["time"] / ar.MS
        lon, lat, depth = f["geometry"]["coordinates"]
        out += ar.spells(t, [(t, f["id"], "UPDATE", 0, f["properties"]["mag"], (lat, lon, depth))], 5.0)
    return np.array(out)


def verdict(q):
    p = q["pairs"]

    def passes(pair, least):
        return {
            f"at least {least}": p[pair]["gain"] >= least,
            "region-quarter range above zero": p[pair]["region_quarter"][0] > 0,
        }

    first = passes("updated - midnight", 0.05)
    second = {b: passes(f"makoto - {b}", 0.005) for b in ("updated", "ridge", "cart")}
    return dict(
        updating=dict(passed=all(first.values()), checks=first),
        makoto=dict(passed=all(all(c.values()) for c in second.values()), checks=second),
    )


def main():
    wanted = set(collect.wanted())
    kept = {json.loads(line)["id"] for line in collect.KEPT.read_text().splitlines()}
    assert wanted <= kept, f"{len(wanted - kept)} histories are still to come"
    out = dict(timing=timing())
    for name, least, mode in (("recorded M5+", 5.0, "prompt"), ("recorded M4+", 4.0, "ideal")):
        s, how = ar.recorded(least)
        r = ar.run(s, mode)
        ev.write(TMP / f"score-{mode}.npz", **r)
        out[name] = summary(r) | dict(spells=len(s), reports=how)
        if least == 5:
            false = np.vstack((s, spurious()))
            out["recorded M5+ with false reports"] = summary(ar.run(false[np.argsort(false[:, TIME], kind="stable")], mode))
    out["verdict"] = verdict(out["recorded M5+"])
    OUT.mkdir(exist_ok=True)
    (OUT / "recorded.json").write_text(json.dumps(out, indent=1) + "\n")
    print(json.dumps(out, indent=1))


if __name__ == "__main__":
    main()
