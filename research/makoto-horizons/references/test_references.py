"""No live feeds or historical training caches are needed for these tests."""

import copy
import json
from pathlib import Path
import unittest

import area
import census
import numpy as np

HERE = Path(__file__).resolve().parent


class GeometryOfScores(unittest.TestCase):
    def test_worldwide_offset(self):
        # One issue, worldwide counts multiplied by two in every cell.
        x = np.array([[3.0, 10.0, 2.0, 0.0, 20.0, 2 * np.log(2), np.log(2)]])
        a, b = census.split_scores(x)
        self.assertAlmostEqual(a.item(), 3 * np.log(2) - 10)
        self.assertAlmostEqual(b.item(), 0)

    def test_redistribution(self):
        x = np.array([[2.0, 4.0, 1.0, 0.0, 4.0, np.log(3), np.log(3)]])
        a, b = census.split_scores(x)
        self.assertAlmostEqual(a.item(), 0)
        self.assertAlmostEqual(b.item(), 2 * np.log(3))

    def test_empty_issue(self):
        x = np.array([[0.0, 4.0, 0.0, 0.0, 3.0, 0.0, 0.0]])
        a, b = census.split_scores(x)
        self.assertEqual((a.item(), b.item()), (1.0, 0.0))

    def test_issue_tails(self):
        self.assertEqual(
            [len(census.issue_days(h, 2026)) for h in (1, 7, 30)], [355, 50, 11]
        )
        self.assertEqual(
            [len(census.issue_days(h, 2016)) for h in (1, 7, 30)], [731, 104, 24]
        )
        self.assertTrue(np.all(np.diff(census.issue_days(30, 2024)) == 30))

    def test_extra_not_selected(self):
        scores = {
            "Soon": {"gain": 0},
            "cart": {"gain": 1.0},
            "residual.geometry-b-local": {"gain": 2.0},
        }
        self.assertEqual(census.leader(scores, True)["model"], "cart")
        self.assertEqual(
            census.leader(scores, False)["model"], "residual.geometry-b-local"
        )

    def test_changes_fail(self):
        profile = dict(events=6, cellIssues=4, occupied=2)
        sample = dict(
            counts=dict(
                cells=4,
                events=6,
                repeats=4,
                expected=1.0,
                first_log=2.0,
                repeat_log=3.0,
            ),
            score=4.0,
            miss=1,
            hit=5,
            occupiedHit=1,
            occupiedMiss=1,
            bands=[dict(cells=4, occupied=2)],
        )
        census.validate_counts(sample, profile)
        for key in ("cells", "events", "repeats", "expected"):
            wrong = copy.deepcopy(sample)
            wrong["counts"][key] += 1
            with self.assertRaises(ValueError):
                census.validate_counts(wrong, profile)

    def test_all_archived_references(self):
        data = json.loads((HERE / "references.json").read_bytes())
        for phase in census.PHASES:
            for h in (1, 7, 30):
                n = sum(len(census.issue_days(h, y)) for y in census.PHASES[phase])
                for scenario in census.MODES:
                    row = data[phase][scenario][str(h)]
                    self.assertEqual(row["cellIssues"], n * census.N)
                    m = row["models"]
                    self.assertEqual(row["leader"], census.leader(m, True))
                    self.assertEqual(row["maximum"], census.leader(m, False))
                    self.assertEqual("flat" in m, h == 1)
                    for k, d in m.items():
                        self.assertAlmostEqual(
                            d["gain"] * row["events"],
                            d["score"] - m["Soon"]["score"],
                            places=5,
                            msg=k,
                        )
                        if "windowComponents" in d:
                            self.assertAlmostEqual(
                                d["gain"],
                                d["totalGain"] + d["placementGain"],
                                places=8,
                                msg=k,
                            )


class FixedArea(unittest.TestCase):
    def test_ties(self):
        rates = np.array([0.5, 0.6, 0.5, 0.7, 0.4])
        take = area.top(rates, 3, True)
        np.testing.assert_array_equal(take, [True, True, False, True, False])

    def test_repeats_and_misses(self):
        y = np.array([6, 1, 0, 2, 3])
        chosen = np.array([True, False, True, False, True])
        prior = np.array([True, True, False, True, False])
        self.assertEqual(area.counts(y, chosen, prior), [9, 2, 3, 3])

    def test_area_reconciles(self):
        capture = json.loads((HERE / "area.json").read_bytes())
        data = json.loads((HERE / "references.json").read_bytes())
        for phase in ("replay", "extension"):
            for h in ("7", "30"):
                for s in census.MODES:
                    profile = data[phase][s][h]
                    reference = profile["models"]["Soon"]
                    for name, item in capture[phase][h][s].items():
                        self.assertEqual(
                            item["hits"] + item["misses"], profile["events"]
                        )
                        self.assertEqual(
                            item["occupiedHits"] + item["occupiedMisses"],
                            profile["occupied"],
                        )
                        self.assertEqual(
                            item["misses"],
                            reference["misses"] + item["lost"] - item["gained"],
                        )
                        self.assertAlmostEqual(
                            item["inside"] + item["outside"],
                            profile["models"][name]["gain"],
                            places=8,
                        )


if __name__ == "__main__":
    unittest.main()
