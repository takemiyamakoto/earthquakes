"""Offline checks of the inputs for the location prior."""

import csv
import hashlib
import io
import json
import tempfile
import unittest
from pathlib import Path
from unittest import mock
from urllib.parse import parse_qs, urlparse

from scripts import footprint_history as history

HEADER = "time,latitude,longitude,depth,mag,id,type\n"
EVENT = "1990-01-01T00:00:00.000Z,50,-179.9,,4.0,first,earthquake\n"


class ArchiveTests(unittest.TestCase):
    def test_queries_cover_only_training_and_match_manifest(self):
        manifest = json.loads(history.META.read_text("utf-8"))
        intervals = list(history.intervals())
        self.assertEqual(list(manifest["files"]), [span[0] for span in intervals])
        previous = "0001-01-01"
        for _, start, end in intervals:
            self.assertEqual(previous, start)
            previous = end
            params = parse_qs(urlparse(history.query(start, end)).query)
            self.assertEqual(params["starttime"], [start])
            self.assertEqual(params["endtime"], [end])
            self.assertEqual(params["minmagnitude"], ["4.0"])
            self.assertEqual(params["eventtype"], ["earthquake"])
        self.assertEqual(previous, "2023-12-31T23:59:59.999")
        with self.assertRaises(ValueError):
            history.query("2023-10-01", "2024-01-01")

    def test_half_open_intervals_and_inclusive_final_millisecond(self):
        span = ("1990-01-01", "1990-04-01")
        boundary = EVENT.replace("1990-01-01", "1990-04-01")
        self.assertEqual(list(history.records(io.StringIO(HEADER + boundary), *span)), [])
        final = EVENT.replace("1990-01-01T00:00:00.000", history.END)
        self.assertEqual(len(list(history.records(io.StringIO(HEADER + final), "2023-10-01", history.END))), 1)
        for bad in [boundary.replace("00:00:00", "00:00:01"), EVENT.replace("1990", "2024"),
                    EVENT.replace("50,", "91,"), EVENT.replace("earthquake", "explosion")]:
            with self.assertRaises(ValueError):
                list(history.records(io.StringIO(HEADER + bad), *span))
        with mock.patch.object(history, "LIMIT", 1), self.assertRaises(ValueError):
            list(history.records(io.StringIO(HEADER + EVENT), *span))

    def test_missing_depth_does_not_hide_an_epicenter(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "source.csv"
            later = "1990-01-03T05:06:01.110Z,42,179.4,-0.2,4.1,last,earthquake\n"
            smaller = EVENT.replace("4.0,first", "3.99,tiny")
            path.write_text(HEADER + later + EVENT + smaller + EVENT, encoding="utf-8")
            body, meta = history.derive([((path.name, "1990-01-01", "1990-04-01"), (path, {}))])
            rows = list(csv.DictReader(io.StringIO(body.decode("utf-8"))))
            self.assertEqual([r["id"] for r in rows], ["first", "last"])
            self.assertEqual([r["depth"] for r in rows], ["", "-0.2"])
            self.assertEqual(meta["missing_depth"], 1)
            self.assertEqual(meta["duplicate_ids"], 1)
            self.assertEqual(meta["annual_counts"], {"1990": 2})
            self.assertEqual(meta["sha256"], hashlib.sha256(body).hexdigest())

    def test_download_once_then_check_digests_offline(self):
        span = ("m40_1990q1.csv", "1990-01-01", "1990-04-01")
        source = (HEADER + EVENT).encode()
        pins = {span[0]: {"sha256": hashlib.sha256(source).hexdigest(), "retrieved_utc": "2026-12-23"}}
        with tempfile.TemporaryDirectory() as folder, mock.patch.object(history, "download", return_value=source) as get:
            root = Path(folder)
            with mock.patch.multiple(history, ROOT=root, CACHE=root / ".cache" / "footprint"):
                with self.assertRaises(FileNotFoundError):
                    history.acquire(span, pins, {}, offline=True)
                path, info = history.acquire(span, pins, {}, offline=False)
                self.assertEqual(info, pins[span[0]])
                self.assertEqual(history.acquire(span, pins, {}, offline=True), (path, info))
                path.write_bytes(source + b"revision")
                with self.assertRaises(ValueError):
                    history.acquire(span, pins, {}, offline=True)
                get.assert_called_once_with(history.query(*span[1:]))


if __name__ == "__main__":
    unittest.main()
