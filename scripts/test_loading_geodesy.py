"""Offline geodetic audit. Numerical tests use synthetic station positions."""
import hashlib
import json
import math
import unittest
from importlib.util import find_spec

from scripts import loading_gps as gps

if find_spec("numpy"):
    import numpy as np
    from scripts import loading_geodesy as geo


def saved(name):
    return json.loads((gps.STUDY / (name+".json")).read_text())


class GeodeticReport(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.r = saved("geodesy-results")
        cls.cells = cls.r["cells"]
        cls.book = saved("gps")
        cls.baselines = saved("gps-baselines")

    def test_original_map_and_weighted_sum(self):
        digest = hashlib.sha256((gps.STUDY / "geodesy-plan.md").read_bytes()).hexdigest()
        self.assertEqual(digest, self.r["plan_sha256"])
        old = saved("cycle-results")["three_eras"]
        self.assertEqual(len(self.cells), 17)
        self.assertEqual(self.book["cells"], [c["center"] for c in self.cells])
        self.assertEqual([sum(c["events"][i] for c in self.cells) for i in range(6)], old["events"])
        self.assertAlmostEqual(sum(c["weight"] for c in self.cells), 1)
        for j, gap in enumerate(old["gaps"]):
            self.assertAlmostEqual(sum(c["weight"]*c["gaps_pa"][j] for c in self.cells), gap)
        audit = self.r["support_audit"]
        parts = [audit["with_later_pair"], audit["without_later_pair"]]
        self.assertAlmostEqual(sum(p["contribution_pa"] for p in parts), old["change"])
        self.assertAlmostEqual(sum(p["weight"] for p in parts), 1)
        for i, gap in enumerate(old["gaps"]):
            self.assertAlmostEqual(sum(p["weight"]*p["gaps_pa"][i] for p in parts), gap)
        self.assertEqual([round(v, 6) for v in parts[0]["gaps_pa"][1:]],
                         [round(v, 6) for v in self.r["500"]["later"]["gaps_pa"]])

    def test_missing_observations_are_never_zero_release(self):
        self.assertEqual(self.r["joint_cells"], 0)
        for c in self.cells:
            self.assertEqual(c["slip_deficit_change_mm"], [None]*3)
            self.assertEqual(c["slow"]["records"], 0)
            self.assertEqual(c["slow"]["positive_slab_points"], 0)
            self.assertGreater(c["slow"]["nearest_record_km"], 500)
        rows = saved("coupling")["constraints"]
        self.assertEqual({tuple(c["center"]) for c in self.cells if c["patch_models"]},
                         {tuple(r["cell"]) for r in rows})
        self.assertEqual(self.r["300"]["all"]["cells"], 0)
        self.assertIsNone(self.r["300"]["all"]["change_pa"])

    def test_pairs_and_empirical_support(self):
        self.assertEqual(set(self.book["stations"]), set(self.baselines["stations"]))
        for rad in ("300", "500"):
            for comparison in self.r[rad].values():
                chosen = comparison["selected"]
                self.assertEqual(comparison["cells"], len(chosen))
                self.assertAlmostEqual(comparison["original_weight"],
                                       sum(self.cells[s["cell"]]["weight"] for s in chosen))
                for s in chosen:
                    center = self.cells[s["cell"]]["center"]
                    a, b = (self.book["stations"][k]["position"] for k in s["pair"].split("-"))
                    self.assertLessEqual(max(gps.distance(center, p) for p in (a, b)), int(rad))
                    self.assertAlmostEqual(gps.distance(a, b), s["length_km"], places=4)
                    self.assertTrue(30 <= s["length_km"] <= 600)
                    for i, era in enumerate(comparison["eras"]):
                        self.assertAlmostEqual(s["shortening_nstrain_yr"][i],
                                               s["shortening_mm_yr"][i]*1000/s["length_km"])
                        years = s["rate_years"][i]
                        lo, hi = self.r["eras"][era]
                        self.assertGreaterEqual(len(years), comparison["minimum_years"])
                        self.assertTrue(all(lo < y <= hi for y in years))
                if comparison["regions"] < 3:
                    self.assertIsNone(comparison["prediction"])

    def test_rolling_archive_cut_and_longitude(self):
        head = b"site YYMMMDD yyyy.yyyy __MJD\n"
        row = f"CODE 25DEC31 2025.99 {gps.END-1}\n".encode()
        new = f"CODE 26JAN01 2026.00 {gps.END}\n".encode()
        self.assertEqual(gps.historical(head+row+new), head+row)
        with self.assertRaises(ValueError):
            gps.historical(b"changed")
        self.assertAlmostEqual(gps.distance((0., 179.), (0., -179.)), math.pi*6371/90)
        self.assertAlmostEqual(gps.tangent((0., 179.), (0., -179.))[0], 1.)
        with self.assertRaises(ValueError):
            gps.tangent((1., 0.), (1., 0.))

    def test_direct_strain_has_no_rate_extrapolation(self):
        audit = self.r["displacement_audit"]["regional_pairs"]
        selected = {r["pair"] for key in ("all", "later") for r in self.r["500"][key]["selected"]}
        self.assertEqual(set(audit), selected)
        for key, rows in audit.items():
            pair = self.baselines["pairs"][key]
            self.assertEqual(len(rows), len(pair["boundary_displacements"]))
            for r in rows:
                self.assertEqual(r["days"], (r["to"]-r["from"])*365)
                self.assertGreaterEqual(r["matches"], 90)
                self.assertAlmostEqual(r["shortening_nstrain"], 1000*r["shortening_mm"]/pair["km"])


@unittest.skipUnless(find_spec("numpy"), "NumPy is optional for the site")
class GeodeticPhysics(unittest.TestCase):
    def test_relative_motion_shortening_and_seasonal_cancellation(self):
        sites = {"A": {"position": [0, 179]}, "B": {"position": [0, -179]}}
        t = np.arange(730)
        zero = np.zeros_like(t)
        def motion(speed):
            return np.column_stack([speed*t/365.25 + .02*np.sin(2*np.pi*t/365), zero]), zero
        def annual(x, y):
            data = {"A": motion(x), "B": motion(y)}
            return gps.rates("A", "B", sites, data, t//365 + 1999)[0]["2000"]
        self.assertAlmostEqual(annual(.002, .002)[0], 0.)
        self.assertAlmostEqual(annual(.002, -.003)[0], 5.)
        self.assertAlmostEqual(annual(-.002, .003)[0], -5.)
        self.assertEqual(annual(.002, -.003)[2:], [365, 365, 5.])

    def test_steps_missing_days_and_lagged_filter(self):
        t = np.arange(730)
        xy = np.zeros((730, 2))
        xy[365:, 1] = .04
        breaks = gps.breaks(xy, [])
        self.assertGreater(breaks[-1], 0)
        _, ok, clean = gps.annual_differences(xy[:, 1], t//365, [breaks])
        self.assertTrue(ok.all())
        self.assertFalse(clean.any())
        flags = gps.breaks(np.zeros_like(xy), [365])
        self.assertEqual(flags[364], 0)
        self.assertEqual(flags[365], 1)
        # These last six days cannot pass the prior-year support rule.
        xy[:] = np.nan
        xy[275:365] = 0.
        xy[365:] = 0.
        sites = {"A": {"position": [0, 1]}, "B": {"position": [0, 2]}}
        data = {key: (xy, np.zeros(len(t))) for key in sites}
        summary = gps.rates("A", "B", sites, data, t//365 + 1999)[0]["2000"]
        self.assertEqual(summary[2], 90)
        self.assertIsNone(summary[4])
        xy[365:500] = np.nan
        self.assertEqual(gps.rates("A", "B", sites, data, t//365 + 1999), ({}, []))

    def test_displacement_uses_one_continuous_record(self):
        t = np.arange(6*365)
        years = t//365 + 1997
        x = t*.002/365
        flags = np.zeros(len(x))
        changes = gps.boundary_displacements(x, years, (flags, flags))
        self.assertEqual([p["shortening_mm"] for p in changes], [2., 6., 10.])
        self.assertEqual([p["days"] for p in changes], [365, 1095, 1825])
        flags[years >= 2000] = 1
        self.assertEqual(gps.boundary_displacements(x, years, (flags,)), [])
        x[years == 2000] = np.nan
        x[years == 1999] = np.nan
        self.assertEqual(gps.boundary_displacements(x, years, ()), [])

    def test_slip_budget_requires_exclusive_coupling_and_observed_releases(self):
        rates = {2000: 30, 2001: 40}
        self.assertIsNone(geo.deficit_mm(2000, 2002, rates, None))
        self.assertIsNone(geo.deficit_mm(2000, 2003, rates, []))
        self.assertEqual(geo.deficit_mm(2000, 2002, rates, []), 70)
        self.assertEqual(geo.deficit_mm(2000, 2002, rates, [(2001.5, 90), (2002, 40)]), -20)
        row = {"coupling_fraction": [.5, .75], "convergence_mm_year": [50, 60], "slip_deficit_mm_year": None}
        self.assertEqual(geo.patch_rate(row), [25, 45])
        with self.assertRaises(ValueError):
            geo.patch_rate({**row, "coupling_fraction": [0., 1.1]})

    def test_no_reuse_across_folds_and_known_signal(self):
        rows = [{"cell": i, "pair": p} for i,p in enumerate(["A-B", "B-C", "D-E", "F-G", "X-Y"])]
        g = geo.clusters(rows, [1, 2, 2, 3, 4])
        self.assertEqual(len(set(g)), 3)
        self.assertTrue(g[0] == g[1] == g[2])
        x = np.arange(1., 6.)
        w = np.full(5, .2)
        self.assertIsNone(geo.predict(x[:4], 2*x[:4], w[:4], g[:4]))
        self.assertAlmostEqual(geo.predict(x, 2*x, w, g)["strain"]["rmse_pa"], 0.)
        self.assertIsNone(geo.predict(x*0, 2*x, w, g))
        self.assertEqual(geo.epochs({"2000": [2.], "2001": [1.], "2014": [4.]}), [{}, {2001: 1.}, {}])
