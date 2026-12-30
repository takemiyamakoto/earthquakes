"""Volume solver, phase sign and historical coverage checks."""
import hashlib
from importlib.util import find_spec
import json
from pathlib import Path
from types import SimpleNamespace
import unittest
from xml.etree import ElementTree

READY = all(find_spec(package) for package in ("numpy","scipy"))
if READY:
    import numpy as np
    from scripts import loading_east as east, loading_east_fem as fem, loading_east_checks as checks

ROOT = Path(__file__).resolve().parents[1]
STUDY = ROOT/"research/loading"


@unittest.skipUnless(READY,"NumPy and SciPy required for three-dimensional stresses")
class Elasticity(unittest.TestCase):
    def setUp(self):
        self.axes = (np.array([-10.,0.,25.]),np.array([-3.,0.,8.]),np.array([0.,15.,35.]))
        self.lam = self.mu = np.full((2,2,2),35.)

    def test_constrained_uniform_loading_and_stress_sign(self):
        k,mass,free = fem.stiffness(self.axes,self.lam,self.mu,3.)
        np.testing.assert_allclose(k.toarray(),k.T.toarray(),atol=1.e-10)
        for axis in range(3):
            u = np.zeros((3,27))
            u[axis] = 1.
            np.testing.assert_allclose(k @ u.ravel(),0.,atol=1.e-10)
        self.assertAlmostEqual(mass.sum(),3*3.*35*11*35)
        a,b = [np.convolve(np.diff(t),[.5,.5]) for t in self.axes[:2]]
        load = np.zeros((3,3,3,3,4))
        amplitude = np.array([900.,450.,-1200.,0.])
        load[2,:,:,0,:] = np.outer(a,b)[:,:,None]*amplitude
        u,diag = fem.solve(k,mass,free,load.reshape(-1,4),np.zeros(4),rtol=1.e-10)
        stress = fem.stress(self.axes,u,self.lam,self.mu)
        self.assertLess(diag["residual"],1.e-10)
        np.testing.assert_allclose(stress[:,:,:,2,2,:]+amplitude,0.,atol=1.e-6)
        np.testing.assert_allclose(stress[:,:,:,0,0,:]+amplitude/3.,0.,atol=1.e-6)
        np.testing.assert_allclose(stress[:,:,:,2,0,:],0.,atol=1.e-6)

    def test_signed_shear_normal_projection_and_pressure(self):
        # n is up, slip east. Positive stress in down-east opposes slip.
        planes = np.eye(3)[[0,2]][None,:,:]
        t = np.zeros((1,3,3,4))
        t[0,2,0,0] = t[0,0,2,0] = 3.
        t[0,:,:,2] = 8.*np.eye(3)
        a = fem.resolve(t,planes)
        np.testing.assert_allclose(a,[[-3.+2.4j,0.]])
        np.testing.assert_allclose(fem.resolve(t,planes[:,::-1]),a)

    def test_offsets_round_trip_both_sides_of_center(self):
        east = np.array([0.,-110.,100.])
        south = np.array([0.,18.,-65.])
        lat,lon = fem.coordinates(2.,east,south)
        grids = SimpleNamespace(bathy=np.full((1200,1600),-2000.,dtype=float))
        pos = fem.xyz(lat,lon,np.full(3,90.),2,grids)
        np.testing.assert_allclose(pos,np.column_stack([east,south,[88.,88.,88.]]),atol=1.e-9)

    def test_wrap_and_magnitude_on_complex_change(self):
        z = np.exp(1j*np.deg2rad(np.array([[179.,85.],[-179.,88.]])))
        result = east.change(z,z.conj())
        np.testing.assert_allclose(result["phase_max_deg"],[2.,176.])
        np.testing.assert_allclose(east.change(z,z)["relative_rms"],[0.,0.])

    def test_constant_clock_paired_statistic(self):
        g = np.repeat(np.eye(3,dtype=bool),4,axis=1)
        h = np.tile([True,False,True,False],3)
        y = (-g[2].astype(float)*(~h))[:,None]*np.ones((1,2))
        p = SimpleNamespace(cell=np.zeros(12,int),g=g,era=g.argmax(axis=0),weight=np.array([1.]),
                            hit=np.broadcast_to(h[:,None],y.shape),u=y+0j,y=1000*y,year=g.argmax(axis=0))
        mask = np.ones(12,bool)
        self.assertEqual(east.measure(p,mask),dict(pa=1000.,cosine=1.))
        r = east.clock_test(p,mask)
        self.assertEqual(r["cosine"]["tail"],1.)
        self.assertEqual(r["cosine"]["central_95"],[1.,1.])

    def test_unique_nearby_origin_across_dateline_without_depth_screen(self):
        targets = np.array([[1.,0.,179.8,101.],[2.,0.,-179.,110.],[3.,0.,10.,140.]])
        rows = np.array([[1.,0.,-179.8,40.,4.8],[1.,0.,179.8,101.,4.7],
                         [2.,0.,-179.,110.,5.],[2.,0.,-179.1,70.,5.2],
                         [3.,2.,10.,140.,5.1],[3.+100./86400.,0.,10.,140.,5.]])
        ids,count = checks.match(targets,rows)
        np.testing.assert_array_equal(ids,[0,-1,-1])
        self.assertEqual(count,1)
        with self.assertRaises(ValueError):
            checks.match(targets[[0,0]],rows)

    def test_station_support_does_not_infer_missing_early_halves(self):
        g = np.repeat(np.eye(3,dtype=bool),4,axis=1)
        site = np.tile([0,0,1,1],3)
        h = np.tile([True,False],6)[:,None]
        p = SimpleNamespace(ids=np.arange(12),g=g,hit=h,cell=site,weight=np.ones(2),
                            y=h.astype(float),u=h+0j)
        x = SimpleNamespace(mw=np.full(12,5.4))
        stations = np.array([10,12,7,9,15,21,8,8,22,23,7,9])[:,None]
        s = east.network.receiver_support(x,p,site,stations,np.zeros(12,bool))
        self.assertIsNone(s["south"]["overlap"]["contrast"])
        self.assertIsNone(s["north"]["mw55"]["contrast"])
        self.assertEqual(s["north"]["overlap"]["contrast"],0.)


class PublishedComparison(unittest.TestCase):
    def test_plans_figure_and_inputs(self):
        from scripts import loading_east_plot
        data = json.loads((STUDY/"east-results.json").read_text())
        for filename,digest in (("east-plan.md",data["plan_sha256"]),
                                ("east-checks.md",data["checks_sha256"]),
                                ("seven-results.json",data["previous_sha256"]),
                                ("east-picks.json",data["picks"]["manifest_sha256"]),
                                ("east-uptime.json",data["uptime"]["manifest_sha256"])):
            self.assertEqual(hashlib.sha256((STUDY/filename).read_bytes()).hexdigest(),digest)
        svg = loading_east_plot.figure(data)
        ElementTree.fromstring(svg)
        self.assertEqual(svg+"\n",(ROOT/"docs/east.svg").read_text())

    def test_contrasts_and_case_membership(self):
        data = json.loads((STUDY/"east-results.json").read_text())
        for label in ("south","north","both","eleven"):
            d = data["history"][label]
            self.assertEqual(d["n"],sum(map(sum,d["counts"])))
            r,o = [d["halves"][key]["projection"] for key in ("reinforcing","opposing")]
            self.assertAlmostEqual((r[-1]-r[0])-(o[-1]-o[0]),d["projection"])
            self.assertAlmostEqual(data["tests"]["base"]["reassigned"][label]["cosine"],d["projection"])
        labels = [row["case"] for row in data["cases"]]
        links = [r["case"] for r in data["picks"]["events"] if r["case"]]
        self.assertEqual(links,labels)
        self.assertEqual(len(links),5)
        self.assertEqual(data["origin"]["matched"],data["history"]["both"]["n"])
