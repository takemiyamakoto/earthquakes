"""Synthetic calibration checks independent of the catalog."""

import unittest
import numpy as np
import assess
import curve
import review
import tails


class Calibration(unittest.TestCase):
    def test_first_and_earlier_only(self):
        np.testing.assert_array_equal(curve.fit({}, 2008), 0.0)
        one = np.zeros((2, 4, curve.M, 3))
        one[0, 3, 4, 0] = 1.0
        beta = curve.fit({2008: one}, 2010)
        self.assertTrue(np.all(beta[0, 3] > 0))
        np.testing.assert_array_equal(beta[1], 0.0)
        with self.assertRaises(ValueError):
            curve.fit({2008: one, 2010: one}, 2010)
        with self.assertRaises(ValueError):
            curve.fit({2010: one}, 2012)

    def test_tridiagonal_reproduction(self):
        rng = np.random.default_rng(11)
        raw = []
        for _ in range(7):
            x = np.array(
                [
                    np.interp(np.linspace(-20, 6, 1000), curve.KNOTS, v)
                    for v in np.eye(curve.M)
                ]
            )
            fisher = (x * rng.uniform(size=1000)) @ x.T
            raw.append(
                np.column_stack(
                    [
                        rng.normal(size=curve.M) * 8,
                        np.diag(fisher),
                        np.r_[np.diag(fisher, 1), 0],
                    ]
                )
            )
        direct = curve.solve(np.sum(raw, axis=0))
        np.testing.assert_allclose(review.independent(raw), direct, rtol=0, atol=1e-14)

    def test_monotone_under_extreme_outcomes(self):
        mom = np.zeros((curve.M, 3))
        mom[::2, 0] = 1e6
        mom[1::2, 0] = -1e6
        beta = curve.solve(mom)
        h = np.geomspace(1e-10, 1e4, 10000)
        b = h / (1 + h)
        x = np.interp(np.log2(h), curve.KNOTS, beta)
        corrected = b + b * (1 - b) * x
        self.assertTrue(np.all(np.diff(corrected) > 0))
        self.assertTrue(np.all((corrected > 0) & (corrected < 1)))
        self.assertTrue(np.all(np.abs(beta) <= 0.8))

    def test_capped_and_saturated_reference(self):
        # Include a cell where 1-exp(-100) rounds to one, with no event.
        means = np.array([0.001, 0.01, 1.0, 100.0])
        rows, mom = curve.reference(
            means,
            means,
            [1.0, 1.0, 1.0],
            np.ones((4, 9)),
            np.array([1, 0, 2, 0]),
            np.full((4, curve.M), 0.8),
            30,
        )
        self.assertTrue(np.isfinite(rows).all())
        self.assertTrue(np.all(rows[:, 7] >= 1))
        np.testing.assert_allclose(rows[:, 0], means.sum())
        np.testing.assert_allclose(mom[..., 0].sum(-1), 2 - (means / (1 + means)).sum())
        np.testing.assert_allclose(assess.grouped(rows)[..., 0].sum(-1), 4)
        np.testing.assert_allclose(assess.grouped(rows)[..., 2].sum(-1), 2)
        np.testing.assert_allclose(assess.grouped(rows)[..., 9].sum(-1), 2)
        self.assertTrue(np.all(rows[:, 2] < -100))

    def test_current_labels_leave_probabilities_fixed(self):
        size = 65
        mu = np.geomspace(1e-7, 20.0, size)
        ratios = np.linspace(0.72, 1.58, 9 * size).reshape(size, 9)
        beta = np.linspace(-0.3, 0.4, curve.M * 4).reshape(4, curve.M)

        def one(n):
            return curve.reference(mu, mu, [0.84, 0.88, 0.3], ratios, n, beta, 7)

        x, a = one(np.zeros(size))
        y, b = one(np.arange(size))
        np.testing.assert_array_equal(x[:, [0, 7]], y[:, [0, 7]])
        fields = [0, 1, 3, 4, 7, 8, 10, 11]
        np.testing.assert_array_equal(
            assess.grouped(x)[..., fields], assess.grouped(y)[..., fields]
        )
        np.testing.assert_array_equal(a[:, :, 1:], b[:, :, 1:])
        self.assertGreater(np.linalg.norm(a[:, :, 0] - b[:, :, 0]), 0.0)

    def test_weighting_and_bands(self):
        raw = np.zeros((2, curve.F))
        raw[:, 1:5] = [[1.0, -3.0, 0.5, -2.0], [2.0, -5.0, 2.5, -4.0]]
        g = assess.grouped(raw)
        g[:, 0, :3] = [[2.0, 1.0, 1.0], [8.0, 1.0, 3.0]]
        g[:, 0, 7:10] = [[2.0, 2.0, 1.0], [8.0, 2.0, 3.0]]
        g[:, 0, 10:13] = g[:, 0, :3]
        old, new, prior = assess.rates(raw.sum(0))
        np.testing.assert_allclose(assess.improved(raw.sum(0)), [0.0, 0.5, 0.5])
        np.testing.assert_allclose(old, [300000.0, -2.0, 0.5])
        np.testing.assert_allclose(new, [300000.0, -1.5, 0.0])
        self.assertAlmostEqual(float(prior[2]), 0.5)
        self.assertNotEqual(float(assess.improved(raw)[:, 0].mean()), 0.0)

    def test_full_block_distribution(self):
        y, b = assess.samples()
        self.assertEqual(y.shape, (20000, 12))
        self.assertEqual(b.shape, (46656, 12))
        np.testing.assert_array_equal(b[:, ::2], b[:, 1::2])
        np.testing.assert_array_equal(b.sum(1), 12)
        np.testing.assert_array_equal(y.sum(1), 12)
        self.assertEqual(int((b[:, 0] == 6).sum()), 1)

    def test_empty_and_populated_tails(self):
        cells = np.array(
            [[100, 5, 0, 0, 0.0, 0.0, 0.0, 0.0], [900, 5, 10, 7, 8.0, 7.5, 0.1, 1.0]]
        )
        values = tails.effect(cells)
        self.assertTrue(np.isnan(values[0, 2]))
        np.testing.assert_allclose(values[1], [1e5 / 900, 0.2, 5.0])
        checked = tails.ranges(cells, np.eye(2))
        self.assertEqual(checked["noMembers"], 1)
        np.testing.assert_allclose(checked["intervals"][2], [5.0, 5.0])

    def test_strict_rule(self):
        r = dict(
            year=[[1.0, 3.0], [2.0, 3.0], [-0.1, 0.1]],
            block=[[0.2, 1.0], [0.1, 0.2], [0.0, 1.0]],
            wins=[8, 6, 5],
            gain=[0.3, 0.1, 0.01],
        )
        e = dict(gain=[1.0, 1.0, 1.0])
        self.assertTrue(assess.verdict(r, e))
        self.assertFalse(assess.verdict(r, dict(gain=[1.0, 0.0, 1.0])))
        r["block"][1][0] = 0.0
        self.assertFalse(assess.verdict(r, e))


if __name__ == "__main__":
    unittest.main()
