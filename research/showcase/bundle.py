"""Measure one refit or assemble a local file:// replay from verified results."""

import argparse
import base64
import hashlib
import json
import platform
import resource
import subprocess
import sys
import time
import decision
from decision import HERE, RESULTS, read

ROOT = HERE.parents[1]
BIN = HERE / "target/release/showcase"
CACHE = ROOT / ".cache/showcase/v1"
VIEW = HERE / "replay"


def measure():
    start = time.monotonic()
    res = subprocess.check_output([BIN, "benchmark"], cwd=ROOT)
    seconds = time.monotonic() - start
    rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
    # Rust validates the choice in a child process whose first line gives
    # the digest and model name. The benchmark itself prints one JSON line.
    proof, record = res.decode().splitlines()
    chosen = read("choice.json")["chosen"]
    digest = hashlib.sha256((RESULTS / "choice.json").read_bytes()).hexdigest()
    if proof != f"{digest} {chosen}":
        raise ValueError("Benchmark lock differs")
    data = dict(
        **json.loads(record),
        seconds=seconds,
        platform=platform.system(),
        machine=platform.machine(),
        peakRSSBytes=rss * (1 if sys.platform == "darwin" else 1024),
    )
    assert data["byteIdentical"] and data["model"] == chosen
    assert (
        abs(sum(d[2] for d in read("issues-replay-1.json") if d[6] >= 2024) - data["scoreDelta"])
        < 1e-5
    )
    # Time is a measurement, not a deterministic part of a replay.
    path = RESULTS / "benchmark.json"
    if not path.exists():
        decision.save("benchmark.json", data)
    else:
        previous = read("benchmark.json")
        for k in [
            "model",
            "fit",
            "days",
            "trainingRows",
            "trainingEvents",
            "predictedRows",
            "issues",
            "ruleBytes",
        ]:
            assert previous[k] == data[k]
    print(json.dumps(data, indent=2))


def describe(d):
    return (
        f"On {d['machine']} {d['platform']}, a fresh daily correction fit for 2024 took "
        f"{d['trainingSeconds']:.1f} s on {d['trainingRows']:,} cached rows. Applying it took "
        f"{1000 * d['predictSeconds'] / d['issues']:.2f} ms per issue. The rule file used "
        f"{d['ruleBytes']:,} bytes. Peak process memory was {d['peakRSSBytes'] / 2**20:,.0f} MiB. "
        "Times include contention from other jobs. Building the offset and features is separate."
    )


def terrain():
    data = (ROOT / "public/earth/elevation.png").read_bytes()
    return "data:image/png;base64," + base64.b64encode(data).decode("ascii")


def bundle():
    decision.main()
    subprocess.run(["python3", HERE / "lock.py", "check"], check=True, cwd=ROOT)
    data = json.loads((CACHE / "frames.json").read_text())
    scores = {h: read(f"scores-replay-{h}.json") for h in decision.HORIZONS}
    for m, days in data["samples"].items():
        assert m in ["Outlook", "candidate"]
        assert len(days) >= 12
        issues = read("issues-replay-1.json")
        col = 4 if m == "Outlook" else 2
        ranking = sorted(issues, key=lambda r: (r[col], r[0]))
        for label, i in [("Gain", -1), ("Middle", len(issues) // 2), ("Loss", 0)]:
            day = next(d for d in days if d["kind"] == label)
            assert day["day"] == ranking[i][0] and day["focus"] == ranking[i][col + 1]
            assert abs(day["delta"] - ranking[i][col]) < 1e-10
        for day in days:
            ids = {row[0] for row in day["cells"]}
            assert day["focus"] in ids and len(ids) == len(day["cells"])
            assert day["fit"] <= day["year"] < day["fit"] + 2
            for row in day["cells"]:
                assert min(row[4:6]) > 0
                if row[7] is None:
                    assert row[4] == row[5] and row[6] == 0
    data.update(
        terrain=terrain(),
        scores=scores,
        verdict=read("verdict.json"),
        costs=describe(read("benchmark.json")),
    )
    js = "const ATLAS=" + json.dumps(data, allow_nan=False, separators=(",", ":")) + ";\n"
    path = VIEW / "frames.js"
    if path.exists() and path.read_text() != js:
        raise ValueError("Display export has changed")
    if not path.exists():
        path.write_text(js)
    print("Offline export", path.stat().st_size, "bytes")


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--measure", action="store_true")
    if ap.parse_args().measure:
        measure()
    else:
        bundle()
