"""Run after both historical phases, using their read-only local replay records."""

from pathlib import Path
import json
import os
import sys

sys.dont_write_bytecode = True
for var in (
    "VECLIB_MAXIMUM_THREADS",
    "OPENBLAS_NUM_THREADS",
    "OMP_NUM_THREADS",
    "MKL_NUM_THREADS",
):
    os.environ[var] = "1"


def run():
    import numpy as np
    import clock_check
    import review
    import predictions
    import geometry_check as g
    import metrics
    from geometry_check import require

    inputs = review.sources()
    sys.path.insert(0, str(g.MAIN))
    import seal
    import origins as o
    import neighbors
    import allocation
    import learn_place as learner
    import score_place as scorer

    for module in (seal, o, neighbors, allocation, learner, scorer):
        require(Path(module.__file__).resolve().parent == g.MAIN, module.__name__)
    seal.verify()
    region = metrics.region_ids()
    np.testing.assert_array_equal(o.t.r.REGION, region)
    require(scorer.NEW == ("sequence", *predictions.MODELS), "Model order")
    require(scorer.LIMITS == metrics.BUDGETS, "Area budgets")
    np.testing.assert_array_equal(allocation.CUTS, metrics.CUTS)
    full_catalog, _ = g.inputs()
    detail = {}
    cases = []
    for y in (2014, 2026):
        issue = int(g.day(y))
        links = []
        for scenario in range(2):
            edges, _, stats = g.geometry(y, scenario, neighbors)
            links.append(edges)
            detail[f"{y}-{scenario}"] = stats
        model = json.loads(learner.modelpath(y).read_bytes())
        require(model["through"] == y - 1 and model["year"] == y, "Fit period")
        steady, _ = o.t.o.state(o.t.o.previous.load(y))
        table = allocation.table_for(y)
        prefix = {key: x[x[:, 0] < issue] for key, x in table.items()}
        for h in (1, 7, 30):
            d, _, n, modes = next(o.frames(h, y))
            require(d["t"] == issue and d["ends"] == issue + h, "Issue metadata")
            observed = g.labels(full_catalog, issue, h)
            np.testing.assert_array_equal(n, observed)
            with np.load(scorer.path(h, y)) as tape:
                require(tape["days"][0] == issue, "First replay entry")
                daily, opening, support = (
                    tape["daily"][:, 0],
                    tape["opening"],
                    tape["support"][:, 0],
                )
            for s, full in enumerate(modes):
                rows = allocation.headings(full, h, s, issue, table, steady)
                past = allocation.headings(full, h, s, issue, prefix, steady)
                np.testing.assert_array_equal(rows, past)
                require((rows["n"] == 0).all(), "Premature labeling")
                rows["n"] = observed[rows["cell"]]
                cells, predicted, target, hazard, calc = predictions.forecast(
                    model, rows, links[s], issue, h, steady, full, learner
                )
                base = full["sequence"]
                expected_support = [
                    len(cells),
                    calc["groups"],
                    observed[cells].sum(),
                    np.count_nonzero(observed[cells]),
                    base[cells].sum(),
                    np.count_nonzero(rows["x"][:, 10]),
                    np.count_nonzero(rows["x"][:, 11]),
                ]
                np.testing.assert_array_equal(
                    np.delete(expected_support, 4), np.delete(support[s], 4)
                )
                g.error(expected_support[4], support[s, 4], 1e-9)
                scores = metrics.verify_grid(
                    cells,
                    predicted,
                    target,
                    base,
                    hazard,
                    observed,
                    region,
                    daily[s],
                    opening[s],
                    scorer,
                )
                cases.append(
                    dict(
                        year=y,
                        horizon=h,
                        mode=s,
                        events=int(observed.sum()),
                        assignedEvents=int(observed[cells].sum()),
                        **calc,
                        **scores,
                    )
                )
                print(y, h, s, "matched", flush=True)
        del prefix, table

    report = dict(
        inputs=inputs,
        models=list(scorer.NEW),
        cells=g.N,
        geometry=detail,
        issues=cases,
        clock=clock_check.compare(),
    )
    review.validate(report)
    path = Path(__file__).with_name("verified.json")
    if path.exists():
        archived = json.loads(path.read_bytes())
        review.validate(archived)
        require(
            review.discrete(archived) == review.discrete(report),
            "Different archived audit",
        )
        print("Replay agrees with the archived audit within tolerances.")
    else:
        with path.open("x") as out:
            json.dump(report, out, allow_nan=False, indent=2)
            out.write("\n")
    print(review.summary(report))


if __name__ == "__main__":
    run()
