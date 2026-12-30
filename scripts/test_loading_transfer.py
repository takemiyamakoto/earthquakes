"""Offline checks for the static transfer calculation and its matched samples."""
import hashlib
import json
import unittest
from importlib.util import find_spec
from pathlib import Path

from scripts import loading_gps as gps

NUMPY = find_spec("numpy") is not None
FINITE = NUMPY and find_spec("cutde") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_transfer as tr
if FINITE:
    from cutde import fullspace
    from scripts import loading_rupture as rupture, loading_reconstruction as study

STUDY = Path(__file__).resolve().parents[1]/"research/loading"


def read(name):
    return json.loads((STUDY/name).read_text())


@unittest.skipUnless(NUMPY, "NumPy needed for tensor calculations")
class Transfer(unittest.TestCase):
    def test_stress_is_hooke_law_applied_to_displacement_gradient(self):
        moment = 1e19*np.array([[2., .3, -.25], [.3, -2., .5], [-.25, .5, 0.]])
        x = np.array([-19000., 5000., 23000.])
        u, s = tr.elastic(moment, x)
        grad = np.array([(tr.elastic(moment, x+z)[0]-tr.elastic(moment, x-z)[0])/2
                         for z in np.eye(3)])
        np.testing.assert_allclose(tr.strain(s), (grad+grad.T)/2, rtol=1e-7)
        np.testing.assert_allclose(tr.elastic(moment, -x)[0], -u)
        np.testing.assert_allclose(tr.elastic(moment, 2*x)[1], s/8)
        np.testing.assert_allclose(tr.elastic(-moment, x)[1], -s)
        with self.assertRaises(ValueError):
            tr.elastic(moment, np.zeros(3))

    def test_shear_unclamping_and_pressure_sign(self):
        planes = np.eye(3)[:2]
        s = np.array([[1., -3., 0.], [-3., 5., 0.], [0., 0., 0.]])
        self.assertAlmostEqual(tr.resolve(s, planes), -3+.6*3)
        self.assertAlmostEqual(tr.resolve(s, planes[::-1], .5), -3+.6*2)
        self.assertAlmostEqual(tr.resolve(-np.eye(3), planes), -.6)
        self.assertAlmostEqual(tr.resolve(np.eye(3), planes, 1.), 0.)
        self.assertAlmostEqual(tr.source_radius(16*4e6*1e9/7), 1000.)

    def test_pre_year_cutoff_depth_dateline_and_omissions(self):
        first, stop = tr.JAN[1990], tr.JAN[2000]

        def row(day, lon=-179.9, depth=15., moment=1e18):
            return [day, 0., lon, depth, moment, 6., 0., 0., 0., 90.]

        base = [row(first, 179.7), row(stop-1, depth=95.)]
        src = base+[row(stop+150)]
        totals, _, counts, _ = tr.Catalog(np.array(src)).history(2)
        self.assertEqual(counts, (2, 0, 0))
        self.assertNotEqual(totals[0], 0.)
        more = [row(first-1, 179.2), *base, row(stop-.5, -179.8),
                row(stop, 179.3), row(stop+145, 179.4), src[-1], row(stop+200, 179.6)]
        cat = tr.Catalog(np.array(more))
        new, _, counts, history = cat.history(6, True)
        self.assertEqual(counts, (2, 1, 0))
        self.assertAlmostEqual(new[0], totals[0])
        self.assertAlmostEqual(history[2000-1986], totals[0])
        self.assertNotEqual(new[5], totals[5])
        self.assertNotEqual(new[4], totals[4])
        self.assertAlmostEqual(cat.history(6)[0][4], new[4])
        self.assertEqual(tr.Catalog(np.array([row(first), row(stop)])).history(1)[2], (0,1,0))

    def test_ndk_scale_and_cross_year_offset(self):
        first = b"TEST 1999/12/31 23:59:60.0"
        cen = f"CENTROID: {1.5:8.1f}    {-15.:7.2f}     {170.:8.2f}      {25.:5.1f}".encode()
        axes = f"V00{2.:8.3f}{0:3}{45:4}{0.:8.3f}{90:3}{0:4}{-2.:8.3f}{0:3}{315:4}{2.:8.3f}".encode()
        raw = b"\n".join([first, b"identifier", cen, b"25", axes])
        c = tr.Catalog(np.array(list(tr.parse_ndk(raw))))
        self.assertEqual(c.year[0], 2000)
        self.assertAlmostEqual(c.m0[0], 2.e18)
        self.assertAlmostEqual((c.time[0]-tr.JAN[2000])*86400, 1.5, places=6)
        with self.assertRaises(ValueError):
            list(tr.parse_ndk(raw+b"\ntruncated"))


@unittest.skipUnless(FINITE, "Use the isolated cutde environment for finite sources")
class FiniteRupture(unittest.TestCase):
    def test_moment_recovery_from_both_planes(self):
        cat = tr.Catalog(np.array([[tr.JAN[1990], 0., 0., 15., 3e18, 6.25, 5., 25., 0., 115.]]))
        x = np.array([[100000., 40000., -50000.]])
        for plane in (0, 1):
            f, t, s = rupture.rectangles(cat, np.array([0]), plane)
            self.assertLess(t[:, :, 2].max(), 0.)
            area = np.linalg.norm(np.cross(t[0, 1]-t[0, 0], t[0, 2]-t[0, 0]))
            self.assertAlmostEqual(area*tr.MU*np.linalg.norm(s[0])/cat.m0[0], 1.)
            u = fullspace.disp(x.repeat(2, axis=0), t, s, tr.NU).sum(axis=0)
            ref, _ = tr.elastic(f[0] @ cat.moment[0] @ f[0].T, x[0]+[0., 0., 15000.])
            self.assertLess(np.linalg.norm(u-ref)/np.linalg.norm(ref), .01)

    def test_shared_regions_and_geographic_buffer(self):
        g = study.regions([(0., 179.), (0., -176.), (0., -171.), (30., 0.)])
        self.assertEqual(len(set(g)), 2)
        d = type("Mock", (), {})()
        d.cell, d.area = study.cycle.grid(np.array([0.,0.,0.,0.]), np.array([179.,-176.,-171.,40.]))
        d.valid = np.array([True, True, True, False])
        p = type("Mock", (), {"cells": d.cell[:1], "areas": d.area[:1]})
        np.testing.assert_array_equal(study.training(d, p, 700), [False, False, True, False])


class Results(unittest.TestCase):
    def setUp(self):
        self.out = read("transfer-results.json")

    def test_original_support_and_weights(self):
        old = read("geodesy-results.json")
        omit = {r["cell"] for r in old["500"]["later"]["selected"]}
        original = [c for c in old["cells"] if c["id"] not in omit]
        self.assertEqual(len(self.out["cells"]), 11)
        self.assertEqual(sum(sum(c["counts"]) for c in self.out["cells"]), 212)
        for c, r in zip(self.out["cells"], original):
            self.assertEqual(c["center"], r["center"])
            self.assertEqual(c["counts"], r["events"])
            self.assertAlmostEqual(c["weight"]*self.out["original_weight"], r["weight"])
            self.assertEqual(len(c["annual_fixed_kpa"]), 40)
        self.assertAlmostEqual(self.out["stress"]["observed"],
                               old["support_audit"]["without_later_pair"]["change_pa"])
        for name, digest in self.out["sha256"].items():
            self.assertEqual(hashlib.sha256((STUDY/name).read_bytes()).hexdigest(), digest)

    def test_same_map_and_temporal_contrasts(self):
        for panel in [self.out["stress"], *self.out["constant_rate"].values()]:
            for name, (a, b, total) in panel["changes_pa"].items():
                self.assertAlmostEqual(a+b, total)
                self.assertAlmostEqual(total, panel["models"][name]["estimate"])
            self.assertAlmostEqual(panel["observed_gaps_pa"][-1]-panel["observed_gaps_pa"][0],
                                   panel["observed"])
        for radius, model in self.out["constant_rate"].items():
            for pair in model["pairs"]:
                self.assertLessEqual(max(pair["distance_km"]), int(radius))
                self.assertAlmostEqual(pair["shortening_nstrain_yr"]*27,
                                       pair["scenario_midpoint_nstrain"][-1]-
                                       pair["scenario_midpoint_nstrain"][0])

    def test_campaign_epochs_and_unknowns(self):
        book = read("campaigns.json")
        for i, cell in enumerate(self.out["campaigns"]):
            self.assertEqual(cell["center"], book["cells"][i])
            for m in cell["measurements"]:
                r = book["pairs"][m["pair_index"]]
                self.assertEqual(m["approx_mm"] is None, r["timing"] != "common_campaign_years")
                a,b = [book["stations"][k]["position"] for k in r["sites"]]
                self.assertAlmostEqual(gps.distance(a,b), r["length_km"], places=4)
                self.assertAlmostEqual(max(gps.distance(site,cell["center"]) for site in (a,b)),
                                       m["distance_km"], delta=.001)
