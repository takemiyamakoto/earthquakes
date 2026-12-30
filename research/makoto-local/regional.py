"""Paired yearly contrasts against the previous regional and unrestricted fits."""

import json
from pathlib import Path

HERE = Path(__file__).resolve().parent


def compare():
    records = {}
    for phase in ("replay", "extension"):
        source = json.loads(
            (
                HERE.parent / f"makoto-first/adaptive/results/corrected/{phase}.json"
            ).read_bytes()
        )
        tested = json.loads((HERE / f"results/{phase}.json").read_bytes())
        records[phase] = {}
        for h, scenarios in tested.items():
            records[phase][h] = {}
            for mode, data in scenarios.items():
                parent = source[mode][h]
                if not all(data[k] == parent[k] for k in ("issues", "cells", "events")):
                    raise ValueError("Sample mismatch")
                keys = list(data["methods"])
                parts = {}
                for ref in ("local-makoto", "direct-makoto"):
                    delta = data["methods"]["halfMakoto"]["gain"] - parent["gains"][ref]
                    yearly = {}
                    for year, group in data["years"].items():
                        prev = parent["years"][year]
                        if (
                            group["events"] != prev["events"]
                            or abs(
                                group["gains"][keys.index("oldMakoto")]
                                - prev["separate-makoto"]
                            )
                            > 1e-9
                        ):
                            raise ValueError((year, group["events"]))
                        yearly[year] = (
                            group["gains"][keys.index("halfMakoto")] - prev[ref]
                        )
                    if (
                        abs(
                            sum(yearly[y] * data["years"][y]["events"] for y in yearly)
                            / data["events"]
                            - delta
                        )
                        > 1e-10
                    ):
                        raise ValueError("Year weights")
                    parts[ref] = dict(
                        previous=parent["gains"][ref],
                        change=delta,
                        yearsWon=sum(j > 0 for j in yearly.values()),
                        years=yearly,
                    )
                records[phase][h][mode] = parts
                print(
                    phase,
                    h,
                    mode,
                    round(parts["local-makoto"]["change"], 6),
                    parts["local-makoto"]["yearsWon"],
                )
    return records


if __name__ == "__main__":
    data = compare()
    target = HERE / "results/compare-regional.json"
    if target.exists():
        if data != json.loads(target.read_bytes()):
            raise ValueError("Regional comparisons changed")
    else:
        with target.open("x") as f:
            json.dump(data, f, indent=2)
