"""Check the published files with the standard library, or write their digests."""

import csv
import hashlib
import json
import math
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
LIST = HERE / "SHA256SUMS"
SKIP = {"SHA256SUMS", ".DS_Store"}


def files():
    found = (p for p in HERE.rglob("*") if p.is_file() and p.name not in SKIP)
    return sorted(p for p in found if "__pycache__" not in p.parts and ".ruff_cache" not in p.parts)


def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def check():
    want = dict(reversed(line.split("  ", 1)) for line in LIST.read_text().splitlines())
    got = {str(p.relative_to(HERE)): digest(p) for p in files()}
    assert got == want, sorted(set(got.items()) ^ set(want.items()))
    for name in ("PLAN", "AMENDMENT", *(f"AMENDMENT-{k}" for k in range(2, 6))):
        assert digest(HERE / f"{name}.md") == (HERE / f"{name}.sha256").read_text().split()[0], name
    main, soon = (json.loads((HERE / f"results/{k}.json").read_text()) for k in ("recorded", "soon"))
    for name in ("recorded M5+", "recorded M4+", "recorded M5+ with false reports"):
        q = main[name]
        assert q["events"] == 1971 == sum(g["events"] for g in q["groups"].values())
        for pair, v in q["pairs"].items():
            a, b = pair.split(" - ")
            assert math.isclose(v["gain"], q["gain"][a] - q["gain"][b], abs_tol=1e-9)
        for k in ("updated", "ridge", "cart", "makoto"):
            logs = sum(g["events"] * g["log_gain"][k] for g in q["groups"].values())
            due = q["expected"][k] - q["expected"]["midnight"]
            assert math.isclose((logs - due) / q["events"], q["gain"][k], abs_tol=1e-7), (name, k)
    p = main["recorded M5+"]["pairs"]
    ok = lambda pair, least: p[pair]["gain"] >= least and p[pair]["region_quarter"][0] > 0
    assert main["verdict"]["updating"]["passed"] == ok("updated - midnight", 0.05)
    assert main["verdict"]["makoto"]["passed"] == all(ok(f"makoto - {b}", 0.005) for b in ("updated", "ridge", "cart"))
    d, h = ({k: v["gain"] for k, v in soon[x].items()} for x in ("daily", "hourly"))
    same = lambda a, b: math.isclose(a, b, abs_tol=1e-9)
    assert same(d["known - earlier"], d["known - complete"] + d["complete - earlier"])
    assert same(h["Soon - simple, every six hours"], h["Soon every six hours - known midnight"] - h["simple every six hours - known midnight"])
    assert same(h["makoto - simple, every hour"], h["makoto every hour - known midnight"] - h["simple every hour - known midnight"])
    tests = soon["checks"]
    assert tests["no_delay"]["identical"] and len(tests["exact"]) == 5
    assert all(abs(x["total"] - 1) < 0.01 and x["mean_change"] < 0.01 for x in tests["exact"])
    with (HERE / "results/arrivals.csv").open() as f:
        rows = list(csv.DictReader(f))
    assert len({r["id"] for r in rows}) == len(rows) and all("2026-01-01" <= r["time"] < "2026-12-22" for r in rows)
    print(f"Verified {len(got)} files, the scores, the verdict and {len(rows)} report times.")


if __name__ == "__main__":
    if sys.argv[1:] == ["write"]:
        LIST.write_text("".join(f"{digest(p)}  {p.relative_to(HERE)}\n" for p in files()))
    check()
