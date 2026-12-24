"""Offline tests for the 2027 test of the first-week forecast design."""

import contextlib
import io
import json
import tempfile
import unittest
from datetime import datetime, timedelta, timezone
from pathlib import Path
from unittest import mock

from scripts import confirm_next_2027, confirm_soon_2027

HEAD = "time,latitude,longitude,depth,mag,magType,net,id,updated,place,type\n"
ROW = "{time},1.5,-179.25,{depth},{mag},mb,us,{id},2028-02-01T00:00:00.000Z,\"5 km W of Town, Land\",earthquake\n"


def table(rows, depth=731.25):
    return (HEAD + "".join(ROW.format(id=i, time=t, mag=m, depth=depth) for i, t, m in rows)).encode()


class SoonProtocol2027Tests(unittest.TestCase):
    test = confirm_soon_2027
    before, opened = (datetime(y, m, 1, tzinfo=timezone.utc) for y, m in ((2026, 12), (2027, 1)))

    def setUp(self):
        self.protocol = self.test.read(self.test.PROTOCOL)

    def test_the_draft_or_freeze_is_consistent(self):
        with contextlib.redirect_stdout(io.StringIO()):
            self.test.check()

    def test_the_primary_claim_needs_a_day_and_a_week_against_the_earlier_design(self):
        claims = self.protocol["hypotheses"]
        self.assertEqual([h["primary"] for h in claims], [True] + [False] * 6)
        got = [[(r[1]["days"], r[3]["added"], r[3]["reference"]) for r in h["requires"]] for h in claims]
        self.assertEqual(got, [[(1, "new", "earlier"), (7, "new", "earlier")], [(1, "new", "earlier")], [(7, "new", "earlier")], [(30, "new", "earlier")],
                               [(1, "new", "folded")], [(7, "new", "folded")], [(1, "new", "etas")]])
        verdicts = self.test.judge(self.protocol, self.test.read(self.test.REHEARSAL))
        self.assertEqual([len(v["estimates"]) for v in verdicts], [2, 1, 1, 1, 1, 1, 1])

    def test_one_weak_estimate_fails_the_primary_claim(self):
        def result(week):
            pair = lambda a, b, low: {"added": a, "reference": b, "n": 1500, "gain": 0.05, "interval": [low, 0.1]}
            each = lambda low: [pair("new", "earlier", low), pair("new", "folded", 0.01), pair("new", "etas", 0.01)]
            return {"horizons": [{"days": d, "contrasts": each(week if d == 7 else 0.01)} for d in (1, 7, 30)]}
        first = lambda r: self.test.judge(self.protocol, r)[0]["verdict"]
        self.assertEqual((first(result(0.01)), first(result(-0.01))), ("pass", "fail"))
        few = result(0.01)
        few["horizons"][1]["contrasts"][0]["n"] = 999
        self.assertEqual(first(few), "inconclusive")

    def test_all_three_tests_score_the_same_year(self):
        other = confirm_next_2027.read(confirm_next_2027.PROTOCOL)
        for key in ("window", "run_from", "issues", "score", "minimum"):
            self.assertEqual(self.protocol[key], other[key])
        # Smaller triggers are the one difference in what is downloaded.
        source = self.protocol["source"]
        whole = source["url"].format(start=source["parts"][0], end=source["parts"][-1])
        self.assertEqual(whole.replace("minmagnitude=4&", "minmagnitude=4.8&"), other["source"]["url"])
        self.assertEqual((self.protocol["minimum_magnitude"], self.test.EARLIER_MINIMUM), (4, other["minimum_magnitude"]))

    def test_the_download_starts_where_the_bundled_events_stop_and_has_no_gap(self):
        window, parts = self.protocol["window"], self.protocol["source"]["parts"]
        self.assertEqual((parts[0], parts[-1]), (window["history_from"][:10], window["end"][:10]))
        self.assertEqual(parts, sorted(set(parts)))
        self.assertEqual(parts[1:], [f"2027-{m:02d}-01" for m in range(1, 13)] + ["2028-01-01"])
        for file, column in ((self.test.HISTORY[-1], 1), (self.test.FORECAST[1], 1)):
            if file.exists():
                last = file.read_text("utf-8").strip().rsplit("\n", 1)[1].split(",")[column]
                self.assertTrue(timedelta(0) < self.test.moment(window["history_from"]) - self.test.moment(last) < timedelta(days=1), file.name)

    def test_a_freeze_needs_approval_a_closed_window_and_every_file(self):
        final, draft = {**self.protocol, "status": "final"}, {**self.protocol, "status": "draft"}
        absent = self.test.ROOT / "absent"
        with mock.patch.multiple(self.test, LOCK=absent, RESERVED=absent, RESULT=absent, TESTED=[self.test.PROTOCOL]):
            self.assertEqual(self.test.blockers(final, self.before), [])
            self.assertIn("draft", self.test.blockers(draft, self.before)[0])
            self.assertIn("opened", self.test.blockers(final, self.opened)[0])
            with mock.patch.object(self.test, "TESTED", [absent]):
                self.assertEqual(self.test.blockers(final, self.before), ["absent is missing."])

    def test_the_freeze_covers_everything_the_result_depends_on(self):
        files = self.test.digests()
        for needed in ("research/protocol-soon-2027.json", "research/next/2027/maps.bin", "research/next/2027/1.json", "public/data/outlook-maps.bin",
                       "public/data/outlook-model.json", "research/soon/Cargo.lock", "research/next/Cargo.lock", "scripts/setup-makoto.sh",
                       "scripts/score_soon.mjs", "scripts/score_outlook.mjs", "scripts/confirm_soon_2027.py", "data/history.csv"):
            self.assertRegex(files[needed], "^[0-9a-f]{64}$")
        self.assertEqual([p.name for p in self.test.FORECAST], ["maps.bin", "small.csv", "old.csv", "1.json", "7.json", "30.json"])
        # Neither a Rust module read by path nor a script import may be missing.
        for crate in (self.test.SOON, self.test.NEXT):
            folder = crate / "src"
            for line in (folder / "main.rs").read_text("utf-8").splitlines():
                if line.startswith("#[path"):
                    self.assertIn((folder / line.split('"')[1]).resolve().relative_to(self.test.ROOT).as_posix(), files)
        for path in (p for p in self.test.code() if p.suffix in (".ts", ".mjs")):
            for line in path.read_text("utf-8").splitlines():
                if line.startswith("import") and "from '." in line:
                    self.assertIn((path.parent / line.split("from '")[1].split("'")[0]).resolve().relative_to(self.test.ROOT).as_posix(), files)
        for line in Path(self.test.__file__).read_text("utf-8").splitlines():
            if line.startswith("    import "):
                self.assertIn(f"scripts/{line.split()[1]}.py", files)

    def test_a_changed_forecast_fails_the_check(self):
        absent = self.test.ROOT / "absent"
        for changed in ("research/soon/2027/7.json", "research/next/2027/7.json"):
            lock = {"frozen_at": "2026-12-24T00:00:00+00:00", "files": {**self.test.digests(), changed: "0" * 64}}
            with tempfile.TemporaryDirectory() as folder:
                path = Path(folder) / "lock.json"
                path.write_text(json.dumps(lock), "utf-8")
                with mock.patch.multiple(self.test, LOCK=path, RESERVED=absent, RESULT=absent), self.assertRaises(SystemExit) as stop:
                    self.test.check()
            self.assertIn(changed, str(stop.exception))
            self.assertNotIn("maps", str(stop.exception))

    def test_no_run_before_the_agreed_date(self):
        self.assertIn("2028-03-01", self.test.early(self.protocol, datetime(2028, 2, 29, 23, 59, tzinfo=timezone.utc)))
        self.assertIsNone(self.test.early(self.protocol, datetime(2028, 3, 1, tzinfo=timezone.utc)))
        absent = self.test.ROOT / "absent"
        with mock.patch.multiple(self.test, LOCK=self.test.PROTOCOL, RESERVED=absent, RESULT=absent), mock.patch.object(self.test, "early", return_value="Wait"), \
                mock.patch.object(self.test, "download") as download, self.assertRaises(SystemExit) as stop:
            self.test.run()
        download.assert_not_called()
        self.assertEqual(str(stop.exception), "Wait")

    def test_parts_join_in_time_order_and_a_seam_event_counts_once(self):
        first = table([("b", "2027-01-01T00:00:00.000Z", 4.1), ("a", "2026-12-25T00:00:00.000Z", 6), ("early", "2026-12-21T23:59:59.000Z", 5)])
        second = table([("b", "2027-01-01T00:00:00.000Z", 4.1), ("c", "2027-01-09T00:00:00.000Z", 3.9), ("d", "2027-01-20T00:00:00.000Z", 4)])
        asked = []

        def download(url):
            asked.append(url)
            return {1: first, 2: second}.get(len(asked), table([]))
        with mock.patch.object(self.test, "download", side_effect=download):
            rows, dropped = self.test.gather(self.protocol)
        self.assertEqual(([r[0] for r in rows], dropped), (["a", "b", "d"], 2))
        self.assertEqual(len(asked), 13)
        self.assertIn("starttime=2026-12-22&endtime=2027-01-01&minmagnitude=4&", asked[0])
        self.assertIn("starttime=2027-12-01&endtime=2028-01-01&", asked[-1])
        self.assertTrue(all("2028-01-02" not in url and "starttime=2028" not in url for url in asked))

    def test_a_part_too_large_for_the_service_is_fetched_in_halves(self):
        start, end = (datetime(2027, 3, d, tzinfo=timezone.utc) for d in (1, 5))
        quake = lambda i, day: (i, f"2027-03-0{day}T06:00:00.000Z", 4.5)
        asked = []

        def download(url):
            asked.append(url.split("starttime=")[1].split("&minmagnitude")[0])
            if len(asked) == 1:
                raise RuntimeError(url + ": HTTP Error 400: Bad Request")
            # The second answer is full to the limit, and the rest are not.
            return table([quake("x", 1), quake("y", 2)] if len(asked) == 2 else [quake(f"q{len(asked)}", len(asked))])
        protocol = {**self.protocol, "source": {**self.protocol["source"], "limit": 2}}
        with mock.patch.object(self.test, "download", side_effect=download):
            rows, _ = self.test.stretch(protocol, start, end)
        self.assertEqual(asked, ["2027-03-01&endtime=2027-03-05", "2027-03-01&endtime=2027-03-03", "2027-03-01&endtime=2027-03-02", "2027-03-02&endtime=2027-03-03",
                                 "2027-03-03&endtime=2027-03-05"])
        self.assertEqual([r[0] for r in rows], ["q3", "q4", "q5"])
        # Any other failure stops the run, and so does a moment with too many rows.
        with mock.patch.object(self.test, "download", side_effect=RuntimeError("timed out")), self.assertRaises(RuntimeError):
            self.test.stretch(protocol, start, end)
        with mock.patch.object(self.test, "download", return_value=table([quake("x", 1), quake("y", 1)])), self.assertRaises(SystemExit):
            self.test.stretch(protocol, start, start + timedelta(hours=1))

    def test_depth_is_dropped_before_anything_is_saved_or_printed(self):
        raw = table([("d", "2027-07-01T00:00:00.000Z", 4.2), ("b", "2026-12-25T00:00:00.000Z", 6), ("small", "2027-02-01T00:00:00.000Z", 3.9)])
        kept, dropped = self.test.reserve(raw, self.protocol)
        self.assertEqual(([r[0] for r in kept], dropped), (["b", "d"], 1))
        self.assertNotIn("depth", self.test.COLUMNS)
        self.assertEqual(self.test.reserve(table([("d", "2027-07-01T00:00:00.000Z", 4.2), ("b", "2026-12-25T00:00:00.000Z", 6), ("small", "2027-02-01T00:00:00.000Z", 3.9)], ""),
                                           self.protocol), (kept, dropped))
        # The whole path from download to disk, with the forecasts and the scorer left out.
        lock = {"frozen_at": "2026-12-24T00:00:00+00:00", "files": self.test.digests()}
        printed = io.StringIO()
        with tempfile.TemporaryDirectory() as folder:
            paths = {k: Path(folder) / k for k in ("LOCK", "RESERVED", "RESULT")}
            paths["LOCK"].write_text(json.dumps(lock), "utf-8")
            with mock.patch.multiple(self.test, **paths), mock.patch.object(self.test, "early", return_value=None), \
                    mock.patch.object(self.test, "download", side_effect=[raw] + [table([])] * 12), mock.patch.object(self.test, "moved", return_value=[]), \
                    mock.patch.object(self.test.subprocess, "run", side_effect=RuntimeError("stop")), contextlib.redirect_stdout(printed), self.assertRaises(RuntimeError):
                self.test.run()
            saved = {p.name: p.read_text("utf-8") for p in Path(folder).iterdir()}
        self.assertEqual(saved["RESERVED"], "id,time,latitude,longitude,mag\nb,2026-12-25T00:00:00.000Z,1.5,-179.25,6\nd,2027-07-01T00:00:00.000Z,1.5,-179.25,4.2\n")
        self.assertEqual(printed.getvalue(), "2 events, 1 dropped\n")
        self.assertNotIn("731.25", "".join(saved.values()))
        self.assertEqual(set(json.loads(saved["LOCK"])) - set(lock), {"retrieved_at", "events", "dropped", "reserved_sha256"})

    def test_the_earlier_design_reads_only_what_its_own_test_would(self):
        with tempfile.TemporaryDirectory() as folder:
            events = Path(folder) / "events.csv"
            events.write_text("id,time,latitude,longitude,mag\na,2026-12-25T00:00:00.000Z,1,2,4.8\nb,2027-01-02T00:00:00.000Z,1,2,4.79\nc,2027-01-03T00:00:00.000Z,1,2,6\n", "utf-8")
            out = self.test.larger(events, folder)
            self.assertEqual(out.read_text("utf-8").split("\n"), ["id,time,latitude,longitude,mag", "a,2026-12-25T00:00:00.000Z,1,2,4.8", "c,2027-01-03T00:00:00.000Z,1,2,6", ""])

    def test_issuing_gives_each_forecast_its_own_events(self):
        calls = []

        def run(command, **_):
            calls.append([str(c) for c in command])
            if command[0] == "node":
                Path(command[-1]).write_text(json.dumps({"horizons": [{"days": int(command[6])}]}), "utf-8")
        with tempfile.TemporaryDirectory() as folder:
            events = Path(folder) / "events.csv"
            events.write_text("id,time,latitude,longitude,mag\na,2027-01-02T00:00:00.000Z,1,2,4.1\n", "utf-8")
            with mock.patch.object(self.test.subprocess, "run", side_effect=run):
                draft = self.test.score(Path("new"), Path("old"), Path("live"), "2027-01-01", "2028-01-01", events, Path(folder) / "result.json")
            self.assertEqual([h["days"] for h in self.test.read(draft)["horizons"]], [1, 7, 30])
        issued = [c for c in calls if c[1] == "issue"]
        self.assertEqual([(Path(c[0]).name, c[2], c[3]) for c in issued], [(tool, saved, days) for days in "1 7 30".split() for tool, saved in (("soon", "new"), ("next", "old"))])
        self.assertTrue(all(c[6].endswith("events.csv") == (Path(c[0]).name == "soon") and c[6].endswith("earlier.csv") == (Path(c[0]).name == "next") for c in issued))
        scored = [c for c in calls if c[0] == "node"]
        self.assertTrue(all(c[2].endswith("/new") and c[3].endswith("/earlier") and c[4] == "live" and c[5] == "2028-01-01" for c in scored))
        self.assertTrue(all([Path(f).name for f in c[7:-1]] == ["catalog.csv", "confirm-2026.csv", "events.csv"] for c in scored))


if __name__ == "__main__":
    unittest.main()
