"""Read-only, standard-library verification of the compact release."""

import hashlib
import json
import math
from pathlib import Path

HERE = Path(__file__).resolve().parent
RESULTS = HERE / "results"
CORRECTED = RESULTS / "corrected"
REFERENCE = "separate-makoto"


def unique(pairs):
    result = dict(pairs)
    assert len(result) == len(pairs)
    return result


def load(path):
    return json.loads(path.read_bytes(), object_pairs_hook=unique)


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def close(a, b):
    assert math.isclose(a, b, abs_tol=1.0e-11, rel_tol=1.0e-11), (a, b)


def check_summary(before, row, attr):
    assert row["local"] == before["local"]
    assert len(row["gains"]) == len(row["expected"]) == 19
    assert set(row["gains"]) == set(row["expected"])
    assert row["cells"] == 130392 * row["issues"]
    assert row["events"] == sum(v["events"] for v in row["years"].values())
    assert max(row["errors"]) < 1.0e-9
    for key, g in row["gains"].items():
        if key in before["gains"]:
            close(g, before["gains"][key])
        close(
            g, sum(v["events"] * v[key] for v in row["years"].values()) / row["events"]
        )
    close(row["expected"]["local-makoto"], row["expected"][REFERENCE])
    for k in ("ridge", "cart", "makoto"):
        assert "upstream-direct-" + k in row["gains"] and "direct-" + k in row["gains"]
    for mode in ("direct", "local"):
        key = mode + "-makoto"
        data = row[mode]
        assert len(data["comparisons"]) == 9
        for ref, pair in data["comparisons"].items():
            close(row["gains"][key] - row["gains"][ref], pair["delta"])
            wins = sum(v[key] > v[ref] for v in row["years"].values())
            assert wins == pair["yearsWon"]
        close(
            sum(data["changes"].values()) / row["events"],
            data["comparisons"][REFERENCE]["delta"],
        )
    for ref, v in attr.items():
        close(sum(v.values()), row["local"]["comparisons"][ref]["delta"])


def verify():
    for line in (HERE / "SHA256SUMS").read_text().splitlines():
        expected, name = line.split(maxsplit=1)
        assert digest(HERE / name) == expected, name
    state = load(RESULTS / "choice.json")["state"]
    for name, expected in state["sha256"].items():
        path = Path(name)
        if path.parts[:3] == ("research", "makoto-first", "adaptive"):
            assert digest(HERE / Path(*path.parts[3:])) == expected, name
    selection = load(CORRECTED / "selection.json")
    assert selection["choice"] == state["selection"]["choice"] == "local"
    attr = load(RESULTS / "attribution.json")
    comparisons = 0
    for phase in ("dev", "replay", "extension"):
        old = load(RESULTS / (phase + ".json"))
        data = load(CORRECTED / (phase + ".json"))
        for s in ("revised", "delayed"):
            for h in ("1", "7", "30"):
                check_summary(old[s][h], data[s][h], attr[phase][s][h])
                comparisons += 18
        if phase == "dev":
            for m in ("direct", "local"):
                worst = min(
                    v[m]["comparisons"][REFERENCE]["delta"]
                    for u in data.values()
                    for v in u.values()
                )
                close(worst, selection["worst"][m])
            assert selection["worst"]["local"] >= selection["worst"]["direct"]
    assert load(CORRECTED / "decision.json") == load(RESULTS / "decision.json")
    print(
        "Checked hashes, seals, all 19 labels and", comparisons, "paired differences."
    )


if __name__ == "__main__":
    verify()
