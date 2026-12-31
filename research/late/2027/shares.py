"""The shares of reports listed by each age, for forecasts of 2027.

    p=.cache/loading/py/bin/python                       # needs numpy and scipy, see research/makoto-arrivals/RUN.md
    $p -B research/late/2027/shares.py                   # writes shares.json, once
    $p -B research/late/2027/shares.py compare           # prints it beside the table used for 2026
    $p -B research/late/2027/shares.py check             # makes it again and compares every number

The code is that of ../delays.py, which made the table for 2026 from real delays
up to 2025. This one uses those of 2026 too, except for reports from November on:
the tables were read on 24 December 2026 and lack the ones that were still due.

The raw answers from USGS stay out of the repository. They are named below with
their digests, so that a changed one stops this script.
"""

import hashlib
import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
OUT = HERE / "shares.json"
#: The table for 2026, which this one follows.
BEFORE = ROOT / ".cache/late/delays/shares-2026.json"
#: Years whose late reports show how long a late one waits.
WAITS = (2021, 2026)
ABOUT = "Share of M4+ reports listed by age, for forecasts of 2027. The chance of being late is from real delays of 2016-2026, the wait of late ones from 2021-2026."
#: Histories from USGS, which are not committed: every M4.8+ of 2026 and samples of
#: the smaller ones, samples of 2016-2025, a first probe of 1990-2025, and why each
#: was asked for. Then the four tables of earthquakes. The last is committed as
#: research/soon/2027/small.csv.
INPUTS = {
    ".cache/makoto-arrivals/v1/histories.jsonl": "68510be90b59ab64670a32ad155be48e02877ce24fbe1e4fb4885c385b69f0e3",
    ".cache/late/delays/sample.jsonl": "3d6075b5faa73e9d59b9f51a427000e97fe91c9f4b162f074ffb76679d0f840e",
    ".cache/late/delays/probe.jsonl": "def888e0a4e712fa3fd83f147699c6432f8a2e64154211e81439941b7494a5d8",
    ".cache/late/delays/why.json": "62df73f07d3a20367fd18da933744702c81dde0420ee4fd109e8aee0a3122a61",
    "data/history.csv": "54f0d78537ee1a710958dd7460f3205c55814aa0e67c229c61be1ed7b59841f7",
    "data/catalog.csv": "d0288aeebd6acea54fd5499dd3ea47c93b40df7f052bb05592173e69679df029",
    "data/confirm-2026.csv": "c8de35f06f4f7f824960ad01a06e4f01c46437c6943a69eb1edec98208a31eb0",
    ".cache/soon/small.csv": "b0c4a9fbf693cc30541e594227b1fe73361ada09723fc7762d24b948c09bc1a7",
}


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def make():
    """The table, and the reports with a real delay that it comes from."""
    if changed := [k for k, v in INPUTS.items() if not (ROOT / k).exists() or digest(ROOT / k) != v]:
        sys.exit(f"Missing or changed: {', '.join(changed)}")
    sys.path.insert(0, str(HERE.parent))
    import delays

    t = delays.table()
    s = delays.sources(t)
    assert s["time"].max() < delays.when(delays.WHOLE) and s["year"].min() == 2016 and s["year"].max() == 2026
    # The same steps from the years before 2026 must give the table of 2026.
    old = json.loads(BEFORE.read_text())
    past = delays.pick(s, s["year"] < 2026)
    assert json.loads(json.dumps(delays.book(past, old["about"], delays.weights(t), delays.SINCE))) == old, "delays.py no longer makes the table of 2026"
    return json.loads(json.dumps(delays.book(s, ABOUT, delays.weights(t), WAITS))), s


def main():
    if OUT.exists():
        sys.exit(f"{OUT.relative_to(ROOT)} is already there. Use check or compare.")
    x, _ = make()
    part = OUT.with_suffix(".part")
    part.write_text(json.dumps(x) + "\n", encoding="utf-8")
    part.replace(OUT)
    print(x["cases"], "real delays,", digest(OUT))


def check():
    assert make()[0] == json.loads(OUT.read_text("utf-8")), "shares.json is not what these inputs give"
    print("shares.json is what these inputs give")


def compare():
    """Percent listed by some ages, 2026 table > 2027 table, as a mean over regions
    by how many reports each has."""
    from math import log

    tables = [json.loads(p.read_text("utf-8")) for p in (BEFORE, OUT)]
    print("cases", " > ".join(str(x["cases"]) for x in tables))
    print("".ljust(30), *(f"{d:>13} d" for d in (1, 7, 14, 30, 60)))
    for key, name in (("share", ""), ("after_large", "1 h after M6+"), ("after_large_later", "1-6 h after M6+")):
        for c, size in enumerate(("M4.0-4.4", "M4.5-4.7", "M4.8-4.9", "M5+")):
            cells = []
            for age in (1, 7, 14, 30, 60):
                pair = []
                for x in tables:
                    ages, whole = x["ages_days"], sum(r["weight"] for r in x["regions"].values())
                    k = next(i for i, a in enumerate(ages) if a > age)
                    f = log(age / ages[k - 1]) / log(ages[k] / ages[k - 1])
                    pair.append(100 * sum(r["weight"] * ((1 - f) * x[key][n][c][k - 1] + f * x[key][n][c][k]) for n, r in x["regions"].items()) / whole)
                cells.append(f"{pair[0]:.1f} > {pair[1]:.1f}".rjust(15))
            print(f"{size} {name}".ljust(30), *cells)


if __name__ == "__main__":
    {"make": main, "check": check, "compare": compare}[sys.argv[1] if len(sys.argv) > 1 else "make"]()
