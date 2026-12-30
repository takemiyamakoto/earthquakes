"""Check supported mantle coverage and the paired comparison without downloads."""
import hashlib
from importlib.util import find_spec
import json
from pathlib import Path
import unittest
from unittest.mock import patch

HAVE_NUMPY = find_spec("numpy") is not None
if HAVE_NUMPY:
    import numpy as np
    from scripts import loading_petrology as pet

STUDY = Path(__file__).resolve().parents[1] / "research/loading"


@unittest.skipUnless(HAVE_NUMPY, "NumPy required for scoring")
class MantleMask(unittest.TestCase):
    def test_sloping_band_edges_and_missing_sections(self):
        event = dict(lat=-24.1, lon=184., depth=90.)
        frame = dict(id="ker", inward_km=7., overlap=False)
        with patch.object(pet.mesh, "temperature", return_value=550.):
            for x in [7., 50.]:
                q = pet.profile(event, dict(frame, inward_km=x))
                self.assertEqual(q["section"], "35_Tonga")
                self.assertEqual(q["point"], [90., 550., 550.])
                self.assertEqual(len(q["burial"]), 10)
                self.assertEqual(len(q["refined"]), 100)
                self.assertAlmostEqual(q["refined"][0][0], 90-136.1*.199)
                self.assertAlmostEqual(q["burial"][0][0], 90-136.1*.19)
            for x in [-8., 0., 6.9, 50.1]:
                self.assertEqual(pet.profile(event, dict(frame, inward_km=x))["status"],
                                 "outside_mantle_band")
            for f in [None, dict(frame, overlap=True)]:
                self.assertEqual(pet.profile(event, f)["status"], "missing_or_overlapping_slab")
            self.assertEqual(pet.profile(dict(event, depth=40.), frame)["status"], "shallow_control")
            self.assertEqual(pet.profile(dict(event, lat=2., lon=127.), dict(frame, id="hal"))["status"],
                             "no_regional_section")
            with self.assertRaises(ValueError):
                pet.profile(dict(event, depth=70.), frame)
        with patch.object(pet.mesh, "temperature", return_value=None):
            self.assertEqual(pet.profile(event, frame)["status"], "outside_mesh")

    def test_keep_matched_controls_but_never_score_stopped_path(self):
        original = (np.ones((2, 127)), np.zeros((2, 127)))
        row = {"cases": {"test": {"with": [-821.]*127, "without": [-822.]*127}}}
        a, b = pet.combine(original, [None, row], "test")
        self.assertTrue((a[0] == 1).all() and (b[0] == 0).all())
        self.assertTrue((a[1] == -821).all() and (b[1] == -822).all())
        self.assertTrue((original[0] == 1).all())
        row["cases"]["test"]["with"] = [1.]
        with self.assertRaises(ValueError):
            pet.combine(original, [None, row], "test")
        row["cases"]["test"] = {"stop": "temperature_domain"}
        self.assertIsNone(pet.combine(original, [None, row], "test"))


class PublishedThermalReplay(unittest.TestCase):
    def test_membership_and_baselines(self):
        x = json.loads((STUDY / "petrology-results.json").read_text())
        old = json.loads((STUDY / "state-results.json").read_text())
        for key, filename in (("prior", "state-results.json"), ("plan", "petrology-plan.md"),
                              ("ledger", "slab-temperature.json")):
            self.assertEqual(x[key+"_sha256"], hashlib.sha256((STUDY/filename).read_bytes()).hexdigest())
        self.assertEqual(sum(x["coverage"].values()), old["events"])
        self.assertEqual(sum(sum(c["mantle_counts"]) for c in x["cells"]), x["coverage"]["mantle"])
        self.assertEqual(x["supported"]["centers"], [c["center"] for c in x["cells"] if all(c["mantle_counts"])])
        self.assertEqual(x["all"]["counts"], old["counts"])
        for a, b in zip(x["cells"], old["cells"], strict=True):
            self.assertEqual(a["center"], b["center"])
            for i, count in enumerate(a["mantle_counts"]):
                self.assertLessEqual(count, a["counts"][2*i+1])
                self.assertEqual(count == 0, a["mean_temperature_c"][i] is None)
                self.assertAlmostEqual(a["prior_pa"][i], b["full_pa"][i])
                if count == 0:
                    self.assertEqual(a["prior_pa"][i], a["full_pa"][i])
        for case, record in x["diagnostics"].items():
            self.assertEqual(record["completed"]+sum(record["stops"].values()), x["coverage"]["mantle"])
            self.assertEqual(not record["stops"], case in x["all"]["cases"])
        self.assertLess(x["checks"]["max_timestep_error_pa"], .001)
        fine = x["checks"]["matched_increment_pa"]
        self.assertAlmostEqual(fine["full"], fine["half_hour"], places=7)

    def test_instability_and_step_checks_are_separate_from_timing(self):
        data = json.loads((STUDY / "petrology-results.json").read_text())
        diagnostics = data["diagnostics"]
        for name in ("warm_fine", "warm_fine_half_hour"):
            hot = diagnostics[name]
            self.assertGreater(hot["gain_above_one_including_stops"], 0)
            self.assertGreater(hot["rise_over_50k"], 0)
            self.assertEqual(hot["change_in_50k_class_with_ocean"], 0)
            self.assertEqual(hot["rise_over_50k"], hot["rise_over_50k_before_year"])
            self.assertEqual(hot["above_one_during_target_year"], 0)
        self.assertEqual(diagnostics["fixed_temp"]["min_median_max"]["peak_rise_k"], [0.]*3)
        self.assertEqual(diagnostics["no_water"]["min_median_max"]["peak_pore_pa"], [0.]*3)
        self.assertEqual(diagnostics["no_flow"]["min_median_max"]["peak_per_s"], [0.]*3)
        for variant in ("refined_burial", "warm_fine_half_hour"):
            self.assertLess(abs(data["checks"][variant]["change_difference_pa"]), 1.e-4)
