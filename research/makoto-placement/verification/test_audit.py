"""Synthetic checks that cannot access evaluation labels or fitted results."""

import unittest
import math
from itertools import product
import aggregates
import numpy as np
import geometry_check as g
import metrics
import clock_check
from predictions import allocations, normalized, nonlinear, route


class Geometry(unittest.TestCase):
    def test_center_id(self):
        pts = g.centers()
        self.assertEqual(len(pts), g.N)
        self.assertEqual(g.home(0, 180), g.home(0, -180))
        for j in (0, 1, 3109, 21222, 108319, 130391):
            a, b = pts[j] / g.D
            self.assertEqual(g.home(a, b), j)

    def test_wrap(self):
        pts = np.radians([[0.0, -179.8], [0.0, -178.0]])
        idx, d, a = g.relative(0.0, 179.8, pts, 150)
        np.testing.assert_array_equal(idx, [0])
        self.assertAlmostEqual(float(d[0]), 0.4 * g.EARTH * g.D)
        self.assertAlmostEqual(float(a[0]), math.pi / 2)
        _, n, b = g.relative(89.8, 0.0, np.radians([[89.8, 180.0]]), 150)
        self.assertAlmostEqual(n[0], d[0])
        self.assertAlmostEqual(b[0], 0.0)

    def test_axis(self):
        pts = np.array([[0.0, -g.D, 15], [0, g.D, 15], [0, 0, 16]])
        u, v, n = g.axis(0, 0, pts)
        self.assertGreater(u, 0.0)
        self.assertAlmostEqual(v, 0.0)
        self.assertGreater(n, 1.0)
        self.assertLess(n, 2.0)
        single = g.axis(0, 0, pts[-1:])
        self.assertEqual(single, (0.0, 0.0, 1.0))
        self.assertEqual(g.axis(0, 50, pts), (0.0, 0.0, 0.0))
        # Duplicating every report in one quarter cannot strengthen the axis.
        np.testing.assert_allclose(
            g.axis(0, 0, np.vstack((pts, pts[:2]))), (u, v, n), atol=1e-14
        )
        pts[:, [0, 1]] = pts[:, [1, 0]]
        a, b, _ = g.axis(0, 0, pts[pts[:, 0].argsort()])
        self.assertAlmostEqual(-a, u)
        self.assertAlmostEqual(b, 0.0)

    def test_availability(self):
        at = 7.0

        def r(t, m=4.3):
            return np.array([t, 30.0, 170.0, m])

        self.assertIsNone(g.adjusted(r(at), at, 0))
        self.assertIsNone(g.adjusted(r(-0.01), at, 0))
        self.assertEqual(g.adjusted(r(0), at, 1), (0.0, 30.0, 170.0, 4.3))
        self.assertEqual(g.adjusted(r(5), at, 1), (5.0, 30.0, 170.0, 4.3))
        self.assertIsNone(g.adjusted(r(6), at, 1))
        self.assertIsNotNone(g.adjusted(r(6, 5.8), at, 1))
        self.assertIsNone(g.adjusted(r(6.98, 5.8), at, 1))
        self.assertAlmostEqual(g.adjusted(r(6.0, 5.8), at, 1)[3], 6.0)

    def test_history_cutoff(self):
        days = np.array([8.99, 9.0, 4391.99, 4392.0, 4400.0])
        records = np.column_stack((days, np.zeros((5, 3))))
        history = g.historical(records, 4401)
        self.assertEqual(len(history), 2)


class Rates(unittest.TestCase):
    def test_tie_break(self):
        z = np.array(
            [
                [3, 9, 2, 4.2, 50, 0, 0, 1],
                [3, 9, 1, 4.2, 50, 0, 0, 1],
                [3, 14, 1, 4.2, 50, 0, 0, 1],
            ]
        )
        c, r, x = allocations(z, [], 4, 1, np.ones(16), {"sequence": np.ones(16)})
        np.testing.assert_array_equal(r, [1, 1])
        np.testing.assert_array_equal(c, [9, 14])
        np.testing.assert_array_equal(x[:, [6, 10, 11, 12]], 0)

    def test_conservation(self):
        groups = [0, 4, 2, 0, 4]
        means = np.array([1.0, 7.0, 4.0, 2.0, 3.0])
        d = np.arange(10).reshape(5, 2) * 0.1
        z, e = normalized(groups, means, d)
        self.assertLess(e, 1e-12)
        np.testing.assert_allclose(z[2], 4)
        np.testing.assert_allclose(z[[0, 3]].sum(0), 3)
        np.testing.assert_allclose(z[[1, 4]].sum(0), 10)
        np.testing.assert_allclose(z, normalized(groups, means, d + 0.2)[0])

    def test_integer(self):
        raw = np.array([[-1], [0], [1]], int)
        axes = [[0]]
        rule = dict(a={"w": [1], "b": 0}, b={"w": [-1], "b": 0}, cut=0, left=0, right=1)
        np.testing.assert_array_equal(route(rule, raw.T * 64, []), [1, 0, 1])
        fit = dict(
            axes=axes,
            rules=[
                {
                    "relu": {"units": [{"b": 0, "w": [1]}]},
                    "deep": {"units": []},
                    "geometry": {"tree": rule},
                }
            ],
            makoto={"alpha": [8, 0, 1], "remove": [0.0]},
        )
        np.testing.assert_allclose(nonlinear(raw, fit, "makoto"), [1, 0, 2])


class Scoring(unittest.TestCase):
    def test_paired_draws(self):
        blocks = np.array([[3, 1, 2], [9, 5, -3], [6, 15, 14]], float)
        samples = blocks[np.array(list(product(range(3), repeat=3)))].sum(1)
        ratios = (samples[:, 1] - samples[:, 2]) / samples[:, 0]
        got = aggregates.interval(blocks.tolist(), 1, 2)
        np.testing.assert_allclose(got, np.quantile(ratios, [0.025, 0.975]))
        self.assertEqual(sum(w for _, w in aggregates.counts(6)), 46656)

    def test_boundaries(self):
        m = np.array([0.5, 1e-5, 0.25, 1e3])
        h = np.array([3.0, 1.8, 3.0, 0.8])
        n = np.array([1, 0, 7, 0])
        brier, ll, bands = metrics.probability_metrics(m, h, n)
        self.assertAlmostEqual(brier, 0.5**2 + 1e-10 + 0.75**2 + 1.0)
        self.assertAlmostEqual(ll, math.log(0.125) + math.log1p(-1e-5) - 800.0)
        np.testing.assert_allclose(
            bands[[2, 8, 9]], [[1, 1e-5, 0], [1, 0.25, 1], [2, 1.5, 1]]
        )

    def test_exposure(self):
        n = np.array([2, 0, 0, 1])
        v = np.array([2.0, 4.0, 8.0, 16.0])
        base = v / 2
        z, raw = metrics.gains(v, base, n)
        log = math.log(2)
        np.testing.assert_allclose(z, (15, log * 3 - 15, 2 * log, log))
        np.testing.assert_allclose(raw, (log * 2 - 1.0, -2.0, -4.0, log - 8.0))
        order, hits = metrics.captures(np.ones(4), n, (1, 3, 4))
        np.testing.assert_array_equal(order, np.arange(4))
        np.testing.assert_array_equal(hits, [2, 1, 2, 1, 3, 2])

    def test_jitter(self):
        t = 0.05 / 86400.0
        # The elapsed-times convention in the dataset is nonnegative.
        self.assertEqual(clock_check.jitters(t), (1, -1))
        self.assertEqual(clock_check.visible(10, 4.3, 12, 1, False), 4.3)
        self.assertEqual(clock_check.visible(10, 4.3, 12, 1, True), 4.5)
        self.assertIsNone(clock_check.visible(10, 4.1, 11.2, -1, False))


if __name__ == "__main__":
    unittest.main()
