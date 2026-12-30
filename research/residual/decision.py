"""Evaluate the original practical thresholds and contribution tests."""

import json
from study import CHOICE, H, OUT, put, read, seal


def assess(a, week, month):
    name = a["chosen"]
    if name != week["chosen"] or name != month["chosen"]:
        raise ValueError("Only one method across horizons")
    gain = a["gains"][name]
    pre, post = a["Soon"], a["forecast"]
    count_error = post["counts"]["expected"] / post["counts"]["events"] - 1
    brier = post["brier"] / pre["brier"] - 1
    calibration = post["calibration"] - pre["calibration"]
    years = sum(v[name] > 0 for v in a["years"].values())
    sectors = sum(v[name] > 0 for v in a["sectors"])
    if len(a["years"]) != 12 or len(a["sectors"]) != 4:
        raise ValueError("Wrong population")
    gates = {
        "daily": gain["gain"] >= 0.005,
        "lower": gain["range"][0] > 0,
        "years": years >= 8,
        "sectors": sectors >= 3,
        "withoutLargest": gain["withoutLargest"] > 0,
        "weekly": week["gains"][name]["gain"] >= 0,
        "monthly": month["gains"][name]["gain"] >= -0.005,
        "expected": abs(count_error) <= 0.05,
        "brier": brier <= 0.002,
        "calibration": calibration <= 0.02,
    }
    suffix = "-local" if name.endswith("-local") else ""
    controls = {key: a["gains"][key + suffix] for key in ("ridge", "cart")}
    credit = all(v["pairedRange"][0] > 0 for v in controls.values())
    useful = all(gates.values())
    return dict(
        status="exploratory",
        chosen=name,
        daily=gain,
        positiveYears=years,
        positiveSectors=sectors,
        countError=count_error,
        relativeBrierChange=brier,
        calibrationChange=calibration,
        gates=gates,
        passesSoon=useful,
        beatsBothControls=credit,
        passesBoth=credit and useful,
        matched=controls,
    )


def verdict():
    seal()
    files = {}
    for phase in ["dev", "replay", "extension"]:
        name = read(CHOICE)["chosen"]
        for h in H:
            s = read(OUT / f"scores-{phase}-{h}.json")
            assert s["chosen"] == name
            files[(phase, h)] = s
            n = s["Soon"]["counts"]["events"]
            raw = s["forecast"]["score"] - s["Soon"]["score"]
            g = s["gains"][name]["gain"]
            assert abs(g * n - raw) < 1e-4
            assert (
                abs(g * n - sum(v[2] for v in read(OUT / f"issues-{phase}-{h}.json")))
                < 1e-5
            )
            assert (
                abs(
                    g
                    - s["gains"][name + "-active-only"]["gain"]
                    - s["gains"][name + "-background-only"]["gain"]
                )
                < 1e-9
            )
            for records in [s["years"].values(), s["sectors"]]:
                assert sum(y["events"] for y in records) == n
                assert abs(sum(y["events"] * y[name] for y in records) / n - g) < 1e-8
            independent = read(OUT / f"independent-{phase}.json")
            for variant in [name, "ridge", "cart", "deep", "geometry"]:
                assert (
                    abs(
                        s["gains"][variant]["gain"] * n
                        - sum(
                            v["gains"][variant]
                            for v in independent["blocks"]
                            if v["days"] == h
                        )
                    )
                    < 1e-5
                )
    result = assess(*(files["replay", h] for h in H))
    result["byPeriod"] = {
        p: {str(h): files[p, h]["gains"][name] for h in H}
        for p in ["dev", "replay", "extension"]
    }
    return result


if __name__ == "__main__":
    r = verdict()
    put(OUT / "verdict.json", r)
    print(json.dumps(r, indent=2))
