"""Sign, units, geometry, empty exposure, clipping and score tests."""

import unittest
import numpy as np

import circles as c
import experiment as e
import learner as l


class Geography(unittest.TestCase):
    def test_radius_boundary(self):
        kilometers = np.array([149.999, 150.001])
        lon = 179.98 + np.rad2deg(kilometers / c.EARTH)
        p = c.o.spatial.xyz(np.zeros(2), (lon + 180) % 360 - 180)
        center = c.o.spatial.xyz(np.array([0.0]), np.array([179.98]))
        np.testing.assert_array_equal(
            np.linalg.norm(p - center, axis=1) <= c.R, [True, False]
        )

    def test_spherical_bins(self):
        lat, lon = c.coordinates()
        self.assertAlmostEqual(np.sin(np.radians(lat[: c.N])).sum(), 0.0, places=9)
        centers = np.repeat(
            np.arcsin((2 * c.o.a.START + c.o.a.WIDTH) / c.o.N - 1), c.o.a.WIDTH
        )
        a = np.deg2rad(c.o.a.LONG)
        ix, first = c.members()
        for i in (0, 50, 3000, c.N - 1, c.N, c.J - 1):
            y = np.deg2rad(lat[i])
            x = np.deg2rad(lon[i])
            d = (
                np.sin((centers - y) / 2) ** 2
                + np.cos(y) * np.cos(centers) * np.sin((a - x) / 2) ** 2
            )
            expected = np.flatnonzero(2 * c.EARTH * np.arcsin(np.sqrt(d)) <= 150)
            last = first[i + 1] if i + 1 < c.J else len(ix)
            np.testing.assert_array_equal(ix[first[i] : last], expected)
            self.assertEqual(c.pool(np.ones(c.o.N))[i], len(expected))

    def test_calendar_counts(self):
        days = c.o.a.ledger(30, 2010)
        counts = c.outcomes(2010, 30, days)
        t, lat, lon = c.catalog(2010)
        for j in (0, len(days) - 1):
            use = (t >= days[j]["t"]) & (t < days[j]["ends"])
            for i, k in enumerate(c.CITIES):
                y = np.deg2rad(lat[use])
                y0 = np.deg2rad(k["lat"])
                angle = np.deg2rad(lon[use] - k["lon"])
                d = np.arccos(
                    np.clip(
                        np.cos(y) * np.cos(y0) * np.cos(angle) + np.sin(y) * np.sin(y0),
                        -1,
                        1,
                    )
                )
                self.assertEqual(int((d * c.EARTH <= 150).sum()), counts[j, c.N + i])


class Likelihood(unittest.TestCase):
    def test_grouped_zeros(self):
        base = np.array([0.3, 0.25, 0.5, 0.9])
        y = np.array([True, False, True, False])
        eta = np.array([1.0, 0.2, -0.4, 0.2])
        v, g, w = l.objective(eta, base, y)
        xx, gg, ww = l.objective(eta[:3], np.array([0.3, 1.15, 0.5]), y[:3])
        self.assertAlmostEqual(v, xx)
        self.assertAlmostEqual(gg[1], g[1] + g[3])
        self.assertAlmostEqual(ww[1], w[1] + w[3])
        self.assertAlmostEqual(v * 6, c.scores(y, base * np.exp(eta))[1])

    def test_sign(self):
        m = np.array([1.0e-5, 0.01, 0.3, 3.0, 75.0, 0.6])
        z = np.array([True, False, True, True, False, True])
        x = np.zeros(len(z))
        v, g, w = l.objective(x, m, z)
        for j in range(len(m)):
            d = np.zeros(len(m))
            d[j] = 1.0e-5
            a, ga, _ = l.objective(x + d, m, z)
            b, gb, _ = l.objective(x - d, m, z)
            self.assertAlmostEqual((a - b) / 2.0e-5, g[j], places=8)
            self.assertAlmostEqual((gb[j] - ga[j]) / 2.0e-5, w[j], places=8)
            self.assertEqual(g[j] > 0, z[j])

    def test_precision_and_clipping(self):
        key = np.array([0, 65529], np.uint16)
        ix = l.codes(key, np.array([1e-16, 1e5]))
        raw = l.unpack(ix, 30)
        np.testing.assert_array_equal(raw[:, 0], [-40, 8])
        np.testing.assert_array_equal(raw[:, 2], [-5, 10])
        np.testing.assert_array_equal(raw[:, 6], [0, 4])
        self.assertTrue(np.all(ix < l.LIMIT))

    def test_singletons(self):
        lam = np.array([0.01, 1.0, 100.0])
        z = np.array([True, False, False])
        b = c.scores(z, lam)
        self.assertAlmostEqual(b[1], np.log(-np.expm1(-0.01)) - 101.0)
        self.assertEqual(b[2::3].sum(), 3)
        self.assertEqual(b[4::3].sum(), 1)

    def test_quarter_sign(self):
        t = np.array([2, 74, 105, 180, 244])
        raw = np.zeros((2, 5, 2, 8, c.F))
        raw[0, :, 0, :, 2] = c.N
        raw[0, :, 0, :, 4] = 1
        raw[0, :, 0, 0, :2] = [0.25, -1.0]
        out = e.report(dict(t=t, raw=raw, labels=np.ones((5, 2))), 0, 0)
        r = out["methods"][c.NAMES[0]]
        np.testing.assert_allclose(r["brierRange"], [0.25e6 / c.N] * 2)
        np.testing.assert_allclose(r["logRange"], [1.0, 1.0])


if __name__ == "__main__":
    unittest.main()
