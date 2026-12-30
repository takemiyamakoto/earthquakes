"""Checks added after the result was seen. Writes results/sensitivity.json."""

import json

import numpy as np

import report as r


def grid(d, size):
    a = np.floor((d["lat"] + 90) / size) * 1000 + np.floor(((d["lon"] + 180) % 360) / size)
    return np.unique(d["year"] * 1e6 + a, return_inverse=True)[1]


def main():
    names, family, data = r.load()
    out = {}
    for p in ("direction", "map"):
        d = data[p]
        main = np.isin(d["year"], r.MAIN)
        x = r.gap(d, np.ones(len(main), bool), family["tight"])
        years = np.array([x[d["year"] == y].mean() for y in r.MAIN])
        early = (d["year"] >= 2005) & (d["year"] < 2014)
        v = out[p] = {}
        for size in (5, 20, 40):
            v[f"{size}-degree squares by year"] = r.summary(x[main], grid(d, size)[main])
        v["whole years"] = r.summary(x[main], d["year"][main].astype(int))
        v["10-degree squares, all years together"] = r.summary(x[main], grid(d | dict(year=0 * d["year"]), 10)[main])
        v["2005-2023"] = r.summary(x[early | main], r.blocks(d)[early | main])
        v["2014-2025"] = r.summary(x[d["year"] >= 2014], r.blocks(d)[d["year"] >= 2014])
        v["year t"] = years.mean() / (years.std(ddof=1) / len(years) ** 0.5)
        v["without one year"] = [x[main & (d["year"] != y)].mean() for y in r.MAIN]
        total = np.bincount(r.blocks(d)[main], x[main])
        order = np.sort(total)[::-1]
        v["blocks"] = int((np.bincount(r.blocks(d)[main]) > 0).sum())
        v["total"] = total.sum()
        v["without best blocks"] = {k: (total.sum() - order[:k].sum()) / main.sum() for k in (1, 3, 10)}
        v["per case sd"] = x[main].std()
    (r.HERE / "results/sensitivity.json").write_text(json.dumps(out, indent=1, default=lambda a: a.item()) + "\n")
    for p, v in out.items():
        print(p)
        for k, a in v.items():
            if isinstance(a, dict) and "range95" in a:
                print(f"  {k:40} {a['mean']:+.6f} [{a['range95'][0]:+.6f}, {a['range95'][1]:+.6f}]")
            else:
                print(f"  {k:40}", a)


if __name__ == "__main__":
    main()
