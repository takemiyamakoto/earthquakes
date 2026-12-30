"""Portable standard-library checks. Also cross-check public sources when present."""

from bisect import bisect_right
import csv
from datetime import date, timedelta
from hashlib import sha256
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
FIRST = date(2026, 1, 1)
N = 130392
RADIUS = 150.0
EARTH = 6371.0
WIDTH = [round(640 * math.sin(math.pi * (j + 0.5) / 320)) for j in range(320)]
START = [0]
for w in WIDTH:
    START.append(START[-1] + w)
assert START[-1] == N


def inside(a, b, x, y):
    angle = (
        math.sin(math.radians(a - x) / 2) ** 2
        + math.cos(math.radians(a))
        * math.cos(math.radians(x))
        * math.sin(math.radians(b - y) / 2) ** 2
    )
    return angle <= math.sin(RADIUS / (2 * EARTH)) ** 2


def members(city):
    a, b = city["lat"], city["lon"]
    for start, width in zip(START[:-1], WIDTH, strict=True):
        lat = math.degrees(math.asin((2 * start + width) / N - 1))
        if abs(a - lat) > math.degrees(RADIUS / EARTH):
            continue
        for k in range(width):
            lon = 360.0 * (k + 0.5) / width - 180.0
            if inside(a, b, lat, lon):
                yield start + k, lat, lon


def bin_id(lat, lon):
    j = min(N - 1, math.floor(N * (1 + math.sin(math.radians(lat))) / 2))
    band = bisect_right(START, j) - 1
    width = WIDTH[band]
    return START[band] + min(width - 1, int(((lon + 180.0) % 360) * width / 360.0))


def outcome_check(file, results, maps):
    counts = [[0] * 24 for _ in range(50)]
    grid = [{} for _ in range(50)]
    with file.open() as f:
        for row in csv.DictReader(f):
            day = date.fromisoformat(row["time"][:10])
            i = (day - FIRST).days // 7
            if not 0 <= i < 50 or float(row["mag"]) < 5:
                continue
            lat, lon = float(row["latitude"]), float(row["longitude"])
            k = bin_id(lat, lon)
            grid[i][k] = grid[i].get(k, 0) + 1
            for j, city in enumerate(results["cities"]):
                counts[i][j] += int(inside(city["lat"], city["lon"], lat, lon))
    assert sum(sum(q.values()) for q in grid) == 1949
    assert counts == results["counts"]
    for i, g in enumerate(grid):
        for j, cells in enumerate(maps["cells"]):
            assert [g.get(x["id"], 0) for x in cells] == maps["counts"][i][j]


def close(a, b):
    if not math.isclose(a, b, abs_tol=1.0e-10, rel_tol=1.0e-10):
        raise ArithmeticError((a, b))


def load(file):
    def distinct(pairs):
        d = dict(pairs)
        assert len(d) == len(pairs)
        return d

    return json.loads(file.read_bytes(), object_pairs_hook=distinct)


def digest(path):
    return sha256(path.read_bytes()).hexdigest()


def check(r, m):
    assert r["radiusKm"] == 150 and r["days"] == 7
    assert len(r["cities"]) == len(m["cells"]) == len(r["gridCells"]) == 24
    assert r["dates"] == [str(FIRST + timedelta(days=j * 7)) for j in range(50)]
    assert len(r["methods"]) == len(set(r["methods"])) == 9
    assert len(r["groups"]) == 8
    assert m["methods"] == ["Soon", "sequence-half-makoto"]
    for j, city in enumerate(r["cities"]):
        expected = list(members(city))
        assert len(expected) == len(m["cells"][j]) == r["gridCells"][j]
        for (ix, lat, lon), cell in zip(expected, m["cells"][j], strict=True):
            assert cell["id"] == ix == bin_id(lat, lon)
            close(cell["lat"], lat)
            close(cell["lon"], lon)
    assert len(r["counts"]) == len(m["counts"]) == 50
    for mode in ("revised", "delayed"):
        assert len(r[mode]) == len(m[mode]) == len(r["terms"][mode]) == 50
        ranked = []
        for i in range(50):
            assert len(r[mode][i]) == len(m[mode][i]) == len(r["terms"][mode][i]) == 24
            assert len(r["counts"][i]) == len(m["counts"][i]) == 24
            for j, v in enumerate(r[mode][i]):
                y = m["counts"][i][j]
                w = m[mode][i][j]
                exact = r["counts"][i][j]
                assert len(w) == len(y) == r["gridCells"][j]
                assert all(type(n) is int and n >= 0 for n in [*y, exact])
                assert len(v) == 9 and all(x > 0 and math.isfinite(x) for x in v)
                assert all(
                    len(pair) == 2 and all(x > 0 and math.isfinite(x) for x in pair)
                    for pair in w
                )
                for k, method in enumerate(m["methods"]):
                    close(math.fsum(z[k] for z in w), v[r["methods"].index(method)])
                terms = r["terms"][mode][i][j]
                assert len(terms) == 8
                close(
                    math.fsum(terms),
                    v[r["methods"].index(m["methods"][1])]
                    - v[r["methods"].index("halfMakoto")],
                )
                assert [z[0] for z in w] == [z[0] for z in m["revised"][i][j]]
                gain = math.fsum(
                    n * math.log(a / b) + b - a for (b, a), n in zip(w, y, strict=True)
                )
                ranked.append((gain, i, j))
        ranked.sort()
        for key, k in (("worst", 0), ("typical", 599), ("best", 1199)):
            gain, i, j = ranked[k]
            pair = r["cases"][mode][key]
            assert [i, j] == pair[:2]
            close(gain, pair[2])


def verify():
    for row in (HERE / "SHA256SUMS").read_text().splitlines():
        expected, rel = row.split(maxsplit=1)
        assert digest(HERE / rel) == expected, rel
    r = load(HERE / "results.json")
    m = load(HERE / "maps.json")
    check(r, m)
    for name, expected in r["sources"].items():
        file = HERE.parent / name
        if file.exists():
            assert digest(file) == expected, name
    panel = HERE.parent / "neighborhood/panel.json"
    if panel.exists():
        source = load(panel)
        assert source["cities"] == r["cities"]
        for k in ("dates", "counts"):
            assert source["horizons"]["7"][k] == r[k]
        print("Exact outcomes match the previous city panel.")
    file = HERE.parents[2] / "data/confirm-2026.csv" if len(HERE.parents) > 2 else None
    if file and file.exists():
        outcome_check(file, r, m)
        print("Recounted epicenters and cell outcomes independently.")
    print(
        "Verified 21,600 city forecasts, all grids, contributions and six selected examples."
    )


if __name__ == "__main__":
    verify()
