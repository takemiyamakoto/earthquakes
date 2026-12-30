"""Render the portable interactive report only from saved numerical records."""

import json
from pathlib import Path

HERE = Path(__file__).resolve().parent


def load(s):
    return json.loads((HERE / s).read_text())


def render():
    daily = load("diagnosis/daily.json")
    traces = load("diagnosis/comparison.json")["traces"]
    old = load("calibration/results.json")
    seasons = [
        k
        for k in ["replay", "extension", "dev"]
        if (HERE / f"results/{k}.json").exists()
    ]
    snapshots = {k: load(f"results/{k}.json") for k in seasons}
    targets = {k: {s: old[k][s] for s in ("Deep", "delayed")} for k in seasons}
    supplemental = {
        k: load(f"transfer/results/{k}.json")
        for k in seasons
        if (HERE / f"transfer/results/{k}.json").exists()
    }
    record = dict(
        scenes=load("results/scenes.json"),
        daily=daily,
        traces=traces,
        old=targets,
        periods=snapshots,
        transfer=supplemental,
    )
    data = json.dumps(record, allow_nan=False, separators=(",", ":")).replace(
        "<", "\\u003c"
    )
    return (
        (HERE / "viewer.in")
        .read_text()
        .replace("/*STYLE*/", (HERE / "viewer.css").read_text())
        .replace("/*PAGE*/", (HERE / "viewer.js").read_text())
        .replace("/*DATA*/", data)
    )


if __name__ == "__main__":
    page = render()
    (HERE / "index.html").write_text(page)
    print(len(page), "characters")
