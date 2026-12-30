"""Offline regression checks against the sealed panel and its numerical edge cases."""

from datetime import date
from functools import lru_cache
import json
import math
import subprocess
import sys
import unittest
from unittest.mock import patch

import historical as h
import query as q


class Boundaries(unittest.TestCase):
    def test_dates(self):
        for text in (
            "2026-12-22",
            "2013-12-31",
            "2026-02-29",
            "20260101",
            "2026-W20-1",
        ):
            with self.assertRaises(ValueError):
                q.resolve(0, 0, 1, text, True)
        for days, expected in (
            (1, "2026-12-21"),
            (7, "2026-12-10"),
            (30, "2026-10-28"),
        ):
            self.assertEqual(
                str(q.resolve(90, 180, days, "2026-12-21", True)), expected
            )
        self.assertEqual(str(q.resolve(-90, -180, 7, "2025-01-01", True)), "2024-12-30")
        self.assertEqual(str(q.resolve(0, 0, 30, "2025-12-31", True)), "2025-11-21")
        with self.assertRaisesRegex(ValueError, "--previous"):
            q.resolve(0, 0, 7, "2026-01-02", False)

    def test_invalid_args(self):
        for a, b in (
            (float("nan"), 0),
            (-91, 30),
            (91, 0),
            (0, 181),
            (0, float("inf")),
        ):
            with self.assertRaises(ValueError):
                q.query(a, b, 1, "2026-01-01")
        with self.assertRaises(ValueError):
            q.query(0, 0, 5, "2026-01-01")

    def test_geometry(self):
        self.assertEqual(h.members(8, 180), h.members(8, -180))
        self.assertEqual(h.members(90, -60), h.members(90, 135))
        self.assertEqual(h.members(-90, -60), h.members(-90, 135))
        self.assertTrue(h.inside(0, 179.9, 0, -179.9))
        self.assertFalse(h.inside(0, 179.9, 0, -175))
        self.assertTrue(h.inside(0, 0, 0, math.degrees(149.999 / h.EARTH)))
        self.assertFalse(h.inside(0, 0, 0, math.degrees(150.001 / h.EARTH)))

    def test_calibration_boundary(self):
        for p in (0.0, 0.001, 0.01, 0.1, 0.5, 1.0):
            v = {k: {"makoto": p} for k in q.MODES}
            b = q.context(date(2026, 1, 1), 7, v)["revised"]
            self.assertTrue(b["lower"] <= p < b["upper"] or p == b["upper"] == 1)

    def test_flags(self):
        def flag(z):
            x = [0] * 28
            x[24] = 32
            x[3] = z
            x[4] = -10
            return h.report(x)

        self.assertEqual([flag(j) for j in (-1, 0, 21, 22)], [1, 3, 3, 4])
        self.assertEqual(h.report(None), 0)


class Historical(unittest.TestCase):
    def test_cli(self):
        args = [
            sys.executable,
            "-B",
            str(h.Path(__file__).with_name("query.py")),
            "--lat",
            "35.6762",
            "--lon",
            "139.6503",
            "--days",
            "7",
            "--issue",
            "2026-01-02",
            "--json",
        ]
        failed = subprocess.run(args, capture_output=True, text=True)
        self.assertEqual(failed.returncode, 2)
        self.assertIn("2026-01-01", failed.stderr)
        self.assertEqual(failed.stdout, "")
        result = json.loads(subprocess.check_output(args + ["--previous"]))
        self.assertTrue(result["usedPrevious"])
        self.assertNotIn("observed", result)
        self.assertEqual(result["issue"], "2026-01-01")
        self.assertEqual(result["endExclusive"], "2026-01-08")

    def test_default_no_observations(self):
        with patch.object(
            q, "observed", side_effect=AssertionError("unexpected catalog access")
        ):
            r = q.query(40.3, -110.5, 30, "2026-01-01")
        self.assertNotIn("observed", r)
        self.assertTrue(
            all(0 < x < 1 for a in r["probabilities"].values() for x in a.values())
        )

    def test_dateline(self):
        a = q.query(0, 180, 30, "2014-01-01", include_observed=True)
        b = q.query(0, -180, 30, "2014-01-01", include_observed=True)
        self.assertEqual(a["observed"], b["observed"])
        self.assertEqual(a["probabilities"], b["probabilities"])

    def test_sealed_panel(self):
        panel = h.read(h.LOCAL, "panel.json")
        self.assertEqual(tuple(panel["methods"]), h.METHODS)
        total = 0
        error = 0.0
        # Reuse compressed archive chunks only in this multi-query test.
        with patch.object(h, "decompress", lru_cache(maxsize=3)(h.decompress)):
            for days in (1, 7, 30):
                data = panel["horizons"][str(days)]
                for j in (0, len(data["dates"]) // 2, len(data["dates"]) - 1):
                    for i in range(24) if days == 30 and j == 0 else (0, 7):
                        x = panel["cities"][i]
                        r = q.query(
                            x["lat"],
                            x["lon"],
                            days,
                            data["dates"][j],
                            include_observed=True,
                        )
                        self.assertEqual(r["observed"]["count"], data["counts"][j][i])
                        for mode in q.MODES:
                            for k, name in enumerate(h.METHODS):
                                diff = abs(
                                    r["probabilities"][mode][name] - data[mode][j][i][k]
                                )
                                self.assertLess(diff, 5.01e-9, (days, j, i, mode, name))
                                error = max(error, diff)
                                total += 1
        print(f"Matched {total} published probabilities, maximum error {error:.4g}")


if __name__ == "__main__":
    unittest.main()
