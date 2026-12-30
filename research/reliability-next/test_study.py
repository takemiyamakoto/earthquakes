import unittest
import numpy as np
import archive
import model
import decision
import score


class Study(unittest.TestCase):
    def test_tied_groups(self):
        w = np.zeros((257, 257))
        w[7, 99] = 1000
        n = w.copy()
        g = np.array(model.groups(w, n))
        self.assertEqual(g.shape, (256, 3))
        np.testing.assert_allclose(g[:, 0], (7 - 128) / 32)
        np.testing.assert_allclose(g[:, 1], (99 - 128) / 32)
        np.testing.assert_allclose(g[:, 2], 0)

    def test_weights(self):
        rng = np.random.default_rng(5)
        w = rng.uniform(size=257)
        w[1::3] = 0.0
        d = model.bins(w)
        np.testing.assert_allclose(d @ w, w.sum() / 16)
        np.testing.assert_allclose(d.sum(0)[w > 0], 1)

    def test_eligibility(self):
        obs = np.ones(archive.N) * 1e-6
        obs[3] = 0.001
        rows = np.zeros(1, dtype=archive.ROW)
        rows["cell"] = 5
        rows["x"][0, 0] = np.log(1e-6)
        kwargs = ([obs, obs], None, dict(level=[1.0, 1.0]), 1, 1)
        back = np.zeros((archive.N, 16))
        idx, a = archive.inputs(rows[["cell", "x"]], back, obs, *kwargs)
        self.assertEqual(idx.tolist(), [3, 5])
        self.assertEqual(a[:, 24].tolist(), [0, 32])
        rows["y"] = 100
        rows["mu"] = 5
        _, b = archive.inputs(rows[["cell", "x"]], back, obs, *kwargs)
        np.testing.assert_array_equal(a, b)

    def test_extrapolation_and_ties(self):
        z = model.standardized(
            np.array([[50.0, -5.0, 0.5 / 32, 1.5 / 32]]),
            dict(center=[0] * 4, sd=[1] * 4),
        )
        self.assertEqual(z.tolist(), [[128, -128, 0, 2]])

    def test_empty_proposal(self):
        self.assertFalse(model.features({"tree": None}, [0, 0]))
        self.assertFalse(model.features({"units": []}, [0, 0]))

    def test_calibration(self):
        curves = score.calibrate({}, 2004)
        np.testing.assert_allclose(curves[0], [0.92, 1.5])
        x = np.geomspace(1e-9, 150, 200)
        for a in [0.5, 0.92, 1.0]:
            for k in [0.05, 1.0, 20.0]:
                p = -np.expm1(-score.hazard(x, [a, k]))
                self.assertTrue(np.all((p >= 0) & (p <= x) & (p <= 1)))
                self.assertTrue(np.all(np.diff(p) >= 0))
        with self.assertRaises(AssertionError):
            score.calibrate({2004: None}, 2004)

    def test_resampling(self):
        rows = np.array([[2.0, 1.0, 2.0, 3.0], [4.0, 2.0, 4.0, 6.0]])
        r, d = decision.paired(rows, "windows")
        np.testing.assert_allclose(r[:, 0], [0.5, 1, 1.5])
        np.testing.assert_allclose(d[:, 0], [1, 0.5, 0])
        self.assertIsNone(decision.paired(rows[:1]))

    def test_native_empty_and_repeat(self):
        score.compile_metrics()
        m = np.full(archive.N, 1e-5)
        y = np.zeros(archive.N, np.int16)
        y[6] = 4
        m[6] = 2
        w = np.full((archive.N, 6), 1.25)
        probs = np.zeros((5, 36))
        raw = np.zeros(22)
        gains = np.zeros(6)
        score.evaluate(
            m,
            y,
            w,
            0.91,
            score.calibrate({}, 2004),
            np.zeros((score.NR, 7)),
            np.zeros((4, 7)),
            probs,
            np.zeros(score.HIST),
            raw,
            gains,
        )
        np.testing.assert_allclose(gains, 4 * np.log(1.25) - 0.25 * m.sum())
        np.testing.assert_allclose(raw[5:7], [np.log(1.25), 3 * np.log(1.25)])
        for k, h in enumerate(
            [0.91 * m, *([score.hazard(m * 1.25, [0.92, 1.5])] * 3), 0.91 * m * 1.25]
        ):
            p = -np.expm1(-h)
            self.assertAlmostEqual(
                float(np.sum((p - (y > 0)) ** 2)), probs[k, 0], places=9
            )
            self.assertAlmostEqual(
                float(np.where(y > 0, np.log(p), -h).sum()), probs[k, 1], places=8
            )
            self.assertEqual(probs[k, 2], 1)


if __name__ == "__main__":
    unittest.main()
