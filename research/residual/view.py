"""Generate one portable HTML document from the archived comparisons."""

from pathlib import Path
import json

HERE = Path(__file__).resolve().parent


def load(s):
    return json.loads((HERE / s).read_text())


def render():
    f = load("results/verdict.json")
    data = {
        "verdict": f,
        "delays": load("results/delays.json"),
        "scenes": load("results/scenes.json"),
        "allocation": load("results/allocation.json"),
        "examples": load("results/examples.json"),
        "old": load("diagnosis/diagnosis.json")["replay"],
        "restored": load("diagnosis/replay.json")["days"],
    }
    for phase in ("dev", "replay", "extension"):
        data[phase] = {
            str(d): load(f"results/scores-{phase}-{d}.json") for d in (1, 7, 30)
        }
    template = (HERE / "viewer.in").read_text()
    template = template.replace("/*LOCAL*/", (HERE / "local.js").read_text())
    template = template.replace("/*BANDS*/", (HERE / "calibration.js").read_text())
    out = template.replace(
        "/*EXPORT*/", json.dumps(data, separators=(",", ":"), allow_nan=False)
    )
    return out


def build():
    out = render()
    path = HERE / "index.html"
    path.write_text(out)
    print("Local comparison", path.stat().st_size, "bytes")


if __name__ == "__main__":
    build()
