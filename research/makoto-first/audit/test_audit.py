"""Synthetic checks independent of earthquake outcomes and scoring code."""

from itertools import product
from math import log

import numpy as np
import unittest

import aggregate as ag
import issues as i


class FirstMark(unittest.TestCase):
    def test_continuous_gradient(self):
        eta = np.array([-3.0, -0.25, 1.4, 3.8])
        m = np.array([2.0e-7, 0.2, 1.0, 6.0])
        y = np.array([1, 1, 2, 11])
        w = -np.expm1(-m) / m

        def terms(x):
            q = 1 / (1 + np.exp(-x) * 0.08 / 0.92)
            p = q * w
            return (np.log(p) + (y - 1) * np.log1p(-p)) / 6

        value, gradient, info = i.fit.mark_loss(eta, w, y)
        self.assertAlmostEqual(value, terms(eta).sum(), places=12)
        eps = 1.0e-5
        numeric = (terms(eta + eps) - terms(eta - eps)) / (2 * eps)
        np.testing.assert_allclose(gradient, numeric, atol=1.0e-10, rtol=0)
        # Negative curvature treating the expected number of successes
        # in the working Binomial likelihood as one.
        p = w / (1 + np.exp(-eta) * 0.08 / 0.92)

        def deriv(x):
            return i.fit.mark_loss(x, w, 1 / p)[1]

        curvature = (deriv(eta - eps) - deriv(eta + eps)) / (2 * eps)
        np.testing.assert_allclose(info, curvature * p * y, atol=1.0e-10, rtol=0)

    def test_grid(self):
        for h in (1, 7, 30):
            table = i.feature_grid(h)
            np.testing.assert_array_equal(table, i.o.mark_inputs(np.arange(26460), h))
            np.testing.assert_array_equal(
                i.codes(
                    2 ** table[:, 0],
                    2 ** table[:, 2],
                    table[:, 4:8].sum(1).astype(int),
                    (table[:, 3] * 3 + table[:, 8]).astype(int),
                ),
                np.arange(26460),
            )

    def test_thresholds(self):
        m = 2.0 ** np.array(
            [-45, -19, -18, -17.749999999, 0.249999999, 0.250000001, 6.0, 10.0]
        )
        r = 2.0 ** np.array(
            [-45, -3, -2.499999999, -2, 0.499999999, 0.500000001, 8.0, 10.0]
        )
        flags = np.arange(8) % 5
        profile = np.arange(8)
        ids = i.codes(m, r, flags, profile)
        np.testing.assert_array_equal(ids, i.o.mark_code(m, r, flags, profile))
        np.testing.assert_array_equal(
            i.feature_grid(1)[ids, 0], [-18, -18, -18, -17.5, 0, 0.5, 6, 6]
        )
        np.testing.assert_array_equal(
            i.feature_grid(1)[ids, 2], [-3, -3, -2, -2, 0, 1, 8, 8]
        )

    def test_quantized_reports(self):
        z = np.zeros(7, dtype=i.o.a.DYN)
        z["day"] = 3
        z["cell"] = np.arange(7)
        z["z"][:, 24] = [32] * 6 + [0]
        z["z"][:, 3] = [-21, -21, -1, 0, 21, 22, 22]
        z["z"][:, 4] = [-10, -9, -10, -10, -10, -10, -10]
        out = i.flags_from_archive(z, 3)
        np.testing.assert_array_equal(out[:7], [1, 2, 1, 3, 3, 4, 0])
        np.testing.assert_array_equal(out, i.o.reports(z, 3))


class Scores(unittest.TestCase):
    def test_placement_and_tied_rank(self):
        m = np.ones(6530)
        n = np.zeros(len(m), int)
        n[[0, 6519, 6520]] = [1, 2, 7]
        p = -np.expm1(-m)
        r = i.score(m / 2, n, (m, p, -m))
        self.assertAlmostEqual(r[1], 10 * log(2) - len(m) / 2)
        self.assertAlmostEqual(r[2], 3 * log(2))
        self.assertAlmostEqual(r[3], 7 * log(2))
        self.assertAlmostEqual(r[5], 3 * log(p[0]) - 6527)
        np.testing.assert_array_equal(r[6:8], [3, 2])
        self.assertEqual(r[-1], 3)

    def test_orders(self):
        labels = np.array([2, 4, 10])
        raw = np.column_stack([labels, np.zeros(3), [1, -1, 5]])
        pair, individual = ag.count_ranges(raw, 1, True)
        vals = []
        for draw in product(range(3), repeat=3):
            a = raw[list(draw)].sum(0)
            vals.append(a[-1] / a[0])
        np.testing.assert_allclose(pair[1], [0, 0])
        np.testing.assert_allclose(pair[0], np.quantile(vals, [0.025, 0.975]))
        np.testing.assert_allclose(pair[0], individual[1])
        self.assertEqual(ag.count_ranges(raw[:1], 1, True), (None, None))

    def test_calibration_signs(self):
        t = np.array([2, 5, 9, 120, 180, 240, 270, 400, 510])
        labels = np.ones((len(t), 2))
        labels[:, 1] = np.arange(1, 10)
        d = np.zeros((len(t), 2, 6))
        d[:, 0, 4] = i.N / 1e6
        d[:, 1, 5] = labels[:, 1] / 4
        result = ag.probability_ranges(t, labels, d, 1)
        np.testing.assert_allclose(result[0], [[1.0, 1.0], [0.25, 0.25]])
        np.testing.assert_allclose(result[1], 0)

    def test_quarter_sums(self):
        data = np.arange(2 * 7 * 25 * 38).reshape(2, 7, 25, 38)
        mask = np.array([True, False, True, False, False, True, True])
        actual = data[:, :, :17, 1][:, mask].sum(1)
        np.testing.assert_array_equal(
            actual, sum(data[:, k, :17, 1] for k in (0, 2, 5, 6))
        )

    def test_comparison_stops(self):
        with self.assertRaises(ArithmeticError):
            i.compare(np.zeros(2), np.array([0.0, 1.0e-5]))
        with self.assertRaises(ArithmeticError):
            i.compare(0, np.nan)


if __name__ == "__main__":
    unittest.main()
