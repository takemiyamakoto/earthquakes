"""Numerical and geometric checks on the retrospective analysis."""

import math
import unittest

import diagnose as d
import world
import occurrence

import numpy as np


class TestAudit(unittest.TestCase):
    def test_plan(self):
        d.verify()

    def test_score_sign_first_and_repeats(self):
        y = np.array([0.0, 1.0, 3.0])
        mu = np.array([2.0, 3.0, 4.0])
        cart = np.array([1.0, 3.0, 2.0])
        deep = np.array([2.0, 2.0, 5.0])
        delta = dict(ridge=np.zeros(3), cart=np.log(cart / mu), deep=np.log(deep / mu))
        terms = d.aggregate(y, mu, delta)
        stats = d.total(terms, 3)
        self.assertAlmostEqual(stats["firstLog"], math.log(3 / 2) + math.log(2 / 5))
        self.assertAlmostEqual(stats["repeatLog"], 2 * math.log(2 / 5))
        self.assertAlmostEqual(stats["penalty"], 3)
        self.assertAlmostEqual(terms["cartMinusDeep"][0], 1)
        expected = (y * np.log(cart) - cart).sum() - (y * np.log(deep) - deep).sum()
        self.assertAlmostEqual(stats["cartMinusDeep"], expected)
        self.assertAlmostEqual(stats["cartVsSoon"] - stats["deepVsSoon"], expected)

    def test_closed_lower_bins_and_ties(self):
        rows = np.zeros(5, dtype=[("mu", float), ("x", float, (16,))])
        rows["mu"] = [0.0001, 0.001, 0.01, 0.1, 1.0]
        rows["x"][:, 3] = [4.0, 5.0, 6.0, 7.0, 8.0]
        rows["x"][:, 2] = np.log1p([1.0, 7.0, 10.0, 23.0, 48.0])
        delta = dict(
            ridge=np.zeros(5),
            cart=np.array([-1.0, -1.0, 0.0, 1.0, 1.0]),
            deep=np.array([1.0, 0.0, 0.0, -1.0, 1.0]),
        )
        g = {
            k: [names[i] for i in idx] for k, idx, names in d.group_indices(rows, delta)
        }
        self.assertEqual(g["soon"], ["0", "0.001", "0.01", "0.1", "1"])
        self.assertEqual(g["maxM"], ["0", "5", "6", "7", "7"])
        self.assertEqual(g["ageH"], ["0", "6", "6", "6", "24"])
        self.assertEqual(
            g["cartDeepVsRidge"],
            ["down-up", "down-same", "same-same", "up-down", "up-up"],
        )

    def test_antimeridian_and_disc(self):
        c = d.label(-22.0, 179.9)
        near = world.disc(c)
        self.assertIn(d.label(-22.0, -179.9), near)
        self.assertIn(c, near)
        self.assertNotIn(d.label(-22.0, -173.0), near)
        _, xyz = world.geography()
        brute = np.flatnonzero(xyz @ xyz[c] >= world.CUTOFF)
        np.testing.assert_array_equal(near, brute)

    def test_probability_counts_once(self):
        mu = np.array([0.1, 0.1, 0.1, 1000.0])
        y = np.array([0, 1, 10, 0])
        p, count, binary, brier = occurrence.contribution(mu, y, 0.8)
        self.assertAlmostEqual(binary[-1], -800.0)
        self.assertAlmostEqual(binary[0], -0.08)
        self.assertAlmostEqual(binary[1], np.log(-math.expm1(-0.08)))
        self.assertEqual(binary[2], binary[1])
        self.assertAlmostEqual(count[2] - count[1], 9 * math.log(0.1))
        self.assertEqual(brier[1], brier[2])
        self.assertAlmostEqual(brier[0], -(p[0] ** 2))

    def test_resample_denominators(self):
        data = np.tile([5, 3, 10, 1.0, -1.0, 0.5], (8, 1))
        r = occurrence.interval(data)
        for k, v in (
            ("countPerEvent", 0.2),
            ("binaryPerOccupied", -1 / 3),
            ("brierReductionPerMillion", 50000.0),
        ):
            np.testing.assert_allclose(r[k], [v, v])

    def test_complete_windows(self):
        c = d.label(80.0, 170.0)
        truth = {t: {c: [["a", 5.2]]} for t in range(8)}
        span, cases = world.windows([{"t": t} for t in range(8)], truth)
        self.assertEqual(len(cases), 2)
        self.assertEqual(list(map(len, span)), [1, 2, 2, 2, 2, 2, 2, 1])

    def test_omission_changes_denominator(self):
        out = world.omit(1.0, 12, 1.8, 8)
        self.assertEqual(out["events"], 4)
        self.assertAlmostEqual(out["perEvent"], -0.2)
        self.assertIsNone(world.omit(1.0, 12, 1.0, 12)["perEvent"])


if __name__ == "__main__":
    unittest.main()
