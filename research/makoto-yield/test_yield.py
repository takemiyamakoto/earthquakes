"""Leaks, agreement with the eighth study, and recovery of planted yields."""

import unittest

import numpy as np
from scipy.sparse import csr_array

import places as pl
import regional as rg
import stack
import tally
from places import ev  # isort: skip
import hourly  # noqa: E402
import physics as ph  # noqa: E402
import rows  # noqa: E402


class Inputs(unittest.TestCase):
    def test_later_earthquakes_change_no_earlier_input(self):
        q, t = pl.quakes(), ev.block(2010)["prompt_trig"]
        x, old = pl.inputs(t, q, pl.parents(q))
        for cut in (ev.a.daynum(2010, 9, 3), ev.a.daynum(2011, 3, 11), ev.a.daynum(2011, 3, 12)):
            mine = np.floor(t[:, 0]) <= cut
            few = q[q[:, 0] < cut]
            y, aged = pl.inputs(t[mine], few, pl.parents(few))
            # Sums over a shorter list may round differently in the last place.
            np.testing.assert_allclose(x[mine], y, rtol=0, atol=1e-12)
            np.testing.assert_allclose(old[mine], aged, rtol=0, atol=1e-12)

    def test_record_waits_a_week_and_reads_its_own_ring(self):
        p = np.array([[100.0, 0, 179.9, 10, 9.0, 1.0, 9]])
        lat, lon, z = np.zeros(3), np.array([-179.9, -170.0, 179.9]), np.array([10.0, 10, 200])

        def ask(day, lo, hi, age=0.0):
            return pl.record(p, lat, lon, z, np.full(3, day), lo, hi, age).round(4).tolist()

        self.assertEqual(ask(107.0, 0, 300), [0, 0, 0])
        self.assertEqual(ask(108.0, 0, 300), [1.6094, 0, 0])
        self.assertEqual(ask(108.0, 300, 2500), [0, 1.6094, 0])
        self.assertEqual(ask(400.0, 0, 300, pl.YEAR), [0, 0, 0])


class Rates(unittest.TestCase):
    def test_a_yield_of_one_is_the_eighth_study(self):
        for y, mode in ((2010, "prompt"), (2012, "ideal")):
            old, q = hourly.compare(y, mode), tally.base(y, mode)
            gain, extra = tally.score(q, 0.0, np.zeros(len(q["b"][f"{mode}_trig"])))
            np.testing.assert_allclose(gain, old["gain"], rtol=0, atol=1e-10)
            np.testing.assert_allclose(extra, old["extra"], rtol=0, atol=1e-10)

    def test_rows_with_a_yield_of_one_are_archived_rows(self):
        kept = {}
        old_write, old = ev.write, (rows.ph, rows.path)
        ev.write = lambda _, **arrays: kept.update(arrays)
        try:
            stack.use("law")
            rows.build(2012, "prompt")
        finally:
            ev.write, (rows.ph, rows.path) = old_write, old
        with np.load(rows.path(2012, "prompt")) as z:
            self.assertEqual(set(z.files), set(kept))
            for k in z.files:
                np.testing.assert_array_equal(z[k], kept[k])

    def test_likelihood_agrees_with_the_eighth_study(self):
        fit = ph.model(2004, "prompt")
        g = rg.gather(range(2000, 2004, 2), "prompt", fit)
        full = g["still"] + g["r"].sum(1)
        v = np.array(fit["v"])
        value = -np.log(full).sum() + g["base"] + g["due"].sum()
        # The archived loss adds a prior on every parameter.
        prior = 0.5 * (((v - ph.CENTER) / ph.WIDTH) ** 2)[np.arange(8) != 6].sum()
        self.assertAlmostEqual(value + prior, fit["loss"], places=3)


def world(seed, truth, n=20000):
    """Reports with known yields, one event for each aftershock, and a background."""
    rng = np.random.default_rng(seed)
    x = rng.normal(size=(n, 8))
    due = np.full(n, 0.15)
    count = rng.poisson(due * np.exp(truth(x)))
    j = np.repeat(np.arange(n), count)
    quiet = 1000
    still = np.r_[np.full(len(j), 1e-3), np.full(quiet, 1.0)]
    r = csr_array((due[j], (np.arange(len(j)), j)), shape=(len(still), n))
    return dict(x=x, due=due, still=still, r=r, base=quiet + 1e-3 * len(j), level=0.0)


class Learners(unittest.TestCase):
    penalty = dict.fromkeys(rg.KINDS, 30.0)

    def gain(self, m, g, kind):
        level, move = rg.yields(m, g["x"], kind)
        full = np.exp(level) * g["still"] + g["r"] @ np.exp(move)
        flat = g["still"] + g["r"].sum(1)
        due = (np.exp(level) - 1) * g["base"] + g["due"] @ (np.exp(move) - 1)
        return (np.log(full / flat).sum() - due) / len(g["still"])

    def test_makoto_finds_planted_folds(self):
        def falling(x):
            return 0.5 - 1.2 * np.maximum(0, x[:, 6] + x[:, 4])

        def valley(x):
            return 0.8 * np.minimum(np.abs(x[:, 6] + x[:, 4]), 2) - 0.6

        for truth in (falling, valley):
            m, new = rg.learn(world(1, truth), self.penalty), world(2, truth)
            ridge, makoto = self.gain(m, new, "ridge"), self.gain(m, new, "makoto")
            self.assertGreater(makoto, ridge + 0.02)
            found = np.corrcoef(rg.yields(m, new["x"], "makoto")[1], truth(new["x"]))[0, 1]
            self.assertGreater(found, 0.9)

    def test_slopes_match_differences(self):
        g = world(6, lambda x: 0.4 * x[:, 0], n=300)
        d = np.column_stack((np.ones(300), g["x"]))
        kept = []

        def spy(loss, z0, **_):
            z = np.random.default_rng(0).normal(size=len(z0))
            step = 1e-6 * np.eye(len(z0))
            kept.append((loss(z)[1], [(loss(z + s)[0] - loss(z - s)[0]) / 2e-6 for s in step]))
            return type("Best", (), dict(x=z0))

        real, rg.minimize = rg.minimize, spy
        try:
            rg.solve(d, g, 30.0)
        finally:
            rg.minimize = real
        np.testing.assert_allclose(*kept[0], rtol=1e-4, atol=1e-4)

    def test_noise_gains_nothing(self):
        def truth(x):
            return np.zeros(len(x))

        m, new = rg.learn(world(3, truth), self.penalty), world(4, truth)
        for kind in rg.KINDS:
            self.assertLess(self.gain(m, new, kind), 0.002)

    def test_a_dropped_input_is_never_read(self):
        def truth(x):
            return 0.5 * x[:, 6]

        g = world(5, truth)
        m = rg.learn(g, self.penalty, drop=(6, 7))
        x = g["x"].copy()
        x[:, 6:] = 9
        for kind in rg.KINDS:
            np.testing.assert_array_equal(rg.yields(m, x, kind)[1], rg.yields(m, g["x"], kind)[1])


if __name__ == "__main__":
    unittest.main()
