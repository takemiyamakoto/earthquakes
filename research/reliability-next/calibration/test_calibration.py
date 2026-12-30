"""Independent checks for monotone fitting, native scoring and paired summaries."""

import unittest

import numpy as np

from run import PRIOR, KNOTS, basis, probabilities, fit, evaluate, objective
from report import EDGES, bootstrap_histogram, losses, pairs


class Calibration(unittest.TestCase):
    @staticmethod
    def example():
        mu = np.r_[
            1e-12,
            1e-7,
            1e-6,
            0.00011,
            0.0013,
            0.0099,
            0.02,
            0.04,
            0.08,
            0.22,
            0.35,
            0.65,
            1.5,
            5.0,
            12.0,
            KNOTS[1:],
        ]
        y = np.array([0, 0, 0, 0, 1, 0, 2, 0, 0, 1, 2, 1, 0, 3, 1, 1, 1, 1, 0, 0, 1])
        return mu, y

    def test_scores(self):
        x, y = self.example()
        curves = np.stack([PRIOR, PRIOR * 0.7])
        scores, total, occupied = evaluate(x, y, 0.82, curves)
        np.testing.assert_allclose(total, basis(x).sum(0), atol=1e-13)
        np.testing.assert_array_equal(occupied, x[y > 0])
        rows = [
            -np.expm1(-x * 0.82),
            x / (1.0 + x),
            *[probabilities(x, s) for s in curves],
        ]
        high = rows[0] >= 0.5
        hit = y > 0
        for p, r in zip(rows, scores, strict=True):
            self.assertAlmostEqual(r[0], ((p - hit) ** 2).sum(), 12)
            self.assertAlmostEqual(
                r[1], np.where(hit, np.log(p), np.log1p(-p)).sum(), 11
            )
            self.assertAlmostEqual(r[2], high.sum())
            self.assertAlmostEqual(r[3], p[high].sum())
            self.assertAlmostEqual(r[4], hit[high].sum())
            self.assertAlmostEqual(r[5], ((p - hit)[high] ** 2).sum())
            for i, (a, b) in enumerate(zip(EDGES[:-1], EDGES[1:], strict=True)):
                mask = (p >= a) & (p < b)
                np.testing.assert_allclose(
                    r[6 + 3 * i : 9 + 3 * i],
                    [mask.sum(), p[mask].sum(), hit[mask].sum()],
                )

    def test_exact_bernoulli_and_gradient(self):
        x, y = self.example()
        total = basis(x).sum(0)
        positive = basis(x[y > 0])
        s = PRIOR * 0.9
        value, gradient = objective(s, total, positive)
        p = probabilities(x, s)
        loss = np.where(y > 0, -np.log(p), -np.log1p(-p)).sum()
        self.assertAlmostEqual(
            value, loss + 15.0 * np.sum(s / PRIOR - 1.0 - np.log(s / PRIOR))
        )
        eps = 1e-6
        finite = np.array(
            [
                (
                    objective(s + eps * d, total, positive)[0]
                    - objective(s - eps * d, total, positive)[0]
                )
                / (2 * eps)
                for d in np.eye(7)
            ]
        )
        np.testing.assert_allclose(finite, gradient, atol=1e-6)

    def test_future_deletion_and_block_cutoff(self):
        x, y = self.example()
        old = dict(year=2004, exposure=basis(x).sum(0), occupied=x[y > 0])
        future = dict(year=2006, exposure=basis(x * 3).sum(0), occupied=x[y == 0])
        all_blocks = [old, future]
        before = fit(2006, [r for r in all_blocks if r["year"] < 2006])
        future["exposure"] *= 100.0
        after = fit(2006, [r for r in all_blocks if r["year"] < 2006])
        np.testing.assert_array_equal(before, after)
        np.testing.assert_array_equal(before, fit(2006, all_blocks[:1]))
        with self.assertRaises(ValueError):
            fit(2006, all_blocks)
        with self.assertRaises(ValueError):
            fit(2008, [future])
        np.testing.assert_array_equal(fit(2004, []), PRIOR)
        self.assertFalse(np.array_equal(before, PRIOR))

    def test_bounds_and_direction(self):
        x = np.geomspace(1e-13, 1e3, 5000)
        p = probabilities(x, PRIOR)
        self.assertTrue(np.all(np.diff(p) >= 0) and np.all(p <= np.minimum(1.0, x)))
        np.testing.assert_allclose(basis(x).sum(1), x, rtol=1e-12)
        np.testing.assert_allclose(
            probabilities(x, np.ones(7)), -np.expm1(-x), rtol=1e-12
        )

    def test_invalid_inputs(self):
        with self.assertRaises(ValueError):
            evaluate([1.0], [], 0.9, [PRIOR])
        with self.assertRaises(ValueError):
            evaluate([0.0], [1], 0.9, [PRIOR])
        with self.assertRaises(ValueError):
            evaluate([1.0], [1], 0.9, [PRIOR[:6]])

    def test_bootstrap_counts(self):
        x, y = self.example()
        first, _, _ = evaluate(x, y, 0.8, [PRIOR])
        second, _, _ = evaluate(x * 1.5, y, 0.9, [PRIOR])
        raw = np.stack([first, second])
        idx = bootstrap_histogram(2)[:10]
        self.assertTrue(np.all(idx.sum(1) == 2))
        delta = pairs(raw, idx)
        for d, counts in zip(delta, idx, strict=True):
            replica = losses(first * counts[0] + second * counts[1])
            np.testing.assert_allclose(d, replica[0] - replica[1:], atol=1e-8)


if __name__ == "__main__":
    unittest.main()
