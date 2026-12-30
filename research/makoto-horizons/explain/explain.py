"""Exact decomposition of fixed two-part count contrasts and geographic sensitivity."""

import numpy as np
from extract import c, REF, H, HERE, path

NAMES = (
    "Soon",
    "priorRidge",
    "priorCart",
    "priorMix",
    "anchor",
    "separate-ridge",
    "separate-cart",
    "separate-makoto",
)
CHOSEN = "separate-makoto"


def inspect(phase, h, s, ref):
    j = REF.index(ref)
    sumParts = np.zeros((3, 2))
    byreg = {}
    maximum = 0.0
    for y in c.PERIOD[phase]:
        with np.load(path(y, h)) as z:
            delta = z["coef"][:, [2, 5]] - (1 if j == 0 else z["coef"][:, [0, 3]])
            fields = (
                np.concatenate([z["logs"][s, j], -z["mu"][s, None]], axis=0)
                * delta[None, :, :]
            )
            sumParts += fields.sum(1)
            geo = np.bincount(c.a.regions(), fields.sum((0, 2)))
        with np.load(c.CACHE / f"replay-{h}-{y}.npz") as z:
            reg = z["areas"][s]
            diff = reg[:, :, NAMES.index(CHOSEN) + 1] - reg[:, :, NAMES.index(ref) + 1]
            discrepancy = float(np.max(abs(geo - diff.sum(0))))
            assert discrepancy < 1e-6
            maximum = max(maximum, discrepancy)
            for k, q in enumerate(z["quarters"]):
                byreg[int(q)] = byreg.get(int(q), 0) + np.stack(
                    [reg[k, :, 0], diff[k]], axis=1
                )
    regiontime = np.stack(list(byreg.values()))
    regions = regiontime.sum(0)
    obs, gain = regions.sum(0)
    root = c.read(c.OUT / (phase + ".json"))[c.MODES[s]][str(h)]
    m = root["methods"][CHOSEN]
    baseline = root["methods"][ref]
    target = m["totalGain"] - baseline["totalGain"]
    assert (
        obs == root["events"]
        and abs(target - gain) < 1e-6
        and abs(gain - sumParts.sum()) < 1e-6
    )
    refParts = np.array(
        [
            m["first"] - baseline["first"],
            m["repeat"] - baseline["repeat"],
            baseline["expected"] - m["expected"],
        ]
    )
    np.testing.assert_allclose(refParts, sumParts.sum(1), atol=1e-6, rtol=0)

    def omit(arr):
        a = arr.reshape(-1, 2)
        order = np.argsort(-a[:, 1], kind="stable")
        out = []
        for k in (1, 5, 10):
            n, t = a[order[:k]].sum(0)
            out.append(
                dict(
                    k=k,
                    removedEvents=int(n),
                    removedGain=float(t),
                    remaining=float((gain - t) / (obs - n)),
                )
            )
        return out

    def describe(k):
        idx = np.flatnonzero(c.a.regions() == k)
        i = c.a.START.searchsorted(idx, side="right") - 1
        lat = np.degrees(np.arcsin((2 * c.a.START[i] + c.a.WIDTH[i]) / c.N - 1))
        lon = np.rad2deg(np.angle(np.exp(1j * np.deg2rad(c.a.LONG[idx])).sum()))
        return dict(
            index=int(k),
            lat=round(float(lat.mean()), 2),
            lon=round(float(lon), 2),
            n=int(regions[k, 0]),
            gain=float(regions[k, 1]),
        )

    return dict(
        events=int(obs),
        total=float(gain),
        gain=float(gain / obs),
        terms=sumParts.tolist(),
        heads=sumParts.sum(0).tolist(),
        rows=sumParts.sum(1).tolist(),
        regionsWon=int((regions[:, 1] > 0).sum()),
        regionCount=len(regions),
        largest=describe(np.argmax(regions[:, 1])),
        smallest=describe(np.argmin(regions[:, 1])),
        omitRegions=omit(regions),
        omitBlocks=omit(regiontime),
        maxRegionError=maximum,
        regions=regions.tolist(),
    )


if __name__ == "__main__":
    results = {}
    for phase in ("replay", "extension"):
        results[phase] = {}
        for h in H:
            out = {}
            results[phase][str(h)] = out
            for s, name in enumerate(c.MODES):
                out[name] = {}
                for ref in REF:
                    r = inspect(phase, h, s, ref)
                    out[name][ref] = r
                    print(
                        phase,
                        h,
                        name,
                        ref,
                        round(r["total"], 3),
                        np.round(r["heads"], 3),
                        np.round(r["rows"], 3),
                        r["regionsWon"],
                        np.round([a["remaining"] for a in r["omitRegions"]], 6),
                        flush=True,
                    )
    c.save(HERE / "results.json", results)
