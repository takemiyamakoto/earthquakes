"""Answers the plan's questions from the yearly walk. Writes results/summary.json.

    report.py
"""

import csv
import json
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
RUN = ROOT / ".cache/consistency"
FROZEN = ROOT / "research/replication/results/score.json"
PARTS = ("direction", "distance", "map")
MAIN = range(2014, 2024)
DRAWS = 4000


def load():
    names = json.loads((RUN / "arms.json").read_text())
    with (RUN / "cases.csv").open() as f:
        rows = list(csv.DictReader(f))
    part = np.array([r["part"] for r in rows])
    case = {k: np.array([float(r[k]) for r in rows]) for k in ("year", "lat", "lon", "ring", "depth")}
    gain = np.fromfile(RUN / "gain.f32", "<f4").reshape(len(names), -1).astype(float)
    hit = np.fromfile(RUN / "hit.i8", "i1").reshape(len(names), -1).astype(int)
    assert gain.shape[1] == len(rows) and np.isfinite(gain).all()
    out = {}
    for p in PARTS:
        k = part == p
        out[p] = {n: v[k] for n, v in case.items()} | dict(gain=gain[:, k], hit=hit[:, k])
    family = dict(
        tight=np.array([n.startswith("tight") for n in names]),
        original=np.array([n.startswith("shuffle") for n in names]),
    )
    return names, family, out


def check(names, data):
    """The 2024-25 rows must give the scores already on record."""
    old = json.loads(FROZEN.read_text())
    for y in (2024, 2025):
        d = data["direction"]
        want = old["components"][f"bearing{y}"]["meanLog"]
        assert abs(d["gain"][0, d["year"] == y].mean() - want) < 1e-9
        m = data["map"]
        for family in ("original", "tight"):
            got = old["full"][family]["static"]["years"][str(y)]["models"]
            base = got["summary"]["meanLog"]
            for i, n in enumerate(names):
                if n.startswith("tight" if family == "tight" else "shuffle") or n == "real":
                    # Both families are stored under the name of their seed.
                    row = got[n.replace("tight", "shuffle")]
                    assert abs(m["gain"][i, m["year"] == y].mean() - (row["meanLog"] - base)) < 1e-8, (n, y)
    d, c = data["distance"], old["components"]
    late = d["year"] >= 2024
    whole = sum(c[f"distance{y}"]["meanLog"] * c[f"distance{y}"]["events"] for y in (2024, 2025))
    assert abs(d["gain"][0, late].sum() + c["common"]["meanLog"] * late.sum() - whole) < 1e-6


def blocks(d):
    """10-degree squares by year."""
    a = np.floor((d["lat"] + 90) / 10).clip(0, 17) * 36 + np.floor(((d["lon"] + 180) % 360) / 10)
    return np.unique(d["year"] * 1000 + a, return_inverse=True)[1]


def resample(x, block, seed=20261231):
    """Means of x over resampled blocks."""
    n = block.max() + 1
    total, count = np.bincount(block, x, n), np.bincount(block, minlength=n)
    rng = np.random.default_rng(seed)
    w = rng.multinomial(n, np.full(n, 1 / n), DRAWS)
    return (w @ total) / (w @ count)


def gap(d, keep, others):
    """Real minus the mean of others, one value per case."""
    g = d["gain"][:, keep]
    return g[0] - g[others].mean(0)


def summary(x, b):
    boot = resample(x, np.unique(b, return_inverse=True)[1])
    return dict(
        cases=len(x),
        mean=x.mean(),
        se=boot.std(),
        range95=np.percentile(boot, [2.5, 97.5]).tolist(),
        range98=np.percentile(boot, [100 / 120, 100 - 100 / 120]).tolist(),
    )


def main():
    names, family, data = load()
    assert names[0] == "real" and family["tight"].sum() == family["original"].sum()
    check(names, data)
    out = dict(shuffles=int(family["tight"].sum()), primary=[MAIN[0], MAIN[-1]], parts={})
    for p in PARTS:
        d = data[p]
        block = blocks(d)
        main = np.isin(d["year"], MAIN)
        r = out["parts"][p] = {}
        for f in family:
            r[f] = summary(gap(d, main, family[f]), block[main])
        r["shared"] = summary(d["gain"][0, main], block[main])
        r["late"] = summary(gap(d, d["year"] >= 2024, family["tight"]), block[d["year"] >= 2024])

        # Year by year.
        r["years"] = []
        for y in range(2005, 2026):
            k = d["year"] == y
            x, g = gap(d, k, family["tight"]), d["gain"][:, k].mean(1)
            mine = g[family["tight"]]
            r["years"].append(
                dict(
                    year=y,
                    cases=int(k.sum()),
                    gap=x.mean(),
                    se=resample(x, np.unique(block[k], return_inverse=True)[1]).std(),
                    spread=mine.std(ddof=1),
                    shuffle_gain=mine.mean(),
                    beaten=(g[0] > mine).mean(),
                    beaten_original=(g[0] > g[family["original"]]).mean(),
                    hits=int(d["hit"][0, k].sum()),
                    shuffle_hits=d["hit"][family["tight"]][:, k].sum(1).mean(),
                )
            )
        ten = [v for v in r["years"] if v["year"] in MAIN]
        r["years_positive"] = sum(v["gap"] > 0 for v in ten)
        r["hits"] = dict(real=sum(v["hits"] for v in ten), shuffles=sum(v["shuffle_hits"] for v in ten))
        t = r["tight"]
        r["passes"] = bool(t["range95"][0] > 0 and r["years_positive"] >= 8)
        r["worthwhile"] = bool(t["mean"] >= 0.001)

        # Is a count of beaten shuffles a measure of reliability?
        side = [1 if v["beaten"] >= 0.95 else -1 if v["beaten"] <= 0.05 else 0 for v in ten]
        r["rank"] = dict(
            error_over_spread=float(np.median([v["se"] / v["spread"] for v in ten])),
            high=side.count(1),
            low=side.count(-1),
            flips=sum(a * b < 0 for a, b in zip(side, side[1:])),
        )

        # Cases needed to see the gain with 80% power, two-sided 5%. The
        # block error already includes clustering.
        need = t["cases"] * (2.8 * t["se"] / t["mean"]) ** 2
        r["needed"] = dict(cases=need, years=need / (t["cases"] / len(MAIN))) if t["mean"] > 0 else None

        # Known only afterward: outcomes at the default depth.
        for name, k in (("at10", d["depth"] == 10), ("other", d["depth"] != 10)):
            both = main & k
            r[name] = summary(gap(d, both, family["tight"]), block[both])
            r[name]["years_positive"] = sum(gap(d, k & (d["year"] == y), family["tight"]).mean() > 0 for y in MAIN)
    # Direction by distance from the start, the part blamed for the reversal.
    d, block = data["direction"], blocks(data["direction"])
    out["rings"] = {}
    for name, k in (("under 80 km", d["ring"] < 4), ("80-100 km", d["ring"] == 4)):
        k = k & np.isin(d["year"], MAIN)
        out["rings"][name] = summary(gap(d, k, family["tight"]), block[k])
        out["rings"][name]["years_positive"] = sum(gap(d, k & (d["year"] == y), family["tight"]).mean() > 0 for y in MAIN)
    (HERE / "results").mkdir(exist_ok=True)
    (HERE / "results/summary.json").write_text(json.dumps(out, indent=1, default=lambda v: v.item()) + "\n")
    show(out)


def show(out):
    def line(v):
        return f"{v['mean']:+.6f} [{v['range95'][0]:+.6f}, {v['range95'][1]:+.6f}] n={v['cases']}"

    for p, r in out["parts"].items():
        print(f"\n{p}: passes {r['passes']}, worthwhile {r['worthwhile']}, years {r['years_positive']}/10")
        for k in ("tight", "original", "shared", "late", "at10", "other"):
            print(f"  {k:9}", line(r[k]), r[k].get("years_positive", ""))
        print("  98.3%    ", [round(v, 7) for v in r["tight"]["range98"]])
        plain = lambda v: v and {k: round(float(x), 2) for k, x in v.items()}
        print("  hits", plain(r["hits"]), "rank", plain(r["rank"]), "needed", plain(r["needed"]))
        for v in r["years"]:
            print(f"  {v['year']} n={v['cases']:5} gap {v['gap']:+.6f} se {v['se']:.6f} spread {v['spread']:.7f} beaten {v['beaten']:.3f} / {v['beaten_original']:.3f} hits {v['hits']:+d} vs {v['shuffle_hits']:+.1f}")
    for k, v in out["rings"].items():
        print(k, line(v), v["years_positive"])


if __name__ == "__main__":
    main()
