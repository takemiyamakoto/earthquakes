"""Synthetic tests for time boundaries, support and score arithmetic."""

from unittest import TestCase

import full_grid as grid
import numpy as np


class FullGrid(TestCase):
    def test_strict_and_inclusive_edges(self):
        events = np.array(
            [
                [t, 0, 0, m]
                for t, m in [
                    (3.0, 3.1),
                    (2.99, 3.9),
                    (9.0, 3.1),
                    (9.75, 3.6),
                    (9.7, 3.5),
                    (10.0, 3.5),
                ]
            ]
        )
        np.testing.assert_array_equal(
            grid.before(events, 10, False)[:, 0], [3.0, 9.0, 9.75, 9.7]
        )
        np.testing.assert_array_equal(grid.before(events, 10, True)[:, 0], [3.0, 9.7])
        self.assertEqual(grid.before(events, 0, True).shape, (0, 4))

    def test_haversine_antimeridian(self):
        km = grid.distance(0, np.deg2rad(179.8), 0, np.deg2rad(-179.8))
        self.assertAlmostEqual(km, grid.DT * np.deg2rad(0.4))
        self.assertAlmostEqual(grid.distance(0, 0, 0, 0), 0)

    def test_spread_conserves_power(self):
        near = grid.spread(np.array([[8.0, 0.0, 179.99, 3.5]]), grid.centers())
        self.assertGreater(len(near), 1)
        self.assertTrue((near[:, 2] <= 100).all())
        self.assertAlmostEqual(near[:, 4].sum(), 0.0015)

    def test_rounded_fields(self):
        events = np.array([[9.0, 2, 91, 3.8, 1.2], [8.0, 2, 3, 3.1, 1.3]])
        ids, x = grid.predictors(
            events, 10.0, 7, np.array([1.0, 1.0, 7 / 16]), np.array([0, 1, 8])
        )
        np.testing.assert_array_equal(ids, [2])
        np.testing.assert_allclose(x[0, 1:], [-4, 5, 0, 4, 1, 8, np.log2(7)])
        ids, x = grid.predictors([], 10.0, 7, None, None)
        self.assertEqual((len(ids), x.shape), (0, (0, 8)))

    def test_tie_break_and_count_bound(self):
        y = np.zeros(grid.N, dtype=int)
        y[6519] = 1
        y[6520] = 3
        mu = np.full(grid.N, 0.01)
        v = grid.measure(mu, y, mu, np.full(grid.N, -2.0))
        self.assertEqual(tuple(v[6:8]), (1, 1))
        self.assertAlmostEqual(v[4], (grid.N - 2) * 0.0001 + 2 * 0.99**2)
        self.assertAlmostEqual(v[5], 2 * np.log(0.01) + (grid.N - 2) * np.log(0.99))

    def test_discrepancy_rejects_nan(self):
        with self.assertRaises(ValueError):
            grid.discrepancy([1.0], [np.nan])
