"""Portable checks for sequence scores, all comparisons and selection."""

from pathlib import Path
import hashlib
import json
import math

HOME = Path(__file__).resolve().parent
OUT = HOME / "results"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def distinct(pairs):
    record = dict(pairs)
    assert len(record) == len(pairs)
    return record


def read(name):
    return json.loads((OUT / f"{name}.json").read_text(), object_pairs_hook=distinct)


def close(a, b):
    assert math.isclose(a, b, abs_tol=1.0e-9, rel_tol=1.0e-11), (a, b)


def verify():
    lines = (HOME / "SHA256SUMS").read_text().splitlines()
    for line in lines:
        expected, rel = line.split(maxsplit=1)
        assert digest(HOME / rel) == expected, rel
    state = read("choice")["state"]
    for name, d in state["sha256"].items():
        parts = Path(name).parts
        if parts[:3] == ("research", "makoto-local", "sequence"):
            assert digest(HOME / Path(*parts[3:])) == d, name
    for name in ("COVERAGE", "PLAN"):
        assert (
            digest(HOME / f"{name}.md")
            == (HOME / f"{name}.sha256").read_text().split()[0]
        )
    for y in range(2012, 2027, 2):
        model = read(f"model-{y}")
        assert model["year"] == y and model["through"] == y - 1
        assert (
            len(model["history"]["rules"]) == 7 and len(model["current"]["rules"]) == 2
        )
    dev = read("dev")
    choices = state["selection"]
    for strength, values in choices["gains"].items():
        for i, value in enumerate(values):
            row = dev[("revised", "delayed")[i % 2]][("1", "7", "30")[i // 2]][
                "methods"
            ]
            close(
                value,
                row[f"sequence-{strength}-makoto"]["gain"] - row["halfMakoto"]["gain"],
            )
    assert choices["choice"] == "half"
    assert min(choices["gains"]["half"]) >= min(choices["gains"]["full"])
    coverage = read("coverage")
    pairs = 0
    for phase in ("dev", "replay", "extension"):
        data = read(phase)
        for scenario in ("revised", "delayed"):
            for h in ("1", "7", "30"):
                row = data[scenario][h]
                hit = coverage[phase][scenario][h]
                assert hit["events"] == row["events"]
                assert hit["occupied"] == row["occupied"]
                assert hit["maximumError"] < 1.0e-8
                assert row["cells"] == 130392 * row["issues"]
                assert hit["areaCells"] == 6520
                target = row["target"]
                assert target == "sequence-half-makoto"
                all_models = row["methods"]
                assert len(all_models) == 19
                n = row["events"]
                for name, m in all_models.items():
                    pairs += 1
                    close(m["gain"] * n, m["score"] - all_models["Soon"]["score"])
                    close(
                        m["gain"] * n,
                        m["first"]
                        + m["repeat"]
                        + all_models["Soon"]["expected"]
                        - m["expected"],
                    )
                    close(m["difference"], all_models[target]["gain"] - m["gain"])
                    for blocks in (row["years"].values(), row["windows"]):
                        assert sum(v["events"] for v in blocks) == n
                        close(m["gain"] * n, sum(v["events"] * v[name] for v in blocks))
                    assert m["yearsWon"] == sum(
                        v[target] > v[name] for v in row["years"].values()
                    )
                for m in hit["methods"].values():
                    assert m["hits"] + m["misses"] == n
                    assert m["occupiedHits"] + m["occupiedMisses"] == row["occupied"]
                    close(m["share"], m["hits"] / n)
                    close(m["difference"], hit["methods"][target]["share"] - m["share"])
    main = read("replay")
    ext = read("extension")
    verdict = read("verdict")
    for key, v in verdict["checks"].items():
        scenario, h = key.split("-")
        a = main[scenario][h]["methods"]
        b = ext[scenario][h]["methods"]

        def accepted(name):
            return (
                a[name]["regionQuarter"][0] > 0
                and a[name]["window"][0] > 0
                and b[name]["difference"] > 0
            )

        controls = (
            "Soon",
            "halfMakoto",
            "oldMakoto",
            "adaptiveRegional",
            "sequence-half-ridge",
            "sequence-half-cart",
        )
        assert [k for k in controls if not accepted(k)] == v["failed"]
        assert v["history"] == accepted("sequence-half-noHistory")
    assert verdict["passed"] == all(not v["failed"] for v in verdict["checks"].values())
    print(
        len(lines),
        "hashes checked,",
        pairs,
        "paired scores checked, all coverage totals and decision reproduced.",
    )


if __name__ == "__main__":
    verify()
