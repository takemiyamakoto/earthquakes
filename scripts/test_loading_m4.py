"""Window boundaries, reporting scenarios and fixed historical outcomes."""
from importlib.util import find_spec
import hashlib
import json
from pathlib import Path
from types import SimpleNamespace
import unittest
from xml.etree import ElementTree

from scripts import loading_m4_plot as plot

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_m4_windows as w, loading_m4_coverage as cov

ROOT = Path(__file__).resolve().parents[1]
STUDY = ROOT/"research/loading"


@unittest.skipUnless(NUMPY,"NumPy required for the historical windows")
class Windows(unittest.TestCase):
    def test_alignment_magnitude_overlap_and_prior_week_boundary(self):
        t = w.com.START+93.
        targets = np.array([[t,0.,-179.9,100.]])
        def event(lag,m,z=125.):
            return [t-lag,0.,179.9,z,m]
        events = np.array([event(91.,4.5),event(14.,4.1),event(7.001,4.1),event(7.,4.),
                           event(5.,4.7),event(4.,4.8),event(3.,4.3,125.1),event(10./1440,4.3),
                           event(0.,4.2),event(-1.,4.3)])
        e = w.edges(events,targets)
        np.testing.assert_array_equal(e.week,[12,1,0,0,0])
        masks = w.masks(e)
        for k in ("small","literal","low","high","large","any","repeat"):
            self.assertTrue(masks[k][0])
        self.assertFalse(masks["small_only"][0])
        self.assertFalse(masks["day"][0])
        self.assertEqual(w.counts(e,e.m<4.75)[0,0],2)
        with self.assertRaises(ValueError):
            w.edges(events[::-1],targets)

    def test_quiet_windows_use_only_preceding_centroids(self):
        targets = np.array([[200.,0.,179.9,125.]])
        events = np.array([[186.,0.,-179.9,30.,5.5],[192.,0.,179.9,70.,5.4],
                           [194.,0.,170.,125.,6.],[200.,0.,179.9,125.,6.]])
        q = w.quiet_windows(targets,events)
        self.assertTrue(q[0,0])
        self.assertFalse(q[0,1])
        self.assertTrue(q[0,2:].all())

    def test_coverage_and_fraction_capped_at_one(self):
        centers = np.array([[0,-180],[0,0]])
        np.testing.assert_array_equal(cov.assigned(np.array([0.,.5,-.5]),
                                      np.array([179.9,0.,.1]),centers),[0,-1,1])
        np.testing.assert_array_equal(cov.band(np.array([4.,4.3,4.4,4.7,4.8])),[0,0,1,1,2])
        counts = np.array([[[1,4,2],[9,0,2],[2,6,0]]])
        r = cov.retention(counts)
        self.assertTrue(((r>0)&(r<=1.)).all())
        corrected = r*(counts[:,:,:2]+.5)/(counts[:,:,2:]+.5)
        np.testing.assert_allclose(corrected,np.repeat(corrected[:,:1],3,axis=1))

    def test_thinning_keeps_shared_sources_together(self):
        # The same record is in two targets' neighborhoods. If the two
        # targets are removed together, their opposing stresses cancel.
        g = np.repeat(np.eye(3,dtype=bool),6,axis=1)
        p = SimpleNamespace(g=g,cell=np.zeros(18,int),weight=np.ones(1),
                            y=np.zeros((18,1)),u=np.zeros((18,1),complex),
                            hit=np.tile([True,True,True,False,False,False],3)[:,None])
        p.y[-2:,0] = [-100.,100.]
        e = SimpleNamespace(week=np.array([0,0]),row=np.array([16,17]),n=18,
                            m=np.array([4.,4.]),source=np.array([0,0]))
        x = SimpleNamespace(center=np.array([[0.,0.]]),region=np.array([0]))
        counts = np.array([[[1,1,1],[3,2,1],[3,3,1]]])
        rec = np.array([[cov.DAYS[-1]+1.,0.,0.,120.,4.]])
        z = w.thinning(p,e,rec,counts,counts,x)
        for val in z.values():
            np.testing.assert_allclose(val["pa"]["central_95"],0.,atol=1.e-12)
            self.assertTrue(0.<val["excluded_mean"]<2.)


class Published(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.r = json.loads((STUDY/"m4-results.json").read_text())

    def test_inputs_and_overlapping_screens(self):
        for name,k in (("clusters-results.json","previous_sha256"),("m4-plan.md","plan_sha256"),
                       ("m4-checks.md","checks_sha256")):
            self.assertEqual(hashlib.sha256((STUDY/name).read_bytes()).hexdigest(),self.r[k])
        self.assertEqual(hashlib.sha256((ROOT/"data/stations.csv").read_bytes()).hexdigest(),self.r["stations_sha256"])
        samples = self.r["samples"]
        prev = json.loads((STUDY/"clusters-results.json").read_text())["comcat"]["screens"]
        for key,old in (("base","baseline"),("large","close48"),("any","close4")):
            for metric in ("n","pa","projection"):
                self.assertAlmostEqual(samples[key][metric],prev[old][metric])
        self.assertEqual(samples["small"],samples["literal"])
        self.assertEqual(samples["small"],samples["hour"])
        self.assertEqual(samples["base"]["n"]-samples["small"]["n"],sum(self.r["influence"]["flagged_by_cell"]))
        self.assertEqual(samples["large"]["n"]-samples["any"]["n"],samples["base"]["n"]-samples["small_only"]["n"])

    def test_era_counts_and_baseline(self):
        r = self.r
        cells = r["coverage"]["cells"]
        self.assertEqual(len(cells),11)
        self.assertEqual(r["quality"]["quarters"],144)
        for j,era in enumerate(r["coverage"]["inside"]):
            self.assertEqual(era["counts"],[sum(c["eras"][j]["counts"][k] for c in cells) for k in range(3)])
            self.assertEqual(sum(era["counts"][:2]),r["quality"]["small"][j]["n"])
        self.assertEqual(r["week"]["all"]["targets"][0],r["quiet_weeks"]["all"]["observed"])
        self.assertEqual(r["samples"]["small"]["n"],r["activity"]["local"]["unflagged"]["targets"])
        self.assertAlmostEqual(r["activity"]["local"]["conditional"]["projection"]["screened"],
                               r["samples"]["small"]["projection"])

    def test_figure(self):
        svg = plot.figure(self.r)
        ElementTree.fromstring(svg)
        self.assertEqual(svg,(ROOT/"docs/m4.svg").read_text())


if __name__=="__main__":
    unittest.main()
