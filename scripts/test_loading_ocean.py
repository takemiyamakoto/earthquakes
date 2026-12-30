"""Offline checks for the ocean atlas. The website suite needs no NetCDF installation."""

import hashlib
import io
import json
import tempfile
import unittest
from importlib.util import find_spec
from pathlib import Path
from unittest.mock import patch

from scripts import loading_ocean as ocean


class OceanTests(unittest.TestCase):
    def test_grid_extent_order_and_byte_count(self):
        book = json.loads(ocean.MANIFEST.read_text(encoding="utf-8"))
        grid = book["grid"]
        self.assertEqual(tuple(grid["constituents"]), ("M2", "S2", "K1", "O1"))
        self.assertEqual(ocean.WAVES, tuple(grid["constituents"]))
        self.assertEqual(grid["latitude_start"] + (ocean.ROWS - 1) * grid["latitude_step"], -90)
        self.assertEqual(grid["longitude_start"] + ocean.COLS * grid["longitude_step"], 360)
        self.assertEqual(book["outputs"]["ocean.bin"]["bytes"], ocean.ROWS * ocean.COLS * 4 * 8)
        self.assertEqual(book["inputs"][ocean.ARCHIVE]["members"],
                         [f"GOT5.5/ocean_tides/{w.lower()}.nc" for w in ocean.WAVES])

    def test_reject_changed_download_without_publishing_it(self):
        record = {"url": "https://example.org", "bytes": 3, "sha256": hashlib.sha256(b"old").hexdigest()}
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / ocean.ARCHIVE
            for bad in (b"new", b"different", b""):
                with patch.object(ocean, "urlopen", return_value=io.BytesIO(bad)):
                    with self.assertRaises(ValueError):
                        ocean.fetch(path, record)
                self.assertEqual(list(path.parent.iterdir()), [])

    @unittest.skipUnless(find_spec("numpy"), "Uses the research environment")
    def test_lag_sign_units_and_dry_mask(self):
        import numpy as np

        a = np.full((1, 5), 50.)
        phase = np.array([[0., 90., 180., 270., 99.]])
        wet = np.array([[True] * 4 + [False]])
        data = ocean.coefficients(a, phase, wet)
        self.assertEqual(data.dtype, np.dtype("<f4"))
        np.testing.assert_allclose(data[0, :4], [[.5, 0], [0, -.5], [-.5, 0], [0, .5]])
        self.assertTrue(np.isnan(data[0, 4]).all())
        with self.assertRaises(ValueError):
            ocean.coefficients(a, phase + 360, wet)
