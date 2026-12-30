"""Post hoc check of a single archived Next control. Run at the project root.

No fit or split search. The archived predictions survive, but the tree that
produced them was not recorded. An equivalent split is a possible explanation.
"""

import bisect
import datetime
import json
import math
from pathlib import Path


CACHE = Path(".cache")
PRIOR = [18018, 15491, 19719, 18277, 24367]  # 1996 to 2005, two-year blocks
INDEX = 5261  # all row, column, forest, tree and node indices are zero-based


def read(path):
    # Mirror soon/src/trial.rs::old for the historical Next records.
    if path.parent == CACHE / "next":
        shadow = CACHE / "soon" / path.name
        if shadow.is_file():
            path = shadow
    with path.open("rb") as stream:
        return json.load(stream)


def draw(seed, offset):
    # Random access to patches/src/rng.rs::unit, skipping complete prior trees.
    mask = (1 << 64) - 1
    z = (seed + 0x9E3779B97F4A7C15 * (offset + 1)) & mask
    z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & mask
    z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & mask
    return ((z ^ (z >> 31)) >> 11) / (1 << 53)


def leaf(tree, bins):
    at = 0
    while tree[at][2]:
        col, cut, child, _ = tree[at]
        at = child + int(bins[col] > cut)
    return at


def main():
    if not __debug__:
        raise RuntimeError("Run without Python optimization to enable verification")
    archive = CACHE / "next"
    spot = read(archive / "spots-30-2026-1.json")[7][INDEX]
    assert (spot["cell"], spot["issue"], spot["event"]) == (105405, 13569, None)
    assert math.isclose(spot["mass"], 36.735616817866756, rel_tol=1e-14)
    grove = read(CACHE / "showcase/v1/trees-30-2006.json")[0]["own"][0]
    assert [len(f["trees"]) for f in grove] == [87, 86, 115, 72]
    edges = grove[2]["edges"]
    assert all(f["edges"] == edges and f["columns"] == list(range(20)) for f in grove)
    tree = grove[2]["trees"][99]
    assert [tree[i][:3] for i in (0, 1, 3, 7)] == [
        [14, 5, 1],
        [18, 3, 3],
        [17, 37, 7],
        [8, 39, 15],
    ]
    assert tree[15][2] == tree[16][2] == edges[9][0] == 0

    def route(x):
        if x[14] > edges[14][5] or x[18] > edges[18][3] or x[17] > edges[17][37]:
            return None
        # next/src/learn.rs::features. Age vs positive recent M5+ magnitude
        # excess. The latter reverses the children compared with a <= split.
        return (15 if x[8] <= edges[8][39] else 16, 15 if x[9] > 0 else 16)

    # next/src/trial.rs::Fitted::new and next/src/trees.rs::Grove::fit,
    # fit, grow. One draw per row followed by one draw per feature per tree.
    n = sum(PRIOR)
    seed = (100 + len(PRIOR) + 2 * 7919) ^ 0x5BD1
    start = (n + 20) * 99
    offered = [k for k in range(20) if draw(seed, start + n + k) < 0.7]
    assert {14, 18, 17, 8, 9} <= set(offered)
    prior = 0
    sampled = [0, 0]
    i = 0
    for year, count in zip(range(1996, 2006, 2), PRIOR, strict=True):
        rows = read(archive / f"lean-30-{year}-{count}-1.json")["features"]
        assert len(rows) == count
        for x in rows:
            pair = route(x)
            if pair:
                prior += 1
                assert pair[0] == pair[1]
                if draw(seed, start + i) < 0.6:
                    sampled[pair[0] - 15] += 1
            i += 1
    assert (i, prior, sampled) == (95872, 688, [290, 121])

    raw = read(archive / "lean-30-2006-28749-1.json")
    counts = read(archive / "four forests, 20 features-lean-30-2006-28749-1.json")
    assert len(counts) == len(raw["features"]) == len(raw["count"]) == 28749
    cases = [(j, p) for j, x in enumerate(raw["features"]) if (p := route(x))]
    assert len(cases) == 1948
    assert [(j, p) for j, p in cases if p[0] != p[1]] == [(INDEX, (15, 16))]
    x = raw["features"][INDEX]
    bins = [bisect.bisect_left(e, a) for a, e in zip(x, edges, strict=True)]
    assert leaf(tree, bins) == 15 and 1095 < math.expm1(x[8]) < math.expm1(edges[8][39])

    def expected(alternative):
        logs = []
        for j, f in enumerate(grove):
            eta = f["bias"] + sum(
                t[16 if alternative and (j, k) == (2, 99) else leaf(t, bins)][3]
                for k, t in enumerate(f["trees"])
            )
            logs.append(min(3, max(-3, eta)))
        return raw["count"][INDEX] * math.exp(sum(logs) / len(logs))

    original = counts[INDEX]
    rebuilt, alternate = expected(False), expected(True)
    gap = math.log(rebuilt / original)
    discrepancy = (tree[15][3] - tree[16][3]) / len(grove)
    tolerance = 1e-13
    assert abs(math.log(alternate / original)) < tolerance
    assert abs(gap - discrepancy) < tolerance
    assert abs(gap - 0.008341475246897717) < tolerance
    date = datetime.date(1970, 1, 1) + datetime.timedelta(days=spot["issue"])
    return {
        "status": "post hoc equivalent split, original tree unavailable",
        "days": 30,
        "date": date.isoformat(),
        "cell": spot["cell"],
        "row": INDEX,
        "controlWeight": spot["mass"],
        "zeroBased": {"forest": 2, "tree": 99, "node": 7, "leaves": [15, 16]},
        "rebuiltLeft": "feature 8 <= edge 39",
        "alternateLeft": "feature 9 > 0",
        "ageDays": math.expm1(x[8]),
        "rebuiltCutDays": math.expm1(edges[8][39]),
        "alternateCutDays": 1095,
        "seed": seed,
        "offeredFeatures": offered,
        "priorRows": n,
        "priorAtNode": prior,
        "priorDisagreements": 0,
        "sampledAtNodeByLeaf": sampled,
        "scoredRows": len(counts),
        "scoredAtNode": len(cases),
        "scoredDisagreements": 1,
        "raw": raw["count"][INDEX],
        "archived": original,
        "rebuilt": rebuilt,
        "alternate": alternate,
        "logRatio": gap,
        "leafDeltaOverFour": discrepancy,
        "residual": math.log(alternate / original),
        "extraExpected": (rebuilt - original) * spot["mass"],
    }


if __name__ == "__main__":
    print(json.dumps(main(), indent=2, allow_nan=False))
