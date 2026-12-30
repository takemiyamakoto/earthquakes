"""Boundary and population tests for the spatial forecasting study."""

from unittest import TestCase
from unittest.mock import patch
import numpy as np

import spatial
import common
import judge
import learn
import replay


class Study(TestCase):
    def test_rings_and_wrap(self):
        lat = np.array([-90.0, -60.0, 0.0, 78.0, 90.0])
        phi = np.full(5, 180.0)
        np.testing.assert_array_equal(spatial.cell(lat, phi), spatial.cell(lat, -phi))
        ids = spatial.cell(lat, phi)
        self.assertTrue(np.all((ids >= 0) & (ids < common.N)))
        centers = np.repeat(
            np.rad2deg(
                np.arcsin((2.0 * common.a.START + common.a.WIDTH) / common.N - 1)
            ),
            common.a.WIDTH,
        )
        np.testing.assert_array_equal(
            spatial.cell(centers, common.a.LONG), np.arange(common.N)
        )

    def test_pinned(self):
        np.testing.assert_array_equal(
            spatial.depth_ok(
                np.array([5.0, 10.0, 33.0, 35.0, 50.0, 100.0, 101.0, 150.0, np.nan])
            ),
            [0, 0, 0, 0, 1, 0, 1, 0, 0],
        )

    def test_mass(self):
        f = np.array([1.0, 0.0, 2.0])
        for m in spatial.spatial_mass(
            np.array([0.0, 89.0, -60.0]), np.array([-180.0, 180.0, 30.0]), [f]
        ):
            self.assertAlmostEqual(m.sum(), 3.0, places=12)
            self.assertTrue(np.all(m >= 0))

    def test_gate(self):
        with patch.object(common, "LOCK") as lock:
            lock.exists.return_value = False
            with self.assertRaises(ValueError):
                common.prepare(2014)
        with patch.object(learn, "LOCK") as lock:
            lock.exists.return_value = False
            with self.assertRaises(ValueError):
                learn.trail(2014)

    def test_label_boundary(self):
        for y in range(2004, 2027, 2):
            for h in common.DAYS:
                d = common.a.ledger(h, y)
                self.assertTrue(all(t["ends"] == t["t"] + h for t in d))
                self.assertLessEqual(
                    d[-1]["ends"],
                    min(common.a.daynum(y + 2), common.a.daynum(2026, 12, 22)),
                )

    def test_group_ties(self):
        z = np.zeros((100, 4))
        n = np.arange(100.0)
        w = 2 * n + 1.0
        groups = np.array(learn.grouped(z, w, n))
        np.testing.assert_allclose(groups[:, :4], 0.0)
        expected = np.log((n.sum() / 256 + 6) / (w.sum() / 256 + 6))
        np.testing.assert_allclose(groups[:, 4], expected)
        np.testing.assert_allclose(groups, learn.grouped(z[::-1], w[::-1], n[::-1]))

    def test_missing_and_zero(self):
        m = np.ones(30)
        x = np.ones((30, 20))
        _, w, fit = learn.linear(x, m, np.zeros(30))
        self.assertTrue(np.all(w < m))
        self.assertEqual(fit["observed"], 0.0)
        self.assertTrue(np.all(w > 0))

    def test_calibration_bounds(self):
        m = np.geomspace(1.0e-8, 100.0, 1000)
        for h in (1, 7, 30):
            p = common.p0(h, m, (0.83, 0.95, 0.5))
            self.assertTrue(np.all(p <= m))
            for f in np.exp([-0.47, 0.47]):
                b = p + p * (1 - p) * (f - 1.0)
                self.assertTrue(np.all((b > 0) & (b <= 1.0 + 1e-15)))
                self.assertTrue(np.all(b + (m - p) * f >= b))

    def test_native_boundary(self):
        with self.assertRaises(ValueError):
            replay.score(1, *([np.zeros(2)] * 8))

    def test_weighted_bootstrap(self):
        rows = np.array([[2, 0, 1], [4, 0, -2]], float)
        _, diff = judge.bootstrap(rows, 1, True)
        np.testing.assert_allclose(
            diff[0], np.quantile([0.5, -1 / 6, -1 / 6, -0.5], [0.025, 0.975])
        )
        self.assertIsNone(judge.bootstrap(rows[:1], 1, True))

    def test_one_direction(self):
        self.assertEqual(
            learn.standard(
                np.array([-0.5 / 32, 1.5 / 32, 99]), np.zeros(3), np.ones(3)
            ).tolist(),
            [-0.0, 2 / 32, 4.0],
        )

    def test_future_year_does_not_enter_training(self):
        with patch.object(learn, "load", wraps=learn.load) as load:
            x, mass = learn.trail(2008)
        self.assertEqual([v.args[0] for v in load.call_args_list], [2004, 2006])
        self.assertEqual(len(x), 2 * common.N)
        self.assertEqual(mass.shape, (len(x), 4))

    def test_four_inputs_are_excluded_from_units(self):
        block = dict(
            relu=dict(units=[dict(b=0, w=[1, 0, 0, 0])]),
            deep=dict(units=[dict(b=1, w=[0, 0, 0, -1]), dict(b=0, w=[0, 0, 0, 0, 2])]),
            geometry=dict(tree=None),
        )
        x = np.ones((3, 21))
        x[1, 1:] = -1.0
        x[2, 1:] = 0.0
        u = learn.basis([block] * len(spatial.GROUPS), x, "makoto")
        self.assertEqual(u.shape, (3, len(spatial.GROUPS) * 3))
        np.testing.assert_allclose(u[:, :3], [[1, 0, 0], [0, 2, 4], [0, 1, 2]])
