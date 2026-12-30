"""Synthetic checks of issue timing, score gradients and aggregation."""

import unittest

import numpy as np

import layers
import binary_scores as metrics
from occ_numpy import reference


def toy_inputs(n):
    count = np.asarray(n)
    size = len(n)
    mu = np.geomspace(1e-7, 2.0, size)
    return (
        1,
        mu,
        np.ones(size),
        np.ones((size, 9)),
        mu,
        np.linspace(0.2, 8, size),
        np.arange(size) % 5,
        np.arange(size) % 9,
        count,
        np.array([0.81, 0.86, 0.61]),
        np.zeros((size, 7)),
        np.full(26460, 0.92),
        np.zeros((layers.SIZE, 3)),
    )


class Binary(unittest.TestCase):
    def test_features_and_earliest(self):
        x = layers.features(1)
        self.assertEqual(x.shape, (38880, 10))
        np.testing.assert_array_equal(x[0], [-23, 0, -3, 0, 0, 0, 0, 0, -1, -23])
        np.testing.assert_array_equal(x[-1], [0, 0, 8, 4, 2, 2, 1, 1, 1, 0])
        np.testing.assert_array_equal(layers.movement(1, layers.learn(2010, {})), 0)

    def test_no_current_or_missing_history(self):
        with self.assertRaises(AssertionError):
            layers.learn(2012, {2012: None})
        with self.assertRaises(AssertionError):
            layers.learn(2014, {2010: None})

    def test_both_positive_and_empty(self):
        blank, info = reference(*toy_inputs(np.zeros(500)))
        all_positive, occupied = reference(*toy_inputs(np.ones(500)))
        doubled, double_info = reference(*toy_inputs(np.full(500, 2)))
        self.assertLess(info[:, 0].sum(), 0)
        self.assertGreater(occupied[:, 0].sum(), 0)
        np.testing.assert_array_equal(info[:, 1], occupied[:, 1])
        np.testing.assert_array_equal(occupied, double_info)
        np.testing.assert_allclose(doubled[:, :2], all_positive[:, :2])
        np.testing.assert_array_equal(all_positive[:, 6:35:3], blank[:, 6:35:3])
        np.testing.assert_allclose(all_positive[3], all_positive[6])

    def test_likelihood_derivative(self):
        n = np.arange(100) % 3
        args = toy_inputs(n)
        _, stats = reference(*args)
        _, mu, _, _, _, _, _, _, _, (q, a, k), _, _, _ = args
        del q
        p = (
            0.35 * (-np.expm1(-np.log1p(a * k * mu) / k))
            + 0.65 * (-np.expm1(-mu)) * 0.92
        )

        def objective(step):
            r = p * np.exp(step) / (1 + p * np.expm1(step))
            return np.sum(
                (1 + 5 * p * (1 - p)) * np.where(n > 0, np.log(r), np.log1p(-r))
            )

        h = 1e-4
        self.assertAlmostEqual(
            (objective(h) - objective(-h)) / (2 * h), stats[:, 0].sum(), places=6
        )
        self.assertAlmostEqual(
            (2 * objective(0) - objective(h) - objective(-h)) / h**2,
            stats[:, 1].sum(),
            places=3,
        )

    def test_gain_sign_denominators(self):
        raw = np.array([[1.0, -100.0], [0.5, -96.0]])
        np.testing.assert_array_equal(
            metrics.gained(1000000, 10, raw), [[0.5, 0.4], [0, 0]]
        )
        raw = np.stack([raw, 2 * raw])
        actual = metrics.gained(np.array([1e6, 4e6]), np.array([10, 10]), raw)
        np.testing.assert_array_equal(actual[:, 0], [[0.5, 0.4], [0.25, 0.8]])

    def test_resampling(self):
        y, b = metrics.draws().values()
        self.assertEqual(b.shape, (46656, 12))
        self.assertEqual(y.shape, (20000, 12))
        np.testing.assert_array_equal(b[:, ::2], b[:, 1::2])
        np.testing.assert_array_equal(y.sum(1), 12)
        np.testing.assert_array_equal(b.sum(1), 12)
