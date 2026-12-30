"""Put the scores and six days into one page that needs no network."""

import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
KEYS = ("replay", "extension", "cadence", "cases", "verdict", "reissued")


def render():
    data = {}
    for k in KEYS:
        path = HERE / f"results/{k}.json"
        data[k] = json.loads(path.read_text()) if path.exists() else None
    for k in ("replay", "extension"):
        for mode in data[k].values():
            mode.pop("bands")
    text = json.dumps(data, separators=(",", ":"), ensure_ascii=False).replace("<", "\\u003c")
    return (HERE / "page.in").read_text().replace("@@DATA@@", text)


if __name__ == "__main__":
    (HERE / "index.html").write_text(render())
