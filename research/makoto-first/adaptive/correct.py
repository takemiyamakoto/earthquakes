"""Recover unique reporting labels without altering any locked input or fitted model."""

import sys
import numpy as np
import records as r
import policy
import run
import report
import lock


def names():
    # Change ONLY the names used for output and positional pairing.
    # Preserve original keys in report.ORIG for read-only upstream checks.
    original = tuple(
        "upstream-" + name if name.startswith("direct-") else name
        for name in report.ORIG
    )
    columns = (*original, *run.ALL)
    assert len(columns) == len(set(columns))
    assert set(report.ORIG).intersection(run.ALL) == {
        f"direct-{k}" for k in ("makoto", "cart", "ridge")
    }
    return columns


def validate(data, old, h, s):
    for field in ("gains", "expected"):
        assert len(data[field]) == len(report.NAMES)
        for key, v in old[field].items():
            assert data[field][key] == v
    assert data["local"] == old["local"]
    assert data["years"].keys() == old["years"].keys()
    for y, row in data["years"].items():
        assert len(row) == len(report.NAMES) + 1
        assert all(row[k] == v for k, v in old["years"][y].items())
    for mode in run.MODES:
        actual = data[mode]
        for key, contrast in actual["comparisons"].items():
            assert key in data["gains"]
            delta = data["gains"][mode + "-makoto"] - data["gains"][key]
            assert abs(contrast["delta"] - delta) < 1.0e-13
            wins = sum(v[mode + "-makoto"] > v[key] for v in data["years"].values())
            assert contrast["yearsWon"] == wins
        changes = actual["changes"]
        ref = actual["comparisons"][report.PRIOR]
        assert abs(sum(changes.values()) / data["events"] - ref["delta"]) < 1.0e-12
        expected = data["expected"]
        assert (
            abs(
                expected[report.PRIOR]
                - expected[mode + "-makoto"]
                - changes["exposure"]
            )
            < 1.0e-8
        )


def audit_changes(phase, data):
    totals = {}
    for y in r.PHASES[phase]:
        grid = policy.grids(r.c.read(policy.modelpath(y)))["makoto"]
        for h in r.H:
            for s, name in enumerate(r.SCENARIOS):
                rows = r.get(h, y, s)
                n = rows["y"].astype(float)
                m = rows["mass"].copy()
                ratio = np.exp(policy.logmove(rows, grid))
                idx = rows["day"].astype(int) * r.NR + rows["region"]
                local = run.conserve(m, ratio, idx)[0]
                for mode, u in zip(run.MODES, (ratio, local), strict=True):
                    key = (name, h, mode)
                    pos = n > 0
                    repeated = n > 1
                    first = np.log(u[pos]).sum()
                    extra = (n[repeated] - 1) @ np.log(u[repeated])
                    exposure = m.sum() - (m * u).sum()
                    totals[key] = totals.get(key, 0) + np.array(
                        [first, extra, exposure]
                    )
    for (name, h, mode), v in totals.items():
        changes = data[name][str(h)][mode]["changes"]
        np.testing.assert_allclose(
            v,
            [changes[k] for k in ("first", "repeat", "exposure")],
            rtol=0,
            atol=1.0e-8,
        )


def corrected(phase):
    report.NAMES = names()
    old = r.c.read(r.OUT / f"{phase}.json")
    data = {}
    for s, name in enumerate(r.SCENARIOS):
        data[name] = {}
        for h in r.H:
            new = report.collect(phase, h, s)
            validate(new, old[name][str(h)], h, s)
            data[name][str(h)] = new
    audit_changes(phase, data)
    chosen = r.c.read(r.LOCK)["state"]["selection"]
    dest = r.OUT / "corrected"
    if phase == "dev":
        choice = report.select(data)
        assert choice["choice"] == chosen["choice"] == "local"
        assert choice["worst"]["local"] == chosen["worst"]["local"]
        r.c.save(dest / "selection.json", choice)
        print(choice, flush=True)
    elif phase == "extension":
        verdict = report.decision(
            chosen["choice"], r.c.read(dest / "replay.json"), data
        )
        assert verdict == r.c.read(r.OUT / "decision.json")
        r.c.save(dest / "decision.json", verdict)
    r.c.save(dest / f"{phase}.json", data)
    print("verified", phase, len(report.NAMES), "distinct labels", flush=True)


if __name__ == "__main__":
    lock.check()
    assert (
        r.c.digest(r.HERE / "LABELS.md")
        == (r.HERE / "LABELS.sha256").read_text().split()[0]
    )
    for phase in sys.argv[1:] or r.PHASES:
        corrected(phase)
