"""Tests for normal sensitivity, geography and mechanism controls."""
import hashlib
from importlib.util import find_spec
import json
from pathlib import Path
from types import SimpleNamespace
import unittest
from xml.etree import ElementTree

from scripts import loading_magnitude_plot as plot

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_magnitude as mag, loading_magnitude_mix as mix

ROOT = Path(__file__).resolve().parents[1]
STUDY = ROOT/"research/loading"


@unittest.skipUnless(NUMPY,"NumPy required for the timing calculations")
class Sensitivity(unittest.TestCase):
    def test_plane_swap_slip_reversal_and_dateline(self):
        planes = np.array([[[1.,0.,0.],[0.,1.,0.]]])
        dc,span = mix.orientation(planes)
        np.testing.assert_allclose((dc,span),mix.orientation(planes[:,::-1]))
        np.testing.assert_allclose(dc,[[0,0,0,1,0,0]])
        np.testing.assert_allclose(span,[[1/3,1/3,-2/3,0,0,0]])
        planes[:,0] *= -1
        np.testing.assert_allclose((-dc,span),mix.orientation(planes))
        with self.assertRaises(ValueError):
            mix.orientation(planes[:,[1,1]])
        np.testing.assert_allclose(mix.position(np.array([.25]),np.array([179.75]),
                                   np.array([90.]),np.array([[0,-180]])),[[.5,-.5,-.5]])

    def test_same_grids_and_only_the_normal_interaction_added(self):
        u = np.array([[[1.,-2.,1.,2.],[-1.,2.,-1.,-2.]]]*2)
        d = SimpleNamespace(normal=u,shear=2*u,mag=np.array([-1.,1.]),
                            geography=np.zeros((2,3)),orientation=np.zeros((2,2)))
        p = SimpleNamespace(hit=np.array([[True,False],[False,True]]))
        a,b = mag.drivers(p,d)
        np.testing.assert_allclose(b[:,:,:-1],a)
        np.testing.assert_allclose(b[:,:,-1],[[-2.,2.],[2.,-2.]])
        np.testing.assert_allclose(a[:,:,-1],2*b[:,:,-1])
        split_a,split_b = mag.drivers(p,d,"split")
        np.testing.assert_allclose(split_b[:,:,:-2],split_a)
        np.testing.assert_allclose(split_b[:,:,-2],p.hit*b[:,:,-1])
        np.testing.assert_allclose(split_b[:,:,-1],~p.hit*b[:,:,-1])
        np.testing.assert_allclose(mag.drivers(p,d,"no_m2")[1][:,:,-1],b[:,:,-1]/2)

    def test_full_model_recovers_planted_timing_sensitivity(self):
        # Each region has opposite normal stresses at the two magnitudes.
        # Only their product is consistently positive at candidate zero.
        cell = np.tile([0,0,1,1],3)
        era = np.repeat(np.arange(3),4)
        g = era==np.arange(3)[:,None]
        p = SimpleNamespace(ids=np.arange(12),cell=cell,region=cell,era=era,
                            g=g,weight=np.array([.5,.5]),w=.25*g)
        m = np.tile([-1.,1.],6)
        u = m[:,None]*np.array([1.,-1.])
        d = SimpleNamespace(normal=u[:,:,None],shear=np.zeros((12,2,1)),mag=m)
        a,b = mag.drivers(p,d,"simple")
        weights = np.ones((4,12))
        beta = mag.fit.sensitivity(p,b,weights)
        self.assertAlmostEqual(beta["coefficient"],.8)
        self.assertAlmostEqual(mag.fit.sensitivity(p,-b,weights)["coefficient"],-.8)
        design = mag.fit.models.training(p,p.region)
        def prob(v):
            return np.exp(mag.fit.models.fit(mag.fit.models.moments(v,design),np.zeros((12,1),int)))
        np.testing.assert_allclose(prob(a),.5)
        self.assertTrue((prob(b)[:,0]>.8).all())
        n = weights.copy()
        n[0,:2] = 0
        np.testing.assert_allclose(mix.resampled_weights(p,n)[0,:4],[0,0,1/6,1/6])

    def test_distribution_shift_and_empty_stratum(self):
        era = np.repeat(np.arange(3),4)
        hit = np.tile([True,True,False,False],3)
        p = SimpleNamespace(cell=np.zeros(12,int),weight=np.full(11,1/11),era=era,hit=hit[:,None])
        mw = np.tile([-1.,1.],6)
        mw[-2:] -= .5
        controls = np.column_stack([np.zeros((12,4)),mw])
        y = np.column_stack([6*mw,mw/2,3*mw])
        y[-2:,0] -= 2.
        n = np.ones(12,int)
        cells,v = mix.refit_mix(p,controls,y,n)
        self.assertEqual(cells,1)
        self.assertAlmostEqual(v[2,0],5.)
        np.testing.assert_allclose(v[3],[2,0,0],atol=1.e-12)
        n[-2:] = 0
        self.assertIsNone(mix.refit_mix(p,controls,y,n))


class Published(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.r = json.loads((STUDY/"magnitude-results.json").read_text())

    def test_pinned_inputs_and_previous_outcomes(self):
        for name,k in (("stress-rate-results.json","previous_sha256"),("magnitude-plan.md","plan_sha256"),
                       ("magnitude-checks.md","checks_sha256")):
            self.assertEqual(hashlib.sha256((STUDY/name).read_bytes()).hexdigest(),self.r[k])
        prev = json.loads((STUDY/"stress-rate-results.json").read_text())
        self.assertEqual([self.r["samples"][k]["n"] for k in ("expanded","original","added")],[290,112,178])
        for key,s in self.r["samples"].items():
            ob = (prev if key=="expanded" else prev["samples"][key])["observed"]
            self.assertAlmostEqual(ob["contrast_pa"],s["pa"])
            self.assertAlmostEqual(ob["projection_contrast"],s["projection"])
            self.assertAlmostEqual(s["pa"],s["shear_pa"]+s["normal_pa"])
        self.assertEqual(self.r["mix"]["cells"],7)
        pairs = self.r["pairs"]
        self.assertEqual(pairs["pairs"],sum(map(sum,pairs["counts"])))
        self.assertLessEqual(pairs["pairs"],min(pairs["small"],pairs["large"]))

    def test_gains_and_candidate_grid(self):
        v = self.r
        self.assertEqual(sum(x["events"] for x in v["regions"]),290)
        self.assertEqual(len(v["regions"]),6)
        gain = v["regional"]["added"]["gain_nats"]
        self.assertAlmostEqual(gain,sum(x["weight"]*x["gain_nats"] for x in v["regions"]))
        self.assertAlmostEqual(gain,v["validation"]["shift"]["gain_nats"])
        self.assertEqual(v["validation"]["shift"]["draws"],1999)
        self.assertEqual(sum(map(sum,v["screen"]["removed"])),290-v["checks"]["quiet5"]["events"])
        self.assertLessEqual(len(v["screen"]["common"]),v["mix"]["cells"])
        for entry in (v["regional"],v["years"],v["era"],*v["checks"].values()):
            a,b = entry["base"],entry["added"]
            self.assertAlmostEqual(b["gain_nats"],b["uniform_nats"]-a["uniform_nats"])
            for model in (a,b):
                for half in model["phase"].values():
                    self.assertTrue(all(0 <= r <= 1 for r in half["r"]))
                first,_,last = model["means_pa"]
                self.assertAlmostEqual(model["contrast_pa"],last[0]-first[0]-last[1]+first[1])

    def test_figure(self):
        text = plot.figure(self.r)
        ElementTree.fromstring(text)
        self.assertEqual(text,(ROOT/"docs/magnitude.svg").read_text())


if __name__=="__main__":
    unittest.main()
