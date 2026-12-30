"""Checks on synthetic data and archived development predictions."""

import unittest
from unittest.mock import patch
import numpy as np

import fields as f
import learn as l
import native as c
import report


class Scale(unittest.TestCase):
    def setUp(self):
        g = np.random.default_rng(88)
        self.m = g.uniform(0.001, 0.3, 30)
        self.n = g.integers(0, 8, size=30, dtype=np.int16)
        self.z = f.quantize(g.normal(size=(30, 10)))
        self.pick = np.asarray([0, 2, 8, 29])
        self.z1 = self.z.copy()
        self.z1[self.pick, 6:8] = f.quantize(g.normal(size=(4, 2)))
        self.q = self.z1[self.pick]
        self.reg = (np.arange(30) % 4).astype(np.int64)
        self.reg[-1] = 7

    def test_issue(self):
        d = dict(t=8, ends=15)
        self.assertEqual(f.timely(d, dict(t=8, ends=9)), 7)
        for issued in (7, 9, 15):
            with self.assertRaises(ValueError):
                f.timely(d, dict(t=issued, ends=issued + 1))

    def test_no_future_training(self):
        seen = []

        def prior(y):
            seen.append(y)
            return np.zeros(f.HIST)

        with patch.object(f, "prior", prior):
            f.table(2008)
        self.assertEqual(seen, [2000, 2002, 2004, 2006])

    def test_clipping(self):
        out = f.quantize([0.5 / 16, 1.5 / 16, -1.5 / 16, -4.2, 7])
        np.testing.assert_array_equal(out, [0, 2, -2, -64, 64])
        z = np.array([[64] * 10, [-64] * 10], dtype=np.int16)
        np.testing.assert_array_equal(
            f.indices(z), np.array([[129**2 - 1] * 5, [0] * 5])
        )

    def test_disagreement(self):
        v = f.predictors(self.z, 7, self.m, self.m / 7, np.log(self.m / 7), self.reg)
        np.testing.assert_array_equal(v[:, [0, 1, 3]], 0)
        w = f.predictors(
            self.z, 30, self.m, 2 * self.m / 30, np.log(self.m / 30), self.reg
        )
        np.testing.assert_array_equal(w[:, [0, 1]], f.quantize(np.log(2)))

    def test_grams(self):
        hist = np.zeros(f.HIST)
        f.accumulate(hist, self.z, self.pick, self.q, self.m, self.n)
        x = np.column_stack([np.ones(60), np.vstack((self.z, self.z1)) / 16])
        m = np.tile(self.m, 2) / 4
        n = np.tile(self.n, 2) / 4
        a, b = l.gram(hist)
        np.testing.assert_allclose(a, (x.T * m) @ x, atol=1e-12)
        np.testing.assert_allclose(b, x.T @ (n - m), atol=1e-12)
        self.assertTrue((l.linear(hist, True)[1:3] == 0).all())

    def test_normalize(self):
        r = np.exp(self.z[:, :4] / 16)
        vals = l.normalize(self.m, r, self.reg)
        np.testing.assert_allclose(vals[-1], np.ones(4), rtol=0, atol=1e-12)
        for v in vals.T:
            np.testing.assert_allclose(
                np.bincount(self.reg, self.m * v), np.bincount(self.reg, self.m)
            )
        np.testing.assert_allclose(self.m @ l.normalize(self.m, r), self.m.sum())

    def test_selection(self):
        dev = {
            str(h): {
                s: dict(gains=dict(local_mix=(h - 7) / 23, global_mix=0.1))
                for s in f.data.SCENARIOS
            }
            for h in (7, 30)
        }
        self.assertEqual(report.winner(dev)["choice"], "global")
        for s in dev["7"].values():
            s["gains"]["local_mix"] = 0.1
        self.assertEqual(report.winner(dev)["choice"], "local")

    def test_kernel(self):
        if not c.SO.exists():
            c.compile_native()
        rows = f.data.read(f.OUT / "model-2004.json")
        block = l.daily(rows)
        beta, grid = map(np.stack, zip(*block, strict=True))
        hist = np.zeros(f.HIST)
        area = np.zeros((2, 8, 8))
        daily = np.zeros((2, 8))
        check = np.zeros(2)
        c.evaluate(
            self.z,
            self.m,
            self.n,
            beta,
            grid,
            self.pick,
            self.q,
            hist,
            area,
            daily,
            check,
            self.reg,
        )
        legacy = np.zeros_like(hist)
        f.accumulate(legacy, self.z, self.pick, self.q, self.m, self.n)
        np.testing.assert_array_equal(hist, legacy)
        for s, z in enumerate((self.z, self.z1)):
            raw = np.exp(l.forecast(z, *block))
            for i, reg in enumerate((self.reg, None)):
                correct = l.normalize(self.m, raw, reg)
                score = self.n @ np.log(correct) + self.m @ (1 - correct)
                np.testing.assert_allclose(
                    score, daily[s, 4 * i : 4 * i + 4], atol=1e-12, rtol=0
                )
        np.testing.assert_allclose(area.sum(1), daily, atol=1e-12, rtol=0)


if __name__ == "__main__":
    unittest.main()
