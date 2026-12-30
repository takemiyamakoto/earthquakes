"""Verify the published ocean/slab comparison offline, without the raw catalog."""
import hashlib
import json
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / "research" / "loading"
BANDS = ("depth_0_40", "depth_70_150")
SCHEMES = ("one_degree", "half_degree", "two_degrees", "shifted",
           "same_slab", "same_fault", "free_depth", "five_years")


class SlabResults(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.study = json.loads((ROOT / "slab-results.json").read_text())
        cls.prior = json.loads((ROOT / "reversal.json").read_text())

    def test_design_and_replay(self):
        d = self.study["design"]
        self.assertEqual(d["plan_sha256"], hashlib.sha256((ROOT / "slab-plan.md").read_bytes()).hexdigest())
        self.assertEqual((d["ratio"], d["thickness_km"], d["fixed_solid_km"]), (1.1, 50, 15))
        for key in ("pooled", "repeat", "steps"):
            self.assertEqual(d[key], self.prior["design"][key])
        for period in ("pooled", "repeat"):
            for band in BANDS:
                old = self.prior[period][band]["models"]
                new = self.study[period][band]["models"]
                for key in ("events", "mean_excess", "matched_rms"):
                    self.assertAlmostEqual(new["reference"][key], old["D1"][key])
                    if band == BANDS[1]:
                        self.assertAlmostEqual(new["reference_15"][key], old["D1_15"][key])

    def test_coverage_and_factorial_changes(self):
        for period in ("pooled", "repeat"):
            for band in BANDS:
                r = self.study[period][band]
                m, changes, c = r["models"], r["changes"], r["coverage"]
                n = m["reference"]["events"]
                self.assertTrue(0 <= c["inside"] <= c["unique_slab"] <= n - c["overlapping_slabs"])
                self.assertTrue(0 <= c["inside_15"] <= c["unique_slab"])
                self.assertTrue(0 <= c["both"] <= min(c["inside"], c["stress"]) <= n)
                self.assertEqual(c["nonpositive_solid"], 0)
                self.assertEqual(changes["slab_inside"]["events"], c["inside"])
                self.assertEqual(changes["both_supported"]["events"], c["both"])
                self.assertEqual(changes["stress_supported"]["events"], c["stress"])
                for v in m.values():
                    self.assertEqual((v["events"], v["unit"]), (n, "Pa"))
                for model in ("reference", "combined", "column"):
                    delta = changes[model + "_depth"]
                    self.assertAlmostEqual(delta["mean_excess"],
                                           m[model]["mean_excess"] - m[model + "_15"]["mean_excess"])
                    self.assertTrue(0 <= delta["negative_sites"] <= delta["loaded_sites"] <= n)
                    self.assertTrue(-1 <= delta["pooled_correlation"] <= 1)
                components = ("slab_only", "stress_only", "interaction")
                self.assertAlmostEqual(sum(changes[k]["mean_excess"] for k in components),
                                       m["combined"]["mean_excess"] - m["reference"]["mean_excess"])

    def test_geographic_decomposition_and_same_sample(self):
        for period in ("pooled", "repeat"):
            r = self.study[period]
            g = r["geography"]
            self.assertEqual(g["side_order"], ["shallow", "deep"])
            self.assertEqual(g["all"]["events"], [r[b]["models"]["reference"]["events"] for b in BANDS])
            for model in ("reference", "combined"):
                full = g["all"][model]
                for i, band in enumerate(BANDS):
                    for key, suffix in (("actual_means", ""), ("at15_means", "_15")):
                        self.assertAlmostEqual(full[key][i], r[band]["models"][model + suffix]["mean_excess"])
                for name in SCHEMES:
                    group = g[name]
                    self.assertTrue(0 < group["shared_strata"] <= group["strata"])
                    self.assertTrue(0 < group["year_successes"] <= g["draws_requested"])
                    for i, n in enumerate(group["shared_events"]):
                        self.assertTrue(0 < group["effective_n"][i] <= n + 1e-8)
                        self.assertTrue(n <= group["eligible"][i] <= g["all"]["events"][i])
                    out = group[model]
                    for v in (full, out["shared"], out["matched"]):
                        for key in ("actual", "at15"):
                            a, b = v[key + "_means"]
                            self.assertAlmostEqual(b - a, v[key]["estimate"])
                        self.assertAlmostEqual(v["actual"]["estimate"] - v["at15"]["estimate"],
                                               v["depth_increment"]["estimate"])
                    self.assertAlmostEqual(full["actual"]["estimate"],
                                           out["support"]["estimate"] + out["mix"]["estimate"]
                                           + out["matched"]["actual"]["estimate"])
                    if name == "one_degree":
                        self.assertEqual(group["spatial_successes"], g["draws_requested"])
                        for metric in ("actual", "at15", "depth_increment"):
                            for key in ("year_95", "spatial_95", "leave_one_out"):
                                lo, hi = out["matched"][metric][key]
                                self.assertLessEqual(lo, hi)

    def test_shared_locations_across_both_samples(self):
        common = self.study["across_periods"]
        self.assertTrue(common["post_inspection"])
        self.assertEqual(common["order"], ["pooled", "repeat"])
        for counts, period in zip(common["events"], common["order"], strict=True):
            geo = self.study[period]["geography"]
            self.assertTrue(1 < common["blocks"] <= geo["shared_spatial_blocks"])
            self.assertLessEqual(common["shared_cells"], geo["one_degree"]["shared_strata"])
            for n, shared in zip(counts, geo["one_degree"]["shared_events"], strict=True):
                self.assertTrue(common["shared_cells"] <= n <= shared)
        for model in ("reference", "combined"):
            m = common[model]
            for key in ("actual", "at15", "depth_increment"):
                a, b, diff = m[key]["estimate"]
                self.assertAlmostEqual(b - a, diff)
                for lo, hi in m[key]["spatial_95"]:
                    self.assertLessEqual(lo, hi)
            for i, actual in enumerate(m["actual"]["estimate"]):
                self.assertAlmostEqual(actual, m["at15"]["estimate"][i]
                                       + m["depth_increment"]["estimate"][i])
