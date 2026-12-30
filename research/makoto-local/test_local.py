"""Boundary, conservation, scoring and feature checks for the M3 layer."""

import unittest
from datetime import date
import numpy as np
import localdata as d
import kernel
import compare as c
import micro


class Local(unittest.TestCase):
    def test_bounds(self):
        for stop in [date(2027, 1, 1), date(2026, 12, 23), date(1990, 1, 1)]:
            with self.assertRaises(ValueError):
                micro.query(date(1990, 1, 1), stop)
        self.assertIn("2026-12-21T23", micro.query(date(2026, 1, 1), micro.END))

    def test_center_index(self):
        xyz = d.centers()
        i = d.o.spatial.cell(
            np.degrees(np.arcsin(xyz[:, 2])),
            np.degrees(np.arctan2(xyz[:, 1], xyz[:, 0])),
        )
        np.testing.assert_array_equal(i, np.arange(d.N))

    def test_wrap(self):
        e = np.array([[100.0, 2.0, 179.9999, 3.5]])
        r = d.neighborhood(e)
        self.assertAlmostEqual(r[:, 4].sum(), 0.0015, places=15)
        np.testing.assert_allclose(r, d.neighborhood(e - [0, 0, 360, 0]), atol=1e-10)

    def test_delays(self):
        near = np.array(
            [
                [t, 0, 0, m, 0]
                for t, m in [
                    (2.0, 3.1),
                    (3.0, 3.5),
                    (9.0, 3.2),
                    (9.5, 3.5),
                    (9.75, 3.9),
                    (10, 3.9),
                ]
            ]
        )
        self.assertEqual(list(d.window(near, 10, 0)[:, 0]), [3, 9, 9.5, 9.75])
        self.assertEqual(list(d.window(near, 10, 1)[:, 0]), [3, 9.5])

    def test_simultaneous(self):
        with self.assertRaises(ValueError):
            d.encode(
                np.array([[1.0, 0.0, 0.0, 3.0, 1.0]]), 1.0, 1, np.ones(1), np.ones(1)
            )

    def test_empty(self):
        i, k = d.encode(np.empty((0, 5)), 7, 30, np.ones(d.N), np.zeros(d.N))
        self.assertEqual(len(k) + len(i), 0)

    def test_cap(self):
        p, log = c.probability(np.array([-5.0, -0.5]), np.array([0.3, 0.5]))
        self.assertEqual(p[0], 0.3)
        np.testing.assert_allclose(1 - np.exp(log), p)

    def test_bounds_on_codes(self):
        z = np.array([[9.9, 0, 0, 3.99, 0.01], [9.7, 0, 90, 3.2, 0.02]])
        results = d.encode(z, 10, 1, np.full(1, 1e-14), np.array([0]))[1]
        row = d.decode(results)[0]
        self.assertEqual(list(row[[0, 1, 3, 4, 5]]), [8, -22, 0, 4, 1])

    def test_reduce(self):
        k, m, y = np.array([2, 1, 2]), np.array([1.0, 2.0, 3.0]), np.array([0, 2, 5])
        a = d.collapse(k, m, y)
        z = np.array([0, 0.2, -0.1])

        def value(x, n, b):
            return np.sum(n * b - x * np.expm1(b))

        self.assertAlmostEqual(value(m, y, z[k]), value(a["m"], a["n"], z[a["key"]]))

    def test_top(self):
        m = np.array([2.0, 4.0, 3.0, 1.0, 1.0, 3.0])
        i = np.array([0, 2, 5])
        pool = np.r_[c.fill(m, i, 3), i]
        m[i] = [3, 1, 1]
        self.assertEqual(set(c.winners(m[pool], pool, 3)), {0, 1, 2})

    def test_counts(self):
        x = np.zeros((2, 8))
        x[:, 0] = 1.0
        _, _, small = kernel.linear(x, np.array([0.2, 0.3]), np.array([0.0, 1.0]), True)
        self.assertTrue(np.all(np.array(small["beta"])[[1, 3, 4, 5, 6]] == 0))
        self.assertEqual(len(c.NAMES), len(set(c.NAMES)))

    def test_deletion(self):
        start = d.a.daynum(2012)
        records = d.raw()
        np.testing.assert_array_equal(
            d.coverage(records[records[:, 0] < start - 2], 2012),
            d.coverage(records, 2012),
        )
