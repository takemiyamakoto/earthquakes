"""Account for the gap between log scores for a count and a binary outcome."""

from concurrent.futures import ProcessPoolExecutor

import numpy as np
import evaluate as e
from summarize import PHASES

PLAN = "3c5365301d7a05114278ae71103c23bf1b329f68556c4009d103beae1d9b0568"
PAIRS = {"priorToMakoto": (0, 5), "matchedToMakoto": (4, 5), "anchorToMatched": (3, 4)}
ROWS = ("zero", "one", "twoToFour", "fiveToNine", "tenPlus")
COLS = (
    "size",
    "events",
    "count",
    "binary",
    "repeatProbability",
    "positiveMean",
    "exposure",
    "minusEmptyBinary",
)
OBSERVED = ("firstLog", "repeatLog", "exposure")
FORECAST = ("firstForecast", "repeatForecast")


def bridge(n, old, new):
    m, p, v = old
    u, q, w = new
    z = n > 0
    # Split each nonempty count term by m = P(occupied) * E[n | occupied].
    logp = np.log(q[z] / p[z])
    terms = (
        n[z],
        e.gain(n[z], m[z], u[z]),
        logp,
        (n[z] - 1) * logp,
        n[z] * np.log((u[z] / q[z]) / (m[z] / p[z])),
        m[z] - u[z],
    )
    g = np.searchsorted([2, 5, 10], n[z], side="right")
    result = np.zeros((5, 8))
    result[1:, :7] = np.stack(
        [np.bincount(g, weights=o, minlength=4) for o in (None, *terms)], axis=1
    )
    total = m.sum() - u.sum()
    empties = total - result[1:, 6].sum()
    empty_log = (w - v)[~z].sum()
    result[0] = (len(n) - z.sum(), 0, empties, empty_log, 0, 0, empties, -empty_log)
    np.testing.assert_allclose(
        result[:, 2], result[:, 3:].sum(axis=1), atol=1e-9, rtol=0
    )
    return result


def cross(n, old, new):
    m, p, _ = old
    u, q, _ = new
    z = n > 0
    a, b, h = m[z], u[z], q[z] - p[z]
    first = 0.5 * (np.log1p(h / a) - np.log1p(-h / b))
    other = np.log(b / a) - first
    change = p.sum() - q.sum()
    data = np.array(
        [
            [first.sum(), (n[z] - 1) @ first, change],
            [other.sum(), (n[z] - 1) @ other, m.sum() - u.sum() - change],
        ]
    )
    return data


def run_block(y):
    assert y in e.YEARS
    weights = e.ratios(y)
    par = e.replay.params(30, y)
    setup = [e.c.old(30, y, s, True) for s in (0, 1)]
    rows = np.zeros((2, 3, 5, 8))
    tables = np.zeros((2, 3, 2, 3))
    with np.load(e.path(y)) as data:
        raw = data["raw"]
        labels = data["labels"]
        stages = data["stages"]
    for j, (issue, mu, _) in enumerate(e.a.grids(30, y, full=False)):
        n = e.a.actual(issue)
        for s, source in enumerate(setup):
            forecasts, _ = e.forecasts_for_issue(
                mu, source, issue["t"], weights, par[s]
            )
            for k, (a, b) in enumerate(PAIRS.values()):
                h = bridge(n, forecasts[a], forecasts[b])
                rows[s, k] += h
                diff = raw[s, j, b] - raw[s, j, a]
                np.testing.assert_allclose(
                    h.sum(0)[:4],
                    [len(n), labels[j, 0], diff[1], diff[5]],
                    atol=1e-7,
                    rtol=0,
                )
                if k:
                    value = cross(n, forecasts[a], forecasts[b])
                    tables[s, k] += value
                    np.testing.assert_allclose(
                        value.sum(1), stages[s, j, a - 3], atol=1e-7, rtol=0
                    )
                    np.testing.assert_allclose(
                        value.sum(0), [diff[2], diff[3], -diff[0]], atol=1e-7, rtol=0
                    )
    print(y, "verified", flush=True)
    return rows, tables


def aggregate(scores, rows, tables):
    out = {}
    for k, (name, (a, b)) in enumerate(PAIRS.items()):
        ref = (
            scores["steps"][e.NODES[b]]
            if k
            else scores["comparisons"]["prior"]["total"]
        )
        value = rows[k].sum(0)
        np.testing.assert_allclose(
            value[:4],
            [scores["cellIssues"], scores["events"], ref["gain"], ref["binary"]],
            atol=1e-7,
            rtol=0,
        )
        d = out[name] = {
            g: dict(zip(COLS, r.tolist(), strict=True))
            for g, r in zip((*ROWS, "total"), [*rows[k], value], strict=True)
        }
        if k:
            z = tables[k]
            np.testing.assert_allclose(
                z.sum(0), [ref[x] for x in OBSERVED], atol=1e-7, rtol=0
            )
            np.testing.assert_allclose(
                z.sum(1), [ref[x] for x in FORECAST], atol=1e-7, rtol=0
            )
            d["cross"] = {
                h: dict(zip(OBSERVED, r.tolist(), strict=True))
                for h, r in zip(FORECAST, z, strict=True)
            }
    return out


def run():
    e.verify()
    assert e.c.digest(e.HERE / "BRIDGE.md") == PLAN
    main = e.c.read(e.HERE / "results.json")
    results = {}
    with ProcessPoolExecutor(2) as pool:
        blocks = dict(zip(e.YEARS, pool.map(run_block, e.YEARS), strict=True))
    for phase, years in PHASES.items():
        rows = sum(blocks[y][0] for y in years)
        tables = sum(blocks[y][1] for y in years)
        results[phase] = {
            mode: aggregate(main[phase][mode], rows[s], tables[s])
            for s, mode in enumerate(e.c.MODES)
        }
    e.a.save(e.HERE / "bridge.json", results)


if __name__ == "__main__":
    run()
