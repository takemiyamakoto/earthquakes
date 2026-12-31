"""What the forecasts for 2025 expected, for the rehearsal's level correction.

    python3 -I research/late/2027/ledger.py [out.json]

`late final 1` kept its raw counts in .cache/late, and ../soon those on complete
records. Each scored cell stands for a known number of cells, so their weighted sum
is what a forecast expected over the whole Earth. It is written by day and by region
of the cell, before the level, in the format of ledger.json. Only the rehearsal on
2026 reads it. The run on 2027 reads the ledger that the rehearsal writes.
"""
import array
import json
import sys
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.dont_write_bytecode = True
sys.path.insert(0, str(HERE.parent))
from recheck import HALVES, LATER, LISTING, FINE, given, region, table  # noqa: E402

FIRST, LAST = 20089, 20453  # 1 January and 31 December 2025, in days since 1970


def kept(arm, year, size):
    """Mean counts of an arm at the scored cells of the window from `year`."""
    if arm == "complete":
        sets = [""] + [f", trees {1000 * k}" for k in (1, 2, 3)]
        lists = [given(f"four forests, 26 features-{v}{s}-1-{year}-{size}") for v in HALVES for s in sets]
        return [sum(v) / len(lists) for v in zip(*lists)]
    parts, sets, tag = (["lean"], 1, LISTING) if arm == "large" else (HALVES, 4, LISTING + (f" {LATER}" if arm == "aware" else ""))
    total = [0.0] * size
    for part in parts:
        a = array.array("d")
        a.frombytes((ROOT / f".cache/late/counts, {part}, {arm}, {tag}-1-{year}-3").read_bytes())
        # The physics alone comes first, and new cells follow the scored ones.
        half = len(a) // 2
        total = [p + q for p, q in zip(total, a[half : half + size])]
    return [v / (len(parts) * sets) for v in total]


def main(out):
    shares = table("shares-2026.json")
    names = list(shares["regions"])
    spots = given("spots-1-2026")[-2]
    homes, arms = {}, {}
    for arm in ("aware", "unchanged", "large", "complete"):
        days = defaultdict(lambda: [0.0] * len(names))
        for s, v in zip(spots, kept(arm, 2024, len(spots)), strict=True):
            if s["event"] is None and FIRST <= s["issue"] <= LAST:
                if s["cell"] not in homes:
                    homes[s["cell"]] = names.index(region(shares, *FINE.place(s["cell"])))
                days[s["issue"] + 1][homes[s["cell"]]] += s["mass"] * v
        ends = [float(d) for d in range(FIRST + 1, LAST + 2)]
        arms[arm] = {"ends": ends, "expected": [days[e] for e in ends]}
        print(arm, round(sum(map(sum, arms[arm]["expected"])), 1))
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps({"regions": names, "arms": arms}) + "\n")


if __name__ == "__main__":
    main(Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / ".cache/late/2027/ledger-2025.json")
