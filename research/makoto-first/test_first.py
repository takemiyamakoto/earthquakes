"""Numerical, chronological and calibration checks for the conditional models."""

import unittest
import numpy as np
from unittest.mock import patch

import evidence
import evaluate as ev
import fit
import history
import observations as o


class TestForecast(unittest.TestCase):
    def test_score_mark(self):
        x = np.array([0.25, -1.15, 1.3])
        m = np.array([0.998, 0.876, 0.54])
        y = np.array([1, 4, 16])
        _, g, info = fit.mark_loss(x, m, y)
        self.assertTrue((info > 0).all())
        d = 1.0e-5
        for j in range(len(x)):
            offset = d * np.eye(3)[j]
            num = (
                fit.mark_loss(x + offset, m, y)[0] - fit.mark_loss(x - offset, m, y)[0]
            ) / (2 * d)
            self.assertAlmostEqual(g[j], num, places=8)

    def test_probability_ceiling(self):
        m = np.geomspace(1e-11, 90, 100)
        p = -np.expm1(-m) * 0.91
        self.assertTrue(np.all((p <= m) & (p > 0) & (p < 1)))
        self.assertAlmostEqual(p[0] / m[0], 0.91)

    def test_categorical_report(self):
        data = np.zeros(5, dtype=o.a.DYN)
        data["cell"] = np.arange(5)
        data["day"] = 4
        data["z"][:, 24] = [0, 32, 32, 32, 32]
        data["z"][:, 3] = [-20, -20, -20, 1, 38]
        data["z"][:, 4] = [-30, -30, 4, 0, 1]
        np.testing.assert_array_equal(o.reports(data, 4)[:5], np.arange(5))
        self.assertFalse(o.reports(data, 5).any())

    def test_key(self):
        k = o.mark_code(
            np.array([1e-12, 1.0, 1000.0]),
            np.array([1e-4, 1.0, 256.0]),
            np.array([0, 1, 4]),
            np.array([0, 2, 8]),
        )
        self.assertEqual(k[0], 0)
        self.assertEqual(k[-1], np.prod(o.SHAPE) - 1)
        v = o.mark_inputs(k, 7)
        self.assertEqual(v.shape, (3, 9))
        self.assertEqual(v[1, 0], 0)
        self.assertEqual(v[1, 2], 0)
        self.assertEqual(v[-1, 7], 1)
        self.assertEqual(v[-1, 8], 2)

    def test_empty_history(self):
        features = history.census(2008, np.zeros((5, 0)))
        self.assertEqual(features.shape, (o.N, 6))
        self.assertEqual(features.sum(), 0)

    def test_cutoff(self):
        t = o.a.daynum(2010) - 2
        with self.assertRaises(AssertionError):
            history.census(2010, np.array([[t, 1.0, 2.0, 4.8, 50.0]]).T)

    def test_date_line(self):
        vectors = o.spatial.xyz(np.array([0.0, 0.0]), np.array([-179.99, 179.99]))
        self.assertLess(np.linalg.norm(vectors[0] - vectors[1]) * 6371, 2.3)
        index = o.spatial.cell(np.array([0.0, 0.0]), np.array([-180.0, 180.0]))
        self.assertEqual(index[0], index[1])

    def test_no_future_block(self):
        with patch.object(fit, "CACHE", o.CACHE):
            x, m, y = fit.training(2010, "mark")
        self.assertTrue(np.all((m > 0) & (m <= 1)))
        self.assertEqual(
            y.sum(), 2 * sum(d["n"] for h in o.DAYS for d in o.a.ledger(h, 2008))
        )
        self.assertEqual(x.shape, (len(y), 9))

    def test_state_totals(self):
        x, m, y = fit.training(2010, "state")
        _, b, z = fit.training(2010, "shared")
        np.testing.assert_allclose([b.sum(), z.sum()], [m.sum(), y.sum()], rtol=1.0e-12)
        self.assertEqual(set(x[:, -1]), {0, 1})

    def test_signed_oblique(self):
        g = [(0, 1, 2, 3)]
        r = [
            dict(
                relu=dict(units=[]),
                deep=dict(
                    units=[
                        dict(b=-0.25, w=[1, -1, 0, 0]),
                        dict(b=0.25, w=[0, 0, 0, -1, 1]),
                    ]
                ),
                geometry=dict(tree=None),
            )
        ]
        x = np.array([[1.0, 0.0, 1.0, 2.0, 3.0], [1.0, 1.0, 0.0, 1.0, 0.5]])
        np.testing.assert_array_equal(
            fit.basis(r, g, x, "makoto"), [[0, 0], [0.75, 0.5]]
        )

    def test_bound(self):
        for key in fit.TASKS:
            r = fit.model(2010, key)
            x = np.vstack([r["center"], np.full(len(r["center"]), 90.0)])
            a = fit.apply(r, x)
            self.assertEqual(a.shape, (2, 3))
            self.assertTrue(
                ((a > 0) & (a < 1)).all()
                if key == "mark"
                else (np.abs(a) <= 0.47).all()
            )

    def test_positive_differences(self):
        d = np.zeros((8, ev.K, 38))
        d[:, 0, 4] = 1
        d[:, 0, 5] = -1
        y = np.ones((8, 4))
        ranges = evidence.quarter_ranges(d, y, np.arange(8) * 100, 1)
        self.assertTrue((ranges[0] > 0).all())
        self.assertFalse(ranges[1].any())

    def test_tie_break(self):
        self.assertEqual(max(evidence.OPTIONS, key=lambda _: 0), "half")

    def test_calibration_decision(self):
        opts = evidence.references("full")
        row = dict(
            gain=0.002,
            regions=[0.001, 0.01],
            blocks=[0.001, 0.02],
            expected=500,
            change=0.003,
            betterYears=10,
            betterSectors=4,
            omit1=0.001,
            brierSaved=1.0,
            logGain=0.001,
            qBrier=[0.1, 1.1],
            qLog=[0.001, 0.002],
        )
        b = dict(events=500, methods={k: row.copy() for k in (*opts, "fullMakoto")})
        self.assertTrue(evidence.verdict(b, b, "full")["robust"])
        b["methods"]["oldMakoto"]["logGain"] = 0
        self.assertFalse(evidence.verdict(b, b, "full")["calibration"])
        b["methods"]["oldRidge"]["change"] = -1
        self.assertFalse(evidence.verdict(b, b, "full")["count"])


if __name__ == "__main__":
    unittest.main()
