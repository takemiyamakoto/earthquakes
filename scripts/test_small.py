"""Offline tests for the tables of small and of older earthquakes."""

import contextlib
import csv
import io
import tempfile
import unittest
from pathlib import Path
from unittest import mock
from urllib.parse import parse_qs, urlparse

from scripts import small

HEAD = "time,latitude,longitude,depth,mag,magType,id"


def write(path, lines):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("\n".join([HEAD, *lines]) + "\n", encoding="utf-8")


def table(path):
    with path.open(encoding="utf-8", newline="") as stream:
        return list(csv.DictReader(stream))


class RequestTests(unittest.TestCase):
    def test_no_request_reaches_the_reserved_days_or_2027(self):
        seen = set()
        for name, (files, _) in small.SOURCES.items():
            least = small.KNOWN if name == "comcat_old" else small.LEAST
            for file, url in files:
                query = parse_qs(urlparse(url).query)
                self.assertLessEqual(query["endtime"][0], small.END, file)
                self.assertLess(query["starttime"][0], query["endtime"][0], file)
                self.assertGreaterEqual(query["starttime"][0], "1973", file)
                self.assertEqual(float(query["minmagnitude"][0]), least, file)
                self.assertNotIn((name, file), seen)
                seen.add((name, file))
        self.assertEqual(len(small.SOURCES["comcat_old"][0]), 17)

    def test_the_old_record_stops_where_the_catalog_starts(self):
        ends = [parse_qs(urlparse(url).query)["endtime"][0] for _, url in small.SOURCES["comcat_old"][0]]
        self.assertEqual(max(ends), "1990-01-01")


class DeriveTests(unittest.TestCase):
    def run_in(self, files, step, held=()):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            for name in ("history.csv", "catalog.csv", "confirm-2026.csv"):
                (root / "data").mkdir(exist_ok=True)
                (root / "data" / name).write_text("id\n" + "".join(f"{i}\n" for i in held), encoding="utf-8")
            for name in ("comcat_small", "comcat_full", "comcat_small_2026", "comcat_old"):
                (root / "sources" / name).mkdir(parents=True)
            for path, lines in files.items():
                write(root / "sources" / path, lines)
            out, old = root / ".cache" / "soon" / "small.csv", root / ".cache" / "soon" / "old.csv"
            names = {"ROOT": root, "CACHE": root / "sources", "OUT": out, "OLD": old}
            with mock.patch.multiple(small, **names), contextlib.redirect_stdout(io.StringIO()):
                step()
            return table(out if step is small.derive else old)

    def test_small_table_keeps_what_data_lacks(self):
        found = self.run_in({
            "comcat_small/m40_1990q1.csv": [
                "1990-01-02T00:00:00.000Z,1,2,10,4.2,mb,b",
                "1990-01-01T00:00:00.000Z,1,2,10,4.74,mb,a",
                "1990-01-03T00:00:00.000Z,1,2,10,4.75,mb,edge",
                "1990-01-03T00:00:00.000Z,1,2,10,3.9,mb,tiny",
                "1990-01-03T00:00:00.000Z,1,2,10,5.1,mb,large",
                "1990-01-04T00:00:00.000Z,1,2,-1,4.2,mb,air",
                "1990-01-04T00:00:00.000Z,1,2,,4.2,mb,blank",
                "1990-01-04T00:00:00.000Z,1,2,10,,mb,unsized",
                "1990-01-05T00:00:00.000Z,1,2,10,4.3,mb,known",
            ],
            "comcat_full/m40_2015q1.csv": [
                "2015-01-01T00:00:00.000Z,1,2,700,4.0,mb,c",
                "1990-01-02T00:00:00.000Z,1,2,10,4.2,mb,b",
            ],
            "comcat_small_2026/m40_2026q4.csv": [
                "2026-12-21T23:59:59.000Z,1,2,10,4.1,mb,d",
                "2026-12-22T00:00:00.000Z,1,2,10,4.1,mb,late",
            ],
        }, small.derive, held=["known"])
        self.assertEqual([r["id"] for r in found], ["a", "b", "c", "d"])
        self.assertEqual(found[0]["mag_type"], "mb")

    def test_old_table_holds_m48_before_1990_only(self):
        found = self.run_in({
            "comcat_old/m48_1989.csv": [
                "1989-12-31T23:59:59.000Z,1,2,33,4.8,mb,y",
                "1989-06-01T00:00:00.000Z,1,2,33,6.0,mb,x",
                "1989-06-01T00:00:00.000Z,1,2,33,6.0,mb,x",
                "1989-06-02T00:00:00.000Z,1,2,33,4.7,mb,minor",
                "1989-06-02T00:00:00.000Z,1,2,701,5.0,mb,deep",
                "1990-01-01T00:00:00.000Z,1,2,33,5.0,mb,next",
            ],
        }, small.derive_old)
        self.assertEqual([r["id"] for r in found], ["x", "y"])
        self.assertNotIn("mag_type", found[0])


if __name__ == "__main__":
    unittest.main()
