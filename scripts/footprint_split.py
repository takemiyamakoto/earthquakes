"""Rebuild the geometry input used by the existing atlas, up to 2023 only."""
import csv
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
FIELDS = "id time latitude longitude depth mag".split()


def training():
    for name in ("history", "catalog"):
        with (ROOT / "data" / (name + ".csv")).open(encoding="utf8", newline="") as source:
            for row in csv.DictReader(source):
                # Both files are chronological. Stop before extracting any test location.
                if row["time"] >= "2024":
                    return
                yield [row[k] for k in FIELDS]


if __name__ == "__main__":
    rows = list(training())
    if len(rows) != 97910 or not all("1990" <= r[1] < "2024" for r in rows):
        raise ValueError("Expected the fixed 1990–2023 atlas training sample")
    dest = ROOT / ".cache" / "footprint" / "geometry.csv"
    dest.parent.mkdir(exist_ok=True, parents=True)
    with dest.open("w", newline="", encoding="utf8") as out:
        csv.writer(out, lineterminator="\n").writerows([FIELDS] + rows)
    print(len(rows), "training records including default depths")
