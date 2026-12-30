"""Leaks, the arithmetic of the forecast, and recovery of planted effects."""

import unittest

import numpy as np

import forecast as fc
import watch as wt
from watch import ev, pl  # isort: skip


class Rows(unittest.TestCase):
    def test_nothing_after_an_issue_changes_an_input(self):
        """Rebuild rows from a catalog that ends at the issue."""
        q = pl.quakes()
        start = ev.a.daynum(2011, 1, 1)
        full = wt.rows(q, pl.parents(q), start=start)
        mine = np.flatnonzero((full["t"] < ev.a.daynum(2011, 4, 1)))
        tohoku = mine[full["m"][mine] > 9]
        self.assertEqual(len(tohoku), 4)
        end, wt.END = wt.END, np.inf
        try:
            for k in (*tohoku, *mine[::29]):
                cut = full["t"][k] + full["issue"][k]
                few = q[q[:, 0] <= cut]
                # The main shock and its earlier sequences must be found again.
                r = wt.rows(few, pl.parents(few), start=full["t"][k] - 1e-6)
                at = np.flatnonzero((abs(r["t"] - full["t"][k]) < 1e-9) & (r["issue"] == full["issue"][k]))
                self.assertEqual(len(at), 1)
                for name in ("m", "usual", "lately", "n", "place"):
                    np.testing.assert_allclose(r[name][at[0]], full[name][k], rtol=0, atol=1e-12)
                a, b = (v["early"][v["early"][:, 0] == i, 1:] for v, i in ((r, at[0]), (full, k)))
                np.testing.assert_array_equal(a, b)
        finally:
            wt.END = end

    def test_counts_by_hand(self):
        def quake(day, lat, mag):
            return (ev.a.daynum(2000) + day, lat, 100.0, 20.0, mag)

        q = np.array([quake(*v) for v in ((0, 10, 6.5), (0.02, 10.1, 5.2), (0.5, 10, 5.0), (0.99, 10, 5.5), (2, 10, 6.1), (3, 10, 4.9), (5, 20, 5.5), (7.5, 10, 5.1))])
        r = wt.rows(q, pl.parents(q), start=ev.a.daynum(2000))
        first = r["m"] == 6.5
        self.assertEqual(r["issue"][first].tolist(), list(wt.ISSUES))
        # The report at 0.02 d is not yet usable at one hour, nor the one at 0.99 d at one day.
        self.assertEqual(r["n"][first].tolist(), [0, 1, 2, 4])
        self.assertEqual(r["y"][first].tolist(), [3, 3, 2, 1])
        self.assertEqual(r["y6"][first].tolist(), [1, 1, 1, 0])

    def test_larger_shock_ends_a_sequence(self):
        t = ev.a.daynum(2000)
        q = np.array([(t, 10.0, 100.0, 20.0, 6.0), (t + 0.5, 10.0, 100.0, 20.0, 6.4)])
        r = wt.rows(q, pl.parents(q), start=t)
        self.assertEqual(r["issue"][r["m"] == 6.0].tolist(), [wt.ISSUES[0], 0.25])


class Counts(unittest.TestCase):
    def test_negative_binomial(self):
        y = np.arange(4000)
        for m, r in ((0.3, 0.4), (8.0, 1.7), (60.0, 12.0)):
            p = np.exp(fc.score(y, m, r))
            self.assertAlmostEqual(p.sum(), 1, places=8)
            self.assertAlmostEqual(p @ y, m, places=5)
            self.assertAlmostEqual(p[0], fc.none(m, r), places=12)
            np.testing.assert_allclose(fc.below(y[:50], m, r), np.cumsum(p)[:50], atol=1e-10)
            # Thinning: each event passes with a chance of 0.1.
            self.assertAlmostEqual(p @ 0.9**y, fc.none(m, r, 0.1), places=8)

    def test_slopes_match_differences(self):
        rng = np.random.default_rng(0)
        d = np.column_stack((np.ones(200), rng.normal(size=(200, 3))))
        y, mean, shape = rng.poisson(1.5, 200).astype(float), np.full(200, 1.2), np.full(200, 0.8)
        kept, real = [], fc.minimize

        def spy(loss, z0, **_):
            z = rng.normal(size=len(z0)) / 2
            step = 1e-6 * np.eye(len(z0))
            kept.append((loss(z)[1], [(loss(z + s)[0] - loss(z - s)[0]) / 2e-6 for s in step]))
            return type("Best", (), dict(x=z0))

        fc.minimize = spy
        try:
            fc.solve(d, y, mean, shape, 5.0)
        finally:
            fc.minimize = real
        np.testing.assert_allclose(*kept[0], rtol=1e-4, atol=1e-4)


def planted(seed, move):
    """Real early rows with counts drawn from the fitted law times a known factor."""
    r = wt.table()
    r = wt.take(r, wt.year(r["t"]) < 2006)
    m = fc.fit_laws(r)
    x, mean, shape = fc.inputs(fc.ready(r, m), m)
    z = (x - x.mean(0)) / x.std(0)
    mean, shape = mean * np.exp(move(z)), np.maximum(shape, 1.0)
    rng = np.random.default_rng(seed)
    y = [rng.negative_binomial(shape, shape / (shape + mean)).astype(float) for _ in range(2)]
    return [r | dict(y=v) for v in y], m, mean, shape


class Learners(unittest.TestCase):
    def gains(self, move, seed):
        (old, new), laws, *_ = planted(seed, move)
        m = fc.fit_learners(old, laws, 30.0, dict(cart=100.0, makoto=100.0))
        p = fc.predict(new, m)
        both = fc.score(new["y"], *p["both"].T).mean()
        return {k: fc.score(new["y"], *p[k].T).mean() - both for k in fc.LEARNERS}

    def test_makoto_finds_a_planted_fold(self):
        got = self.gains(lambda z: 1.2 * np.minimum(np.abs(z[:, 7] + z[:, 13]), 2) - 1, 1)
        self.assertGreater(got["makoto"], got["ridge"] + 0.01)

    def test_noise_gains_nothing(self):
        flat = self.gains(lambda z: np.zeros(len(z)), 2)
        # Only the shape differs from the law here, and all three may correct it.
        self.assertLess(max(flat.values()) - min(flat.values()), 0.01)
        self.assertLess(flat["makoto"] - flat["ridge"], 0.003)


if __name__ == "__main__":
    unittest.main()
