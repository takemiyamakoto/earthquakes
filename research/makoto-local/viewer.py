"""Build an offline, self-contained HTML document without executable dependencies."""

from base64 import b64encode
from pathlib import Path
import csv
import json

HERE = Path(__file__).resolve().parent


def read(name):
    return json.loads((HERE / (name + ".json")).read_bytes())


def outcomes():
    src = HERE.parents[1] / "data/confirm-2026.csv"
    target = HERE / "results/epicenters.json"
    with src.open() as f:
        events = [
            [r["time"], float(r["latitude"]), float(r["longitude"]), float(r["mag"])]
            for r in csv.DictReader(f)
            if float(r["mag"]) >= 5 and "2026-01-01" <= r["time"] < "2026-12-22"
        ]
    if len(events) != 1971:
        raise ValueError("Partial 2026 sample")
    if target.exists():
        if read("results/epicenters") != events:
            raise ValueError("Outcomes changed")
    else:
        with target.open("x") as f:
            json.dump(events, f, separators=(",", ":"))


def data():
    city = read("neighborhood/panel")
    weekly = read("weekly/results")
    main = read("neighborhood/replay")
    if weekly["cities"] != city["cities"] or any(
        city["horizons"]["7"][k] != weekly[k] for k in ("dates", "counts")
    ):
        raise ValueError("Weekly join")
    bands = {
        h: {
            s: {k: v["bands"] for k, v in scores["methods"].items()}
            for s, scores in d["global"].items()
        }
        for h, d in main["days"].items()
    }
    seq = {}
    micro = {}
    for phase in ("replay", "extension"):
        seq[phase] = read("sequence/results/" + phase)
        micro[phase] = {
            h: {s: round(k["methods"]["oldMakoto"]["change"], 10) for s, k in r.items()}
            for h, r in read("results/" + phase).items()
        }
    return dict(
        city=city,
        weekly=weekly,
        maps=read("weekly/maps"),
        micro=micro,
        snap=read("results/snapshot"),
        events=read("results/epicenters"),
        bands=bands,
        cuts=main["probabilityCuts"],
        seq=seq,
    )


def render():
    package = json.dumps(
        data(), ensure_ascii=False, allow_nan=False, separators=(",", ":")
    ).replace("<", r"\u003c")
    img = b64encode((HERE / "results/elevation.png").read_bytes()).decode()
    return (
        (HERE / "page.in")
        .read_text()
        .replace("@STYLE@", (HERE / "page.css").read_text())
        .replace("@SCRIPT@", (HERE / "page.js").read_text())
        .replace("@RELIEF@", img)
        .replace("@DATA@", package)
    )


if __name__ == "__main__":
    outcomes()
    (HERE / "index.html").write_text(render())
