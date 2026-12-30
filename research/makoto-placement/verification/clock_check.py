"""Compare provisional jitter signs from two representations of UTC timestamps.

This input-only check uses no forecasts, fit files or outcome counts.
"""

from collections import defaultdict
from datetime import datetime, timezone
from math import floor
import csv
from geometry_check import FILES, day, require


def jitters(t):
    return tuple(1 if floor(t * k + 0.5) % 2 == 0 else -1 for k in (86400, 864000))


def visible(t, mag, issue, delta, closed):
    age = issue - t
    if age <= 0:
        return None
    if age > 2 or (age == 2 and not closed):
        return mag
    provisional = mag + 0.2 * delta
    if provisional < 4 or age <= (1 / 24 if provisional >= 5 else 1.0):
        return None
    return provisional


def schedule():
    slots = defaultdict(list)
    stats = {}
    for h in (1, 7, 30):
        for y in range(2012, 2027, 2):
            end = int(day(y + 2) if y < 2026 else day(2026, 12, 22))
            period = (
                "development" if y == 2012 else ("replay" if y < 2026 else "extension")
            )
            key = f"{period}-{h}"
            current = stats.setdefault(
                key, dict(issues=0, pairs=0, gate=0, size=0, affected=0)
            )
            for issue in range(int(day(y)), end - h + 1, h):
                slots[issue].append(key)
                current["issues"] += 1
    return slots, stats


def compare():
    before = day(2011, 12, 25)
    after = day(2026, 12, 22)
    epoch = datetime(1970, 1, 1, tzinfo=timezone.utc)
    slots, stats = schedule()
    changed_dates = defaultdict(set)
    rows = midnights = lat = shift = rows_affected = 0
    count = {"unchanged": 0, "gate": 0, "size": 0}
    for path in FILES:
        with path.open() as f:
            for r in csv.DictReader(f):
                mag = float(r["mag"])
                if mag < 4:
                    continue
                raw = r["time"]
                dt = datetime.fromisoformat(raw.replace("Z", "+00:00"))
                t = (dt - epoch).total_seconds() / 86400
                if not before <= t < after:
                    continue
                u = (
                    day(dt.year, dt.month, dt.day)
                    + (dt.hour * 3600 + dt.minute * 60 + float(raw[17:].rstrip("Z")))
                    / 86400
                )
                rows += 1
                midnights += t.is_integer()
                x, y = jitters(t), jitters(u)
                lat += x[0] != y[0]
                shift += x[1] != y[1]
                require(
                    x[1] == y[1] or dt.microsecond % 100000 == 50000,
                    "jitter outside tie",
                )
                changed = False
                for issue in (floor(t) + 1, floor(t) + 2):
                    if not day(2012) <= issue < after:
                        continue
                    a = visible(t, mag, issue, x[1], False)
                    b = visible(u, mag, issue, y[1], True)
                    outcome = (
                        "unchanged"
                        if a == b
                        else ("gate" if a is None or b is None else "size")
                    )
                    count[outcome] += 1
                    if a != b:
                        changed = True
                    for key in slots[issue]:
                        stats[key]["pairs"] += 1
                        if a != b:
                            stats[key][outcome] += 1
                            changed_dates[key].add(issue)
                rows_affected += changed
    for key, dates in changed_dates.items():
        stats[key]["affected"] = len(dates)
    require(
        sum(s["pairs"] for k, s in stats.items() if k.endswith("-1"))
        == sum(count.values()),
        "daily issue count",
    )
    return dict(
        rows=rows,
        midnights=midnights,
        latitudeDisagreements=lat,
        magnitudeDisagreements=shift,
        originsAffected=rows_affected,
        dailyIssuePairs=count,
        bySchedule=stats,
    )


if __name__ == "__main__":
    print(compare())
