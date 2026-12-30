"""Invariants for the 30-day count diagnosis."""

import unittest
import numpy as np
import evaluate as e
import summarize as s
import bridge as b


class ScoreTests(unittest.TestCase):
    def test_zero_and_repeat(self):
        old = np.array([0.4, 0.1, 4.0])
        new = np.array([0.1, 0.2, 3.0])
        n = np.array([0, 1, 5])
        result = e.gain(n, old, new)
        self.assertAlmostEqual(result[0], 0.3)
        self.assertAlmostEqual(result[2], 5 * np.log(0.75) + 1)
        np.testing.assert_allclose(result, -e.gain(n, new, old))

    def test_head_orders(self):
        m = np.array([0.3, 0.01, 1.2, 50.0])
        n = np.array([0, 1, 6, 8])
        p = -np.expm1(-0.8 * m)
        old = (m, p, -0.8 * m)
        only_first = e.dual(p, -0.8 * m, m, np.ones(4) * 1.12, np.ones(4))
        both = e.dual(p, -0.8 * m, m, np.ones(4) * 1.12, np.ones(4) * 0.71)
        self.assertAlmostEqual(e.allocate(n, old, only_first)[1], 0)
        self.assertAlmostEqual(e.allocate(n, only_first, both)[0], 0)
        left = e.allocate(n, old, both)
        right = e.allocate(n, both, old)
        np.testing.assert_allclose(left, -np.array(right), atol=1e-13)
        self.assertAlmostEqual(sum(left), e.gain(n, m, both[0]).sum())

    def test_multiplicity_extremes(self):
        n = np.array([0, 1, 2, 4, 5, 9, 10, 70])
        m = np.array([60.0, 0.1, 0.6, 0.9, 0.0001, 1.0, 4.0, 30.0])
        old = (m, -np.expm1(-0.9 * m), -0.9 * m)
        new = e.dual(old[1], old[2], m, 0.7, 1.2)
        out = b.bridge(n, old, new)
        np.testing.assert_array_equal(out[:, 0], [1, 1, 2, 2, 2])
        np.testing.assert_array_equal(out[:, 1], [0, 1, 6, 14, 80])
        np.testing.assert_allclose(out[:, 2], out[:, 3:].sum(axis=1))
        self.assertAlmostEqual(out[:, 2].sum(), e.gain(n, m, new[0]).sum())
        self.assertAlmostEqual(out[0, 3], new[2][0] - old[2][0])
        self.assertAlmostEqual(out[1, 4], 0.0)
        cross = b.cross(n, old, new)
        np.testing.assert_allclose(cross.sum(1), e.allocate(n, old, new))
        np.testing.assert_allclose(cross, -b.cross(n, new, old))
        np.testing.assert_allclose(
            cross.sum(0),
            [
                np.log(new[0][n > 0] / m[n > 0]).sum(),
                (n - (n > 0)) @ np.log(new[0] / m),
                (m - new[0]).sum(),
            ],
        )

    def test_void_tail(self):
        m = np.array([0.001, 1.0, 120.0])
        lv = -0.9 * m
        p = -np.expm1(lv)
        _, new, void = e.dual(p, lv, m, 0.7, 1.2)
        binary = e.binary(np.array([True, True, False]), new, void)
        self.assertTrue(np.isfinite(binary).all())
        self.assertAlmostEqual(binary[2], lv[2] + np.log(1.3))
        self.assertAlmostEqual(-np.expm1(void[1]), new[1])

    def test_rank_tie_and_bands(self):
        mu = np.full(6550, 0.01)
        n = np.zeros(len(mu), int)
        n[6519] = 5
        n[6520] = 3
        lv = -0.7 * mu
        raw = e.metrics(n, n > 0, mu, (mu, -np.expm1(lv), lv))
        np.testing.assert_array_equal(raw[6:8], [5, 1])
        self.assertEqual(raw[8:38:3].sum(), 6550)
        self.assertEqual(raw[10:38:3].sum(), 2)
        self.assertAlmostEqual(raw[1], 0)

    def test_region_issue_axis(self):
        a = np.arange(2 * 11 * 2 * 5 * 3).reshape(2, 11, 2, 5, 3)
        t = np.arange(11) < 3
        for q in (0, 1):
            expected = sum(a[:, j, q, :, 1] for j in range(3))
            np.testing.assert_array_equal(a[:, :, q, :, 1][:, t].sum(1), expected)

    def test_dateline(self):
        ring = 150
        left = int(e.a.START[ring])
        right = left + int(e.a.WIDTH[ring]) - 1
        self.assertTrue(e.within(left)[right])
        self.assertTrue(e.within(right)[left])
        self.assertFalse(e.within(left)[left + 300])
        self.assertLess(e.coordinate(left)["lon"], -170)


class Denominators(unittest.TestCase):
    def test_sampling(self):
        draw = s.weights(4)
        np.testing.assert_array_equal(draw.sum(axis=1), np.full(20000, 4))
        labels = np.array([[5, 2], [1, 1], [2, 1], [4, 2]])
        v = np.zeros((4, 9))
        v[:, 0] = labels[:, 0] * 0.25
        v[:, 6] = labels[:, 1] * 0.8
        v[:, 7] = e.a.N / 1e6
        result = s.ranges(v, labels, draw)
        np.testing.assert_allclose(result["gain"], [0.25, 0.25])
        np.testing.assert_allclose(result["binary"], [0.8, 0.8])
        np.testing.assert_allclose(result["brierReduction"], [1.0, 1.0])

    def test_omissions(self):
        self.assertAlmostEqual(s.omit(-5.0, 200, -6.0, 50), 1 / 150)
        with self.assertRaises(AssertionError):
            s.omit(-1.0, 4.0, 1.0, 4.0)

    def test_period(self):
        self.assertEqual(e.YEARS[-1], 2026)
        with self.assertRaises(AssertionError):
            e.path(2015)
        self.assertEqual(e.day(e.a.daynum(2026) + 11 * 30), "2026-11-27")


if __name__ == "__main__":
    unittest.main()
