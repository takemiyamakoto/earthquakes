"""Read-only checks of city membership, products, correction and paired intervals."""

import sys
import numpy as np
import circles as c
from checks import check_seal, read

sys.path.insert(0, str(c.FIRST / "audit"))
import issues  # noqa: E402


def inside(lat, lon, x, y):
    phi = np.deg2rad(lat)
    theta = np.deg2rad(x)
    cos = np.sin(phi) * np.sin(theta) + np.cos(phi) * np.cos(theta) * np.cos(
        np.deg2rad(lon - y)
    )
    return cos >= np.cos(150 / 6371)


def labels(panel, report):
    t, lat, lon = c.catalog(2026)
    a, b = c.coordinates()
    result = {}
    hit = np.array([inside(a, b, x, y) for x, y in zip(lat, lon, strict=True)])
    for h in c.DAYS:
        p = panel[str(h)]
        issue = ((t - c.o.a.daynum(2026)) // h).astype(int)
        ix = issue < len(p["counts"])
        expected = np.zeros((len(p["counts"]), c.J), int)
        np.add.at(expected, issue[ix], hit[ix])
        np.testing.assert_array_equal(expected[:, c.N :], p["counts"])
        with np.load(c.path(2026, h)) as archive:
            np.testing.assert_array_equal(expected, archive["n"])
        bins = np.bincount(hit[ix, : c.N].sum(1))
        assert (
            bins @ np.arange(len(bins))
            == report[str(h)]["global"]["revised"]["incidences"]
        )
        result[str(h)] = bins.tolist()
    return result


def reconstruct(q, lam):
    k = q.astype(int)
    cols = [
        k % 2,
        (k // 2) % 8,
        (k // 16) % 4,
        (k // 64) % 8,
        (k // 512) % 8,
        k // 4096 - 5,
    ]
    x = np.column_stack(
        (
            np.round(np.log2(lam)).clip(-40, 8),
            np.full(len(k), np.log2(30)),
            *reversed(cols),
        )
    )
    rec = read("fits/2026.json")
    z = np.clip(np.rint(32 * (x - rec["center"]) / rec["sd"]), -128, 128) / 32
    m = np.column_stack((np.ones(len(k)), z))
    linear = (m @ rec["beta"]).clip(-0.85, 0.85)
    a = [linear]
    for tag in ("cart", "makoto"):
        v = rec[tag]
        offset = -(m @ v["remove"])
        for val, w in zip(issues.terms(rec, z.T, tag), v["alpha"], strict=True):
            offset += val * w
        a.append(linear + offset.clip(-0.35, 0.35))
    return lam[:, None] * np.exp(np.column_stack(a))


def first(panel, report):
    with np.load(c.path(2026, 30)) as data:
        keys = data["keys"]
        lam = data["hazard"].astype(float)
        truth = data["n"] > 0
        base = data["base"]
        ids = np.floor(data["t"] / 91.3125).astype(int)
    lat = np.repeat(
        np.rad2deg(np.arcsin((2 * c.o.a.START + c.o.a.WIDTH) / c.o.N - 1)), c.o.a.WIDTH
    )
    mask = [inside(lat, c.o.a.LONG, d["lat"], d["lon"]) for d in c.CITIES]
    rates, coeff = issues.coefficients(2026)
    mark = issues.predict(coeff, issues.feature_grid(30))
    errors = [0.0, 0.0]
    for row, mode in zip(c.o.grids(30, 2026), c.MODES):
        s, d, mu, factors, ratio, _, _, rel, flags, profile = row
        prev, q = issues.previous_models(30, 2026, s, mu, factors, ratio)
        extra = issues.extra_models(prev, q, rel, flags, profile, rates, mark)
        m, p, _ = extra[3]
        expected = []
        for i in mask:
            expected.append(
                [
                    -np.expm1(-mu[i].sum()),
                    -np.expm1(-q * mu[i].sum()),
                    1 - np.prod(1 - prev[7][1][i]),
                    -np.expm1(-m[i].sum()),
                    1 - np.prod(1 - p[i]),
                ]
            )
        u = reconstruct(keys[s].ravel(), lam[s].ravel()).reshape(11, c.J, 3)
        probs = -np.expm1(-u)
        prediction = np.column_stack((expected, probs[0, c.N :]))
        errors[0] = max(
            errors[0], issues.compare(prediction, panel["30"][mode][0], 1.0e-8)
        )
        actual = truth[:, : c.N, None]
        learned = np.stack(
            [
                np.square(probs[:, : c.N] - actual).sum(1),
                np.where(actual, np.log(probs[:, : c.N]), -u[:, : c.N]).sum(1),
            ],
            axis=2,
        )
        data = np.concatenate((base[s, :, 0, :, :2], learned), axis=1)
        idx = np.random.default_rng(3).integers(
            len(set(ids)), size=(2000, len(set(ids)))
        )
        weights = np.stack([(ids == v).astype(int) for v in sorted(set(ids))])[idx].sum(
            1
        )
        scores = np.tensordot(weights, data, axes=(1, 0))
        delta = scores - scores[:, [-1]]
        delta[:, :, 0] *= 1.0e6 / (weights.sum(1, keepdims=True) * c.N)
        delta[:, :, 1] /= -(weights @ actual.sum(1))
        bounds = np.percentile(delta, [2.5, 97.5], axis=0)
        for j, key in enumerate(c.NAMES):
            published = report["30"]["global"][mode]["methods"][key]
            errors[1] = max(
                errors[1],
                issues.compare(
                    bounds[:, j, :].T,
                    [published["brierRange"], published["logRange"]],
                    1.0e-7,
                ),
            )
    return errors


if __name__ == "__main__":
    check_seal()
    panel = read("panel.json")["horizons"]
    report = read("extension.json")["days"]
    coverage = labels(panel, report)
    err, ci = first(panel, report)
    outcome = dict(
        coverageByMultiplicity=coverage, maxProbabilityError=err, maxRangeError=ci
    )
    print(outcome)
    c.o.SAVE(c.HERE / "verification.json", outcome)
