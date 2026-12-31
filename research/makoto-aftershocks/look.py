"""Plain counts behind the law. Reads results/parents-*.csv, fits nothing."""
import csv, json, math, os, random, collections
here = os.path.dirname(os.path.abspath(__file__))
def load(tier):
    with open(f"{here}/results/parents-{tier}.csv") as f:
        rows = [{k: float(v) for k, v in r.items()} for r in csv.DictReader(f)]
    return [r for r in rows if r["share"] > 0]
def ratio(p):
    """Aftershocks above background, over what size alone predicts."""
    s = lambda k: sum(r[k] for r in p)
    return (s("count") - s("background")) / (s("universal expected") - s("background"))
def region(r):
    return int((r["latitude"] + 90) / 20), int(((r["longitude"] + 180) % 360) / 20), int(r["year"])
def span(p, draws=1000):
    """95% range of the ratio over 20-degree region-years."""
    rng, g = random.Random(5), collections.defaultdict(lambda: [0., 0.])
    for r in p:
        a = g[region(r)]
        a[0] += r["count"] - r["background"]; a[1] += r["universal expected"] - r["background"]
    v = [tuple(x) for x in g.values()]
    out = []
    for _ in range(draws):
        d = rng.choices(v, k=len(v)); out.append(sum(x[0] for x in d) / max(1e-9, sum(x[1] for x in d)))
    out.sort(); return out[draws // 40], out[-1 - draws // 40]
def line(name, p):
    if len(p) < 20: return None
    lo, hi = span(p); none = sum(r["count"] == 0 for r in p) / len(p)
    top = max(p, key=lambda r: r["count"]); rest = [r for r in p if r is not top]
    print(f"  {name:34} n {len(p):4d}  {ratio(p):5.2f}x [{lo:.2f}, {hi:.2f}]  without largest {ratio(rest):5.2f}x  none {none:4.0%}")
    return dict(group=name, parents=len(p), ratio=ratio(p), low=lo, high=hi, without_largest=ratio(rest), none=none, aftershocks=sum(r["count"] for r in p))
def bins(rows, key, n, name):
    rows = sorted(rows, key=key); print(name)
    return [line(f"{key(p[0]):.2f} to {key(p[-1]):.2f}", p) for i in range(n) if (p := rows[i * len(rows) // n:(i + 1) * len(rows) // n])]
