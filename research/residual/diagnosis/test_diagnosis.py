"""Fixtures for the descriptive decomposition and the separate nested test."""

import math
import unittest
import numpy as np
import decompose as d
import hinges as h


class Diagnostics(unittest.TestCase):
    def test_rate_change_no_redistribution(self):
        mu = np.array([1.0, 2.0, 1.0])
        y = np.array([0.0, 3.0, 2.0])
        v = np.array([0.2, 0.2, -0.1])
        split, terms = d.contrast(
            mu,
            y,
            np.array([0, 2]),
            np.array([3.0, 1.0]),
            np.array([3.0, 2.0]),
            v,
            v * 0,
        )
        self.assertAlmostEqual(split["globalCount"], terms.sum())
        self.assertAlmostEqual(split["gateShare"], 0)
        self.assertAlmostEqual(split["insideGate"], 0)
        self.assertAlmostEqual(split["firstLog"], 0.1)
        self.assertAlmostEqual(split["repeatLog"], 0.3)
        self.assertAlmostEqual(
            split["firstLog"] + split["repeatLog"] + split["penalty"], split["total"]
        )

    def test_spatial_change_at_fixed_rate(self):
        a = np.log([1.5, 0.5])
        s, t = d.contrast(
            np.ones(2),
            np.array([1.0, 0.0]),
            np.array([0]),
            np.array([10.0]),
            np.array([3]),
            a,
            np.zeros(2),
        )
        self.assertAlmostEqual(s["globalCount"], 0)
        self.assertAlmostEqual(s["gateShare"], 0)
        self.assertAlmostEqual(s["insideGate"], math.log(1.5))
        self.assertAlmostEqual(t[1], 0.5)

    def test_gate_share_including_unmodified_cells(self):
        a = np.log(np.array([2.0]))
        s, t = d.contrast(
            np.ones(1),
            np.array([0.0]),
            np.array([0]),
            np.array([3.0]),
            np.array([4.0]),
            a,
            np.zeros(1),
        )
        self.assertAlmostEqual(s["insideGate"], 0)
        self.assertAlmostEqual(s["globalCount"], 4 * math.log(4 / 3) - 1)
        self.assertAlmostEqual(s["gateShare"], -4 * math.log(4 / 3))
        self.assertAlmostEqual(s["total"], -1)
        self.assertAlmostEqual(t[0], -1)

    def test_weighted_projection(self):
        x = np.array([1.0, -1.0, 1.0, -1.0])
        z = np.array([1.0, 1.0, -1.0, -1.0])
        base = np.stack([np.ones(4), x, 2 * x])
        self.assertAlmostEqual(d.projection(np.ones(4), base, z + 2), 0)
        self.assertAlmostEqual(d.projection(np.ones(4), base, x + z + 4), 0.5)
        self.assertAlmostEqual(d.projection(np.arange(1, 5), base, 2 * x - 1), 1)
        with self.assertRaises(ValueError):
            d.projection(np.ones(4), base, np.ones(4))

    def test_rows_and_time_guard(self):
        self.assertEqual(d.ROW.itemsize, 100)
        self.assertEqual(d.ROW.fields["support"][1], 96)
        old = h.Inputs("develop")
        old.guard(1, 2012)
        for invalid in ((1, 2014), (3, 2010), (7, 2007)):
            with self.assertRaises(ValueError):
                old.guard(*invalid)

    def test_nested_basis_ignores_labels_and_drops_affine(self):
        rows = np.zeros(2, dtype=d.ROW)
        rows["inputs"][:, 0] = [-7, 2]
        rows["support"] = [0.25, 0.5]
        rule = {"weights": [1] + [0] * 11, "bias": -512, "norm": 1.0}
        r = {
            "name": d.RIDGE,
            "center": [0] * 12,
            "sd": [1] * 12,
            "rules": [],
            "beta": [0] * 13,
            "trees": [],
        }
        m = {
            "name": d.RECT,
            "rules": [dict(rule, rectified=False), dict(rule, rectified=True)],
            "beta": [0] * 3,
            "trees": [],
        }
        aug, orig = h.columns(rows, r, m, original=True)
        self.assertEqual(aug.shape, (14, 2))
        np.testing.assert_array_equal(aug[1], [-1, 1])
        np.testing.assert_array_equal(aug[-1], [0, 0.5])
        np.testing.assert_array_equal(aug[-1], orig[-1])
        rows["y"] = 16
        np.testing.assert_array_equal(h.columns(rows, r, m), aug)

    def test_penalized_likelihood(self):
        x = np.stack([np.ones(40), np.tile([0.0, 1.0], 20)], axis=1)
        y = np.tile([0.0, 2.0], 20)
        m = np.ones(40)
        beta, obj = h.newton(x, y, m, x.T @ x + h.PENALTY * np.eye(2))
        self.assertTrue(np.all(np.diff(obj) >= 0))
        self.assertGreater(beta[1], 0)
        self.assertLess(beta[0], 0)
        eta = x @ beta
        self.assertAlmostEqual(
            obj[-1], float(y @ eta - m @ np.expm1(eta) - 60 * beta @ beta)
        )
        # The sample is inside the cap. Bound the difference from the
        # ordinary penalized Poisson optimum by strong concavity.
        self.assertLess(np.max(np.abs(eta)), h.CAP)
        grad = x.T @ (y - m * np.exp(eta)) - 120 * beta
        self.assertLess(grad @ grad / (2 * h.PENALTY), 1e-8)

    def test_paired_blocks_preserve_joint_ratios(self):
        events = np.array([1, 4, 7])
        e = np.zeros((3, 4, 3))
        e[:, :, 0] = events[:, None] * 0.5
        e[:, :, 1] = events[:, None] * 0.75
        stats, n = h.paired(np.array([1, 2, 500]), events, e)
        self.assertEqual(n, 2)
        for s in stats.values():
            self.assertAlmostEqual(s["overRidge"]["estimate"], 0.25)
            np.testing.assert_allclose(s["overRidge"]["timeRange"], [0.25, 0.25])


if __name__ == "__main__":
    unittest.main()
