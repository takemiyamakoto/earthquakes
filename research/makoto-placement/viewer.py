"""Create the self-contained replay. Only portable data and the standard library."""

from pathlib import Path
from base64 import b64encode
import json
import math

HERE = Path(__file__).resolve().parent


def read(key):
    return json.loads((HERE / (key + ".json")).read_bytes())


def validate(package):
    ranks = package["ranks"]
    loc = package["locals"]
    assert loc["dates"] == ranks["days"] and len(loc["cities"]) == 24
    assert sum(map(sum, loc["observed"])) == 38
    for side in ("revised", "delayed"):
        assert len(loc[side]) == 50
        seen = 0
        for records in loc[side]:
            for centers, places in zip(loc["centers"], records, strict=True):
                assert len(places) == len(centers)
                for r in places:
                    assert len(r) in (5, 11) and 0 < r[2] <= min(1, r[0])
                    seen += r[3]
                    if len(r) == 11:
                        assert 0 < r[6] <= min(1, r[5]) and math.isclose(
                            r[0] * math.exp(max(-0.72, min(0.72, r[7] + r[8])) + r[9]),
                            r[5],
                            abs_tol=1e-13,
                        )
        assert seen == 34
    assert len(ranks["days"]) == 50
    for mode in ("revised", "delayed"):
        paper = package["extension"]["7"][mode]
        methods = paper["methods"]
        cases = package["weeks"][mode]
        assert len(cases) == 50 and len(ranks[mode]) == 50
        close = math.isclose
        assert close(
            sum(p["total"] for p in cases),
            methods["sequence"]["change"] * paper["events"],
            abs_tol=1e-9,
        )
        hits = []
        for i, p in enumerate(cases):
            ref = ranks[mode][i]
            assert len(set(p["ranks"])) == len(ref) == len(p["ranks"])
            by_cell = {}
            for row, rank in zip(ref, p["ranks"], strict=True):
                assert 1 <= rank <= 130392
                hits.append((rank, row[1]))
                by_cell[row[0]] = row[1], row[4], rank
            points = p["cells"]
            assert close(
                sum(t["a"] for t in points), sum(t["b"] for t in points), abs_tol=1e-12
            )
            for v in points:
                r = min(0.72, max(-0.72, v["linear"] + v["nonlinear"]))
                assert close(v["a"] * math.exp(r + p["offset"]), v["b"], abs_tol=1e-13)
                assert 0 < v["p"] <= min(1, v["a"]) and 0 < v["q"] <= min(1, v["b"])
                if v["observed"] or v["id"] in by_cell:
                    assert by_cell[v["id"]] == (v["observed"], v["ra"], v["rb"])
        for k in ("130", "1304", "6520"):
            excluded = [v for rank, v in hits if rank > int(k)]
            assert len(excluded) == methods["makoto"]["occupiedMisses"][k]
            assert sum(excluded) == methods["makoto"]["misses"][k]


def render():
    package = {k: read("results/" + k) for k in ("replay", "extension", "verdict")}
    package.update(
        ridge=read("results/linear"),
        locals=read("results/cities"),
        weeks=read("results/weekly"),
        ranks=read("threshold/ranks"),
    )
    profiles = read("results/profiles")
    for phase in ("replay", "extension"):
        for h, rows in package[phase].items():
            for mode, row in rows.items():
                row["subsets"] = profiles[phase][h][mode]["splits"]
    validate(package)
    buf = json.dumps(
        package, ensure_ascii=False, allow_nan=False, separators=(",", ":")
    ).replace("<", r"\u003c")
    relief = b64encode((HERE / "results/elevation.png").read_bytes()).decode()
    return (
        (HERE / "page.in")
        .read_text()
        .replace("@@CSS@@", (HERE / "page.css").read_text())
        .replace("@@JS@@", (HERE / "page.js").read_text())
        .replace("@@PNG@@", relief)
        .replace("@@JSON@@", buf)
    )


if __name__ == "__main__":
    (HERE / "index.html").write_text(render())
