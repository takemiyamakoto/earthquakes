"""Offline checks for Natural Earth preprocessing."""

import json
import unittest
from importlib.util import find_spec

from scripts import loading_coast as coast


class CoastTests(unittest.TestCase):
    def test_manifest_and_encoding(self):
        book = json.loads(coast.MANIFEST.read_text())
        self.assertEqual(set(book["inputs"]), {"ne_10m_land.zip", "ne_10m_minor_islands.zip"})
        row = book["outputs"]["coast.bin"]
        self.assertEqual(row["bytes"], row["segments"] * 16)

    def test_remove_map_frame_and_match_antimeridian(self):
        west = [(-179.9, -70), (-180, -70), (-180, -90), (-179, -90)]
        east = [(179, -90), (180, -90), (180, -70.001), (179.9, -70)]
        segments = coast.edges([west, east])
        self.assertEqual(len(segments), 2)
        self.assertEqual(segments[0][0], (-coast.DATELINE, -700005000))
        self.assertEqual(segments[1][1], (coast.DATELINE, -700005000))
        self.assertEqual(segments, coast.edges([list(reversed(east)), list(reversed(west))]))
        with self.assertRaises(ValueError):
            coast.edges([west])
        with self.assertRaisesRegex(ValueError, "Mismatched"):
            coast.edges([west, [(179.9, -71), (180, -71)]])

    @unittest.skipUnless(find_spec("shapely") and find_spec("shapefile"), "optional map preparation")
    def test_dissolve_splits_overlaps_and_inland_water(self):
        import tempfile
        from pathlib import Path
        import shapefile

        def square(x, y, w):
            return [[x, y], [x, y + w], [x + w, y + w], [x + w, y], [x, y]]

        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "test.shp"
            with shapefile.Writer(str(path), shapeType=shapefile.POLYGON) as f:
                f.field("label", "C")
                f.poly([square(0, 0, .5), list(reversed(square(.1, .1, .2)))])
                f.record("land with lake")
                for x in [.5, .5]:
                    f.poly([square(x, 0, .5)])
                    f.record("neighbor")
            result = coast.outlines([path])
            self.assertEqual(len(result), 1)
            for a, b in coast.edges(result):
                self.assertTrue(a[0] == b[0] in (0, coast.SCALE)
                                or a[1] == b[1] in (0, coast.SCALE // 2))
