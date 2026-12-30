"""The offline demonstration has no runtime data dependencies."""

import json
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
CACHE = HERE.parents[1] / ".cache/makoto-first/v1"


def read(name):
    return json.loads((HERE / (name + ".json")).read_bytes())


def render(preview=False):
    phases = ("replay", "extension")
    result = dict(
        relief=read("results/relief"),
        scenes=json.loads((CACHE / "scenes.json").read_text())
        if preview
        else read("results/scenes"),
        previous=read("why/results")["extension"],
        bridge=read("why/bridge")["extension"],
        adaptive={p: read("adaptive/results/corrected/" + p) for p in phases},
    )
    if not preview:
        result.update(
            calibration={
                p: read("calibration/" + p + "-scores")["results"] for p in phases
            },
            study={p: read("results/" + p) for p in phases},
            decision=read("results/verdict"),
            trace=read("results/trace"),
            reversal=read("reversal/results"),
            groups=read("groups/groups"),
        )
    contents = json.dumps(result, allow_nan=False, separators=(",", ":")).replace(
        "<", "\\u003c"
    )
    return (
        (HERE / "page.in")
        .read_text()
        .replace("/*CSS*/", (HERE / "page.css").read_text())
        .replace("/*DATA*/", contents)
        .replace("/*JS*/", (HERE / "page.js").read_text())
    )


if __name__ == "__main__":
    early = sys.argv[1:] == ["preview"]
    target = CACHE / "preview.html" if early else HERE / "index.html"
    target.write_text(render(early))
