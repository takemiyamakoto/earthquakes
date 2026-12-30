"""Offline weather checks. The website tests need neither NetCDF nor network access."""

import hashlib
import io
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from scripts import loading_weather as weather


class WeatherTests(unittest.TestCase):
    def test_coverage_and_binary_sizes(self):
        book = json.loads(weather.MANIFEST.read_text(encoding="utf-8"))
        self.assertEqual((book["first_day_utc"], book["last_day_utc"]), ("1999-01-01", "2013-12-31"))
        self.assertEqual(book["days"], 15 * 365 + 4)
        files = {f"{field}.{year}.nc" for field in ("air.sig995", "pres.sfc") for year in weather.YEARS}
        self.assertEqual(set(book["inputs"]), files | {"land.nc"})
        for name, record in book["inputs"].items():
            self.assertTrue(record["url"].endswith("/surface/" + name))
        for name, record in book["outputs"].items():
            slices = 1 if name == "land.bin" else book["days"]
            self.assertEqual(record["bytes"], slices * 73 * 144 * 4)

    def test_source_revision_leaves_no_cached_file(self):
        record = {"url": "https://example.org/", "bytes": 3, "sha256": hashlib.sha256(b"old").hexdigest()}
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "land.nc"
            with patch.object(weather, "urlopen", return_value=io.BytesIO(b"new")):
                with self.assertRaisesRegex(ValueError, "differs"):
                    weather.fetch(path, record)
            self.assertEqual(list(path.parent.iterdir()), [])
            with patch.object(weather, "urlopen", return_value=io.BytesIO(b"old")):
                weather.fetch(path, record)
            self.assertEqual(path.read_bytes(), b"old")

    def test_failed_decode_preserves_previous_output(self):
        with tempfile.TemporaryDirectory() as tmp, patch.object(weather, "CACHE", Path(tmp)):
            out = Path(tmp) / "land.bin"
            out.write_bytes(b"previous")
            with patch.object(weather, "read_grid", side_effect=ValueError("bad grid")):
                with self.assertRaisesRegex(ValueError, "bad grid"):
                    weather.derive({})
            self.assertEqual(out.read_bytes(), b"previous")
            self.assertEqual(list(out.parent.iterdir()), [out])
