"""Offline checks for georeferencing and raw ETOPO elevation preservation."""

import json
import struct
import unittest

from scripts import loading_bathy as bathy


def block(code, values):
    return struct.pack(f">II{len(values)}{code}", len(values), len(values), *values)


class BathyTests(unittest.TestCase):
    def test_dimensions_and_spacing(self):
        book = json.loads(bathy.MANIFEST.read_text())
        record = book["outputs"]["bathy.bin"]
        self.assertEqual((record["rows"], record["columns"]), (180 * 12, 360 * 12))
        self.assertEqual(record["bytes"], 4 * bathy.ROWS * bathy.COLS)
        self.assertGreater(book["inputs"][bathy.INPUT]["bytes"], record["bytes"])

    def setUp(self):
        self.header = b"Float32 z[latitude = 2][longitude = 3];\nData:\n"
        self.grid = block("f", [-10278.3125, 0., 1614.375, -1., 1., 1200.])
        self.latitude = block("d", [-90 + 1/24, -90 + 3/24])
        self.longitude = block("d", [1/24, 3/24, 5/24])

    def test_preserves_signed_float32_bytes(self):
        data = self.header + self.grid + self.latitude + self.longitude
        self.assertEqual(bathy.decode(data, 2, 3), self.grid[8:])

    def test_reject_wrong_orientation_or_corrupt_dap2(self):
        data = self.header + self.grid + self.latitude + self.longitude
        for bad in [
            data.replace(b"Float32", b"Float64"),
            data.replace(self.latitude, block("d", [-90 + 3/24, -90 + 1/24])),
            data.replace(self.longitude, block("d", [-180 + x/24 for x in (1, 3, 5)])),
            data.replace(self.grid, b"\x00" * 4 + self.grid[4:]),
            data[:-1],
            data + b"\x00",
        ]:
            with self.assertRaises(ValueError):
                bathy.decode(bad, 2, 3)
