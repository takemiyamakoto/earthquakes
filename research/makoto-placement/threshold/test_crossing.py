"""Numerical tests use the original repository and its scientific stack."""

import unittest
from math import log

import numpy as np
import crossing as c
import review as r


class Checks(unittest.TestCase):
    def test_ties(self):
        np.testing.assert_equal(c.rank(np.array([0.4, 0.5, 0.4, 0.2])), [2, 1, 3, 4])
        np.testing.assert_equal(c.rank(np.ones(3)), [1, 2, 3])

    def test_reject_invalid(self):
        for value in (0, float("nan"), float("inf"), -1):
            self.assertRaises(ValueError, c.rank, np.array([value, 1]))

    def test_all_categories(self):
        b = np.array([1.0, 2.0, 3.0, 4.0])
        m = np.array([1.0, 4.0, 2.0, 3.0])
        y = np.array([2, 0, 3, 1])
        groups = c.flow(
            y, (b, c.rank(b)), (m, c.rank(m)), np.array([False, True, True, True]), 2
        )
        outside, exit_, entrant, both = groups
        self.assertEqual(outside[:4], [1, 0, 2, 1])
        self.assertEqual(exit_[:4], [1, 1, 3, 1])
        self.assertEqual(entrant[:4], [1, 1, 0, 0])
        self.assertEqual(both[:4], [1, 1, 1, 1])
        self.assertAlmostEqual(exit_[6], log(2 / 3))
        self.assertAlmostEqual(exit_[7], 2 * log(2 / 3))
        self.assertEqual(entrant[9], -2.0)
        self.assertAlmostEqual(sum(g[9] for g in groups), 3 * log(2 / 3) + log(3 / 4))

    def test_identity(self):
        mean = np.arange(1.0, 5.0)
        ranked = (mean, c.rank(mean))
        both = c.flow(np.zeros(4), ranked, ranked, np.zeros(4, bool), 1)
        self.assertEqual([row[0] for row in both], [3, 0, 0, 1])
        self.assertEqual([row[-1] for row in both], [0] * 4)

    def test_singleton(self):
        row = [[20, 3, 1, 2, 3]]
        self.assertEqual(r.curve(row)["1"]["Soon"], dict(events=3, occupied=1))
        self.assertEqual(r.curve(row)["1"]["sequence"], dict(events=0, occupied=0))

    def test_denominator(self):
        rows = [dict(events=2 * k, day=str(k), score=k) for k in range(1, 7)]
        sens = r.sensitivity(rows, "score")
        self.assertEqual(sens["issue95"], [0.5, 0.5])
        self.assertEqual(sens["noFive"], 0.5)
        self.assertEqual(sens["topFive"], ["6", "5", "4", "3", "2"])
        self.assertEqual(sens["noOne"], [0.5, 0.5])


if __name__ == "__main__":
    unittest.main()
