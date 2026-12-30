"""Crossed-receiver checks on synthetic groups and public aggregates."""
import hashlib
from importlib.util import find_spec
import json
from pathlib import Path
from types import SimpleNamespace
import unittest

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_receivers as r

STUDY = Path(__file__).resolve().parents[1]/"research/loading"


@unittest.skipUnless(NUMPY, "NumPy needed to cross receiver responses")
class SyntheticReceivers(unittest.TestCase):
    def test_fixed_mix_is_equal_by_era_and_never_crosses_depth_groups(self):
        code = np.array([0, 0, 1, 2, 3, 4, 5])
        p = SimpleNamespace(size=1, code=code)
        ok, dist = r.groups(p, r.THREE, np.ones(len(code)))
        self.assertTrue(ok[0])
        response = np.array([1., 3., -2., 4., -4., 6., -6.])[:, None]
        times = np.array([1., -1., 2., -2., 3., 4., -3.])[:, None, None]
        out = r.standardize(response, times, np.zeros(len(code), int), code % 2, code//2, dist)
        np.testing.assert_allclose(out["fixed"][:, 0], np.where(code % 2, -4., 4.)*times[:, 0, 0])
        np.testing.assert_allclose(out["pairing"][:, 0], [-1., -1., 0., 0., 0., 0., 0.])
        np.testing.assert_allclose(out["catalog"], out["fixed"]+out["mix"]+out["pairing"])
        self.assertAlmostEqual(r.contrast(dist, np.ones(1)) @ out["catalog"][:, 0], (18.-24.)-(-4.+1.))

    def test_all_links_required_and_reuse_handled(self):
        code = np.array([0, 0, 2, 4, 1, 3, 5])
        graph = np.ones((7, 7), dtype=bool)
        graph[4, 6] = graph[6, 4] = False
        count, degree = r.participation(code, 1, graph, r.THREE)
        np.testing.assert_array_equal(count, [[2, 0]])
        np.testing.assert_array_equal(degree, [1, 1, 2, 2, 0, 0, 0])
        ok, dist = r.groups(SimpleNamespace(size=1, code=code), r.THREE, degree > 0)
        self.assertFalse(ok.any())
        self.assertEqual(len(dist), 0)
        pairs, _ = r.participation(code, 1, graph, (0, 1))
        np.testing.assert_array_equal(pairs, [[2, 1]])

    def test_shift_shared_across_year_and_reproducible(self):
        offsets = r.rotations(np.array([2000, 1988, 2000]))
        np.testing.assert_array_equal(offsets[0], offsets[2])
        self.assertFalse(np.array_equal(offsets[0], offsets[1]))
        self.assertTrue((offsets < 127).all())
        track = np.tile(np.arange(127), (3, 1))
        np.testing.assert_array_equal(r.shifted(track, np.array([1., 0., -1.]), offsets), 0.)


class PublicResults(unittest.TestCase):
    def setUp(self):
        self.report = json.loads((STUDY/"receivers-results.json").read_text())

    def test_replays_previous_sample_and_closes_all_era_gaps(self):
        data = self.report
        for key, name in (("state", "state-results.json"), ("plan", "receivers-plan.md"),
                          ("post_hoc", "receivers-checks.md")):
            self.assertEqual(data[key+"_sha256"], hashlib.sha256((STUDY/name).read_bytes()).hexdigest())
        previous = json.loads((STUDY/"state-results.json").read_text())
        self.assertEqual(data["events"], previous["events"])
        self.assertLess(data["max_replay_error_pa"], 1e-6)
        self.assertLess(data["max_closure_error_pa"], 1e-7)
        for row, old in zip(data["cells"], previous["cells"], strict=True):
            self.assertEqual(row["center"], old["center"])
            self.assertEqual(row["counts"], old["counts"])
            for i, gap in enumerate(old["actual_pa"]):
                self.assertAlmostEqual(gap, sum(row[key+"_pa"][i] for key in ("fixed", "mix", "pairing")))
                self.assertAlmostEqual(row["fixed_pa"][i], sum(row[f"fixed_{k}_pa"][i] for k in range(3))/3)
            for key in ("catalog", "fixed"):
                total = sum(row["component_changes_pa"][key+"_"+v] for v in ("M2", "S2", "K1", "O1"))
                self.assertAlmostEqual(total, row[key+"_pa"][-1]-row[key+"_pa"][0])
        for v in data["components"].values():
            self.assertGreaterEqual(v["max_of_eight_fraction"], v["year_shifts"]["two_sided_fraction"])

    def test_matched_selection_replays_on_same_weights(self):
        selected = [c for c in self.report["cells"] if min(c["triplets"]) > 0]
        main = self.report["screens"]["012"]
        self.assertEqual([c["center"] for c in selected], main["centers"])
        self.assertEqual(main["events_after"], sum(sum(c["participating"]) for c in selected))
        self.assertEqual(main["events_before"], sum(sum(c["counts"]) for c in selected))
        for k, column in (("before", "catalog_pa"), ("matched", "matched_pa")):
            effect = sum(c["weight"]*(c[column][-1]-c[column][0]) for c in selected)
            self.assertAlmostEqual(main[k]["change_pa"], effect/main["original_weight"])
