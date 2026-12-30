"""Rebuild the offline viewer from the study records using only the standard library."""

import json
from pathlib import Path

BASE = Path(__file__).resolve().parent


def read(key):
    return json.loads((BASE / (key + ".json")).read_bytes())


def render():
    periods = ("replay", "extension")
    record = dict(
        scale={p: read("scale/results/" + p) for p in periods},
        control=read("scale/results/control"),
        flat=read("ridge/flat"),
        refit=read("ridge/refits"),
        earlier=read("ridge/attribution")["replay"]["1"],
        scenes=read("results/scenes"),
        trace=read("results/trace"),
        method=read("results/choice")["winner"],
        results={p: read("results/" + p) for p in periods},
        guard={p: read("guard/" + p) for p in periods},
        decision=read("results/verdict"),
    )
    assert read("scale/results/choice")["choice"] == "local"
    s = json.dumps(record, allow_nan=False, separators=(",", ":")).replace(
        "<", "\\u003c"
    )
    return (
        (BASE / "page.in")
        .read_text()
        .replace("/*CSS*/", (BASE / "page.css").read_text())
        .replace("/*DATA*/", s)
        .replace("/*JS*/", (BASE / "page.js").read_text())
    )


if __name__ == "__main__":
    (BASE / "index.html").write_text(render())
