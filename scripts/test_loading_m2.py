"""Synthetic phase, inference and aggregate replay tests. No downloads."""
import hashlib
from importlib.util import find_spec
import json
from pathlib import Path
from types import SimpleNamespace
import unittest
from xml.etree import ElementTree

from scripts import loading_m2_plot as plot

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_m2 as m2, loading_m2_models as models

ROOT = Path(__file__).resolve().parents[1]
STUDY = ROOT/"research/loading"


@unittest.skipUnless(NUMPY, "NumPy required for phase calculations")
class Phases(unittest.TestCase):
    def test_delay_sign_crossing_midnight_and_wrap(self):
        z = m2.complex_pair([0., 800.])
        self.assertAlmostEqual(m2.projection(z, m2.PERIOD/4), 800.)
        self.assertAlmostEqual(m2.projection(z, -m2.PERIOD/4), -800.)
        self.assertAlmostEqual(m2.projection(z, m2.PERIOD*1.25), 800.)
        a, b = np.exp(1j*np.deg2rad([179., -179.]))
        self.assertAlmostEqual(m2.hours(b*a.conjugate()), m2.PERIOD*2/360)
        self.assertIsNone(m2.hours(0j))
        with self.assertRaises(ValueError):
            m2.unit(np.array([1j, 0j]))

    def test_split_phase_shift_strength_and_correction(self):
        np.testing.assert_allclose(m2.split_product([1000, .3, 1], [1000, .3, -1]), [0, 0, -600])
        np.testing.assert_allclose(m2.split_product([1000, .7, 1], [1000, .2, 1]), [0, -500, 0])
        a = np.array([[100, 50], [80, 90]], dtype=float)
        u = np.array([[.5, .3j], [-.2j, -.2]])
        raw = a*u+[[1, 3], [2, 5]]
        z = raw-[[1, 0], [4, 2]]
        parts = m2.accounting(u, a, raw, z, 0, 1)
        self.assertAlmostEqual(parts["gap"]["covariance"], 1.)
        self.assertAlmostEqual(parts["gap"]["centering"], 1.)
        self.assertAlmostEqual(parts["gap"]["total"], (z[1]-z[0]).real @ [-1, 1])

    def test_balanced_training_excludes_held_region_and_year(self):
        p = SimpleNamespace(size=3, cell_index=np.repeat(np.arange(3), 6),
                            group=np.tile(np.arange(6), 3), code=np.arange(18),
                            weight=np.array([.4, .4, .2]))
        for labels in (p.cell_index, np.array([1990]*6+[1991]*8+[1992]*4)):
            design = models.training(p, labels)
            train, inverse = design[:2]
            for j, label in enumerate(inverse):
                self.assertFalse(train[label, :, j].any())
            x = np.array([1j]*18)[:, None]
            y = x.copy()
            y[labels == labels[0]] = 1.
            mask = labels == labels[0]
            first = dict(models.fits(p, design, x))
            second = dict(models.fits(p, design, y))
            for k in first:
                np.testing.assert_allclose(first[k][mask], second[k][mask])
        with self.assertRaises(ValueError):
            models.training(p, np.zeros(18))

    def test_planted_quarter_cycle_and_signed_model(self):
        u = np.array([[1j, -1., -1j, 1.]])
        avg = np.full((1, 3, 2, 1), .5j)
        b = models.coefficients(avg)
        signed = b["peak_trough"][:, 0, 0]
        full = b["both"][:, 0, 0]
        log, expected = models.evaluate(u, full, u[:, :1], u.imag)
        self.assertGreater(log[0, 0], 0.)
        self.assertGreater(expected[0], 0.)
        log0, _ = models.evaluate(u, signed, u[:, :1])
        self.assertEqual(log0[0, 0], 0.)
        b = models.coefficients(np.zeros_like(avg))
        self.assertTrue(all(not v.any() for v in b.values()))

    def test_decline_and_switch_are_separate(self):
        g = np.array([[1., .5, .2], [-1., 0., -2.], [3., 8., -1.]])
        self.assertEqual(m2.count_changes(g), {"cells": 3, "declines": 3, "positive_to_negative": 1})
        predicted = np.tile([1., 0., -1.], (3, 1))
        self.assertEqual(models.switches(g, predicted)["extra"], 2)


class Results(unittest.TestCase):
    def setUp(self):
        self.report = json.loads((STUDY/"m2-results.json").read_text())

    def test_replay_previous_sample_and_lag_grid(self):
        r = self.report
        for key, name in (("plan", "m2-plan.md"), ("additional", "m2-checks.md"),
                          ("previous", "receivers-results.json")):
            self.assertEqual(r[key+"_sha256"], hashlib.sha256((STUDY/name).read_bytes()).hexdigest())
        old = json.loads((STUDY/"receivers-results.json").read_text())
        self.assertEqual(r["events"], old["events"])
        for a, b in zip(r["cells"], old["cells"], strict=True):
            self.assertEqual(a["center"], b["center"])
            self.assertEqual(a["counts"], b["counts"])
            self.assertAlmostEqual(a["gap_pa"][-1]-a["gap_pa"][0], b["component_changes_pa"]["catalog_M2"])
        self.assertAlmostEqual(r["lags"][0]["change_pa"], old["components"]["catalog_M2"]["change_pa"])
        self.assertLess(r["max_lag_approximation_error_pa"], .1)
        self.assertEqual(r["agreement"]["max_tests"], 72)
        self.assertGreaterEqual(r["agreement"]["max_tail"], r["agreement"]["either_direction_tail"])
        for step in r["changes"].values():
            for band, terms in step["components_pa"].items():
                self.assertAlmostEqual(sum(v for k,v in terms.items() if k != "total"), terms["total"])
                self.assertAlmostEqual(terms["total"], step["timing"][band]["change_pa"])

    def test_cells_and_cross_validation(self):
        r = self.report
        self.assertEqual(r["validation"]["region"]["folds"], r["regions"])
        for key, model in r["validation"]["region"]["models"].items():
            predictions = [c["fitted_elsewhere_pa"][key] for c in r["cells"]]
            for j in range(3):
                self.assertAlmostEqual(model["gaps_pa"][j], sum(c["weight"]*x[j]
                                       for c, x in zip(r["cells"], predictions)))
            self.assertEqual(model["switches"]["modeled"], sum(t[0]>1e-9 and t[2]<-1e-9 for t in predictions))

    def test_figure_replay(self):
        svg = plot.figure(self.report)
        ElementTree.fromstring(svg)
        self.assertEqual(svg.strip(), (ROOT/"docs/m2.svg").read_text().strip())
