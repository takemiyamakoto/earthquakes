"""Offline tests for data preparation, completeness and the frozen protocol."""

import contextlib
import csv
import io
import json
import math
import random
import struct
import tempfile
import unittest
from datetime import datetime, timedelta, timezone
from pathlib import Path
from unittest import mock

from scripts import confirm, confirm_2027, confirm_next_2027, confirm_outlook_2027, derive, observability, sky, small, sources, web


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


class ForecastProtocol2027Tests(unittest.TestCase):
    test = confirm_outlook_2027
    before, opened = (datetime(y, m, 1, tzinfo=timezone.utc) for y, m in ((2026, 12), (2027, 1)))

    def setUp(self):
        self.protocol = self.test.read(self.test.PROTOCOL)

    def result(self, n, lows):
        """A finished run in which each claim, in order, has this lower limit."""
        out = {}
        for h, low in zip(self.protocol["hypotheses"], lows):
            (_, days, _, contrast), = h["requires"]
            out.setdefault(days["days"], []).append({**contrast, "n": n, "gain": low + 0.01, "interval": [low, low + 0.02]})
        return {"horizons": [{"days": d, "contrasts": c} for d, c in out.items()]}

    def test_the_draft_or_freeze_is_consistent(self):
        with contextlib.redirect_stdout(io.StringIO()):
            self.test.check()

    def test_every_claim_has_one_estimate_and_one_claim_is_primary(self):
        claims = self.protocol["hypotheses"]
        self.assertEqual([h["primary"] for h in claims], [True, False, False, False, False])
        wanted = [(1, "folded", "etas"), (7, "folded", "etas"), (30, "folded", "etas"), (1, "folded", "flat"), (1, "etas", "steady")]
        got = [(h["requires"][0][1]["days"], *(h["requires"][0][3][k] for k in ("added", "reference"))) for h in claims]
        self.assertEqual(got, wanted)
        verdicts = self.test.judge(self.protocol, self.test.read(self.test.PAST)["years"][-1])
        self.assertTrue(all(len(v["estimates"]) == 1 for v in verdicts))

    def test_verdicts_need_enough_events_and_a_range_above_zero(self):
        enough = max(h["minimum_events"] for h in self.protocol["hypotheses"])

        def verdicts(n, lows):
            return [v["verdict"] for v in self.test.judge(self.protocol, self.result(n, lows))]

        self.assertEqual(verdicts(enough, [0.01, 0, -0.01, 0.01, 0.01]), ["pass", "fail", "fail", "pass", "pass"])
        # Secondary claims never rescue the primary one.
        self.assertEqual(verdicts(enough, [-0.01, 1, 1, 1, 1])[0], "fail")
        self.assertEqual(set(verdicts(10, [1, 1, 1, 1, 1])), {"inconclusive"})

    def test_a_freeze_needs_approval_a_closed_window_and_every_file(self):
        final, draft = {**self.protocol, "status": "final"}, {**self.protocol, "status": "draft"}
        absent = self.test.ROOT / "absent"
        with mock.patch.multiple(self.test, LOCK=absent, RESERVED=absent, RESULT=absent):
            self.assertEqual(self.test.blockers(final, self.before), [])
            self.assertIn("draft", self.test.blockers(draft, self.before)[0])
            self.assertIn("opened", self.test.blockers(final, self.opened)[0])
            with mock.patch.object(self.test, "TESTED", [absent]):
                self.assertEqual(self.test.blockers(final, self.before), ["absent is missing."])
        for taken in ("LOCK", "RESERVED", "RESULT"):
            paths = {"LOCK": absent, "RESERVED": absent, "RESULT": absent, taken: self.test.PROTOCOL}
            with mock.patch.multiple(self.test, **paths):
                self.assertEqual(len(self.test.blockers(final, self.before)), 1, taken)

    def test_the_freeze_covers_everything_the_result_depends_on(self):
        files = self.test.digests()
        for needed in ("research/protocol-outlook-2027.json", "research/outlook-flat-2027.json", "public/data/outlook-model.json", "public/data/outlook-maps.bin",
                       "public/data/outlook-replay.json", "src/outlook.ts", "src/feed.ts", "src/catalog.ts", "scripts/score_outlook.mjs", "scripts/confirm_outlook_2027.py",
                       "scripts/confirm_2027.py", "scripts/confirm.py", "scripts/sources.py", "data/catalog.csv", "data/confirm-2026.csv"):
            self.assertRegex(files[needed], "^[0-9a-f]{64}$")
        # Nothing the scorer imports may be missing from that list.
        for path in (p for p in self.test.CODE if p.suffix in (".ts", ".mjs")):
            for line in path.read_text("utf-8").splitlines():
                if line.startswith("import") and "from '." in line:
                    found = (path.parent / line.split("from '")[1].split("'")[0]).resolve()
                    self.assertIn(found.relative_to(self.test.ROOT).as_posix(), files)

    def test_a_changed_forecast_fails_the_check(self):
        lock = {"frozen_at": "2026-12-24T00:00:00+00:00", "files": {**self.test.digests(), "public/data/outlook-maps.bin": "0" * 64}}
        # As before the run. Once the result is in, the website's model may change.
        absent = self.test.ROOT / "absent"
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "lock.json"
            path.write_text(json.dumps(lock), "utf-8")
            with mock.patch.multiple(self.test, LOCK=path, RESERVED=absent, RESULT=absent), self.assertRaises(SystemExit) as stop:
                self.test.check()
        self.assertIn("outlook-maps.bin", str(stop.exception))
        self.assertNotIn("catalog", str(stop.exception))

    def test_no_run_before_the_agreed_date(self):
        self.assertEqual(self.protocol["run_from"], "2028-03-01T00:00:00.000Z")
        self.assertIn("2028-03-01", self.test.early(self.protocol, datetime(2028, 2, 29, 23, 59, tzinfo=timezone.utc)))
        self.assertIsNone(self.test.early(self.protocol, datetime(2028, 3, 1, tzinfo=timezone.utc)))
        # Even with a lock in place, an early run stops before any download.
        absent = self.test.ROOT / "absent"
        with mock.patch.multiple(self.test, LOCK=self.test.PROTOCOL, RESERVED=absent, RESULT=absent), mock.patch.object(self.test, "early", return_value="Wait") as early, \
                mock.patch.object(self.test, "download") as download, self.assertRaises(SystemExit) as stop:
            self.test.run()
        early.assert_called_once()
        download.assert_not_called()
        self.assertEqual(str(stop.exception), "Wait")

    def test_depth_is_dropped_before_anything_is_saved_or_printed(self):
        row = "{time},1.5,-179.25,{depth},{mag},mww,us,{id},2028-02-01T00:00:00.000Z,\"5 km W of Town, Land\",{type}\n"
        rows = [("d", "2027-07-01T00:00:00.000Z", 5.1, "earthquake"), ("b", "2026-12-25T00:00:00.000Z", 6, "earthquake"), ("early", "2026-12-21T23:59:59.000Z", 5, "earthquake"),
                ("late", "2028-01-01T00:00:00.000Z", 5, "earthquake"), ("small", "2027-02-01T00:00:00.000Z", 4.9, "earthquake"), ("blast", "2027-02-01T00:00:00.000Z", 5, "mining explosion"),
                ("unsized", "2027-02-01T00:00:00.000Z", "", "earthquake")]
        head = "time,latitude,longitude,depth,mag,magType,net,id,updated,place,type\n"
        raw = (head + "".join(row.format(id=i, time=t, mag=m, type=k, depth=731.25) for i, t, m, k in rows)).encode()
        kept, dropped = self.test.reserve(raw, self.protocol)
        self.assertEqual(([r[0] for r in kept], dropped), (["b", "d"], 5))
        self.assertNotIn("depth", self.test.COLUMNS)
        # A missing or absurd depth changes nothing, so the count of rows says nothing about depth.
        self.assertEqual(self.test.reserve(raw.replace(b"731.25", b""), self.protocol), (kept, dropped))
        # The whole path from download to disk, with the scorer left out.
        lock = {"frozen_at": "2026-12-24T00:00:00+00:00", "files": self.test.digests()}
        printed = io.StringIO()
        with tempfile.TemporaryDirectory() as folder:
            paths = {k: Path(folder) / k for k in ("LOCK", "RESERVED", "RESULT")}
            paths["LOCK"].write_text(json.dumps(lock), "utf-8")
            with mock.patch.multiple(self.test, **paths), mock.patch.object(self.test, "early", return_value=None), mock.patch.object(self.test, "download", return_value=raw), \
                    mock.patch.object(self.test, "name", side_effect=lambda p: p.name), mock.patch.object(self.test, "moved", return_value=[]), \
                    mock.patch.object(self.test.subprocess, "run", side_effect=RuntimeError("stop")), contextlib.redirect_stdout(printed), self.assertRaises(RuntimeError):
                self.test.run()
            saved = "".join(p.read_text("utf-8") for p in Path(folder).iterdir())
        self.assertIn("2027-07-01", saved)
        self.assertNotIn("731", saved + printed.getvalue())
        self.assertNotIn("depth", saved.split("\n", 1)[1] if saved.startswith("id") else saved.replace("confirm_2027", ""))

    def test_the_download_starts_where_the_bundled_events_stop(self):
        window, url = self.protocol["window"], self.protocol["source"]["url"]
        self.assertEqual((window["start"], window["end"]), ("2027-01-01T00:00:00.000Z", "2028-01-01T00:00:00.000Z"))
        self.assertIn(f"starttime={window['history_from'][:10]}&endtime={window['end'][:10]}&minmagnitude=5&eventtype=earthquake", url)
        with confirm.RESERVED.open(encoding="utf-8", newline="") as stream:
            last = [r["time"] for r in csv.DictReader(stream)][-1]
        self.assertTrue(timedelta(0) < self.test.moment(window["history_from"]) - self.test.moment(last) < timedelta(days=1))
        self.assertEqual(self.test.read(self.test.TESTED[1])["trained_through"], window["history_from"])


class NextProtocol2027Tests(unittest.TestCase):
    test = confirm_next_2027
    before, opened = (datetime(y, m, 1, tzinfo=timezone.utc) for y, m in ((2026, 12), (2027, 1)))

    def setUp(self):
        self.protocol = self.test.read(self.test.PROTOCOL)

    def test_the_draft_or_freeze_is_consistent(self):
        with contextlib.redirect_stdout(io.StringIO()):
            self.test.check()

    def test_every_claim_has_one_estimate_and_one_claim_is_primary(self):
        claims = self.protocol["hypotheses"]
        self.assertEqual([h["primary"] for h in claims], [True, False, False, False, False])
        got = [(h["requires"][0][1]["days"], *(h["requires"][0][3][k] for k in ("added", "reference"))) for h in claims]
        self.assertEqual(got, [(1, "new", "folded"), (7, "new", "folded"), (30, "new", "folded"), (1, "new", "etas"), (1, "new", "physics")])
        verdicts = self.test.judge(self.protocol, self.test.read(self.test.REHEARSAL))
        self.assertTrue(all(len(v["estimates"]) == 1 for v in verdicts))

    def test_both_tests_score_the_same_year(self):
        other = confirm_outlook_2027.read(confirm_outlook_2027.PROTOCOL)
        for key in ("window", "run_from"):
            self.assertEqual(self.protocol[key], other[key])
        # Smaller triggers are the one difference in what is downloaded.
        self.assertEqual(self.protocol["source"]["url"], other["source"]["url"].replace("minmagnitude=5", "minmagnitude=4.8"))
        self.assertEqual((self.protocol["minimum_magnitude"], other["minimum_magnitude"]), (4.8, 5))

    def test_a_freeze_needs_approval_a_closed_window_and_every_file(self):
        final, draft = {**self.protocol, "status": "final"}, {**self.protocol, "status": "draft"}
        absent = self.test.ROOT / "absent"
        with mock.patch.multiple(self.test, LOCK=absent, RESERVED=absent, RESULT=absent):
            self.assertEqual(self.test.blockers(final, self.before), [])
            self.assertIn("draft", self.test.blockers(draft, self.before)[0])
            self.assertIn("opened", self.test.blockers(final, self.opened)[0])
            with mock.patch.object(self.test, "TESTED", [absent]):
                self.assertEqual(self.test.blockers(final, self.before), ["absent is missing."])

    def test_the_freeze_covers_everything_the_result_depends_on(self):
        files = self.test.digests()
        for needed in ("research/protocol-next-2027.json", "research/next/2027/maps.bin", "research/next/2027/1.json", "public/data/outlook-maps.bin",
                       "public/data/outlook-model.json", "research/next/Cargo.lock", "scripts/setup-makoto.sh", "scripts/score_outlook.mjs", "data/history.csv"):
            self.assertRegex(files[needed], "^[0-9a-f]{64}$")
        # Neither a Rust module read by path nor a script import may be missing.
        folder = self.test.NEXT / "src"
        for line in (folder / "main.rs").read_text("utf-8").splitlines():
            if line.startswith("#[path"):
                self.assertIn((folder / line.split('"')[1]).resolve().relative_to(self.test.ROOT).as_posix(), files)
        for path in (p for p in self.test.code() if p.suffix in (".ts", ".mjs")):
            for line in path.read_text("utf-8").splitlines():
                if line.startswith("import") and "from '." in line:
                    self.assertIn((path.parent / line.split("from '")[1].split("'")[0]).resolve().relative_to(self.test.ROOT).as_posix(), files)

    def test_a_changed_forecast_fails_the_check(self):
        lock = {"frozen_at": "2026-12-24T00:00:00+00:00", "files": {**self.test.digests(), "research/next/2027/7.json": "0" * 64}}
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "lock.json"
            path.write_text(json.dumps(lock), "utf-8")
            with mock.patch.object(self.test, "LOCK", path), self.assertRaises(SystemExit) as stop:
                self.test.check()
        self.assertIn("2027/7.json", str(stop.exception))
        self.assertNotIn("maps", str(stop.exception))

    def test_small_events_are_kept_without_depth(self):
        rows = [("a", "2026-12-21T23:00:00.000Z", 5), ("b", "2026-12-25T00:00:00.000Z", 4.8), ("c", "2027-07-01T00:00:00.000Z", 4.7), ("d", "2027-08-01T00:00:00.000Z", 6)]
        raw = "time,latitude,longitude,depth,mag,type,id\n" + "".join(f"{t},1,2,99,{m},earthquake,{i}\n" for i, t, m in rows)
        kept, dropped = self.test.reserve(raw.encode(), self.protocol)
        self.assertEqual(([r[0] for r in kept], dropped), (["b", "d"], 2))
        self.assertNotIn("depth", self.test.COLUMNS)
        self.assertNotIn("99", [v for r in kept for v in r])

    def test_no_run_before_the_agreed_date(self):
        absent = self.test.ROOT / "absent"
        with mock.patch.multiple(self.test, LOCK=self.test.PROTOCOL, RESERVED=absent, RESULT=absent), mock.patch.object(self.test, "early", return_value="Wait"), \
                mock.patch.object(self.test, "download") as download, self.assertRaises(SystemExit) as stop:
            self.test.run()
        self.assertEqual(str(stop.exception), "Wait")
        download.assert_not_called()


class LedgerTests(unittest.TestCase):
    def test_every_source_states_license_citation_and_digest(self):
        book = json.loads(sources.LEDGER.read_text("utf-8"))
        self.assertEqual(set(book), {*sources.SOURCES, *sky.SOURCES, *small.SOURCES})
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
