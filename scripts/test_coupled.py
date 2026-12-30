"""Offline checks on the published matched stress statistics."""

import json
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1] / "research" / "loading"
LOADS = ("body", "ocean", "air", "rock")


class CoupledTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.study = json.loads((ROOT / "coupled.json").read_text())
        cls.original = json.loads((ROOT / "results.json").read_text())

    def test_same_receivers_and_years(self):
        s = self.study
        self.assertEqual(s["years"], [2000, 2013])
        self.assertEqual(s["steps"], 127)
        self.assertEqual(s["surface_check"]["events"], 149)
        for key in ("quiet", "all", "quiet_free_depth"):
            timing = s[key]["timing"] if key == "quiet" else s[key]
            for question in ("combined", "tides_times_air_and_rock"):
                row = timing[question]
                self.assertEqual(row["events"], self.original[key]["moon_and_sun"]["events"])
                self.assertEqual(row["blocks"], 14)
        self.assertEqual(s["quiet_1000_km"]["combined"]["events"], 2964)
        self.assertEqual(s["land"]["timing"]["combined"]["events"], 298)
        for key in ("ringing_by_load", "ringing_by_load_without_largest"):
            for mode in ("0S0", "0S2"):
                row = s[key][mode]
                self.assertEqual((row["events"], row["blocks"]), (197, 46))

    def test_each_load_and_its_pressure_count_once(self):
        for key in ("quiet", "land"):
            d = self.study[key]
            total = d["timing"]["combined"]["mean_excess"]
            means = {k: v["mean_excess"] for k, v in d["diagnostics"].items()}
            terms = d["mean_terms_kpa"]
            pressure = self.study["friction"] * means["pressure"]
            self.assertAlmostEqual(sum(v["friction_times_pressure"] for v in terms.values()), pressure)
            self.assertAlmostEqual(total, means["drained"] + pressure)
            self.assertAlmostEqual(total, means["drained"] + self.study["skempton"]
                                   * (means["B_one"] - means["drained"]))
            self.assertAlmostEqual(total, (means["shallow_plane"] + means["steep_plane"]) / 2)
            self.assertAlmostEqual(total, sum(means[k] for k in LOADS))
            for k in LOADS:
                self.assertAlmostEqual(means[k], sum(terms[k].values()))
                self.assertAlmostEqual(total, means[k] + means["without_" + k])

    def test_pair_terms_reconstruct_variance(self):
        for key in ("quiet", "land"):
            d = self.study[key]
            parts = sum(d["diagnostics"][k]["matched_rms"] ** 2 for k in LOADS)
            self.assertAlmostEqual(parts, d["variance_without_cross_terms_kpa2"])
            self.assertEqual(len(d["pair_variance_kpa2"]), 6)
            self.assertAlmostEqual(d["timing"]["combined"]["matched_rms"] ** 2,
                                   parts + sum(d["pair_variance_kpa2"].values()))
