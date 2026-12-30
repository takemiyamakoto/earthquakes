"""Checks for the weekly conversion and full exposure score."""

import unittest
import numpy as np
import evaluate_chance as e
import coherent as c


class Weekly(unittest.TestCase):
    def test_cap(self):
        p = np.array([0.25, 0.25, 0.25])
        new = np.array([0.1, 0.5, 2.0])
        x = c.anchor(p, new, np.full(3, 0.5))
        np.testing.assert_allclose(x, [0.1, 0.25, 1 - 0.75**2])
        self.assertTrue(np.all(c.adjust(p, 1e3, new) <= new))
        self.assertTrue(np.all(c.adjust(p, -0.7, new) > 0))

    def test_code(self):
        np.testing.assert_array_equal(c.code(c.features().T), np.arange(c.SIZE))
        np.testing.assert_array_equal(c.code(np.full((6, 2), 1e6)), [c.SIZE - 1] * 2)

    def test_no_future_input(self):
        x = np.array([0.05, 0.21, 0.09])
        y = np.array([0.07, 0.47, 0.12])
        moves = [np.full((3, c.SIZE), 0.04), np.zeros((1, c.SIZE))]

        def predict(z):
            stats = np.zeros((2, c.SIZE, 2))
            out = c.convert(x, 0.9 * x, x, y, y, 0.8 * y, z, stats, moves)
            return out, stats

        a, p = predict(np.ones(3))
        b, q = predict(np.zeros(3))
        np.testing.assert_array_equal(a, b)
        self.assertTrue(np.all(p[:, :, 1] == q[:, :, 1]))
        self.assertNotEqual(float(p.sum()), float(q.sum()))
        np.testing.assert_allclose(a[3], x + 0.65 * (-0.1 * x) / (1 + 10 * x))

    def test_full_sort(self):
        s = np.full(c.N, 0.1)
        p = np.full((10, c.N), -np.expm1(-0.1))
        n = np.zeros(c.N)
        n[[0, 64, 65, 652, 6519, 6520, -1]] = np.arange(1, 8)
        scores = np.zeros((10, c.F))
        self.assertEqual(c.engine()(p, n, s, s, scores), 0)
        np.testing.assert_allclose(scores, c.verify(p, n, s, s), rtol=0, atol=1e-7)
        np.testing.assert_array_equal(scores[0, 42:], [5, 15, 3, 6, 2, 3])

    def test_paired(self):
        x = np.array([[[5, -7], [4, -5]], [[3, -5], [4, -6]]])
        d = np.array([[1000, 10], [2000, 20]])
        pair = e.compare(x, d)[0]
        self.assertEqual(pair["wins"], [1, 1])
        np.testing.assert_allclose(pair["gain"], [0, 1 / 30])

    def test_dates(self):
        for y in (2010, 2012, 2025, 2028):
            with self.assertRaises(ValueError):
                c.train(y)

    def test_replay(self):
        for kind in ("sequence", "activity"):
            rec = c.read(c.HERE / f"fits/2014-{kind}.json")
            a = c.tables(rec)
            b = c.tables(rec)
            np.testing.assert_array_equal(a, b)
            self.assertTrue(np.max(np.abs(np.log1p(a))) < 0.1800001)


if __name__ == "__main__":
    unittest.main()
