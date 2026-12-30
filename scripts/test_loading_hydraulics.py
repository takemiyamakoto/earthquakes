"""Offline checks for pressure transport, spatial folds and published totals."""
import hashlib
from importlib.util import find_spec
import json
from pathlib import Path
from types import SimpleNamespace
import unittest
from xml.etree import ElementTree

from scripts import loading_hydraulics_plot as plot

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_hydraulics as hydro

ROOT = Path(__file__).resolve().parents[1]
STUDY = ROOT/"research/loading"
NAMES = ["M2","S2","K1","O1"]


@unittest.skipUnless(NUMPY, "NumPy required for hydraulic calculations")
class Hydraulics(unittest.TestCase):
    def test_meters_seconds_and_phase_convention(self):
        length = hydro.skin(12., 1.)
        self.assertAlmostEqual(length, np.sqrt(43200./np.pi))
        self.assertAlmostEqual(hydro.skin(24., .5), length)
        for v in ((-2.,1.), (1.,0.)):
            with self.assertRaises(ValueError):
                hydro.skin(*v)
        for period in (12., 12.420601, 23.93447, 25.819342):
            k = hydro.BAND["k0_m2"]
            h = hydro.transfer(period,k)
            self.assertLess(h.imag, 0.)
            self.assertAlmostEqual(h, 1./np.cosh((1.+1j)/hydro.skin(period, 1.e-4)))
            self.assertAlmostEqual(h, plot.transfer(hydro.BAND, period, k))
            self.assertAlmostEqual(hydro.transfer(period, 1.e-35), 0.)
            self.assertAlmostEqual(hydro.transfer(period, 1.), 1.)

    def test_pressure_counted_once_and_sign_of_unclamping(self):
        h = hydro.transfer(12., 1.e-17)
        self.assertAlmostEqual(hydro.local_pressure(23., 23., h), 23.)
        self.assertEqual(hydro.local_pressure(23., 42., 1.), 23.)
        x = SimpleNamespace(normal=-100., mean=-20., shear=12., mu=.6,
                            host=np.full((1,4), 10.), period=12.)
        # Undrained normal loading exactly cancels the normal stress.
        self.assertAlmostEqual(hydro.forcing(x, "normal", 1.e-35)[0], 12.)
        self.assertAlmostEqual(hydro.forcing(x, "strong", 1.e-35)[0], 12.-.6*84.)
        self.assertAlmostEqual(hydro.forcing(x, "normal", 1.)[0], 12.-.6*90.)

    def test_each_calendar_refits_only_outside_the_region(self):
        p = SimpleNamespace(size=3, cell_index=np.repeat(np.arange(3), 6),
                            group=np.tile(np.arange(6), 3), code=np.arange(18),
                            weight=np.array([.4, .4, .2]))
        design = hydro.models.training(p, p.cell_index)
        candidates = np.broadcast_to(np.log([[.9,.1],[.1,.9]]), (18,2,2)).copy()
        times = np.tile([0,1], (18,1))
        chosen, _ = hydro.select(design, p.group, candidates, times)
        np.testing.assert_array_equal(chosen, times)
        candidates[:6] = candidates[:6,::-1].copy()
        new, _ = hydro.select(design, p.group, candidates, times)
        np.testing.assert_array_equal(chosen[:6], new[:6])
        self.assertTrue((new[6:12] != chosen[6:12]).all())

    def test_phase_wrap_and_extreme_gap_choices(self):
        # One receiver in each era/band, two deterministic timing choices.
        x = SimpleNamespace(w=np.eye(6).reshape(3,2,6), period=np.full(4,12.))
        x.unit = np.ones((6,2,4), complex)
        x.unit[1] = np.exp(1j*np.deg2rad(170))
        x.unit[5] = np.exp(1j*np.deg2rad(-170))
        x.z = np.broadcast_to(np.array([1.,-1.])[None,:,None], (6,2,4))
        logs = np.broadcast_to(np.array([[0.,-np.inf],[-np.inf,0.]]), (6,2,2))
        bounds = hydro.feasible(x, logs)
        self.assertEqual(bounds["M2"]["by_group_pa"], [-4.,4.])
        self.assertEqual(bounds["total"]["by_event_pa"], [-16.,16.])
        rotation = hydro.directions(x, logs)["M2"]["max_rotation_h"]
        self.assertAlmostEqual(rotation, 12.*20/360.)


class Results(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.r = json.loads((STUDY/"hydraulics-results.json").read_text())

    def test_panel_and_replay(self):
        r = self.r
        for filename, key in (("hydraulics-plan.md","plan_sha256"),("m2-results.json","m2_sha256")):
            self.assertEqual(hashlib.sha256((STUDY/filename).read_bytes()).hexdigest(), r[key])
        previous = json.loads((STUDY/"m2-results.json").read_text())
        self.assertEqual(len(r["cells"]), 11)
        self.assertEqual(r["events"], 212)
        self.assertEqual(r["counts"], [42,29,32,37,26,46])
        self.assertLess(r["max_replay_error_pa"], 1.e-7)
        for v,q in zip(r["cells"],previous["cells"], strict=True):
            for k in ("counts","center","weight"):
                self.assertEqual(v[k],q[k])
            for a,b in zip(v["observed_pa"][0],q["gap_pa"], strict=True):
                self.assertAlmostEqual(a,b)

    def test_gap_components_pressure_and_resolution(self):
        r = self.r
        for c in r["time_domain"].values():
            for key in ("with","without","tidal_increment"):
                self.assertAlmostEqual(sum(c[key][j]["change_pa"] for j in NAMES), c[key]["total"]["change_pa"])
            for j in [*NAMES, "total"]:
                self.assertAlmostEqual(c["with"][j]["change_pa"]-c["without"][j]["change_pa"],
                                       c["tidal_increment"][j]["change_pa"])
        for key in ("half_hour","more_modes"):
            self.assertLess(abs(r["checks"][key]["total"]), .001)
        diag = r["min_median_max"]
        self.assertGreater(diag["full"]["min_n_pa"][0],0.)
        self.assertEqual(diag["fixed_k"]["min_k"][0], diag["fixed_k"]["max_k"][-1])
        self.assertLess(diag["full"]["min_k"][0], r["band"]["k0_m2"])
        self.assertGreater(diag["full"]["max_k"][-1], r["band"]["k0_m2"])

    def test_fit_is_inside_eventwise_bounds_and_scores_close(self):
        f = self.r["frequency_check"]
        self.assertEqual(f["folds"], 6)
        self.assertEqual(sum(f["law_counts"].values()), 36)
        self.assertEqual(f["n_candidates"], 63)
        for name, v in f["feasible"].items():
            lo, hi = v["by_event_pa"]
            self.assertLessEqual(lo, v["by_group_pa"][0]+1.e-8)
            self.assertGreaterEqual(hi, v["by_group_pa"][1]-1.e-8)
            self.assertTrue(lo <= f["with"][name]["change_pa"] <= hi)
        scores = f["scores"]
        self.assertAlmostEqual(scores["all_vs_uniform"]["balanced_nats"],
                               scores["m2_vs_uniform"]["balanced_nats"]+scores["all_vs_m2"]["balanced_nats"])
        for s in scores.values():
            self.assertEqual(s["refit_shifts"]["draws"], 1999)
            self.assertEqual(s["regions_improved"], sum(x > 0 for x in s["regional_nats"]))

    def test_figure(self):
        svg = plot.figure(self.r)
        ElementTree.fromstring(svg)
        self.assertEqual(svg, (ROOT/"docs/hydraulics.svg").read_text())
        self.assertEqual([row["name"] for row in self.r["frequencies"]], NAMES)


if __name__ == "__main__":
    unittest.main()
