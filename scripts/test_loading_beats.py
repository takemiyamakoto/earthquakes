"""Synthetic nonlinear clocks and offline checks of the eleven-cell results."""
import hashlib
from importlib.util import find_spec
import json
from pathlib import Path
from types import SimpleNamespace
import unittest
from xml.etree import ElementTree

from scripts import loading_beats_plot as plot

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_beats as beats, loading_beats_models as models

ROOT = Path(__file__).resolve().parents[1]
STUDY = ROOT/"research/loading"


@unittest.skipUnless(NUMPY, "NumPy required for complex tide analysis")
class Interaction(unittest.TestCase):
    def test_envelope_and_phase_wrap(self):
        m = np.exp(1j*np.deg2rad([175., 0., 0.]))
        s = np.exp(1j*np.deg2rad([-175., 180., 0.]))*[1.,1.,2.]
        beat, strength = beats.interference(m,s)
        np.testing.assert_allclose(strength, [1.,1.,.8])
        np.testing.assert_allclose(np.angle(beat[0]), np.deg2rad(10.))
        np.testing.assert_array_equal(beat.real>=0., [True,False,True])
        np.testing.assert_allclose(abs(m+s)**2,(abs(m)**2+abs(s)**2)*(1.+strength*beat.real),
                                   atol=1.e-12)
        with self.assertRaises(ValueError):
            beats.interference(m,s*0.)

    def test_modulation_does_not_duplicate_s2(self):
        waves = np.exp(1j*np.random.default_rng(615).normal(size=(3,17,4)))
        b = models.basis(waves)
        m,s = waves[:,:,0], waves[:,:,1]
        np.testing.assert_allclose(b[:,:,5],m*s)
        np.testing.assert_allclose(m*b[:,:,4].real,(s+b[:,:,6])/2.)
        np.testing.assert_allclose(s*b[:,:,4].real,(m+b[:,:,7])/2.)
        np.testing.assert_allclose(models.basis(waves,np.zeros((3,17)))[:,:,4:],0.)

    def test_mixing_without_within_half_change(self):
        p = np.array([.75, .5, .25])
        mix, within = beats.partition(p,np.ones(3)*400.,np.ones(3)*-400.)
        self.assertAlmostEqual(mix,-400.)
        self.assertEqual(within,0.)
        mix, within = beats.partition(p,np.array([1.,0.,-1.]),np.array([1.,0.,-1.]))
        self.assertEqual(mix,0.)
        self.assertEqual(within,-2.)

    def test_pair_and_higher_order_log_rates(self):
        base = np.array([2.,4.,6.])
        pair = np.array([.1,0.,-.1])
        logs = [base+mask.bit_count()+(pair if mask & 3 == 3 else 0.)
                +(.125 if mask & 7 == 7 else 0.) for mask in range(16)]
        y = beats.factorial(logs)
        np.testing.assert_allclose(y[0],base)
        np.testing.assert_allclose(y[3],pair,atol=1.e-12)
        np.testing.assert_allclose(y[7],.125)
        np.testing.assert_allclose(y[[5,6,9,10,11,12,13,14,15]],0.,atol=1.e-12)
        np.testing.assert_allclose(y.sum(axis=0),logs[-1])
        with self.assertRaises(ValueError):
            beats.factorial(logs[:7])

    def test_refit_omits_entire_region_and_scores_planted_beat(self):
        p = SimpleNamespace(size=3,cell_index=np.repeat(np.arange(3),6),
                            group=np.tile(np.arange(6),3),code=np.arange(18),
                            counts=np.ones((3,6),int),weight=np.array([.2,.5,.3]))
        x = SimpleNamespace(p=p,w=beats.m2.weights(p))
        # Equal numbers of events at all M2 phases but always at alignment.
        clock = 2.*np.pi*np.arange(127)/127.
        a = np.arange(18)*np.pi/6
        phases = a[:,None,None]+clock[None,:,None]*np.array([3.,4.,9.,13.])
        b = models.basis(np.exp(1j*phases))
        for changing in (False,True):
            train = models.training(x,p.cell_index,changing)
            self.assertFalse(train[p.cell_index[:,None]==p.cell_index].any())
            np.testing.assert_allclose(train.sum(axis=1),1.)
            logs = models.fit(b,train)
            self.assertTrue((logs["beat"][:,0]>logs["main"][:,0]).all())
            for v in logs.values():
                np.testing.assert_allclose(np.exp(v).sum(axis=1),1.)
            index = np.broadcast_to([0,5,35],(18,3)).copy()
            first = dict(models.logp(b,train,index,["beat"]))["beat"]
            index[:6] += 3
            later = dict(models.logp(b,train,index,["beat"]))["beat"]
            np.testing.assert_allclose(first[:6],later[:6])
            self.assertGreater(np.max(abs(first[6:]-later[6:])),.001)
        self.assertFalse(models.historical(x)[:,p.group>=4].any())


class Result(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.r = json.loads((STUDY/"beats-results.json").read_text())

    def test_consistent_panel_and_controls(self):
        r = self.r
        for filename,key in (("beats-plan.md","plan_sha256"),("hydraulics-results.json","hydraulics_sha256")):
            self.assertEqual(hashlib.sha256((STUDY/filename).read_bytes()).hexdigest(),r[key])
        old = json.loads((STUDY/"hydraulics-results.json").read_text())
        self.assertEqual((len(r["cells"]),r["events"]),(11,212))
        self.assertAlmostEqual(r["period_days"],14.765294,places=5)
        for j,(cell,prev) in enumerate(zip(r["cells"],old["cells"],strict=True)):
            for key in ("center","counts","weight"):
                self.assertEqual(cell[key],prev[key])
            for v,u in zip(r["observed"]["cell_gaps_pa"][j],prev["observed_pa"][0],strict=True):
                self.assertAlmostEqual(v,u)
        for setting in ("split","astronomical"):
            s = r[setting]
            for label in ("deep","shallow"):
                v = s[label]
                self.assertAlmostEqual(v["mix_pa"]+v["within_pa"],v["all"]["change_pa"])
                for i in range(3):
                    self.assertEqual(v["all"]["counts"][i],sum(v[k]["counts"][i] for k in ("reinforcing","opposing")))
            self.assertAlmostEqual(s["gap"]["mix_pa"]+s["gap"]["within_pa"],old["observed"]["M2"]["change_pa"])
            self.assertGreater(s["matched_half"]["min_times"],0)
            self.assertEqual(s["matched_half"]["deep_cells"]["cells"],11)

    def test_interaction_reconstruction(self):
        p = self.r["physics"]
        self.assertEqual(len(p["factorial"]),16)
        for k in ("m2","total"):
            v = p["cases"]["full"][k]["change_pa"]
            self.assertAlmostEqual(sum(z[k+"_pa"] for z in p["factorial"].values()),v)
            for case in p["cases"].values():
                self.assertAlmostEqual(case[k]["change_pa"]+case["full_minus_"+k+"_pa"],v)

    def test_folds_and_chart(self):
        r = self.r
        for mode in ("steady","by_era"):
            m = r["fits"][mode]
            for v in m["region"].values():
                self.assertEqual(v["refit"]["draws"],1999)
                self.assertEqual(len(v["region_nats"]),6)
            self.assertAlmostEqual(m["models"]["interactions"]["vs_uniform"]["balanced_nats"]-
                                   m["models"]["main"]["vs_uniform"]["balanced_nats"],
                                   m["region"]["joint"]["balanced_nats"])
        svg = plot.figure(r)
        ElementTree.fromstring(svg)
        self.assertEqual(svg,(ROOT/"docs/beats.svg").read_text())


if __name__ == "__main__":
    unittest.main()
