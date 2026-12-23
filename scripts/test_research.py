"""Offline tests for data preparation, completeness and the frozen protocol."""

import csv
import json
import math
import random
import struct
import unittest
from datetime import datetime, timedelta, timezone
from unittest import mock

from scripts import confirm, confirm_2027, derive, observability, sources, web


class PreparationTests(unittest.TestCase):
    def test_packbits_literals_runs_and_length(self):
        # The worked example from Apple Technical Note TN1023.
        packed = bytes.fromhex("FEAA02800 02AFDAA0380002A22F7AA".replace(" ", ""))
        plain = bytes.fromhex("AAAAAA80002AAAAAAAAA80002A22AAAAAAAAAAAAAAAAAAAA")
        self.assertEqual(derive.packbits(packed, 24), plain)
        with self.assertRaises(ValueError):
            derive.packbits(packed, 25)

    def test_polar_projection_matches_epsg_example(self):
        # EPSG Guidance Note 7-2, method 9829: 75 S, 50 degrees from the origin.
        x, y = derive.polar(-75, 50)
        self.assertAlmostEqual(x / 1000, 1255.38079, places=2)
        self.assertAlmostEqual(y / 1000, 1053.38956, places=2)
        for site in ((-60, 179.5), (-77.53, 167.17), (-89.5, -90)):
            for got, want in zip(derive.geographic(*derive.polar(*site)), site):
                self.assertAlmostEqual(got, want, places=7)

    def test_dap_grid_reads_coordinates_and_rejects_bad_length(self):
        head = b"Float32 z[lat = 2][lon = 3];\nData:\n"
        body = struct.pack(">II6f", 6, 6, *range(6)) + struct.pack(">II2d", 2, 2, -90, -60) + struct.pack(">II3d", 3, 3, -180, 0, 180)
        self.assertEqual(derive.dods(head + body), ((-90, -60), (-180, 0, 180), tuple(map(float, range(6)))))
        with self.assertRaises(ValueError):
            derive.dods(head + struct.pack(">II", 5, 5) + body[8:])

    def test_history_ends_where_the_first_catalog_begins(self):
        def read(name):
            with (derive.DATA / name).open(encoding="utf-8", newline="") as stream:
                return list(csv.DictReader(stream))

        old, new = read("history.csv"), read("catalog.csv")
        self.assertEqual((len(old), len(new)), (70403, 33889))
        self.assertLess(old[-1]["time"], "2015")
        self.assertGreaterEqual(new[0]["time"], "2015")
        self.assertFalse({r["id"] for r in old} & {r["id"] for r in new})
        self.assertEqual([r["time"] for r in old], sorted(r["time"] for r in old))
        self.assertTrue(all(float(r["mag"]) >= 4.8 and 0 <= float(r["depth"]) <= 700 for r in old))
        self.assertEqual({r["id"] for r in read("quality.csv")}, {r["id"] for r in new})


class ObservationTests(unittest.TestCase):
    def test_completeness_recovers_a_known_catalog(self):
        rng = random.Random(4)
        # Exponential magnitudes with b = 1, thinned below magnitude 4.5.
        mags = []
        while len(mags) < 20000:
            m = 3.95 + rng.expovariate(math.log(10))
            if m >= 4.45 or rng.random() < 0.25:
                mags.append(round(m, 1))
        cut, b, error, used = observability.completeness(mags)
        self.assertAlmostEqual(cut, 4.7, delta=0.11)
        self.assertLess(abs(b - 1), 4 * error + 0.02)
        self.assertGreater(used, 1000)
        self.assertIsNone(observability.completeness(mags[:20]))

    def test_grid_cells_index_to_themselves_across_the_dateline(self):
        cells = observability.grid(5)
        keys = [observability.index(5, lat, lon) for lat, lon, _ in cells]
        self.assertEqual(len(set(keys)), len(cells))
        self.assertEqual(observability.index(5, 0, 180), observability.index(5, 0, -180))
        self.assertEqual(observability.index(5, 90, 10)[0], 35)

    def test_default_depths(self):
        for z in (5, 10, 33, 35, 100, 150, 600):
            self.assertTrue(observability.pinned(z), z)
        for z in (0, 10.01, 34, 50, 125, 612.4):
            self.assertFalse(observability.pinned(z), z)


class ProtocolTests(unittest.TestCase):
    protocol = {"hypotheses": [
        {"id": "a", "claim": "x", "expected": "yes", "requires": [["shape", {"added": "curved"}, "place"], ["other"]]}]}

    def result(self, low, other):
        return {"shape": [{"added": "flat", "place": {"interval": [9, 9]}}, {"added": "curved", "place": {"interval": [low, 1]}}],
                "other": {"interval": [other, 1]}}

    def test_a_claim_needs_every_interval_above_zero(self):
        self.assertTrue(confirm.judge(self.protocol, self.result(0.1, 0.1))[0]["passed"])
        self.assertFalse(confirm.judge(self.protocol, self.result(0.1, -0.1))[0]["passed"])
        self.assertFalse(confirm.judge(self.protocol, self.result(0, 0.1))[0]["passed"])

    def test_the_freeze_covers_protocol_model_and_training_data(self):
        files = confirm.digests()
        for needed in ("research/protocol.json", "research/patches/src/mixture.rs", "research/atlas/src/etas.rs", "data/history.csv", "data/catalog.csv", "model/src/geometry.rs"):
            self.assertRegex(files[needed], "^[0-9a-f]{64}$")

    def test_protocol_data_and_verdicts_still_match_the_lock(self):
        confirm.check()


class Protocol2027Tests(unittest.TestCase):
    def setUp(self):
        self.protocol = confirm_2027.read(confirm_2027.PROTOCOL)

    def test_the_draft_or_freeze_is_consistent(self):
        confirm_2027.check()

    def test_the_download_covers_history_and_the_whole_window(self):
        window, url = self.protocol["window"], self.protocol["source"]["url"]
        self.assertEqual((window["start"], window["end"]), ("2027-01-01T00:00:00.000Z", "2028-01-01T00:00:00.000Z"))
        # History picks up on the day the 2026 table stops.
        with confirm.RESERVED.open(encoding="utf-8", newline="") as stream:
            last = [r["time"] for r in csv.DictReader(stream)][-1]
        gap = confirm_2027.moment(window["history_from"]) - confirm_2027.moment(last)
        self.assertTrue(timedelta(0) < gap < timedelta(days=1))
        self.assertIn(f"starttime={window['history_from'][:10]}&endtime={window['end'][:10]}&minmagnitude=4.8", url)
        self.assertGreater(self.protocol["run_from"], window["end"])
        self.assertEqual([h["primary"] for h in self.protocol["hypotheses"]].count(True), 1)

    def test_a_freeze_needs_review_and_a_closed_window(self):
        early, late = (datetime(y, m, 1, tzinfo=timezone.utc) for y, m in ((2026, 12), (2027, 1)))
        final, draft = {**self.protocol, "status": "final"}, {**self.protocol, "status": "draft"}
        absent = confirm_2027.ROOT / "absent"
        with mock.patch.multiple(confirm_2027, LOCK=absent, RESERVED=absent, RESULT=absent):
            self.assertEqual(confirm_2027.blockers(final, early), [])
            self.assertIn("draft", confirm_2027.blockers(draft, early)[0])
            self.assertIn("opened", confirm_2027.blockers(final, late)[0])
        with mock.patch.multiple(confirm_2027, LOCK=absent, RESERVED=confirm_2027.PROTOCOL, RESULT=absent):
            self.assertEqual(len(confirm_2027.blockers(final, early)), 1)

    def test_verdicts_need_enough_events(self):
        protocol = {"hypotheses": [{"id": "a", "claim": "x", "primary": True, "expected": "pass", "minimum_events": 100, "requires": [["g"]]}]}

        def verdict(n, low):
            return confirm_2027.judge(protocol, {"g": {"n": n, "gain": 1, "interval": [low, 2]}})[0]["verdict"]

        self.assertEqual([verdict(100, 0.1), verdict(100, 0), verdict(99, 0.1), verdict(99, -1)], ["pass", "fail", "inconclusive", "inconclusive"])

    def test_reserved_rows_keep_late_2026_as_history_and_stop_at_the_end(self):
        rows = [("e", "2028-01-01T00:00:00.000Z", 9, 5), ("c", "2027-06-01T00:00:00.000Z", 9, 5), ("a", "2026-12-21T23:59:59.000Z", 9, 5),
                ("b", "2026-12-25T00:00:00.000Z", 9, 5), ("d", "2027-07-01T00:00:00.000Z", "", 5), ("f", "2027-08-01T00:00:00.000Z", -1, 5)]
        raw = "time,latitude,longitude,depth,mag,id\n" + "".join(f"{t},1,2,{z},{m},{i}\n" for i, t, z, m in rows)
        kept, dropped = confirm_2027.reserve(raw.encode(), self.protocol)
        self.assertEqual(([r[0] for r in kept], dropped), (["b", "c"], 4))


class LedgerTests(unittest.TestCase):
    def test_every_source_states_license_citation_and_digest(self):
        book = json.loads(sources.LEDGER.read_text("utf-8"))
        self.assertEqual(set(book), set(sources.SOURCES))
        for name, entry in book.items():
            with self.subTest(name=name):
                self.assertTrue(entry["license"] and entry["citation"] and entry["use"])
                for row in entry["files"].values():
                    self.assertRegex(row["sha256"], "^[0-9a-f]{64}$")
                    self.assertTrue(row["url"].startswith("https://"))

    def test_browser_files_exist_and_are_strict_json(self):
        def reject(value):
            raise ValueError(value)

        for path in sorted((web.ROOT / "public" / "data").glob("*.json")):
            with self.subTest(path=path.name):
                json.loads(path.read_text("utf-8"), parse_constant=reject)


if __name__ == "__main__":
    unittest.main()
