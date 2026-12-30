"""Offline review of the weekly probability branch. Standard library only."""

from pathlib import Path
from math import fsum, factorial, prod, isclose
from itertools import combinations_with_replacement
from hashlib import sha256
import json
import sys

HERE = Path(__file__).resolve().parent
MODES = ("revised", "delayed")
PHASES = ("replay", "extension")
LOCK = "4635b414545bd63b9623899854bc21c3ae4920ae175f2040b6a8e2f2ab872790"
N = 130392


def read(path):
    return json.loads((HERE / path).read_bytes())


def digest(path):
    return sha256((HERE / path).read_bytes()).hexdigest()


def close(a, b):
    if not isclose(a, b, abs_tol=1e-9, rel_tol=1e-11):
        raise ValueError((a, b))


def quantile(weighted):
    assert sum(m for x, m in weighted) == 6**6

    def at(i):
        j = 0
        for x, m in sorted(weighted):
            j += m
            if i < j:
                return x
        raise ValueError(i)

    def q(p):
        i = (6**6 - 1) * p
        return at(int(i)) * (1 - i % 1) + at(int(i) + 1) * (i % 1)

    return q(0.025), q(0.975)


def verify_pair(annual, raw, index, item):
    for j, sgn in enumerate((1e6, -1)):
        z = [d[j] for d in annual]
        delta = [sgn * (r[index][j] - r[-1][j]) for r in raw]
        close(item["gain"][j], fsum(delta) / sum(z))
        assert item["wins"][j] == sum(v > 0 for v in delta)
        if len(z) == 1:
            continue
        blocks = [fsum(delta[i : i + 2]) for i in range(0, 12, 2)]
        mass = [sum(z[i : i + 2]) for i in range(0, 12, 2)]
        w = []
        for draw in combinations_with_replacement(range(6), 6):
            m = factorial(6) // prod(factorial(draw.count(k)) for k in range(6))
            v = fsum(blocks[k] for k in draw) / sum(mass[k] for k in draw)
            w.append((v, m))
        for u, v in zip(quantile(w), item["blocks"][j], strict=True):
            close(u, v)


def verify_scores(d):
    n, z, events = map(sum, zip(*d["annual"], strict=True))
    assert (n // N, events) == ((624, 20761) if d["phase"] == "replay" else (50, 1949))
    assert len(d["models"]) == 10 and len(d["older"]) == 29
    for b, r in d["audit"].items():
        assert max(r["priorError"], r["numpyError"]) < 1e-7
    for s in MODES:
        raw = d[s]["annualScores"]
        assert len(raw) == len(d["annual"]) and all(len(x) == 39 for x in raw)
        for j, key in enumerate(d["older"]):
            verify_pair(d["annual"], raw, j, d[s]["prior"][key])
        for j, key in enumerate(d["models"]):
            k = j + len(d["older"])
            v = d[s]["scores"][key]
            for x in range(2):
                close(fsum(row[k][x] for row in raw), v["totals"][x])
            close(v["totals"][0] * 1e6 / n, v["brier"])
            close(v["totals"][1] / z, v["log"])
            a, b, c = map(fsum, zip(*v["bands"], strict=True))
            close(a, n)
            close(b, v["expected"])
            close(c, z)
            assert all(
                0 <= r[2] <= r[0] and 0 <= r[1] <= r[0] for r in v["bands"] + v["high"]
            )
            for i, row in enumerate(v["hits"]):
                assert 0 <= row[0] <= row[1] <= events
                assert row[0] <= min(z, d["cutoffs"][i] * (n // N))
                if i:
                    assert all(
                        a <= b for a, b in zip(row, v["hits"][i - 1], strict=True)
                    )
            if key in ("anchor", "ridge", "cart", "makoto"):
                assert v["aboveSequence"] == 0
            if key != "makoto":
                verify_pair(d["annual"], raw, k, d[s]["pairs"][key])


def verdict(a, b):
    tests = {}
    z = sum(t[1] for t in a["annual"])
    for s in MODES:
        r = a[s]
        p = r["pairs"]["twoPart"]
        scores = r["scores"]
        checks = dict(
            material=p["gain"][0] >= 0.01,
            years=p["wins"][0] >= 8,
            calibration=abs(scores["makoto"]["expected"] / z - 1) <= 0.05,
            capture=scores["makoto"]["hits"][1][0] >= scores["twoPart"]["hits"][1][0],
        )
        for key, row in r["pairs"].items():
            checks[key] = (
                all(x[0] > 0 for tag in ("blocks", "years") for x in row[tag])
                and min(b[s]["pairs"][key]["gain"]) > 0
            )
        tests[s] = checks
    return dict(passed=all(all(t.values()) for t in tests.values()), checks=tests)


def review():
    assert digest("lock.json") == LOCK
    for src, h in read("lock.json")["inputs"].items():
        prefix = "research/makoto-placement/chance/"
        if src.startswith(prefix):
            assert digest(src[len(prefix) :]) == h
    for year in range(2014, 2027, 2):
        for kind in ("activity", "sequence"):
            rec = read(f"fits/{year}-{kind}.json")
            assert (
                rec["through"] == year - 1
                and rec["kind"] == kind
                and rec["year"] == year
            )
            assert len(rec["rules"]) == 4 and len(rec["beta"]) == 7 and "makoto" in rec
    replay, extension = [read(phase + ".json") for phase in PHASES]
    verify_scores(replay)
    verify_scores(extension)
    assert verdict(replay, extension) == read("decision.json")
    assert (HERE / "tables.md").read_text() == tables()
    print(
        "Verified 14 fits, all annual contrasts and exact two-year intervals, bands, capture consistency, tables and decisions."
    )


LABELS = [
    "Soon",
    "Two-part",
    "Activity",
    "Prior binary",
    "Sequence Poisson",
    "Anchor",
    "Ridge",
    "CART",
    "Refit on activity",
    "Makoto",
]


def tables():
    rows = [
        "# Weekly occurrence in complete cell forecasts",
        "",
        "[Main findings](README.md) · [Preanalysis plan](PLAN.md) · [Decision](decision.json)",
        "",
        "Brier loss per million forecasts is smaller when better. Log score in nats per occupied cell is larger when better. Hits count occupied cells and recorded events, in that order, among the top K probabilities **on each issue**. The column above S counts probabilities larger than the sequence expected count. The anchor, ridge, CART and new Makoto probabilities are capped at S. The Poisson conversion is also bounded by S. The refit on activity has its own ceiling.",
        "",
    ]

    def add(*v):
        rows.append("| " + " | ".join(str(x) for x in v) + " |")

    for phase in PHASES:
        d = read(phase + ".json")
        n, z, count = map(sum, zip(*d["annual"], strict=True))
        rows.extend(
            [
                "## " + ("2014–25" if phase == "replay" else "Partial 2026"),
                "",
                f"{n // N:,} issues, {n:,} cell forecasts, {z:,} occupied, {count:,} M5+ events.",
                "",
            ]
        )
        for s in MODES:
            r = d[s]
            rows.extend(["### " + s.title(), ""])
            add(
                "Model",
                "Brier",
                "Log",
                "Expected occupied",
                "Above S",
                "K = 65",
                "K = 652",
                "K = 6,520",
            )
            add("---", *["---:"] * 7)
            for name, k in zip(LABELS, d["models"], strict=True):
                v = r["scores"][k]
                add(
                    name,
                    f"{v['brier']:.6f}",
                    f"{v['log']:.6f}",
                    f"{v['expected']:,.2f}",
                    f"{v['aboveSequence']:,}",
                    *[f"{a:,} / {b:,}" for a, b in reversed(v["hits"])],
                )
            rows.extend(
                [
                    "",
                    "Differences favoring Makoto. Intervals resample worldwide years or whole two-year periods.",
                    "",
                ]
            )
            tags = ["years", "blocks"] if phase == "replay" else []
            add(
                "Control",
                "Brier saved",
                "Log gain",
                *[tag.title() + " · " + x for tag in tags for x in ("Brier", "log")],
            )
            add("---", *["---:"] * (2 + len(tags) * 2))
            for name, k in zip(LABELS[:-1], d["models"][:-1], strict=True):
                pair = r["pairs"][k]
                add(
                    name,
                    *[f"{v:+.6f}" for v in pair["gain"]],
                    *[f"{a:+.6f} to {b:+.6f}" for tag in tags for a, b in pair[tag]],
                )
            rows.extend(
                [
                    "",
                    "Probability bands are lower-inclusive except for rounding. The final band includes one.",
                    "",
                ]
            )
            add(
                "Probability",
                "Cell forecasts",
                "Expected",
                "Recorded",
                "Mean probability",
                "Recorded share",
            )
            add("---", *["---:"] * 5)
            for lo, hi, (a, b, c) in zip(
                [0, *d["edges"]],
                [*d["edges"], 1],
                r["scores"]["makoto"]["bands"],
                strict=True,
            ):
                add(
                    f"{lo:g}–{hi:g}",
                    f"{a:,.0f}",
                    f"{b:,.3f}",
                    f"{c:,.0f}",
                    f"{b / a:.7%}" if a else "—",
                    f"{c / a:.7%}" if a else "—",
                )
            rows.extend(
                [
                    "",
                    "For the 29 archived methods, differences from the new Makoto forecast follow. The names match the earlier score archive.",
                    "",
                ]
            )
            add(
                "Earlier method",
                "Brier saved",
                "Log gain",
                "Years with better Brier / log",
            )
            add("---", *["---:"] * 3)
            for key, p in r["prior"].items():
                add(
                    key,
                    *[f"{v:+.6f}" for v in p["gain"]],
                    f"{p['wins'][0]} / {p['wins'][1]}",
                )
            rows.append("")
    return "\n".join(rows)


if __name__ == "__main__":
    if sys.argv[1:] == ["tables"]:
        body = tables()
        with (HERE / "tables.md").open("x") as f:
            f.write(body)
    review()
