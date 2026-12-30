from unittest import TestCase
import numpy as np
import records as r
import policy as p
import run
import report


class Adaptive(TestCase):
    def test_same_origin(self):
        region = np.array([0, 0, 2])
        daily = dict(t=13, ends=14)
        weekly = dict(t=13, ends=20)
        m = np.array([7.0, 7.0, 14.0])
        today = np.array([1.0, 3.0, 90.0])
        i = np.arange(3)
        shift = r.contrast(7, weekly, m, daily, today, i, region)
        np.testing.assert_allclose(shift, np.log([0.5, 1.5, 1.0]))
        with self.assertRaises(ValueError):
            r.contrast(7, weekly, m, dict(t=14, ends=15), today, i, region)

    def test_actions(self):
        rows = np.zeros(3, r.DT)
        rows["g"][:, 0] = r.clipg([0, 3, -3])
        a = np.full((1, 4), 10.0)
        np.testing.assert_allclose(p.logmove(rows, (a, a)), [0, 0.42, -0.42])
        np.testing.assert_allclose(p.logmove(rows, (a, None)), [0, 0.42, -0.42])
        rows["g"][:, 0] = 0
        np.testing.assert_allclose(p.logmove(rows, (a, a)), 0)

    def test_conservation(self):
        m = np.array([1.0, 2.0, 3.0])
        result, err = run.conserve(m, np.array([2.0, 0.5, 4.0]), np.array([0, 0, 3]))
        np.testing.assert_allclose(result, [2.0, 0.5, 1.0])
        self.assertLess(err, 1e-13)

    def test_normals(self):
        x = p.linear(p.X[:3])
        idx = np.array([1, 1, 0, 2, 1])
        g = np.arange(20).reshape(5, 4) / 10
        mass = np.arange(1, 6, dtype=float)
        y = np.array([0, 1, 1, 0, 3])
        m = np.zeros((3, 4, 4))
        e = np.zeros((3, 4))
        u = np.zeros((5, 20))
        for i, j in enumerate(idx):
            m[j] += mass[i] * np.outer(g[i], g[i])
            e[j] += (y[i] - mass[i]) * g[i]
            u[i] = g[i] @ x[j]
        a, b = p.normal(x, m, e)
        np.testing.assert_allclose(a, u.T @ (mass[:, None] * u))
        np.testing.assert_allclose(b, u.T @ (y - mass))

    def test_groups(self):
        x = np.tile(p.X[4], (2, 1))
        data = np.asarray(p.summarize(x, np.array([7.0, 9.0]), np.array([1.0, -2.0])))
        np.testing.assert_allclose(data[:, -1], -1 / (16 + 256 * 6))
        np.testing.assert_allclose(data[:, :4], np.tile(x[0], (256, 1)))

    def test_policy_choice(self):
        d = {k: {"comparisons": {report.PRIOR: {"delta": 1.0}}} for k in run.MODES}
        dev = {s: {str(h): d for h in r.H} for s in r.SCENARIOS}
        self.assertEqual(report.select(dev)["choice"], "local")
        d["local"]["comparisons"][report.PRIOR]["delta"] = -1
        self.assertEqual(report.select(dev)["choice"], "direct")

    def test_no_time(self):
        model = r.c.read(p.modelpath(2010))
        self.assertEqual(model["lastBlock"], 2008)
        for weights in p.grids(model)["withoutTime"]:
            np.testing.assert_allclose(weights[:, 0], 0, atol=1e-12)

    def test_no_future_fit(self):
        self.assertEqual(r.PHASES["extension"], (2026,))
        with self.assertRaises(AssertionError):
            r.prepare(2028)
