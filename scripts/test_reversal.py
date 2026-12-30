"""Check the aggregate depth study offline, without the catalog or spatial grids."""
import hashlib
import json
import math
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / "research" / "loading"
BANDS = ("depth_0_40", "depth_40_70", "depth_70_150")


class ReversalTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.result = json.loads((ROOT / "reversal.json").read_text())

    def test_plan_and_disjoint_windows(self):
        d = self.result["design"]
        self.assertEqual(hashlib.sha256((ROOT / "reversal-plan.md").read_bytes()).hexdigest(), d["plan_sha256"])
        self.assertEqual(d["pooled"], [[1977, 1999], [2014, 2025]])
        self.assertEqual(d["repeat"], [2000, 2013])
        self.assertEqual((d["draws"], d["steps"]), (9999, 127))
        old = json.loads((ROOT / "ocean-results.json").read_text())
        for band in BANDS:
            prior = old["pooled"]["overall"] if band == BANDS[0] else old["diagnostics"][band]
            self.assertEqual(self.result["pooled"][band]["original"], prior)
        self.assertEqual(self.result["repeat"][BANDS[0]]["original"], old["original"]["overall"])

    def test_equal_groups_and_decomposition(self):
        for period in ("pooled", "repeat"):
            p = self.result[period]
            for band in BANDS:
                r = p[band]
                self.assertEqual(r["matched"] + r["nonpositive_solid"], r["original"]["events"])
                self.assertTrue(0 <= r["below_moho"] <= r["matched"])
                m = r["models"]
                for model in m.values():
                    self.assertEqual(model["events"], r["matched"])
                    self.assertEqual(model["unit"], "Pa")
                total = sum(m[k]["mean_excess"] for k in ("normal", "shear", "fluid"))
                self.assertAlmostEqual(total, m["D1"]["mean_excess"])
                self.assertEqual("D1_15" in m, band == BANDS[2])
                for key, pair in r["changes"].items():
                    a, b = key.split("_minus_")
                    self.assertAlmostEqual(m[a]["mean_excess"] - m[b]["mean_excess"], pair["mean_excess"])
                    self.assertAlmostEqual(m[a]["matched_rms"] - m[b]["matched_rms"], pair["rms_change_pa"])
                    self.assertTrue(0 <= pair["negative_sites"] <= pair["loaded_sites"] <= r["matched"])
                    self.assertTrue(-1 <= pair["pooled_correlation"] <= 1)
            for key in ("original", "D1"):
                a, b = (p[name] for name in (BANDS[2], BANDS[0]))
                if key == "D1":
                    a, b = a["models"], b["models"]
                self.assertAlmostEqual(a[key]["mean_excess"] - b[key]["mean_excess"],
                                       p["deep_minus_shallow"][key]["mean_excess"])

    def test_diffusive_skin_length_and_convergence(self):
        d = self.result["design"]
        for diffusivity, lengths in zip(d["diffusivity_m2_s"], d["skin_depth_km"], strict=True):
            self.assertAlmostEqual(lengths[1], math.sqrt(diffusivity * 43200 / math.pi) / 1000)
            self.assertLess(max(lengths), 0.545)
        for band in BANDS:
            r = self.result["numerics"][band]
            self.assertGreater(r["sites"], 1)
            self.assertLess(r["relative_rms_difference"], 0.05)
