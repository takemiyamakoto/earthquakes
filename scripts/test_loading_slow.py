"""Offline tests of the slow-slip coverage screen, using synthetic tables."""
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from scripts import loading_slow as slow


class SlowSlipTests(unittest.TestCase):
    def test_source_columns_west_longitudes_and_missing_rows(self):
        cases = {
            "Alaska/okada2023.txt": "2004 1 31 -122 43",
            "Cascadia/Michel2019.csv": "1\t2004.8\t6.2\t43\t122",
            "Costa_Rica/Perry2023.csv": "2004,1,1,1,1,1,1,-122,43",
            "Costa_Rica/Xie2020.csv": "2003,1,1,1,1,1,1,1,-,-,\n2004,1,1,1,1,1,1,1,-122,43",
            "Japan/Lou2023.csv": "a01,2004.3,-122,43",
            "Mexico/ElYousfi2022.txt": "long_term,2004,1,1,43,-122",
            "Mexico/Rousset2017.txt": "1 -122 43 2004.2",
            "New_Zealand/v005_sf_nm_test018_m1_catalog.txt": "1\t2004\t1\t1\t2004\t1\t4\t3\t-122\t43",
            "South_America/jara2023.txt": "1,1,1,1,1,-122,43,1,2004.6",
            "Taiwan/Chen2018.csv": "2004.5,2005,43,-122",
        }
        self.assertEqual(set(cases), set(slow.TABLES))
        for name, line in cases.items():
            with self.subTest(source=name):
                header = "" if name.startswith("Mexico/ElYousfi") else "header\n"
                records = list(slow.parse(name, (header + line + "\n\n").encode("utf-8-sig")))
                self.assertEqual(records, [{"source": name, "lat": 43., "lon": -122., "year": 2004}])

    def test_distance_screen_and_aggregate_grid_are_separate(self):
        rows = [{"lat": 0, "lon": 179.9, "source": "example"}]
        points = [{"lat": 0, "lon": -179.9, "count": 0}, {"lat": 0, "lon": -178, "count": 3}]
        out = slow.nearby(rows, 0, -179.9, radius_km=30, points=points)
        self.assertEqual((out["records"], out["positive_slab_points"], out["slab_points"]), (1, 0, 1))
        self.assertAlmostEqual(out["nearest_record_km"], 22.24, places=2)
        self.assertEqual(slow.nearby(rows, 0, 180.1, 300, points)["positive_slab_points"], 1)
        empty = slow.nearby([], -12, 166, points=[])
        self.assertEqual(empty["records"], 0)
        self.assertIsNone(empty["nearest_record_km"])
        self.assertIsNone(empty["nearest_positive_slab_point_km"])
        self.assertEqual(empty["inferred_only"], "santa_cruz_2013")
        with self.assertRaises(ValueError):
            slow.nearby(rows, 0, 0, radius_km=-1)

    def test_corrupted_table_and_bad_coordinates_fail(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(slow, "CACHE", Path(tmp)):
            (Path(tmp) / "input.csv").write_bytes(b"bad")
            with self.assertRaisesRegex(ValueError, "digest"):
                slow.verified("input.csv", "unused", "a"*64, False)
        with self.assertRaisesRegex(ValueError, "coordinates"):
            list(slow.parse("Taiwan/Chen2018.csv", b"header\n2004,2005,-91,-122"))
