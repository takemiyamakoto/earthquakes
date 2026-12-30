"""The historical seven, counterfactual projections and exact attribution."""
import hashlib
from importlib.util import find_spec
from itertools import permutations
import json
from pathlib import Path
from types import SimpleNamespace
import unittest
from xml.etree import ElementTree

from scripts import loading_seven_plot as plot

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_seven as seven

STUDY = Path(__file__).resolve().parents[1]/"research/loading"


@unittest.skipUnless(NUMPY,"NumPy required for historical tests")
class Comparisons(unittest.TestCase):
    def test_all_sets_and_saturated_strata(self):
        case = np.array([True,False,False,True,True,False])
        pool = np.array([True,True,True,True,True,False])
        choices,counts = seven.match.assignments(case,pool,np.repeat([0,1],3))
        self.assertEqual(counts,[(1,3),(2,2)])
        np.testing.assert_array_equal(choices,[[0,3,4],[1,3,4],[2,3,4]])
        with self.assertRaises(ValueError):
            seven.match.assignments(~case,pool,np.zeros(6))

    def test_reweighting_and_average_over_deletion_orders(self):
        g = np.repeat(np.eye(3,dtype=bool),6,axis=1)
        cell = np.tile([0,0,0,1,1,1],3)
        y = np.arange(18,dtype=float)[:,None]
        hit = np.tile([True,False,False,True,False,False],3)[:,None]
        p = SimpleNamespace(g=g,cell=cell,weight=np.array([.7,.3]),hit=hit,y=y,u=np.exp(1j*y))
        case = g[-1]&~hit[:,0]
        case[-1] = False
        ids = np.flatnonzero(case)
        terms = seven.match.contributions(p,case)
        result = np.zeros((3,2))
        orders = list(permutations(range(3)))
        def value(mask):
            return seven.c.contrasts(seven.c.means(p,mask))[0]
        for order in orders:
            mask = np.ones(len(y),bool)
            for j in order:
                before = value(mask)
                mask[ids[j]] = False
                result[j] += before-value(mask)
        for row,expected in zip(terms,result/len(orders),strict=True):
            np.testing.assert_allclose(list(row["contribution"].values()),expected)

    def test_donor_changes_phase_and_half(self):
        clock = np.array([[1.,1.],[-1.,1.]],complex)
        a = np.array([[2.,-1.],[-2.,-1.]],complex)
        y,u,hit = seven.tides.resolve(clock,a)
        np.testing.assert_allclose(y,[2.,-2.])
        np.testing.assert_allclose(u,[1.,-1.])
        np.testing.assert_array_equal(hit,[False,True])
        y,u,hit = seven.tides.resolve(np.stack([clock,-clock]),a[:1])
        np.testing.assert_allclose(u,[1.,-1.])
        np.testing.assert_array_equal(hit,[False,False])
        with self.assertRaises(ValueError):
            seven.tides.resolve(clock,a*0.)

    def test_no_case_or_same_year_in_fit(self):
        p = SimpleNamespace(year=np.repeat([2001,2002,2003],6),
                            hit=np.tile([True,False],9)[:,None])
        case = np.arange(18)%7==0
        z = np.column_stack([np.ones(18),np.arange(18)])
        y = np.sin(z)
        original = seven.fit.fit(p,case,z,y,1.)
        y[case] += 5000.
        np.testing.assert_allclose(original,seven.fit.fit(p,case,z,y,1.))
        year = p.year==2002
        y[year] -= 9000.
        np.testing.assert_allclose(original[year],seven.fit.fit(p,case,z,y,1.)[year])

    def test_double_couple_envelope_scale_and_attainment(self):
        dx = np.array([0.,0.,30000.])
        planes = np.eye(3)[:2]
        mw = 4.2
        # For a z-directed separation and nu=1/4 the transverse stress
        # block is proportional to M_xyblock + 1.5 Mzz I. On plane 0
        # the functional is Mxy + 0.6 Mxx + 0.9 Mzz.
        _,v = np.linalg.eigh(np.array([[.6,.5,0.],[.5,0.,0.],[0.,0.,.9]]))
        moment = (np.outer(v[:,2],v[:,2])-np.outer(v[:,0],v[:,0]))*10.**(1.5*mw+9.1)
        _,stress = seven.history.tr.elastic(moment,dx)
        limit = seven.history.orientation_limit(dx,planes,mw)
        self.assertAlmostEqual(limit[0],1000.*seven.history.resolve_kpa(stress,planes)[0])
        np.testing.assert_allclose(seven.history.orientation_limit(2*dx,planes,mw),limit/8)
        np.testing.assert_allclose(seven.history.orientation_limit(dx,planes,mw+2./3.),10*limit)
        with self.assertRaises(ValueError):
            seven.history.orientation_limit(dx/2,planes,mw)


class Published(unittest.TestCase):
    def test_join_conservation_and_figure(self):
        r = json.loads((STUDY/"seven-results.json").read_text())
        for k,f in (("previous","m4-results.json"),("plan","seven-plan.md"),("checks","seven-checks.md")):
            self.assertEqual(r[k+"_sha256"],hashlib.sha256((STUDY/f).read_bytes()).hexdigest())
        self.assertEqual(len(r["sites"]),11)
        self.assertEqual(sum(s["cases"] for s in r["sites"]),7)
        self.assertEqual(r["controls"]["cell"]["assignments"],16*2*21*35)
        self.assertEqual([r["samples"][k]["n"] for k in ("base","seven","others","small")],
                         [272,265,256,249])
        for key in ("pa","projection"):
            change = r["samples"]["base"][key]-r["samples"]["seven"][key]
            self.assertAlmostEqual(sum(a["contribution"][key] for a in r["cases"]),change)
            self.assertAlmostEqual(r["controls"]["cell"][key]["observed"],change)
        for a in r["cases"]:
            self.assertAlmostEqual(a["m2_pa"],a["normal_pa"]+a["shear_pa"])
            self.assertLessEqual(a["neighbor"]["hours"],168.)
            self.assertGreater(a["neighbor"]["hours"],1./6.)
            self.assertEqual(a["tides"]["late"]["n"],a["tides"]["time"]["n"])
        self.assertEqual(len(r["cases"]),7)
        ElementTree.parse(plot.ROOT/"docs/seven.svg")

    def test_focal_diagram_rim_and_polar_planes(self):
        self.assertEqual(plot.boundary([1,0,0]),"")
        self.assertTrue(plot.boundary([-1,0,0]).endswith("Z"))
        self.assertTrue(plot.boundary([0,0,1]).startswith("M0.0000,-1.0000"))
        ElementTree.fromstring(plot.mechanism(0,0,[[1,0,0],[0,0,1]]))
