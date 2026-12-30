"""Check the published files with the standard library, or write their digests."""

import hashlib
import json
import math
import sys
from pathlib import Path

import viewer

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
    assert digest(HERE / "PLAN.md") == (HERE / "PLAN.sha256").read_text().split()[0]
    assert (HERE / "index.html").read_text() == viewer.render()
    read = {k: json.loads((HERE / f"results/{k}.json").read_text()) for k in viewer.KEYS}
    lock = json.loads((HERE / "results/choice.json").read_text())
    for name, d in lock["files"].items():
        if name.startswith("research/makoto-refresh/"):
            assert digest(HERE / name.removeprefix("research/makoto-refresh/")) == d, name
    for phase, n in (("replay", 20821), ("extension", 1971)):
        for mode, q in read[phase].items():
            assert q["events"] == n
            g = q["gain"]
            for pair, v in q["pairs"].items():
                a, b = pair.split(" - ")
                assert math.isclose(v["gain"], g[a] - g[b], abs_tol=1e-9)
            split = [q["groups"][k] for k in list(q["groups"])[:3]]
            assert sum(s["events"] for s in split) == n
            for name in ("updated", "ridge", "cart", "makoto"):
                logs = sum(s["events"] * s["log_gain"][name] for s in split)
                due = q["expected"][name] - q["expected"]["midnight"]
                assert math.isclose((logs - due) / n, g[name], abs_tol=1e-7), (phase, mode, name)
        for mode in read["cadence"]:
            period = "2014-25" if phase == "replay" else "2026"
            assert math.isclose(read["cadence"][mode][period]["1"], read[phase][mode]["gain"]["updated"], abs_tol=1e-9)
    failed = [c for part in read["verdict"]["makoto"]["checks"].values() for c, ok in part.items() if not ok]
    assert read["verdict"]["updating"]["passed"] and not read["verdict"]["makoto"]["passed"] and len(failed) == 3
    print(f"Verified {len(got)} files, both score tables, the verdict and the embedded page.")


if __name__ == "__main__":
    if sys.argv[1:] == ["write"]:
        LIST.write_text("".join(f"{digest(p)}  {p.relative_to(HERE)}\n" for p in files()))
    check()
