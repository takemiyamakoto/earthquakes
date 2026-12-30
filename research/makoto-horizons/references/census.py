"""Read-only census of earlier M5+ count replays and their saved score tapes."""

from datetime import date
import hashlib
import json
import math
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CACHE = ROOT / ".cache/reliability-next/v1"
PHASES = {
    "dev": range(2004, 2014, 2),
    "replay": range(2014, 2026, 2),
    "extension": [2026],
}
N = 130392
MODES = ("revised", "delayed")
METHODS = {
    "ridge": "ridge",
    "cart": "cart",
    "selected": "mix",
    "oldRidge": "residual.ridge",
    "oldCart": "residual.cart",
    "oldDeep": "residual.deep",
}
MAIN = {
    "Soon",
    "ETAS",
    "Outlook",
    "flat",
    "Next",
    "steady",
    "showcase.history",
    "showcase.ridge-history",
    "showcase.ridge",
    "showcase.boost",
    "showcase.boost-history",
    "showcase.physical",
    "showcase.affine",
    "showcase.affine-history",
    "residual.tree",
    "residual.geometry",
    "transfer.transfer",
    "transfer.tree",
    "transfer.linear",
    *METHODS.values(),
}


def check(flag, detail):
    if not flag:
        raise ValueError(detail)


def close(actual, expected, tol=1e-8):
    check(
        math.isclose(actual, expected, abs_tol=tol, rel_tol=0.0),
        (actual, expected, tol),
    )


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def read_source(path, registry):
    study, name = path.split("/", 1)
    root = ROOT / "research" / study
    manifest = root / "SHA256SUMS"
    registry[str(manifest.relative_to(ROOT))] = digest(manifest)
    expected = {
        line.split("  ", 1)[1]: line.split("  ", 1)[0]
        for line in manifest.read_text().splitlines()
    }
    f = root / name
    actual = digest(f)
    check(actual == expected[name], path)
    registry[str(f.relative_to(ROOT))] = actual
    return json.loads(f.read_bytes())


def issue_days(h, year):
    start = date(year, 1, 1)
    stop = min(date(year + 2, 1, 1), date(2026, 12, 22))
    t0 = (start - date(1970, 1, 1)).days
    return np.arange((stop - start).days // h) * h + t0


def split_scores(raw):
    """Columns give worldwide count gain and within-issue placement by model."""
    n, base = raw[:, :2].T
    alt = raw[:, 4::3]
    check(np.all(base > 0) and np.all(alt > 0), "nonpositive rate")
    total = n[:, None] * np.log(alt / base[:, None]) + base[:, None] - alt
    gain = raw[:, 5::3] + raw[:, 6::3] + base[:, None] - alt
    return total, gain - total


def tapes(phase, h, registry):
    data = []
    for year in PHASES[phase]:
        f = CACHE / f"scores-{h}-{year}.npz"
        registry[str(f.relative_to(ROOT))] = digest(f)
        with np.load(f, allow_pickle=False) as tape:
            raw = tape["raw"]
            times = issue_days(h, year)
            check(raw.shape == (2, len(times), 22), year)
            np.testing.assert_array_equal(times, tape["t"])
            np.testing.assert_array_equal(raw[0, :, :4], raw[1, :, :4])
            for i in range(2):
                total, loc = split_scores(raw[i])
                np.testing.assert_allclose(
                    total + loc, tape["gains"][i], rtol=0, atol=1e-7
                )
            data.append(raw)
    return data


def validate_counts(model, p):
    c = model["counts"]
    check(
        (c["cells"], c["events"], c["events"] - c["repeats"])
        == (p["cellIssues"], p["events"], p["occupied"]),
        "changed exposure or outcome",
    )
    check(sum(b["cells"] for b in model["bands"]) == p["cellIssues"], "band exposure")
    check(sum(b["occupied"] for b in model["bands"]) == p["occupied"], "band occupancy")
    check(model["miss"] + model["hit"] == p["events"], "event capture")
    check(model["occupiedMiss"] + model["occupiedHit"] == p["occupied"], "cell capture")
    close(c["first_log"] + c["repeat_log"] - c["expected"], model["score"], 1e-5)
    return c


def compare(source, base, p):
    c = validate_counts(source, p)
    original = base["counts"]
    return dict(
        gain=(source["score"] - base["score"]) / p["events"],
        score=source["score"],
        expected=c["expected"],
        first=c["first_log"] - original["first_log"],
        repeat=c["repeat_log"] - original["repeat_log"],
        brier=1e6 * source["brier"],
        bandError=source["calibration"],
        misses=source["miss"],
        occupiedMisses=source["occupiedMiss"],
    )


def pack(original, residual, p, scenario):
    """Common upstream forecasts, showcase and residual studies."""
    h = original["days"]
    check(
        original["topCells"] == 6520 and original["issues"] == p["issues"],
        "area or schedule",
    )
    check(
        original["candidate"] == "history" and residual["chosen"] == "deep",
        "changed selection",
    )
    base = original["models"]["Soon"]
    other = compare(residual["Soon"], base, p)
    close(other["gain"], 0.0)
    close(other["expected"], p["expectedSoon"], 1e-5)
    close(other["score"], p["scoreSoon"], 1e-5)
    close(other["brier"], p["probabilities"]["Soon"]["brier"], 1e-6)
    close(other["bandError"], p["probabilities"]["Soon"]["error"])
    models = {}
    for k, v in original["models"].items():
        if k in ("candidate", "delayed"):
            if k != ("candidate" if scenario == "revised" else "delayed"):
                continue
            key = "showcase.history"
        else:
            key = k
        entry = compare(v, base, p)
        if k in ("candidate", "delayed"):
            pair = original["pairs"][f"{k} over Soon"]
            close(entry["gain"], pair["gain"])
            entry["regionRange"] = pair["interval"]
        if k in ("ETAS", "Next", "Outlook"):
            pair = original["pairs"][f"Soon over {k}"]
            close(entry["gain"], -pair["gain"])
            entry["regionRange"] = [-pair["interval"][1], -pair["interval"][0]]
        models[key] = entry
    check(("flat" in models) == (h == 1), "daily flat availability")
    n = p["events"]
    z = p["occupied"]
    if scenario == "revised":
        for k, d in original["trials"].items():
            if k == "history":
                close(models["showcase.history"]["gain"], d["gain"])
                continue
            models["showcase." + k] = dict(
                gain=d["gain"],
                score=d["score"],
                expected=d["expected"],
                first=z * d["firstLog"],
                repeat=(n - z) * d["repeatLog"],
                brier=d["brier"] * 1e6,
                regionRange=d["interval"],
            )
        for k, d in residual["gains"].items():
            if k == "deep-delayed":
                continue
            models["residual." + k] = dict(gain=d["gain"], regionRange=d["range"])
        deep = compare(residual["forecast"], base, p)
        close(models["residual.deep"]["gain"], deep["gain"])
        models["residual.deep"].update(deep)
    else:
        d = residual["gains"]["deep-delayed"]
        models["residual.deep"] = dict(
            gain=d["gain"], regionRange=d["range"], brier=residual["delayedBrier"] * 1e6
        )
    return models


def latest(p, data, models):
    raw = np.concatenate(data)
    n = p["events"]
    check(tuple(raw[:, [0, 2]].sum(0)) == (n, p["occupied"]), "tape observations")
    check(len(raw) == p["issues"] and N * len(raw) == p["cellIssues"], "tape census")
    close(raw[:, 1].sum(), p["expectedSoon"], 1e-5)
    close(raw[:, 3].sum() - raw[:, 1].sum(), p["scoreSoon"], 1e-5)
    totals, locations = split_scores(raw)
    windows = [split_scores(a) for a in data]
    for j, (name, key) in enumerate(METHODS.items()):
        d = p["methods"][name]
        if key in models:
            close(models[key]["gain"], d["gain"])
        total = totals[:, j].sum()
        placement = locations[:, j].sum()
        close((total + placement) / n, d["gain"])
        for k, column in enumerate(("expected", "firstLog", "repeatLog")):
            close(raw[:, 4 + 3 * j + k].sum(), d[column], 1e-5)
        window_splits = [
            [float(v[:, j].sum() / r[:, 0].sum()) for v in pair]
            for r, pair in zip(data, windows, strict=True)
        ]
        for pair, block in zip(window_splits, p["windows"].values(), strict=True):
            close(sum(pair), block[name])
        item = models.setdefault(key, {})
        item.update(
            gain=d["gain"],
            score=d["score"],
            expected=d["expected"],
            first=d["firstLog"],
            repeat=d["repeatLog"],
            totalGain=total / n,
            placementGain=placement / n,
            windowComponents=window_splits,
            positiveYears=sum(year[name] > 0 for year in p["years"].values()),
            regionRange=d["regionRange"],
            windowRange=d["windowRange"],
            mixMinusRange=d["pairedRange"],
            omitOne=d["withoutLargest"],
            omitTen=d["withoutTen"],
        )
        if name in p["probabilities"]:
            q = p["probabilities"][name]
            item.update(brier=q["brier"], bandError=q["error"], log=q["log"])
    for k, v in p["variants"].items():
        key = "mix" if k == "mixed" else k
        item = models.setdefault(key, dict(gain=v["gain"]))
        close(item["gain"], v["gain"])
        item.update(fixed=v["fixed"], dynamic=v["dynamic"])
    q = p["probabilities"]["original"]
    models["mix"]["previousConversion"] = dict(
        brier=q["brier"], bandError=q["error"], log=q["log"]
    )


def daily(phase, scenario, models, p, transfer, capture, cal):
    transfer = transfer[scenario]
    check(transfer["events"] == p["events"], "transfer counts")
    for k, v in transfer["gains"].items():
        key = {
            "originalRidge": "residual.ridge",
            "originalCart": "residual.cart",
            "originalDeep": "residual.deep",
            "mixed": "mix",
        }.get(k, k)
        if key in models:
            close(models[key]["gain"], v)
        else:
            models["transfer." + k] = dict(gain=v)
    models["transfer.transfer"]["transferRegionRange"] = transfer["transferMinus"][
        "Soon"
    ]["geographic"]
    if phase in capture:
        g = capture[phase]
        check(
            all(g[k] == p[k] for k in ("issues", "events", "occupied")),
            "capture denominator",
        )
        for name, d in g[scenario].items():
            key = "mix" if name == "mixed" else name
            if key == "Soon":
                check(
                    models[key]["misses"] == d["miss"]
                    and models[key]["occupiedMisses"] == d["occupiedMiss"],
                    "Soon hits",
                )
            models[key].update(misses=d["miss"], occupiedMisses=d["occupiedMiss"])
    check(
        all(cal[k] == p[k] for k in ("events", "cellIssues", "occupied")),
        "calibration counts",
    )
    for name, key in (
        ("Soon", "Soon"),
        ("Deep" if scenario == "revised" else "delayed", "residual.deep"),
    ):
        c = cal[name]
        close(c["expectedCount"], models[key]["expected"], 1e-5)
        close(c["reference"]["brierPerMillion"], models[key]["brier"], 1e-6)
        models[key].update(
            log=c["reference"]["logTotal"], bandError=c["reference"]["bandError"]
        )
        for curve in ("geometric", "monotone"):
            d = c[curve]
            models[key][curve] = dict(
                brier=d["brierPerMillion"], log=d["logTotal"], bandError=d["bandError"]
            )


def leader(models, restrict):
    keys = sorted(k for k in models if not restrict or k in MAIN)
    name = max(keys, key=lambda k: models[k]["gain"])
    return {"model": name, "gain": models[name]["gain"]}


def row(models, p):
    for d in models.values():
        score = p["scoreSoon"] + d["gain"] * p["events"]
        if "score" in d:
            close(score, d["score"], 1e-5)
        else:
            d["score"] = score
        if "expected" in d:
            close(
                d["first"] + d["repeat"] + p["expectedSoon"] - d["expected"],
                d["gain"] * p["events"],
                1e-5,
            )
    return dict(
        issues=p["issues"],
        cellIssues=p["cellIssues"],
        events=p["events"],
        occupied=p["occupied"],
        leader=leader(models, True),
        maximum=leader(models, False),
        models=models,
    )


def build():
    registry = {}

    def read(path):
        return read_source(path, registry)

    cap = read("reliability-next/capture/capture.json")
    cal = read("reliability-next/calibration/results.json")
    out = {}
    for phase in PHASES:
        out[phase] = {s: {} for s in MODES}
        rt = read(f"reliability-next/results/{phase}.json")
        transfer = read(f"reliability-next/transfer/results/{phase}.json")
        hinges = read(
            "residual/diagnosis/" + ("develop" if phase == "dev" else phase) + ".json"
        )
        for h in (1, 7, 30):
            sh = read(f"showcase/results/scores-{phase}-{h}.json")
            rs = read(f"residual/results/scores-{phase}-{h}.json")
            check(
                (sh["period"], rs["period"], sh["days"], rs["days"])
                == (phase, phase, h, h),
                "period",
            )
            blocks = tapes(phase, h, registry)
            for j, s in enumerate(MODES):
                p = rt[s][str(h)]
                models = pack(sh, rs, p, s)
                latest(p, [b[j] for b in blocks], models)
                if s == "revised":
                    d = hinges["days"][str(h)]
                    check(d["events"] == p["events"], "nested control counts")
                    for schedule, terms in d["pairedGainPerEvent"].items():
                        for k in ("ridge", "hinges", "history"):
                            item = terms[k]
                            models[f"nested.{schedule}.{k}"] = dict(
                                gain=item["estimate"], timeRange=item["timeRange"]
                            )
                if h == 1:
                    daily(phase, s, models, p, transfer, cap, cal[phase])
                out[phase][s][str(h)] = row(models, p)
    return out, registry


def record(name, content):
    data = (json.dumps(content, allow_nan=False, separators=(",", ":")) + "\n").encode()
    target = HERE / name
    if target.exists():
        check(target.read_bytes() == data, "changed " + name)
    else:
        with target.open("xb") as f:
            f.write(data)


if __name__ == "__main__":
    check(
        digest(HERE / "PLAN.md") == (HERE / "PLAN.sha256").read_text().split()[0],
        "changed plan",
    )
    results, inputs = build()
    for phase in PHASES:
        for scenario in MODES:
            for h, d in results[phase][scenario].items():
                print(phase, scenario, h, d["events"], d["leader"], d["maximum"])
    record("inputs.json", inputs)
    record("references.json", results)
