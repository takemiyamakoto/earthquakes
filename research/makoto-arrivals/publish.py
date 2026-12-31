"""Write the collected report times as a table that others can use.

results/arrivals.csv has one row for each 2026 earthquake with a history: its
revised time and size, and when and how large USGS first and then showed it.
"""

import csv
from datetime import timedelta

import numpy as np

import arrivals as ar
from arrivals import HERE, ev

HEAD = ("id", "time", "mag", "first_indexed", "first_mag", "km_from_revised", "minutes_late", "versions")


def stamp(day):
    return (ev.EPOCH + timedelta(days=float(day))).isoformat(timespec="seconds").replace("+00:00", "Z")


def main():
    ids, x = ar.table()
    known, rows = ar.histories(), []
    for j, k in enumerate(ids):
        live = [v for v in ar.versions(known[k]) if v[4] is not None and v[5] is not None and v[2] != "DELETE"] if k in known else []
        if not live:
            continue
        first = live[0]
        a, b = (ev.xyz(np.array([p[0]]), np.array([p[1]])) for p in (first[5], x[j, 1:3]))
        km = 2 * ev.R * np.arcsin(np.linalg.norm(a - b) / 2)
        rows.append((k, stamp(x[j, 0]), f"{x[j, 4]:g}", stamp(first[0]), f"{first[4]:g}", f"{km:.1f}", f"{1440 * max(first[0] - x[j, 0], 0):.1f}", len(live)))
    with (HERE / "results/arrivals.csv").open("w", newline="") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(HEAD)
        w.writerows(rows)
    print(len(rows), "rows")


if __name__ == "__main__":
    main()
