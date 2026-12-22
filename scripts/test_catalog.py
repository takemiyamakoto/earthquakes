"""Offline regression tests for the ComCat import."""

import csv
import io
import unittest

from scripts import catalog


def event(**updates):
    return {
        "id": "us0001", "time": "2019-01-01T00:00:00.000Z",
        "latitude": "-19", "longitude": "180", "depth": "0",
        "mag": "4.8", "place": "Near Hihifo, Tonga", **updates,
    }


class CatalogTests(unittest.TestCase):
    def test_boundary_and_column_selection(self):
        source = io.StringIO(
            "time,id,latitude,longitude,depth,mag,place,type,magType\n"
            '2019-01-01T00:00:00.000Z,us0001,-19,180,0,4.8,"Near Hihifo, Tonga",earthquake,mb\n'
            "2020-01-01T00:00:00.000Z,us0002,12,9,12,5.2,Italy,earthquake,mw\n"
        )
        self.assertEqual(catalog.annual_rows(source, 2019), [event()])

    def test_incomplete_or_unrelated_source(self):
        header = "id,time,latitude,longitude,depth,mag,place,type\n"
        for data in (
            "", header, header + "us0001,2019-01-01T00:00:00.000Z\n",
            header + "us0001,2019-01-01T00:00:00.000Z,2,3,10,5.2,Italy,explosion\n",
        ):
            with self.subTest(data=data), self.assertRaises(ValueError):
                catalog.annual_rows(io.StringIO(data), 2019)

    def test_equal_times_retain_both_events_sorted_by_id(self):
        second = event(id="us0002", place='Near "Ōshima", Japan')
        raw = catalog.render([second, event()])
        self.assertEqual(raw, catalog.render([event(), second]))
        rows = list(csv.DictReader(io.StringIO(raw.decode("utf-8"))))
        self.assertEqual(rows, [event(), second])

    def test_duplicate_id(self):
        with self.assertRaisesRegex(ValueError, "Duplicate"):
            catalog.render([event(), event(mag="5.8")])

    def test_invalid_values(self):
        for updates in (
            {"id": ""}, {"id": "../../"}, {"place": "=1+2"}, {"place": "x\ny"},
            {"time": "2019-02-29T00:00:00.000Z"}, {"time": "2026-01-01T00:00:00.000Z"},
            {"mag": "4.79"}, {"mag": "NaN"}, {"longitude": "181"}, {"latitude": "-91"},
            {"depth": "-1"}, {"depth": "701"}, {"depth": ""}, {"depth": "inf"},
        ):
            with self.subTest(updates=updates), self.assertRaises(ValueError):
                catalog.render([event(**updates)])
