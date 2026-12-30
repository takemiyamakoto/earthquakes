"""Checks for conditional phase probabilities and the eleven-cell replay."""
import hashlib
import json
import math
import unittest
from importlib.util import find_spec
from pathlib import Path

HAVE_NUMPY = find_spec("numpy") is not None
if HAVE_NUMPY:
    import numpy as np
    from scripts import loading_state as state

STUDY = Path(__file__).resolve().parents[1]/"research/loading"


@unittest.skipUnless(HAVE_NUMPY, "NumPy needed for phase calculations")
class PhaseWeights(unittest.TestCase):
    def test_constant_state_cancels_within_each_receiver(self):
        x = np.linspace(-1000., 1000., 127)[None, :]
        flat = np.zeros_like(x)
        r = state.response(x, x/10000, flat)
        # Even a large change to a year's absolute level should cancel.
        alt = state.response(x, x/10000 + 1200., flat-1800.)
        np.testing.assert_allclose(alt["probability"],r["probability"],atol=1e-13)
        np.testing.assert_allclose(alt["log_tidal"],r["log_tidal"],atol=1e-12)
        self.assertGreater(r["tidal"][0],0.)
        self.assertLess(r["log_uniform"][0],0.)
        self.assertAlmostEqual(r["probability"].sum(),1.)

    def test_secular_recovery_is_not_a_tidal_effect(self):
        x = np.arange(-63,64,dtype=float)[None, :]
        out = state.response(x,-x,-x)
        self.assertLess(out["with"][0],0.)
        self.assertAlmostEqual(out["tidal"][0],0.)
        self.assertAlmostEqual(out["log_tidal"][0],0.)
        zero = state.response(x,x*0.,x*0.)
        self.assertAlmostEqual(zero["with"][0],0.)
        self.assertAlmostEqual(zero["log_uniform"][0],0.)

    def test_depth_gap_can_reverse_under_positive_gain(self):
        x = np.linspace(-1.,1.,127)
        track = np.array([x, 2*x, 2*x, x])
        y = state.response(track,track*.01,track*0.)["tidal"]
        self.assertTrue((y>0).all())
        self.assertGreater(y[1]-y[0],0.)
        self.assertLess(y[3]-y[2],0.)
        np.testing.assert_allclose(y,np.var(track,axis=1)*.01,rtol=.0001)


class PublishedState(unittest.TestCase):
    def setUp(self):
        self.r = json.loads((STUDY/"state-results.json").read_text())

    def test_exact_cell_identity_and_change(self):
        old = json.loads((STUDY/"transfer-results.json").read_text())
        self.assertEqual(self.r["events"],212)
        self.assertEqual(len(self.r["cells"]),11)
        for old_cell, cell in zip(old["cells"], self.r["cells"], strict=True):
            for k in ("center","counts","weight"):
                self.assertEqual(cell[k],old_cell[k])
            for a,b in zip(cell["actual_pa"],old_cell["gaps_pa"],strict=True):
                self.assertAlmostEqual(a,b)
        self.assertAlmostEqual(self.r["observed"]["change_pa"],old["stress"]["observed"])
        for name, stored in [("state-plan.md","plan_sha256"),("transfer-results.json","prior_sha256")]:
            self.assertEqual(hashlib.sha256((STUDY/name).read_bytes()).hexdigest(),self.r[stored])

    def test_decomposition_and_numerical_resolution(self):
        for r in self.r["cases"].values():
            self.assertAlmostEqual(r["change_pa"],sum(r["adjacent_pa"]))
            for i in range(3):
                self.assertAlmostEqual(r["gaps_pa"][i],r["no_ocean"]["gaps_pa"][i]
                                       +r["ocean_increment"]["gaps_pa"][i])
            self.assertTrue(math.isfinite(r["log_vs_no_ocean"]["mean_nats_event"]))
        self.assertAlmostEqual(self.r["cases"]["uniform"]["change_pa"],0.)
        self.assertAlmostEqual(self.r["cases"]["steady_history"]["no_ocean"]["change_pa"],0.)
        for sim in self.r["state"].values():
            self.assertGreater(sim["min_compression_pa"],0.)
        self.assertLess(self.r["checks"]["track_max_abs_pa"],1e-5)
        self.assertLess(abs(self.r["checks"]["step_change_pa"]),1.)
