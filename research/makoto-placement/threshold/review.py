"""Reproduce the cutoff analysis using only the portable records and standard library."""

from datetime import date, timedelta
from hashlib import sha256
from pathlib import Path
from random import Random
from math import fsum
import sys
import json

HERE = Path(__file__).resolve().parent
BUDGETS = [1, 10, 100, 652, 1304, 2608, 3912, 6520, 13039, 32598, 65196, 130392]
K = 6520
METHODS = ["Soon", "activity", "sequence"]
PAIRS = {"sequence-activity": [1, 2], "sequence-Soon": [0, 2], "activity-Soon": [0, 1]}
BINS = ["neither", "exit", "entrant", "both"]


def require(ok, name):
    if not ok:
        raise ValueError(name)


def close(u, v):
    if not abs(u - v) <= 1e-7:
        raise ValueError((u, v))


def quantiles(x):
    a = sorted(x)

    def quantile(p):
        offset = p * (len(a) - 1)
        i = int(offset)
        return a[i] + (offset - i) * (a[i + 1] - a[i])

    return [quantile(0.025), quantile(0.975)]


def sensitivity(rows, field):
    # All methods use the same paired samples of issues.
    vals = [r[field] for r in rows]
    events = [r["events"] for r in rows]
    total = fsum(vals)
    den = sum(events)
    n = len(vals)

    def remove(order):
        return (total - fsum(vals[i] for i in order)) / (
            den - sum(events[i] for i in order)
        )

    order = sorted(range(n), key=lambda i: -vals[i])
    busiest = max(range(n), key=lambda i: events[i])
    drops = [remove([k]) for k in range(n)]
    rng = Random(3)

    def draw():
        idx = [rng.randrange(n) for _ in range(n)]
        return fsum(vals[k] for k in idx) / sum(events[k] for k in idx)

    return dict(
        total=total,
        perEvent=total / den,
        best=rows[order[0]]["day"],
        peak=vals[order[0]],
        worst=rows[min(range(n), key=lambda i: vals[i])]["day"],
        minimum=vals[order[-1]],
        topFive=[rows[j]["day"] for j in order[:5]],
        noBest=remove(order[:1]),
        noFive=remove(order[:5]),
        busiest=rows[busiest]["day"],
        noBusiest=remove([busiest]),
        noOne=[min(drops), max(drops)],
        issue95=quantiles([draw() for _ in range(2000)]),
        wins=sum(x > 0 for x in vals),
        ties=sum(x == 0 for x in vals),
        losses=sum(x < 0 for x in vals),
    )


def curve(occupied):
    return {
        str(k): {
            name: {
                "events": sum(x[1] for x in occupied if x[j + 2] <= k),
                "occupied": sum(x[j + 2] <= k for x in occupied),
            }
            for j, name in enumerate(METHODS)
        }
        for k in BUDGETS
    }


def pair(ranks, flows, dates, cols, key):
    prior, next_ = PAIRS[key]
    base, model = [flows["reference"][METHODS[j]] for j in (prior, next_)]
    rows = []
    jumps = []
    spans = []
    for r, d, w in zip(ranks, dates, flows["issues"], strict=True):
        data = w[key]
        require(
            len(data) == 4 and [len(part) for part in data] == [10] * 4, "Dimensions"
        )
        require(
            sum(part[0] for part in data) == 130392
            and data[1][0] == data[2][0]
            and data[1][0] + data[3][0] == K,
            "Exposure",
        )
        expected = [[0, 0] for _ in range(4)]
        for cell, y, *loc in r:
            before, after = loc[prior], loc[next_]
            group = int(before <= K) + 2 * int(after <= K)
            if group == 1 or group == 2:
                jumps.append(
                    dict(day=d, cell=cell, events=y, before=before, after=after)
                )
            expected[group][0] += y
            expected[group][1] += 1
        for part, truth in zip(data, expected, strict=True):
            require(0 <= part[1] <= part[0] and part[2:4] == truth, "Rank migration")
            close(part[4] - part[5], part[8])
            close(fsum(part[6:9]), part[9])
        spans.append(data)
        rows.append(
            dict(
                day=d,
                events=sum(part[2] for part in data),
                netHits=data[2][2] - data[1][2],
                score=fsum(part[9] for part in data),
                swaps=data[1][0],
            )
        )
    groups = {}
    for i, name in enumerate(BINS):
        groups[name] = dict(
            zip(
                cols,
                [
                    sum(v) if j < 4 else fsum(v)
                    for j, v in enumerate(
                        zip(*(span[i] for span in spans), strict=True)
                    )
                ],
                strict=True,
            )
        )
    sums = {name: fsum(t[name] for t in groups.values()) for name in cols}
    close(sums["firstLog"], model["first"] - base["first"])
    close(sums["repeatLog"], model["repeat"] - base["repeat"])
    close(sums["score"], model["score"] - base["score"])
    close(sums["baseExpected"], base["expected"])
    close(sums["newExpected"], model["expected"])
    require(
        sum(r["netHits"] for r in rows) == model["hits"] - base["hits"], "Net coverage"
    )
    return dict(
        groups=groups,
        totals=sums,
        changes=jumps,
        netHits=sensitivity(rows, "netHits"),
        score=sensitivity(rows, "score"),
        issues=rows,
    )


def summarize():
    r = json.loads((HERE / "ranks.json").read_bytes())
    f = json.loads((HERE / "flows.json").read_bytes())
    require(
        f["plan"]
        == sha256((HERE / "PLAN.md").read_bytes()).hexdigest()
        == (HERE / "PLAN.sha256").read_text().split()[0],
        "Plan",
    )
    require(
        r["methods"] == METHODS
        and f["pairs"] == PAIRS
        and f["partitions"] == BINS
        and f["grid"] == 130392
        and f["budget"] == K,
        "Order",
    )
    days = [str(date(2026, 1, 1) + timedelta(weeks=k)) for k in range(50)]
    require(r["days"] == days, "Dates")
    require(
        [[row[:3] for row in issue] for issue in r["revised"]]
        == [[row[:3] for row in issue] for issue in r["delayed"]],
        "Outcomes",
    )
    output = {}
    for s in ["revised", "delayed"]:
        x = r[s]
        for issue in x:
            for col in [0, 2, 3, 4]:
                require(
                    len(set(row[col] for row in issue)) == len(issue),
                    "Cell or rank duplicated",
                )
            require(
                all(
                    len(row) == 5
                    and 0 <= row[0] < 130392
                    and row[1] > 0
                    and min(row[2:]) >= 1
                    and max(row[2:]) <= 130392
                    for row in issue
                ),
                "Invalid record",
            )
        observed = [q for w in x for q in w]
        require(
            sum(u[1] for u in observed) == 1949 and len(observed) == 1494, "Population"
        )
        captures = curve(observed)
        for m in METHODS:
            ref = f[s]["reference"][m]
            capture = captures[str(K)][m]
            require(
                [ref["hits"], ref["occupiedHits"]]
                == [capture["events"], capture["occupied"]],
                "Hits",
            )
        output[s] = dict(
            capture=captures,
            comparison={key: pair(x, f[s], days, f["fields"], key) for key in PAIRS},
        )
    return output


if __name__ == "__main__":
    result = summarize()
    record = HERE / "results.json"
    if sys.argv[1:] == ["write"]:
        with record.open("x") as f:
            json.dump(result, f, allow_nan=False, indent=1)
    elif len(sys.argv) > 1:
        raise ValueError("Use no arguments to verify")
    require(json.loads(record.read_bytes()) == result, "Results changed")
    print(
        "Verified the 100 issue summaries, occupied ranks, partitions, score terms, hit curves and paired issue resampling."
    )
