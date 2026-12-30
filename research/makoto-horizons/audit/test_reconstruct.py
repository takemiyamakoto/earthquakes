"""Synthetic checks of the independent audit."""

from unittest import TestCase, main
from unittest.mock import patch

import reconstruct as r
import numpy as np


def node(weights, bias=0):
    return dict(w=weights, b=bias)


class Decode(TestCase):
    def test_rounding_and_clip(self):
        x = np.array([[-6], [-3 / 64], [-1 / 64], [1 / 64], [3 / 64], [9]])
        q = r.units(x, dict(center=[0.0], sd=[1.0]))
        np.testing.assert_array_equal(q[0], [-2048, -32, 0, 0, 32, 2048])
        with self.assertRaises(ValueError):
            r.lattice(0.001)

    def test_four_input_chain(self):
        # Return precisely two learned activations, never the third or fourth input.
        cols = [
            np.array([0, 0]),
            np.array([0, 0]),
            np.array([512, -512]),
            np.array([1024, 1024]),
        ]
        rules = dict(units=[node([0, 0, 1, 0]), node([0, 0, 0, -1, 3])])
        values, index = r.evaluate(rules, cols, [5.0, 7.0], 0)
        self.assertEqual(index, 2)
        np.testing.assert_array_equal(values, [12, 0])

    def test_folded_cut_and_tie(self):
        cols = [np.array([-513, -512, 512, 513])]
        tree = dict(a=node([1]), b=node([-1]), cut=1.0, left=0, right=1)
        values, index = r.evaluate(dict(tree=tree), cols, [77.0, 2.0, -1.0], 1)
        self.assertEqual(index, 3)
        np.testing.assert_array_equal(values, [-1, 2, 2, -1])

    def test_midpoint(self):
        cols = [np.array([-2, -1, 0])]
        tree = dict(a=node([1]), b=None, cut=-3 / 1024, left=0, right=1)
        np.testing.assert_array_equal(r.tree(tree, cols, []), [0, 1, 1])

    def test_excess_coefficients_rejected(self):
        group = {
            "relu": {"units": []},
            "deep": {"units": []},
            "geometry": {"tree": None},
        }
        record = dict(
            rules=[group] * 8, makoto=dict(alpha=[0.0] * 32, remove=[0.0] * 21)
        )
        with self.assertRaisesRegex(ValueError, "extra columns"):
            r.joint(record, np.zeros((20, 1), dtype=np.int64), "makoto")


class Scoring(TestCase):
    def test_anchor_and_shrinkage(self):
        mu = np.array([0.2, 0.4, 1.1])
        old = np.tile(mu, (4, 1))
        shapes = np.ones((3, 3, 3))
        for h in (1, 7, 30):
            values = list(r.forecasts(mu, old, shapes, h, 0.8, [[0.9, 0.7]] * 3))
            self.assertEqual(len(values), 11)
            for m, p, void in values[5:]:
                np.testing.assert_allclose(m, values[4][0])
                np.testing.assert_allclose(p, values[4][1])
                np.testing.assert_allclose(np.log1p(-p), void)
            if h == 30:
                np.testing.assert_allclose(values[0][1], values[4][1])
            else:
                np.testing.assert_allclose(values[1][1], values[4][1])

    def test_repeat_change_only(self):
        mu = np.array([1.0, 2.0])
        old = np.tile(mu, (4, 1))
        shapes = np.ones((3, 3, 2))
        shapes[1] = 1.5
        values = list(r.forecasts(mu, old, shapes, 7, 0.8, [[0.9, 0.7]] * 3))
        m, p, _ = values[4]
        for rate, prob, _ in values[5:8]:
            np.testing.assert_allclose(prob, p)
            np.testing.assert_allclose(rate - p, 1.5 * (m - p))

    def test_top_ties_bands_and_zero_cells(self):
        count = np.zeros(6521, dtype=int)
        count[-2:] = [3, 2]
        mu = np.full(len(count), 0.4)
        p = np.full(len(count), 0.5)
        m = r.measure(mu, count, mu * 2, p, np.log1p(-p))
        self.assertEqual(list(m[6:8]), [3, 1])
        self.assertEqual(list(m[-3:]), [6521, 3260.5, 2])
        self.assertAlmostEqual(m[1], 5 * np.log(2) - 0.4 * 6521)
        self.assertAlmostEqual(m[2], 2 * np.log(2))
        self.assertAlmostEqual(m[3], 3 * np.log(2))
        self.assertAlmostEqual(m[5], 6521 * np.log(0.5))

    def test_lock_guard_and_year_boundaries(self):
        with patch.object(r, "LOCK", r.HERE / "absent-lock"):
            with self.assertRaisesRegex(ValueError, "requires choice"):
                r.authorized("replay")
            with self.assertRaisesRegex(ValueError, "late block"):
                r.block(2014)
        with self.assertRaisesRegex(ValueError, "invalid fit"):
            r.block(2006)


if __name__ == "__main__":
    main()
