"""Toy examples cover cancellation, saturation and shadowing."""

import unittest
import numpy as np
from effects import gradient, shift, total_gain


class Attribution(unittest.TestCase):
    def test_decomposes_with_caps_and_cancellation(self):
        b = np.array([0.0, 0.75, 0.8, -0.4, -0.8, 0.2, 0.65, 0.7, -0.8])
        n = np.array([0.0, 1.0, 3.0, 0.0, 5.0, 2.0, 0.0, 4.0, 1.0])
        mu = np.linspace(0.25, 2.0, len(b))
        terms = np.array(
            [
                [0.1, 0.2, 0.4, -0.1, 0.3, 0.3, 0.2, 0.2, 0.15],
                [-0.1, 0.4, 0.1, -0.7, 0.5, -0.3, 0.05, -0.1, -0.5],
            ]
        )
        r = terms.sum(axis=0)
        a = terms @ gradient(b, r, mu, n)
        self.assertAlmostEqual(
            a.sum(),
            total_gain(shift(b, r), mu, n) - total_gain(0.8 * b, mu, n),
            places=12,
        )
        np.testing.assert_allclose(
            gradient(b, r, mu, n) * r,
            n * (shift(b, r) - 0.8 * b) - mu * (np.exp(shift(b, r)) - np.exp(0.8 * b)),
            atol=1.0e-14,
        )

    def test_zero_and_outside(self):
        z = np.zeros(3)
        b = np.array([0.0, -0.8, 0.8])
        g = gradient(b, z, np.ones(3), z)
        np.testing.assert_allclose(g, [-0.44, 0.0, 0.0])
        np.testing.assert_allclose(
            gradient(b, np.array([0.25, -0.3, 0.5]), np.ones(3), z)[1:], [0.0, 0.0]
        )

    def test_numerical_path(self):
        t = (np.arange(100000) + 0.5) / 100000
        for b, r, mu, n in [
            (0.02, 0.2, 0.15, 0.0),
            (0.7, 0.7, 0.55, 2.0),
            (-0.6, -0.65, 0.05, 1.0),
        ]:
            path = b + 0.55 * t * r
            active = (abs(t * r) < 0.55) & (abs(path) < 0.8)
            expected = np.mean(0.44 * (n - mu * np.exp(0.8 * path)) * active)
            actual = gradient(
                np.array([b]), np.array([r]), np.array([mu]), np.array([n])
            )
            self.assertAlmostEqual(float(actual[0]), float(expected), places=5)


if __name__ == "__main__":
    unittest.main()
