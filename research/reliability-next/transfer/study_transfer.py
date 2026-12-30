"""Run the chronological daily transfer experiment without changing source fits."""

import argparse
import hashlib
import json
from concurrent.futures import ThreadPoolExecutor
from datetime import datetime, timezone

from basis import (
    data,
    old_effect,
    learn,
    batches,
    HERE,
    PARTS,
    SCENARIOS,
    NAMES,
    TRIALS,
    TOL,
    require,
    np,
)
from report import summarize
from noise import inspect

OUT = HERE / "results"
OLD = data.OLD / "results"
LOCK = OUT / "choice.json"
PLAN = "431a18966ffcf6b84860ba02118aa97778eef2d270b14903e132179c16c9d850"


def read(p):
    return json.loads(p.read_bytes())


def save(p, v):
    raw = json.dumps(v, allow_nan=False, separators=(",", ":")).encode() + b"\n"
    p.parent.mkdir(exist_ok=True)
    if p.exists():
        require(p.read_bytes() == raw, f"Changed output {p.name}")
    else:
        with p.open("xb") as f:
            f.write(raw)


def sha(path):
    with path.open("rb") as fp:
        return hashlib.file_digest(fp, "sha256").hexdigest()


def signature():
    paths = [
        HERE / name
        for name in [
            "PLAN.md",
            "PLAN.sha256",
            "study_transfer.py",
            "basis.py",
            "report.py",
            "noise.py",
            "test_transfer.py",
        ]
    ]
    paths += [data.HOME / k for k in ("archive.py", "model.py", "PLAN.md")]
    paths += [
        data.OLD / "independent.py",
        OLD / "choice.json",
        OUT / "dev.json",
        OUT / "noise-dev.json",
    ]
    for year in data.PHASES["dev"]:
        paths += [data.OUT / f"models/1-{year}-{p}.json" for p in PARTS]
        paths += [data.C / f"fixed-1-{year}-{s}.npy" for s in (0, 1)]
        paths += [data.path(1, year, s) for s in (0, 1)]
        paths += [
            data.RAW / f"{p}-1-{year}.bin" for p in ("background", "active", "delayed")
        ]
        paths += [OLD / f"models/1/{year}/{p}.json" for p in ("background", "active")]
        paths += [
            data.OUT / f"gains/1-{year}.json",
            OLD / f"gains-1-{year}.json",
            data.SHOWCASE / f"ledger-1-{year}.json",
            OUT / f"{year}.json",
        ]
    return {str(p.relative_to(data.ROOT)): sha(p) for p in paths}


def seal(create=False):
    require(sha(HERE / "PLAN.md") == PLAN, "Plan changed")
    files = signature()
    if create and not LOCK.exists():
        require(
            not any((OUT / f"{y}.json").exists() for y in range(2014, 2027, 2)),
            "Later comparisons found",
        )
        save(
            LOCK,
            dict(
                utc=datetime.now(timezone.utc).isoformat(),
                chosen="transfer",
                through=2013,
                files=files,
            ),
        )
    record = read(LOCK)
    require(
        record["files"] == files
        and record["chosen"] == "transfer"
        and record["through"] == 2013,
        "Seal failed",
    )
    print("Transfer seal", sha(LOCK), len(files), "files", flush=True)


def world_weeks(y):
    require(y == 2026, "Only used in the extension")
    days = data.ledger(1, y)
    n = (len(days) + 6) // 7
    mu = np.zeros((n, data.N))
    labels = np.zeros_like(mu)
    for j, (day, rate, _) in enumerate(data.grids(1, y, False)):
        mu[j // 7] += rate
        labels[j // 7] += data.actual(day)
    return dict(mu=mu, y=labels, score=np.zeros((n, 1 + len(NAMES))))


def scenario(y, s, bg, background, m, models, weights, global_weeks):
    rows = data.dynamic(1, y, s)
    seen = data.table("active" if s == 0 else "delayed", 1, y)
    fixed = data.fixed(1, y, s)
    region_count = int(data.regions().max()) + 1
    require(
        rows["day"].min() >= data.daynum(y)
        and int(rows["day"].max()) + 1 <= data.ledger(1, y)[-1]["ends"],
        "Incomplete block",
    )
    training = {}
    parts = {}
    checks = {}
    regions = np.zeros((region_count, 1 + len(NAMES)))
    weekly = {k: v.copy() for k, v in global_weeks.items()} if global_weeks else None
    published = read(data.OUT / f"gains/1-{y}.json")[SCENARIOS[s]]
    for part in PARTS:
        if part == "dynamic":
            x, mu, n = rows["z"], rows["mu"], rows["n"].astype(float)
        else:
            x, mu, n = bg["x"], fixed[:, 0], fixed[:, 1]
            if weekly is not None:
                require(
                    np.allclose(weekly["mu"].sum(axis=0), mu, atol=1e-9, rtol=0)
                    and np.array_equal(weekly["y"].sum(axis=0), n),
                    "Weekly exposure mismatch",
                )
        piece = np.zeros_like(regions)
        b, H, noise = batches(
            models[part],
            x,
            mu,
            n,
            background,
            rows if part == "dynamic" else None,
            seen,
            m,
            weights[part],
            piece,
            weekly,
        )
        gains = dict(zip(NAMES, piece[:, 1:].sum(axis=0).tolist(), strict=True))
        steps = {
            name: abs(gains[name] - published[part][name])
            for name in ("ridge", "cart", "mixed")
        }
        require(max(steps.values()) < TOL, "Parent gains disagree")
        checks[part] = steps
        training[part] = (b, H)
        parts[part] = dict(
            events=int(piece[:, 0].sum()),
            gains=gains,
            noise={k: v.tolist() for k, v in noise.items()},
        )
        regions += piece
    n = sum(d["n"] for d in data.ledger(1, y))
    require(int(regions[:, 0].sum()) == n, "Population mismatch")
    gains = dict(zip(NAMES, regions[:, 1:].sum(axis=0).tolist(), strict=True))
    require(abs(gains["Soon"]) == 0.0, "Reference mismatch")
    if s == 0:
        prev = read(OLD / f"gains-1-{y}.json")
        require(prev["events"] == n, "Original event count changed")
        for key in ("ridge", "cart", "deep"):
            err = abs(gains["original" + key.capitalize()] - prev["gains"][key])
            require(err < TOL, "Original gains disagree")
            checks[key] = err
    if weekly is not None:
        require(
            np.max(abs(weekly["score"].sum(axis=0) - regions.sum(axis=0))) < TOL,
            "Weekly score mismatch",
        )
    return training, dict(
        parts=parts,
        events=n,
        gains=gains,
        checks=checks,
        regions=regions.tolist(),
        weeks=weekly["score"].tolist() if weekly is not None else None,
    )


def run_block(y, history):
    expected = list(range(2004, y, 2))
    require(
        [r["year"] for r in history] == expected and y in range(2004, 2027, 2),
        "Future or missing training window",
    )
    if y >= 2014:
        require(LOCK.exists() and data.DECISION.exists(), "Missing seals")
    models = {p: read(data.OUT / f"models/1-{y}-{p}.json") for p in PARTS}
    weights = {}
    for p, m in models.items():
        require(
            m["year"] == y
            and m["lastBlock"] == y - 2
            and m["part"] == p
            and m["horizon"] == 1,
            "Wrong training boundary",
        )
        weights[p] = learn(history, p, 3 + 2 * len(m["pairs"]))
    source = OLD / f"models/1/{y}"
    bg = data.table("background", 1, y)
    background = old_effect(read(source / "background.json"), bg["x"])
    active = read(source / "active.json")
    weekly = world_weeks(y) if y == 2026 else None
    data.regions()
    with ThreadPoolExecutor(max_workers=2) as pool:
        work = [
            pool.submit(scenario, y, s, bg, background, active, models, weights, weekly)
            for s in (0, 1)
        ]
        runs = [f.result() for f in work]
    training = {}
    for p in PARTS:
        b, H = [
            0.5 * (a + c) for a, c in zip(runs[0][0][p], runs[1][0][p], strict=True)
        ]
        training[p] = dict(
            b=b.tolist(),
            H=H.tolist(),
            axes=[item["axes"] for item in models[p]["pairs"]],
        )
        for r in history:
            require(
                r["training"][p]["axes"] == training[p]["axes"], "Pair order changed"
            )
    result = dict(
        year=y,
        history=expected,
        weights={p: {k: weights[p][k].tolist() for k in TRIALS} for p in PARTS},
        training=training,
        **{key: item[1] for key, item in zip(SCENARIOS, runs, strict=True)},
    )
    save(OUT / f"{y}.json", result)
    print(
        y,
        *[
            round(result[k]["gains"]["transfer"] - result[k]["gains"]["ridge"], 6)
            for k in SCENARIOS
        ],
        flush=True,
    )
    return result


def run(phase):
    require(sha(HERE / "PLAN.md") == PLAN, "Plan changed")
    if phase != "dev":
        seal()
        require(data.DECISION.is_file(), "Primary lock required")
    if phase == "extension":
        require((OUT / "replay.json").is_file(), "Main replay must be completed first")
    years = data.PHASES[phase]
    history = [read(OUT / f"{y}.json") for y in range(2004, years[0], 2)]
    for y in years:
        history.append(run_block(y, history))
    result = summarize(phase, history[-len(years) :])
    save(OUT / f"noise-{phase}.json", inspect(history[-len(years) :]))
    if phase == "extension":
        archived = read(OLD / "delays.json")
        by_year = {r["year"]: r for r in history}
        for period in ("replay", "extension"):
            for previous in archived[period]["blocks"]:
                old = previous["delayed"]["natsVsSoon"]
                forecasts = by_year[previous["start"]]["delayed"]["gains"]
                for k in ("ridge", "cart", "deep"):
                    require(
                        abs(forecasts["original" + k.capitalize()] - old[k]["total"])
                        < TOL,
                        "Delayed original mismatch",
                    )
    save(OUT / f"{phase}.json", result)
    for k in SCENARIOS:
        print(k, result[k]["gains"], flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "phase", choices=("dev", "seal", "check", "replay", "extension")
    )
    phase = parser.parse_args().phase
    if phase in ("seal", "check"):
        seal(phase == "seal")
    else:
        run(phase)
