"""Offline checks for the Standard CMT extension."""

import hashlib
import json
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from scripts import loading_gcmt as gcmt


def record(year, month, status="S-"):
    lines = [f"PDE  {year}/{month:02}/01", f"C{year}{month:02}010000A",
             "CENTROID:".ljust(64) + status, "24", "V10"]
    return "".join(line.ljust(80) + "\n" for line in lines).encode("ascii")


def digest(data):
    return {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}


class GcmtTests(unittest.TestCase):
    def test_manifest_covers_only_complete_years(self):
        book = json.loads(gcmt.MANIFEST.read_text(encoding="utf-8"))
        self.assertEqual(list(book["inputs"]), list(gcmt.FILES))
        self.assertEqual(len(gcmt.FILES), 60)
        self.assertEqual(gcmt.FILES["jan21.ndk"], (2021, 1))
        self.assertEqual(gcmt.FILES["dec25.ndk"], (2025, 12))
        joined = book["outputs"]["later.ndk"]
        self.assertEqual(sum(x["bytes"] for x in book["inputs"].values()), joined["bytes"])
        self.assertEqual(joined["records"] * 405, joined["bytes"])

    def test_reject_wrong_month_quick_duplicate_and_truncated(self):
        data = record(2021, 1)
        for invalid in (b"", record(2021, 2), record(2021, 1, "Q-"), data * 2, data[:-81]):
            with self.assertRaises(ValueError):
                gcmt.validate_month(invalid, 2021, 1, set())

    def test_verify_offline_and_preserve_output_on_failure(self):
        with tempfile.TemporaryDirectory() as temp, patch.object(gcmt.weather, "fetch") as fetch:
            root = Path(temp)
            raw = root / "gcmt"
            raw.mkdir()
            files = {}
            combined = bytearray()
            for name, (year, month) in gcmt.FILES.items():
                data = record(year, month)
                (raw / name).write_bytes(data)
                combined.extend(data)
                files[name] = {"url": f"{gcmt.BASE}/{year}/{name}", **digest(data)}
            out = root / "later.ndk"
            book = {"inputs": dict(reversed(list(files.items()))),
                    "outputs": {out.name: {"records": 60, **digest(combined)}}}
            self.assertEqual(gcmt.prepare(book, root, False), 60)
            self.assertEqual(out.read_bytes(), combined)
            self.assertEqual(gcmt.prepare(book, root, True), 60)
            book["outputs"][out.name]["sha256"] = "0" * 64
            with self.assertRaises(ValueError):
                gcmt.prepare(book, root, False)
            self.assertEqual(out.read_bytes(), combined)
            (raw / "jan21.ndk").unlink()
            with self.assertRaises(FileNotFoundError):
                gcmt.prepare(book, root, True)
            fetch.assert_not_called()
