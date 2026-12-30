import unittest
import numpy as np
from scipy.spatial import cKDTree
import allocation as g
import learn_place as model
import neighbors as geo
import origins as o


class Tests(unittest.TestCase):
    def test_sphere(self):
        x = np.array([[1, 0, 179.9, 5], [1, 90, 0, 5]])
        v = geo.SP.xyz(np.array([0, 89.9]), np.array([-179.9, 20]))
        u, w, r = geo.tangents(x, v, np.arange(2), np.arange(2))
        np.testing.assert_allclose(np.hypot(u, w), r, atol=1e-9)
        self.assertAlmostEqual(u[0], np.deg2rad(0.2) * geo.R)
        self.assertTrue(np.all(r < 23))

    def test_axis(self):
        points = np.array([[3, 0, 0, 4]])
        for direction in (1, -1):
            x = np.linspace(-1, 1, 24)
            zeros = np.zeros_like(x)
            xyz = geo.SP.xyz(*((zeros, x) if direction == 1 else (x, zeros)))
            axis = geo.orientations(points, cKDTree(xyz), np.arange(len(x)))
            self.assertTrue(0 < axis[0, 0] * direction < 1)
            self.assertAlmostEqual(axis[0, 1], 0.0)
        zero = geo.orientations(
            points, cKDTree(geo.SP.xyz(np.array([40]), np.array([0]))), np.array([0])
        )
        np.testing.assert_array_equal(zero, 0)

    def test_prefix(self):
        x = np.array(
            [[k, 0, 0, 4] for k in [o.a.daynum(2012) - j for j in (5000, 10, 9, 1)]]
        )
        np.testing.assert_array_equal(geo.sources_for(2012, x), x[1:2])
        r = np.array(
            [[t, 1, 1, 5, 19, 0, 0.3, 1] for t in (4, 6, 9, 10, 11, 12)], float
        )
        minor = np.array([[9.0, 1, 3.4, 0.1], [9.75, 1, 3.6, 0.1]])
        d = {"small": minor, "revised": r, "provisional": r}
        for mode in (0, 1):
            x, y = geo.reported(d, 10, mode)
            self.assertEqual(len(x), 3)
            self.assertEqual(len(y), 0 if mode else 2)
            r[-2:, 1:] = 99.0
            np.testing.assert_array_equal(geo.reported(d, 10, mode)[0], x)

    def test_ownership(self):
        r = np.array(
            [
                [5, 14, 3, 4, 1, 1, 0, 1],
                [6, 14, 4, 7, 20, 0, 0.1, 2],
                [6, 15, 4, 7, 10, 0, 0.1, 2],
            ],
            float,
        )
        table = {"small": np.empty((0, 4)), "revised": r}
        v = np.ones(o.N)
        batch = g.headings(dict(sequence=v, two=v, p=v * 0.5), 7, 0, 10, table, v)
        np.testing.assert_array_equal(batch["group"], [4, 4])
        np.testing.assert_array_equal(batch["cell"], [14, 15])
        self.assertTrue(np.max(abs(batch["x"])) <= 32)
        self.assertFalse(len(g.active_training(batch)))
        batch["n"][1] = 1
        self.assertEqual(len(g.active_training(batch)), 2)

    def test_conservation(self):
        r = np.load(g.training_path(7, 2012))[:240].copy()
        z = o.read(model.modelpath(2014))
        r["group"][-1] = 90000
        rates = model.predict(z, r)
        start = g.groups(r)
        for col in rates.T:
            np.testing.assert_allclose(
                np.add.reduceat(col, start),
                np.add.reduceat(r["mean"], start),
                rtol=2e-14,
            )
            self.assertAlmostEqual(col[-1], r["mean"][-1])
        self.assertTrue((rates > 0).all())
        r["n"] = 500
        np.testing.assert_array_equal(rates, model.predict(z, r))
        self.assertEqual(model.predict(z, r[:0]).shape, (0, 6))

    def test_ablations(self):
        z = o.read(model.modelpath(2014))
        x = np.load(g.training_path(1, 2012))["x"][:128].copy()
        original = model.logmoves(z, x)
        self.assertTrue((np.abs(original) <= 0.72).all())
        x[:, 10] *= -1
        flipped = model.logmoves(z, x)
        np.testing.assert_allclose(original[:, 5], flipped[:, 2])
        np.testing.assert_array_equal(original[:, 3], flipped[:, 3])
        x[:, 11] = 0
        np.testing.assert_array_equal(flipped[:, 4], model.logmoves(z, x)[:, 4])


if __name__ == "__main__":
    unittest.main()
