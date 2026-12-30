import unittest
import numpy as np
import score_place as s
import allocation as g
from origins import N


class Scoring(unittest.TestCase):
    def test_sort(self):
        rng = np.random.default_rng(19)
        v = rng.integers(1, 7, 24000)
        ix = rng.permutation(len(v))
        order = np.lexsort((np.arange(len(v)), -v))
        for k in g.BUDGETS:
            np.testing.assert_array_equal(
                np.sort(s.best(v[ix], ix, k)), np.sort(order[:k])
            )

    def test_probabilities(self):
        m = np.array([0.00001, 0.2, 8.0, 1000])
        p, v = s.binary(m, np.array([0.9, 2.0, 1.0, 0.7]))
        self.assertTrue((p <= m).all())
        self.assertEqual(p[1], m[1])
        np.testing.assert_allclose(-np.expm1(v), p)
        self.assertEqual(v[-1], -700)

    def test_whole(self):
        rng = np.random.default_rng(16)
        v = np.exp(rng.normal(size=N) - 9)
        full = dict(sequence=v, p=-np.expm1(-0.81 * v), two=v)
        n = np.zeros(N)
        n[rng.choice(N, 500, replace=False)] = rng.integers(1, 6, 500)
        ix = rng.choice(N, 3500, replace=False)
        r = np.zeros(len(ix), g.ROW)
        r["n"] = n[ix]
        r["cell"] = ix
        r["mean"] = v[ix]
        r["hazard"] = 0.81
        rates = np.column_stack(
            [v[ix]] + [rng.permutation(v[ix]) for _ in range(s.P - 1)]
        )
        d, areas = s.tally(full, n, r, rates)
        for j, mu in enumerate(rates.T):
            trial = v.copy()
            trial[ix] = mu
            order = np.argsort(-trial, kind="stable")
            for k, b in enumerate(g.BUDGETS):
                self.assertEqual(n[order[:b]].sum(), d[j, 6 + 2 * k])
            np.testing.assert_allclose(
                np.sum(n * np.log(trial / v) + v - trial), d[j, 1], atol=1e-10
            )
            np.testing.assert_allclose(areas[:, j].sum(), d[j, 1], atol=1e-10)
            p = -np.expm1(-0.81 * trial)
            self.assertAlmostEqual(d[j, 4], np.square(p - (n > 0)).sum())
            self.assertAlmostEqual(
                d[j, 5], np.where(n > 0, np.log(p), -0.81 * trial).sum()
            )
            self.assertAlmostEqual(d[j, 13::3].sum(), p.sum())


if __name__ == "__main__":
    unittest.main()
