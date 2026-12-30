"""Directional signs, timing comparisons and the published eleven locations."""
import hashlib
from importlib.util import find_spec
import json
from pathlib import Path
from types import SimpleNamespace
import unittest
from xml.etree import ElementTree

from scripts import loading_stress_rate_plot as plot

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_stress_rate as rate, loading_stress_rate_models as models

ROOT = Path(__file__).resolve().parents[1]
STUDY = ROOT/"research/loading"


@unittest.skipUnless(NUMPY, "NumPy required for the timing model")
class Calculations(unittest.TestCase):
    def test_vectors_turn_at_one_radian_per_hour(self):
        x = np.arange(4)*np.pi/2
        u, v = np.cos(x)[None,:], np.sin(x)[None,:]
        a,b,speed = rate.vectors(u,v,-v,u,0.)
        np.testing.assert_allclose(a,u)
        np.testing.assert_allclose(b,-v)
        np.testing.assert_allclose(speed,1.)
        np.testing.assert_allclose(rate.vectors(u,-v,-v,-u,0.),[a,b,speed])
        np.testing.assert_allclose(rate.vectors(0*u,0*v,0*u,0*v),0.)
        np.testing.assert_allclose(rate.vectors(u,v,-v,u)[2],1./1.01)

    def test_region_and_era_exclusion_and_normalization(self):
        era = np.repeat(np.arange(3),4)
        blocks = np.tile([0,0,1,1],3)
        g = np.arange(3)[:,None]==era
        p = SimpleNamespace(cell=blocks,weight=np.array([.4,.6]),g=g,era=era,
                            w=.25*g,ids=np.arange(12))
        w, inv = models.training(p,blocks,True)
        for i,j in enumerate(inv):
            np.testing.assert_allclose(w[j],.5*((era==era[i]) & (blocks!=blocks[i])))
        self.assertFalse(models.transfer(p)[0][0,g[-1]].any())
        a = np.tile([1.,-1.],(12,1))[:,:,None]
        placed = np.tile([0,1],(12,1))
        log = models.fit(models.moments(a,(w,inv)),placed)
        np.testing.assert_allclose(np.exp(log).sum(axis=1),1.)
        np.testing.assert_allclose(log[:,0]-log[:,1],np.tile([1.6,-1.6],(12,1)))
        placed[0,0] = 1
        changed = models.fit(models.moments(a,(w,inv)),placed)
        np.testing.assert_allclose(log[blocks==0],changed[blocks==0])
        self.assertLess(changed[2,0,0],log[2,0,0])

    def test_each_possible_time_has_its_own_half(self):
        # Both observed times reinforce. Opposition is represented only
        # by the second candidate of each receiver.
        p = SimpleNamespace(w=np.tile([.5,.5],(3,1)),hit=np.array([[1,0],[1,0]],bool),
                            y=np.array([[1.,-1.],[3.,-3.]]),u=np.array([[1,1j],[1,-1j]]))
        prob = np.array([[.75,.25],[.25,.75]])
        np.testing.assert_allclose(models.estimated(p,prob),np.tile([1.5,-2.5],(3,1)))
        phases = models.phase_by_half(p,prob)
        np.testing.assert_allclose(phases["opposing"]["r"],.5)
        np.testing.assert_allclose(phases["opposing"]["phase_h"],-rate.m2.PERIOD/4.)

    def test_standardizing_removes_a_pure_change_in_shares(self):
        group = np.tile([0,1,0,1],3)
        w = np.zeros((3,12))
        w[0,:4],w[1,4:8],w[2,8:] = [.25,.25,.1,.4],.25,[.25,.25,.4,.1]
        hit = np.tile([1,1,0,0],3).astype(bool)
        p = SimpleNamespace(w=w,hit=hit[:,None],y=group[:,None]*10.,u=(2*group[:,None]-1.))
        self.assertAlmostEqual(rate.op.contrast(np.array(rate.table(p,p.y[:,0]))),6.)
        self.assertAlmostEqual(rate.standardize(p,group)["contrast_pa"],0.)
        self.assertAlmostEqual(rate.standardize(p,group)["projection_contrast"],0.)
        w[0,2] = 0.
        self.assertTrue(rate.standardize(p,group)["empty_stratum"])


class Published(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.r = json.loads((STUDY/"stress-rate-results.json").read_text())
        cls.prev = json.loads((STUDY/"opposition-results.json").read_text())

    def test_fixed_panel_and_replay(self):
        r = self.r
        for name,k in (("opposition-results.json","previous_sha256"),("stress-rate-plan.md","plan_sha256"),
                       ("stress-rate-checks.md","checks_sha256")):
            self.assertEqual(hashlib.sha256((STUDY/name).read_bytes()).hexdigest(),r[k])
        self.assertEqual([c["center"] for c in r["cells"]],self.prev["centers"])
        self.assertEqual((r["events"],r["deep"]),(553,290))
        self.assertEqual(sum(c["observed_pa"] is not None for c in r["cells"]),7)
        self.assertLess(r["replay_error_pa"],1.e-6)
        self.assertLess(r["observed"]["max_step_difference_pa_h"],1.)
        for name,x in [("expanded",r),*r["samples"].items()]:
            ob = x["observed"]
            self.assertAlmostEqual(sum(v["contrast_pa"] for v in ob["parts"].values()),ob["contrast_pa"])
            if name=="shallow":
                continue
            prev = self.prev["samples"][name]
            self.assertAlmostEqual(ob["contrast_pa"],prev["contrast_pa"])
            for half in ("reinforcing","opposing"):
                s = ob["phase"][half]
                self.assertAlmostEqual(s["rotation_h"],prev[half]["rotation_h"])
                for k in ("r","phase_h","projection"):
                    for a,b in zip(s[k],prev[half][k],strict=True):
                        self.assertAlmostEqual(a,b)

    def test_shifted_calendar_and_matched_scores(self):
        for key in ("steady","by_era"):
            for name,v in self.r["refit"][key].items():
                self.assertEqual(v["draws"],1999)
                model = self.r[key][name]
                self.assertEqual(len(model["by_region_nats"]),6)
                self.assertAlmostEqual(v["gain_nats"],model["gain_nats"])
                self.assertAlmostEqual(v["gain_nats"],model["uniform_nats"]-self.r[key]["level"]["uniform_nats"])
            c = self.r["checks"][key]
            self.assertAlmostEqual(c["beyond_split_level_nats"],c["split"]["gain_nats"]-c["split_level"]["gain_nats"])

    def test_figure_replays(self):
        text = plot.figure(self.r)
        ElementTree.fromstring(text)
        self.assertEqual(text,(ROOT/"docs/stress-rate.svg").read_text())


if __name__=="__main__":
    unittest.main()
