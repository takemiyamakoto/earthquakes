"""Synthetic, arithmetic and archived development-only controls."""

import unittest

import basis as b
import report
import study_transfer as run
from basis import np


class TestTransfer(unittest.TestCase):
    def test_initial_weights(self):
        result = b.fit(np.zeros(7), np.zeros((7, 7)))
        self.assertEqual(tuple(result), b.TRIALS)
        np.testing.assert_array_equal(result["transfer"], [0, 0.5, 0, 0, 0, 0, 0])
        np.testing.assert_array_equal(result["tree"], [0, 0, 0.5, 0, 0, 0, 0])
        np.testing.assert_array_equal(result["linear"], np.zeros(7))

    def test_pair_suppression_and_bounds(self):
        q = b.fit(np.array([-3.0, 20.0, -20.0, 1.9, 7.0, 1.9, 7.0]), 4 * np.eye(7))
        self.assertEqual(q["transfer"][1], 1.0)
        self.assertEqual(q["tree"][2], 0.0)
        self.assertEqual(q["transfer"][3], 0.0)
        self.assertAlmostEqual(q["transfer"][4], 5 / 29)
        self.assertAlmostEqual(q["tree"][6], 5 / 29)
        self.assertEqual(q["oldTreeOnly"][6], 0.0)

    def test_refit_ablation(self):
        H = np.eye(5) * 5
        H[1, 3] = H[3, 1] = 3
        q = b.fit(np.array([0, 2.0, 0.0, 8.0, 0.0]), H)
        self.assertGreater(q["chainsOnly"][1], q["transfer"][1])
        self.assertGreater(q["pairsOnly"][3], q["transfer"][3])

    def test_feature_disjointness(self):
        a = b.columns(9)
        self.assertEqual(set(a["tree"]) & set(a["transfer"]), {0})
        self.assertEqual(set(a["chainsOnly"]) | set(a["pairsOnly"]), set(a["transfer"]))
        self.assertEqual(set(a["oldTreeOnly"]) | set(a["pairTreeOnly"]), set(a["tree"]))

    def test_future_history_rejected_before_input(self):
        for rows in ([dict(year=2006)], [], [dict(year=2004), dict(year=2006)]):
            with self.assertRaises(ValueError):
                run.run_block(2006, rows)

    def test_sufficient_statistics_match_uncollapsed(self):
        X = np.array([[1.0, 2.0], [1.0, 2.0], [-1.0, 0.5]])
        mu = np.array([1.0, 3.0, 2.0])
        y = np.array([1.0, 0.0, 2.0])
        uncollapsed = b.stats(X, mu, y)
        collapsed = b.stats(X[[0, 2]], [4.0, 2.0] * np.ones(2), np.array([1.0, 2.0]))
        for u, v in zip(uncollapsed, collapsed, strict=True):
            np.testing.assert_allclose(u, v)

    def test_capped_adjustment(self):
        base = np.array([0.0, 0.6, -0.6])
        old = np.array([[0.0, 1.0, -1.0], [0.6, 1.6, -0.4], [-0.6, -1.6, 0.4]])
        X, refs = b.predictor_parts(base, old, np.zeros((3, 1)), np.zeros((3, 1)))
        y = b.output(X, refs, b.fit(np.zeros(5), np.zeros((5, 5))))
        np.testing.assert_allclose(y[:, 0], [0.35, 0.64, -0.64])
        np.testing.assert_allclose(y[:, 1], base)
        np.testing.assert_allclose(y[:, 2], [-0.35, 0.25, -0.25])

    def test_paired_resampling_preserves_counts(self):
        v = np.array([[2.0, 4.0, 3.0], [10.0, 22.0, 3.0]])
        a = report.differences(v)
        z = report.interval(a, np.array([[0, 0], [0, 1], [1, 1]]))
        np.testing.assert_allclose(z, [[0, 0.5], [0, 20 / 12], [0, 1.9]])

    def test_earlier_fits(self):
        for part in b.PARTS:
            src = run.read(b.data.OUT / f"models/1-2004-{part}.json")
            raw = np.random.default_rng(3).normal(size=(69, len(src["center"])))
            a, mix, cart = b.pair_fields(src, raw)
            old = np.zeros((len(raw), 3))
            _, refs = b.predictor_parts(a, old, mix, cart)
            full = b.parent.predict(src, raw)
            for k in ("ridge", "mixed", "cart"):
                np.testing.assert_allclose(refs[k], full[k], atol=1e-13)
        src = run.read(run.OLD / "models/1/2004/active.json")
        raw = b.data.table("active", 1, 2004)["x"][:1024]
        v = b.old_effect(src, raw)
        full = b.data.previous.predict(src, raw)
        for j, k in enumerate(("ridge", "deep", "cart")):
            np.testing.assert_allclose(v[:, j], full[k], atol=1e-13)


if __name__ == "__main__":
    unittest.main()
