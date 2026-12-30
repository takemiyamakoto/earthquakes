"""Coverage, phase signs and the expanded eleven-cell comparison."""
import hashlib
from importlib.util import find_spec
import json
from pathlib import Path
import unittest
from xml.etree import ElementTree

from scripts import loading_opposition_plot as plot

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_opposition as op

ROOT = Path(__file__).resolve().parents[1]
STUDY = ROOT/"research/loading"


@unittest.skipUnless(NUMPY, "NumPy required for the panel calculations")
class Checks(unittest.TestCase):
    def test_weights_retain_cell_shares_until_split(self):
        cell = np.array([0,0,0,1,2])
        keep = np.array([True,False,True,True,False])
        shares = np.array([.2,.3,.5])
        np.testing.assert_allclose(op.weights(cell,keep,shares),[.2,0.,.2,.6,0.])
        with self.assertRaises(ValueError):
            op.weights(cell,~np.ones(5,bool),shares)

    def test_sign_and_loss_of_unrepresented_location(self):
        # Site zero is constant during reinforcement and falls in opposition.
        cell = np.repeat([0,1],[4,3])
        hit = np.array([True,False,True,False,True,True,False])
        end = np.array([False,False,True,True,False,True,True])
        y = np.array([4.,4.,4.,-1.,100.,100.,100.])
        v = op.paired(cell,np.stack([~end,end]),hit,y,np.array([.1,.9]))
        self.assertEqual(v["positive"],1)
        self.assertEqual(v["count"],1)
        self.assertEqual(v["by_cell_pa"],[5.,None])
        self.assertAlmostEqual(v["contrast_pa"],5.)
        self.assertAlmostEqual(op.contrast(np.array([[1.,2.],[3.,8.]])),-4.)

    def test_solar_clock_control_and_phase_wrap(self):
        m = np.array([1+1j,3-1j,-6+1j])
        self.assertEqual(op.clock_residual(m,1.),(-1.,2))
        self.assertEqual(op.clock_residual(-m,-1.),(1.,2))
        # Solar phase at the opposite direction also swaps both halves.
        self.assertEqual(op.clock_residual(m,-1.),(-1.,2))

    def test_covariance_and_projection(self):
        amp = np.array([3.,1.,3.,1.])
        phase = np.array([1.,-1.,-1.,1.])
        w = np.array([[1.,1.,0.,0.],[0.,0.,1.,1.]])
        terms = op.components(w,amp,phase,np.array([1.,1.,0.,0.]))
        self.assertEqual(terms["covariance"],-2.)
        self.assertEqual(terms["direction"],0.)
        self.assertEqual(terms["amplitude"],0.)
        self.assertEqual(terms["centering"],1.)
        weights = np.array([.25,.75,0.,0.])
        for site,expected in (([0,0,1,1],[0.,.75]),([0,1,1,1],[.75,0.])):
            np.testing.assert_allclose(op.covariance_parts(weights,amp,phase,np.array(site)),expected)

    def test_shared_shift_reclassifies_reversing_sample(self):
        from types import SimpleNamespace
        hit = np.array([1.,-1.,1.,-1.])
        x = SimpleNamespace(alignment=np.stack([hit,-hit],axis=1),
                            stress=np.repeat(np.array([0.,0.,0.,-8.])[:,None,None],2,axis=1))
        g = np.array([[1,1,0,0],[0,0,1,1]],bool)
        index = np.tile([0,1],(4,1))
        np.testing.assert_allclose(op.shifted_values(x,g,.5*g,index),[8.,-8.])


class Results(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.r = json.loads((STUDY/"opposition-results.json").read_text())

    def test_original_and_added_are_disjoint(self):
        for name,k in (("beats-results.json","beats_sha256"),("opposition-plan.md","plan_sha256"),
                       ("opposition-checks.md","checks_sha256")):
            self.assertEqual(hashlib.sha256((STUDY/name).read_bytes()).hexdigest(),self.r[k])
        old = json.loads((STUDY/"beats-results.json").read_text())
        self.assertEqual([c["center"] for c in old["cells"]],self.r["centers"])
        s = self.r["samples"]
        a,b,c = [s[key] for key in ("original","added","expanded")]
        self.assertEqual((a["events"],b["events"],c["events"]),(212,341,553))
        self.assertEqual((a["deep"],b["deep"],c["deep"]),(112,178,290))
        self.assertAlmostEqual(a["contrast_pa"],old["split"]["deep"]["reinforcing_minus_opposing_change_pa"])
        for j in range(11):
            for i in range(3):
                self.assertEqual(a["deep_counts"][j][i]+b["deep_counts"][j][i],c["deep_counts"][j][i])
                self.assertGreater(b["deep_counts"][j][i],0)

    def test_contrasts_and_support(self):
        for v in self.r["samples"].values():
            self.assertAlmostEqual(v["reinforcing"]["change_pa"]-v["opposing"]["change_pa"],v["contrast_pa"])
            self.assertAlmostEqual(sum(v["components_pa"].values()),v["contrast_pa"])
            matched = v["paired"]
            self.assertEqual(matched["count"],sum(min(row[0]+row[1])>0 for row in matched["counts"]))
            self.assertEqual(matched["positive"],sum(x is not None and x>0 for x in matched["by_cell_pa"]))
            if "clock_pa" in v:
                self.assertGreater(v["clock_days"][0],1)
                self.assertAlmostEqual(v["combined_contrast_pa"],v["s2_contrast_pa"]+v["contrast_pa"])
            self.assertEqual(v["shift"]["samples"],len(self.r["samples"]))
            self.assertGreaterEqual(v["shift"]["max_absolute_tail"],v["shift"]["absolute_tail"])

    def test_chart_reproduces(self):
        text = plot.figure(self.r)
        ElementTree.fromstring(text)
        self.assertEqual(text,(ROOT/"docs/opposition.svg").read_text())


if __name__ == "__main__":
    unittest.main()
