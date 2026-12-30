"""Offline consistency checks for the ocean comparison. No catalogs required."""

import hashlib
import itertools
import json
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / "research" / "loading"


class OceanResultsTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.r = json.loads((ROOT / "ocean-results.json").read_text())

    def test_plan_and_original_timing_check(self):
        self.assertEqual(self.r["plan_sha256"], hashlib.sha256((ROOT / "ocean-plan.md").read_bytes()).hexdigest())
        before = json.loads((ROOT / "coupled.json").read_text())["quiet"]["diagnostics"]["ocean"]
        replay = self.r["original"]["overall"]
        for k in ("events", "blocks", "shift_p"):
            self.assertEqual(replay[k], before[k])
        for k in ("mean_excess", "matched_rms"):
            self.assertAlmostEqual(replay[k], 1000 * before[k])
        for x, y in zip(replay["block_95"], before["block_95"], strict=True):
            self.assertAlmostEqual(x, 1000 * y)

    def test_annual_means_leave_one_out_and_eras(self):
        r = self.r
        a = {int(k): v for k, v in r["annual"].items()}
        years = [range(1977, 2000), range(2014, 2026)]
        self.assertEqual(set(a), set(itertools.chain(*years)))
        self.assertEqual(r["comparison_years"], [[1977, 1999], [2014, 2025]])
        for group, keys in zip(("earlier", "later", "pooled"), [*years, list(a)], strict=True):
            row = r[group]["overall"]
            self.assertEqual(len(keys), row["blocks"])
            self.assertEqual(sum(a[k]["events"] for k in keys), row["events"])
            total = sum(a[k]["events"] * a[k]["mean_excess_pa"] for k in keys)
            self.assertAlmostEqual(total / row["events"], row["mean_excess"])
        for y in a.values():
            t = total - y["mean_excess_pa"] * y["events"]
            self.assertAlmostEqual(t / (row["events"] - y["events"]), y["without_year_pa"])

    def test_same_events_in_each_partition(self):
        for era in ("earlier", "later", "original", "pooled"):
            study = self.r[era]
            for name, bands in study["groups"].items():
                ref = study["overall"]
                if name == "free_depth":
                    if era != "pooled":
                        continue
                    ref = self.r["diagnostics"]["free_depth"]
                n = sum(b["events"] for b in bands.values())
                self.assertEqual(n, ref["events"])
                self.assertAlmostEqual(sum(b["mean_excess"] * b["events"] for b in bands.values()) / n,
                                       ref["mean_excess"])
                self.assertAlmostEqual(sum(b["matched_rms"] ** 2 * b["events"] for b in bands.values()) / n,
                                       ref["matched_rms"] ** 2)
        checks = self.r["post_hoc"]
        groups = self.r["pooled"]["groups"]
        self.assertEqual(checks["free_0_15"]["stress"], groups["free_depth"]["0_15"])
        self.assertEqual(checks["depth_70_150"]["stress"], self.r["diagnostics"]["depth_70_150"])
        self.assertEqual(sum(checks[k]["stress"]["events"] for k in ("free_0_15", "constrained_0_15")),
                         groups["depth"]["0_15"]["events"])

    def test_contrasts_keep_direction_and_family(self):
        c = self.r["contrasts"]
        self.assertEqual(c["family_size"], 38)
        self.assertEqual((c["events"], c["blocks"]), (6696, 35))
        self.assertEqual(c["ols_successes"], 99999)
        pairs = {(p["factor"], p["first"], p["second"]): p for p in c["pairs"]}
        self.assertEqual(len(pairs), 19)
        for factor, labels in self.r["bands"].items():
            groups = self.r["pooled"]["groups"][factor]
            for i, j in itertools.combinations(range(len(labels)), 2):
                pair = pairs[factor, i, j]
                diff = groups[labels[i]]["mean_excess"] - groups[labels[j]]["mean_excess"]
                self.assertAlmostEqual(pair["raw"]["estimate"], diff)
                for kind in ("raw", "adjusted"):
                    point = pair[kind]["block_95"]
                    family = pair[kind]["family_95"]
                    self.assertTrue(family[0] <= point[0] < point[1] <= family[1])
