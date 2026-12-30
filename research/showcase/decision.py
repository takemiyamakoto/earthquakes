"""Apply PLAN.md without tuning. Independently cross-check the serialized evidence."""

import datetime as dt
import json
import math
from pathlib import Path
import statistics

HERE = Path(__file__).resolve().parent
RESULTS = HERE / "results"
PERIODS = {
    "warmup": (2000, 2002),
    "dev": (2004, 2012),
    "replay": (2014, 2024),
    "extension": (2026, 2026),
}
HORIZONS = [1, 7, 30]


def read(name):
    return json.loads((RESULTS / name).read_text())


def save(name, record):
    p = RESULTS / name
    text = json.dumps(record, allow_nan=False, indent=2) + "\n"
    if p.exists() and p.read_text() != text:
        raise ValueError(f"Recomputation disagrees with {name}")
    if not p.exists():
        p.write_text(text)


def close(a, b, eps=1e-7):
    if not math.isclose(a, b, rel_tol=eps, abs_tol=eps):
        raise ValueError(f"Mismatch {a} v {b}")


def verify(phase, h, chosen):
    scores = read(f"scores-{phase}-{h}.json")
    issues = read(f"issues-{phase}-{h}.json")
    assert scores["days"] == h and scores["period"] == phase and scores["candidate"] == chosen
    first, through = PERIODS[phase]
    days = []
    events = 0
    for y in range(first, through + 1, 2):
        dates = (dt.date(y, 1, 1), dt.date(y + 2, 1, 1) if y < 2026 else dt.date(2026, 12, 22))
        n = (dates[1] - dates[0]).days // h
        days.extend((dates[0] - dt.date(1970, 1, 1)).days + h * i for i in range(n))
        events += read(f"checks/{y}-{h}.json")["events"]
    assert [i[0] for i in issues] == days
    assert len(issues) == scores["issues"]
    assert events == sum(i[1] for i in issues)
    models = scores["models"]
    for name, s in models.items():
        counts = s["counts"]
        cells = counts["cells"]
        assert cells == 130392 * len(days)
        assert counts["events"] == s["hit"] + s["miss"] == events
        assert counts["events"] - counts["repeats"] == s["occupiedHit"] + s["occupiedMiss"]
        close(counts["event_log"], counts["first_log"] + counts["repeat_log"])
        close(s["score"], counts["event_log"] - counts["expected"])
        assert 0 <= s["brier"] <= 1 and 0 <= s["brierPoisson"] <= 1
        for key in ("bands", "poissonBands"):
            assert sum(b["cells"] for b in s[key]) == cells
            assert sum(b["occupied"] for b in s[key]) == events - counts["repeats"]
            for b, lo, hi in zip(s[key], scores["edges"], scores["edges"][1:]):
                if b["cells"]:
                    assert lo - 1e-10 <= b["expected"] / b["cells"] <= hi + 1e-10
        close(
            s["calibration"],
            sum(abs(b["expected"] - b["occupied"]) for b in s["bands"])
            / (events - counts["repeats"]),
        )
        for parts in (
            scores["years"].values(),
            scores["longitudeQuadrants"],
            [scores["groups"][k] for k in ("active", "quiet")],
        ):
            assert events == sum(a["events"] for a in parts)
            close(s["score"], sum(a[name]["score"] for a in parts))
    for key, s in scores["pairs"].items():
        u, v = key.split(" over ")
        close(s["gain"], (models[u]["score"] - models[v]["score"]) / events)
    for key, i in [("candidate over Soon", 2), ("Outlook over ETAS", 4)]:
        close(scores["pairs"][key]["gain"], sum(d[i] for d in issues) / events)
    for name, v in scores["trials"].items():
        close(v["gain"], (v["score"] - models["Soon"]["score"]) / events)
        close(v["candidateOver"], (models["candidate"]["score"] - v["score"]) / events)
    for k in ("score", "brier", "expected"):
        record = models["candidate"]["counts"] if k == "expected" else models["candidate"]
        close(scores["trials"][chosen][k], record[k], 1e-9)
    return scores


def judge(replay):
    s = replay[1]
    a = s["models"]["candidate"]
    b = s["models"]["Soon"]
    g = s["pairs"]["candidate over Soon"]
    matched = "-history" if s["candidate"] == "history" else ""
    daily = dict(
        gain=g["gain"],
        lower=g["interval"][0],
        positiveYears=sum(t["candidate"]["overSoon"] > 0 for t in s["years"].values()),
        positiveSectors=sum(t["candidate"]["overSoon"] > 0 for t in s["longitudeQuadrants"]),
        withoutLargest=g["withoutLargest"],
        relativeCountError=a["counts"]["expected"] / a["counts"]["events"] - 1,
        relativeBrierChange=a["brier"] / b["brier"] - 1,
        extraCalibrationError=a["calibration"] - b["calibration"],
        vsRidgeLower=s["trials"]["ridge" + matched]["candidateOverRange"][0],
        vsBoostLower=s["trials"]["boost" + matched]["candidateOverRange"][0],
    )
    gains = {h: t["pairs"]["candidate over Soon"]["gain"] for h, t in replay.items()}
    checks = dict(
        gain=daily["gain"] >= 0.005,
        lower=daily["lower"] > 0,
        positiveYears=daily["positiveYears"] >= 8,
        positiveSectors=daily["positiveSectors"] >= 3,
        withoutLargest=daily["withoutLargest"] > 0,
        weekly=gains[7] >= 0,
        monthly=gains[30] >= -0.005,
        expected=abs(a["counts"]["expected"] - a["counts"]["events"])
        <= 0.05 * a["counts"]["events"],
        brier=a["brier"] <= 1.002 * b["brier"],
        calibration=a["calibration"] <= b["calibration"] + 0.02,
    )
    specific = daily["vsRidgeLower"] > 0 and daily["vsBoostLower"] > 0
    return dict(
        candidate=s["candidate"],
        period="2014–2025",
        status="exploratory",
        daily=daily,
        gains=gains,
        checks=checks,
        passed=all(checks.values()),
        beatsMatchedControls=specific,
        makotoWin=specific and all(checks.values()),
    )


def history(scores):
    name = scores["candidate"]
    reps = [scores["trials"][n]["gain"] for n in [name, name + "-1731", name + "-2731"]]
    return dict(
        gains=reps,
        mean=statistics.mean(reps),
        sampleSD=statistics.stdev(reps),
        signsAgree=min(reps) > 0 or max(reps) < 0,
    )


def main():
    chosen = read("choice.json")["chosen"]
    reports = {p: {h: verify(p, h, chosen) for h in HORIZONS} for p in PERIODS}
    dev = read("development.json")
    for block in dev["development"]:
        for name, v in block["gains"].items():
            close(reports["dev"][block["days"]]["trials"][name]["gain"], v)
    for j, h in enumerate(HORIZONS):
        old = read(f"archive-{h}.json")
        counts = [reports[p][h]["models"]["Soon"]["counts"]["events"] for p in PERIODS]
        assert [sum(counts[:2]), *counts[2:]] == [
            r["recorded"] for r in old if r["draw"] == "new cells"
        ]
        assert sum(counts) == [48427, 48271, 47701][j]
    result = judge(reports["replay"])
    result["seeds"] = {
        p: {h: history(s) for h, s in table.items()}
        for p, table in reports.items()
        if p != "warmup"
    }
    result["extension"] = {
        h: s["pairs"]["candidate over Soon"] for h, s in reports["extension"].items()
    }
    save("verdict.json", result)
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    main()
