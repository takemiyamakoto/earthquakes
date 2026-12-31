"""Offline tests for the 2027 test of the forecast that allows for late reports."""

import contextlib
import io
import json
import re
import tempfile
import unittest
from datetime import datetime, timedelta, timezone
from http.client import IncompleteRead
from pathlib import Path
from unittest import mock
from urllib.error import HTTPError, URLError

from scripts import confirm_late_2027 as late
from scripts import confirm_outlook_2027, confirm_soon_2027
from scripts.test_soon import table

#: No number like this may ever be saved or printed.
DEPTH = 731.25
LIST = [("a", "2026-09-02T00:00:00.000Z", 6), ("b", "2027-02-01T10:00:00.123Z", 4.2), ("c", "2027-02-01T11:00:00.000Z", 5.1)]


def ms(text):
    return round(late.moment(text).timestamp() * 1000)


def version(index, magnitude="5.1", status="UPDATE", **more):
    """A version of an origin as USGS gives it, with a depth in every place it has one."""
    place = {"depth": str(DEPTH), "eventtime": "2027-02-01T11:00:00.000Z", "latitude": "1.5", "longitude": "-179.25", "depth-type": f"from location {DEPTH}"}
    return {"indexTime": index, "indexid": "1", "source": "us", "code": "c", "status": status, "updateTime": index - 1, "preferredWeight": 158,
            "properties": place | ({} if magnitude is None else {"magnitude": magnitude}),
            "contents": {"": {"bytes": f"depth {DEPTH}"}, "quakeml.xml": {"url": f"https://x/{DEPTH}"}}, **more}


def answer(*versions, **more):
    other = {"moment-tensor": [{"indexTime": 1, "status": "UPDATE", "properties": {"derived-depth": str(DEPTH), "depth": str(DEPTH), "derived-magnitude": "5.2"}}],
             "shakemap": [{"indexTime": 2, "status": "UPDATE", "properties": {"depth": str(DEPTH), "magnitude": "5.1"}}],
             "phase-data": [{"indexTime": 3, "status": "UPDATE", "properties": {"depth": str(DEPTH), "magnitude": "5.1"}}]}
    return {"type": "Feature", "id": "c", "properties": {"mag": 5.1, "time": 1, "title": f"M 5.1 at {DEPTH} km", "products": {"origin": list(versions), **other}, **more},
            "geometry": {"type": "Point", "coordinates": [-179.25, 1.5, DEPTH]}}


class Reply(io.BytesIO):
    def __init__(self, body, status=200):
        super().__init__(body if isinstance(body, bytes) else json.dumps(body).encode())
        self.status = status


def failure(code):
    return HTTPError("https://x", code, f"depth {DEPTH}", {}, io.BytesIO(f"depth {DEPTH}".encode()))


class World:
    """A copy of the paths that a run writes to, and a USGS that answers as told."""

    def __init__(self, folder, replies, listed=None):
        self.folder, self.replies, self.asked, self.rested, self.printed = Path(folder), replies, [], [], io.StringIO()
        self.lists = [table(LIST if listed is None else listed, DEPTH)] + [table([])] * 15
        self.paths = {k: self.folder / k for k in ("LOCK", "RESERVED", "RESULT", "CACHE")}
        self.lock = {"frozen_at": "2026-12-31T12:00:00+00:00", "files": late.digests()}
        self.paths["LOCK"].write_text(json.dumps(self.lock), "utf-8")
        self.protocol = late.read(late.PROTOCOL) | {"run_from": "2026-01-01T00:00:00.000Z"}
        (self.folder / "protocol").write_text(json.dumps(self.protocol), "utf-8")

    def open(self, request, timeout):
        key = re.search(r"eventid=([^&]+)&includesuperseded=true$", request.full_url)[1]
        self.asked.append(key)
        given = self.replies[key]
        found = given.pop(0) if isinstance(given, list) else given() if callable(given) else given
        if isinstance(found, BaseException):
            raise found
        return found if isinstance(found, Reply) else Reply(found)

    @contextlib.contextmanager
    def around(self, **more):
        def download(url):
            return self.lists.pop(0)

        def issue(*args, **_):
            self.issued = args
        kept = {**self.paths, "PROTOCOL": self.folder / "protocol", "name": lambda p: Path(p).name, "early": lambda *_: None, "moved": lambda _: [], "urlopen": self.open,
                "issue": issue, "score": self.score, **more}
        with mock.patch.multiple(late, **kept), mock.patch.object(confirm_soon_2027, "download", side_effect=download), \
                mock.patch.object(late.time, "sleep", side_effect=self.rested.append), contextlib.redirect_stdout(self.printed):
            yield self

    def score(self, *_):
        contrast = lambda b: {"added": "aware", "reference": b, "n": 1500, "gain": 0.05, "interval": [0.01, 0.1]}
        draft = self.paths["RESULT"].with_suffix(".partial")
        draft.write_text(json.dumps({"horizons": [{"days": 1, "contrasts": [contrast(b) for b in ("unchanged", "large", "live")]}]}), "utf-8")
        return draft

    def everything(self):
        return "".join(p.read_text("utf-8") for p in self.folder.rglob("*") if p.is_file()) + self.printed.getvalue()

    def kept(self):
        path = self.paths["CACHE"] / "histories.jsonl"
        return [json.loads(line) for line in path.read_text("utf-8").splitlines()] if path.exists() else []


GOOD = {"a": answer(version(ms("2026-09-02T00:20:00Z"), "6")), "b": answer(version(ms("2027-02-20T00:00:00Z"), "4.2")), "c": answer(version(ms("2027-02-01T11:30:00Z")))}


@contextlib.contextmanager
def world(replies=None, listed=None):
    with tempfile.TemporaryDirectory() as folder:
        yield World(folder, GOOD | (replies or {}), listed)


class Freeze(unittest.TestCase):
    before, opened = (datetime(y, m, 1, tzinfo=timezone.utc) for y, m in ((2026, 12), (2027, 1)))

    def setUp(self):
        self.protocol = late.read(late.PROTOCOL)
        self.final = json.loads(json.dumps(self.protocol).replace("TO COME", "done")) | {"status": "final"}

    def test_the_draft_or_freeze_is_consistent(self):
        with contextlib.redirect_stdout(io.StringIO()):
            late.check()

    def test_a_freeze_needs_approval_a_closed_window_a_rehearsal_and_every_file(self):
        with tempfile.TemporaryDirectory() as folder:
            absent, ledger, rehearsal = (Path(folder) / n for n in ("absent", "ledger", "rehearsal"))
            ledger.write_text('{"b": [1], "a": 2}', "utf-8")
            rehearsal.write_text(json.dumps({"ledger_sha256": late.same({"a": 2, "b": [1]}), "code_sha256": "now"}), "utf-8")
            here = dict(LOCK=absent, RESERVED=absent, RESULT=absent, REHEARSAL=rehearsal, LEDGER=ledger)
            with mock.patch.multiple(late, **here, files=lambda: [late.PROTOCOL], ignored=lambda _: [], numbers=lambda: "now"):
                blockers = lambda protocol=self.final, now=self.before: late.blockers(protocol, now)
                self.assertEqual(blockers(), [])
                self.assertIn("draft", blockers(self.final | {"status": "draft"})[0])
                self.assertIn("TO COME", blockers(self.final | {"rehearsal": "TO COME"})[0])
                self.assertIn("opened", blockers(now=self.opened)[0])
                for key, said in (("LOCK", "already frozen"), ("RESERVED", "already here"), ("RESULT", "already here")):
                    with mock.patch.object(late, key, late.PROTOCOL):
                        self.assertIn(said, blockers()[0])
                with mock.patch.object(late, "REHEARSAL", absent):
                    self.assertIn("rehearsed", blockers()[0])
                with mock.patch.object(late, "numbers", lambda: "later"):
                    self.assertIn("since the rehearsal", blockers()[0])
                ledger.write_text('{"a": 2, "b": [1.5]}', "utf-8")
                with mock.patch.object(late, "name", lambda p: p.name):
                    self.assertIn("not the ledger", blockers()[0])
            with mock.patch.multiple(late, **here, files=lambda: [late.ROOT / "absent"], numbers=lambda: "now"), mock.patch.object(late, "LEDGER", absent):
                self.assertEqual(blockers(), ["absent is missing."])

    def test_a_freeze_refuses_what_a_fresh_clone_would_lack(self):
        paths = [late.ROOT / n for n in (".cache/late/delays/shares-2026.json", "research/late/2027/shares.json", "research/late/target/release/issue", "data/history.csv")]
        if not (late.ROOT / ".git").exists():
            self.skipTest("not a git checkout")
        self.assertEqual(late.ignored(paths), [late.name(paths[0]), late.name(paths[2])])
        self.assertEqual(late.ignored(late.files()), [])
        with mock.patch.object(late, "files", lambda: paths[:1]):
            self.assertTrue(any("fresh clone" in b for b in late.blockers(self.final, self.before)))

    def test_nothing_is_written_when_a_freeze_is_refused(self):
        with tempfile.TemporaryDirectory() as folder:
            lock = Path(folder) / "lock"
            with mock.patch.multiple(late, LOCK=lock, blockers=lambda *_: ["No."]), self.assertRaises(SystemExit):
                late.freeze()
            self.assertFalse(lock.exists())

    def test_a_lock_names_its_moment_and_every_file_and_git_says_what_is_left_to_commit(self):
        with mock.patch.object(late, "version", lambda *command: " ".join(command)):
            lock = late.frozen(self.before)
        self.assertEqual({k: lock[k] for k in ("frozen_at", "node", "compiler")}, {"frozen_at": "2026-12-01T00:00:00+00:00", "node": "node --version", "compiler": "rustc --version"})
        self.assertEqual(set(lock["files"]), {late.name(p) for p in late.files() if p.exists()})
        self.assertEqual(late.moved(lock), [])
        self.assertEqual(late.moved({"files": lock["files"] | {"data/history.csv": "0"}}), ["data/history.csv"])
        with mock.patch.object(late.subprocess, "run", return_value=mock.Mock(stdout="?? a b\n M c\n")) as git:
            self.assertEqual(late.uncommitted(["a b", "c"]), ["?? a b", " M c"])
        self.assertEqual(git.call_args[0][0][-3:], ["--", "a b", "c"])

    def test_the_freeze_covers_everything_the_result_depends_on(self):
        files = {late.name(p) for p in late.files()}
        for needed in ("research/protocol-late-2027.json", "research/late/2027/shares.json", "research/late/2027/ledger.json", "research/late/Cargo.toml", "research/late/Cargo.lock",
                       "research/soon/2027/1.json", "research/soon/2027/small.csv", "research/soon/2027/old.csv", "research/next/2027/maps.bin", "public/data/outlook-maps.bin",
                       "public/data/outlook-model.json", "research/late/src/level.rs", "research/soon/src/frozen.rs", "research/atlas/src/data.rs", "research/patches/src/lib.rs",
                       "research/Cargo.toml", "model/src/geometry.rs", "data/history.csv", "data/catalog.csv", "data/confirm-2026.csv", "src/outlook.ts", "src/feed.ts",
                       "src/catalog.ts", "scripts/score_late.mjs", "scripts/score_outlook.mjs", "scripts/setup-makoto.sh"):
            self.assertIn(needed, files)
        self.assertFalse([f for f in files if f.startswith(".") or "/target/" in f or "2026.json" in f])
        for path in (p for p in late.files() if p.suffix == ".rs"):
            for line in path.read_text("utf-8").splitlines():
                self.assertNotRegex(line, r"include_(str|bytes)!")
                if line.startswith("#[path"):
                    self.assertIn(late.name((path.parent / line.split('"')[1]).resolve()), files)
        for line in Path(late.__file__).read_text("utf-8").splitlines():
            if found := re.match(r"    (?:import (\w+)|from (\w+) import \w+)$", line):
                self.assertIn(f"scripts/{found[1] or found[2]}.py", files)

    def test_a_changed_forecast_fails_the_check(self):
        absent = late.ROOT / "absent"
        for changed in ("research/late/2027/shares.json", "research/soon/2027/1.json", "public/data/outlook-maps.bin"):
            with tempfile.TemporaryDirectory() as folder:
                path = Path(folder) / "lock.json"
                path.write_text(json.dumps({"frozen_at": "2026-12-31T00:00:00+00:00", "files": late.digests() | {changed: "0" * 64}}), "utf-8")
                with mock.patch.multiple(late, LOCK=path, RESERVED=absent, RESULT=absent), self.assertRaises(SystemExit) as stop:
                    late.check()
            self.assertIn(changed, str(stop.exception))
            self.assertNotIn("catalog", str(stop.exception))


class Protocol(unittest.TestCase):
    def setUp(self):
        self.protocol = late.read(late.PROTOCOL)

    def test_every_claim_names_a_comparison_that_the_scorer_makes(self):
        text = late.SCORER.read_text("utf-8")
        made = re.findall(r"^  \['(\w+)', '(\w+)'\],$", text[: text.index("export const issued")], re.M)
        self.assertEqual(len(made), 6)
        for h in self.protocol["hypotheses"]:
            for path in h["requires"]:
                self.assertEqual((path[0], path[1], path[2]), ("horizons", {"days": 1}, "contrasts"))
                self.assertIn((path[3]["added"], path[3]["reference"]), made)

    def test_the_parts_run_from_the_first_replaced_day_to_the_end_without_a_gap(self):
        window, source = self.protocol["window"], self.protocol["source"]
        parts = [datetime.fromisoformat(p) for p in source["parts"]]
        self.assertEqual((source["parts"][0], source["parts"][-1]), (window["history_from"][:10], window["end"][:10]))
        self.assertTrue(all(timedelta(0) < b - a <= timedelta(days=31) for a, b in zip(parts, parts[1:])))
        self.assertIn("minmagnitude=4&eventtype=earthquake", source["url"])
        self.assertIn("eventid={id}&includesuperseded=true", source["history"])
        self.assertGreaterEqual(source["seconds_between_requests"], 1.1)

    def test_the_other_tests_score_the_same_year(self):
        other = late.read(confirm_soon_2027.PROTOCOL)
        self.assertEqual([self.protocol["window"][k] for k in ("start", "end")], [other["window"][k] for k in ("start", "end")])
        self.assertEqual((self.protocol["run_from"], self.protocol["score"]), (other["run_from"], other["score"]))


class Listing(unittest.TestCase):
    def test_the_first_version_with_a_magnitude_that_is_no_deletion_counts(self):
        got = late.history("c", answer(version(900, "5.3"), version(700, "5.0"), version(100, None), version(150, ""), version(200, "5", "DELETE"), version(300, "4.9"), version(500)))
        self.assertEqual(got, {"id": "c", "listed": 300, "versions": 7})
        # Other products, such as a ShakeMap, do not count.
        self.assertEqual(late.history("c", answer(version(9000)))["listed"], 9000)

    def test_a_report_without_such_a_version_has_no_time(self):
        for reply in (404, answer(), answer(version(100, None), version(200, "5", "DELETE")), {}, [], {"properties": None}, answer({"indexTime": "soon"}), answer({"status": "UPDATE"})):
            got = late.history("c", reply)
            self.assertIsNone(got["listed"])
            self.assertNotIn(str(DEPTH), json.dumps(got))

    def test_no_report_is_listed_before_it_struck(self):
        row = ["c", "2027-02-01T11:00:00.007Z", "1.5", "-179.25", "5.1"]
        self.assertEqual(late.told(row, ms("2027-02-01T10:59:00Z")), [*row, row[1]])
        self.assertEqual(late.told(row, ms("2027-02-01T11:00:00Z") + 8), [*row, "2027-02-01T11:00:00.008Z"])
        self.assertEqual(late.told(row, None), [*row, row[1]])
        # Times without fractions get the same form.
        self.assertEqual(late.told(["c", "2027-02-01T11:00:00Z", *row[2:]], None)[1], "2027-02-01T11:00:00.000Z")


class Run(unittest.TestCase):
    def test_no_run_before_the_agreed_date(self):
        protocol, absent = late.read(late.PROTOCOL), late.ROOT / "absent"
        self.assertIn("2028-03-01", late.early(protocol, datetime(2028, 2, 29, 23, 59, tzinfo=timezone.utc)))
        self.assertIsNone(late.early(protocol, datetime(2028, 3, 1, tzinfo=timezone.utc)))
        ask = mock.Mock(side_effect=AssertionError("asked"))
        with tempfile.TemporaryDirectory() as folder:
            lock = Path(folder) / "lock"
            lock.write_text(json.dumps({"files": late.digests()}), "utf-8")
            with mock.patch.multiple(late, LOCK=lock, RESERVED=absent, RESULT=absent, CACHE=Path(folder) / "cache", urlopen=ask), \
                    mock.patch.object(confirm_soon_2027, "download", ask), mock.patch.object(late, "datetime", wraps=datetime) as clock:
                clock.now.return_value = datetime(2028, 2, 29, tzinfo=timezone.utc)
                with self.assertRaises(SystemExit) as stop:
                    late.run()
            self.assertIn("2028-03-01", str(stop.exception))
            self.assertFalse((Path(folder) / "cache").exists())
        ask.assert_not_called()

    def test_a_run_needs_a_freeze_and_unchanged_files(self):
        absent = late.ROOT / "absent"
        with mock.patch.multiple(late, LOCK=absent, RESULT=absent), self.assertRaises(SystemExit) as stop:
            late.run()
        self.assertIn("Freeze", str(stop.exception))
        with world() as w, w.around(moved=lambda _: ["research/late/src/level.rs"]), self.assertRaises(SystemExit) as stop:
            late.run()
        self.assertIn("level.rs", str(stop.exception))
        self.assertEqual(w.asked, [])

    def test_depth_is_never_saved_printed_or_kept(self):
        with world({"b": [failure(503), Reply(f'{{"depth": {DEPTH}'.encode()), GOOD["b"]]}) as w, w.around():
            late.run()
            everything = w.everything()
            self.assertEqual(sorted(w.asked), ["a", "b", "b", "b", "c"])
            self.assertEqual(w.paths["RESERVED"].read_text("utf-8").splitlines(),
                             ["id,time,latitude,longitude,mag,listed", "a,2026-09-02T00:00:00.000Z,1.5,-179.25,6,2026-09-02T00:20:00.000Z",
                              "b,2027-02-01T10:00:00.123Z,1.5,-179.25,4.2,2027-02-20T00:00:00.000Z", "c,2027-02-01T11:00:00.000Z,1.5,-179.25,5.1,2027-02-01T11:30:00.000Z"])
            self.assertEqual([set(h) for h in w.kept()], [{"id", "listed", "versions"}] * 3)
            self.assertNotIn(str(DEPTH), everything)
            self.assertNotIn("depth", everything.replace(w.paths["LOCK"].read_text("utf-8"), "").replace((w.folder / "protocol").read_text("utf-8"), "").lower())
            lock = late.read(w.paths["LOCK"])
            self.assertEqual((lock["events"], lock["unread"], lock["reserved_sha256"]), (3, [], late.digest(w.paths["RESERVED"])))
            self.assertEqual([v["verdict"] for v in late.read(w.paths["RESULT"])["protocol"]["verdicts"]], ["pass"] * 3)

    def test_errors_never_repeat_what_usgs_sent(self):
        for bad in (lambda: failure(400), lambda: failure(429), lambda: failure(500), lambda: URLError(f"depth {DEPTH}"), lambda: IncompleteRead(f"depth {DEPTH}".encode()),
                    lambda: Reply(f"depth {DEPTH}".encode())):
            with world({"a": bad, "b": bad, "c": bad}) as w, w.around():
                with self.assertRaises(SystemExit) as stop:
                    late.run()
                self.assertNotIn(str(DEPTH), str(stop.exception) + w.everything())
                self.assertIsInstance(stop.exception.code, str)
                self.assertFalse(w.paths["RESERVED"].exists())

    def test_requests_come_one_at_a_time_and_slow_down_when_asked(self):
        with world({"a": [failure(429), failure(429), GOOD["a"]]}) as w, w.around():
            late.run()
            self.assertEqual([r for r in w.rested if r >= 60], [60, 300])
            self.assertIn("one request every 4.4 s", w.printed.getvalue())
            # Every request waits for the one before, at the new pace.
            self.assertAlmostEqual(max(r for r in w.rested if r < 60), 4.4, 1)

    def test_an_interrupted_download_goes_on_where_it_stopped(self):
        with world({"b": KeyboardInterrupt()}) as w:
            with w.around(), self.assertRaises(KeyboardInterrupt):
                late.run()
            self.assertEqual([h["id"] for h in w.kept()], ["a"])
            # Nothing looks finished.
            self.assertFalse(w.paths["RESERVED"].exists())
            self.assertNotIn("reserved_sha256", late.read(w.paths["LOCK"]))
            # Even a line that was cut off does no harm.
            with (w.paths["CACHE"] / "histories.jsonl").open("a") as stream:
                stream.write('{"id": "b", "lis')
            w.replies = GOOD | {"a": AssertionError("asked again")}
            with w.around():
                late.run()
            self.assertEqual((w.asked, [h["id"] for h in w.kept()]), (["a", "b", "b", "c"], ["a", "b", "c"]))
            # The list of reports was asked for once, in 16 parts.
            self.assertEqual(w.lists, [])
            self.assertTrue(w.paths["RESULT"].exists())

    def test_a_stop_between_the_lock_and_the_table_does_no_harm(self):
        with world() as w:
            with w.around(), mock.patch.object(Path, "replace", autospec=True, side_effect=self.stop_at(w.paths["RESERVED"])), self.assertRaises(KeyboardInterrupt):
                late.run()
            self.assertFalse(w.paths["RESERVED"].exists())
            with w.around():
                late.run()
            self.assertEqual(len(w.asked), 3)
            self.assertTrue(w.paths["RESULT"].exists())
            # A table that is gone is never downloaded again.
            w.paths["RESERVED"].unlink()
            w.paths["RESULT"].unlink()
            lock = late.read(w.paths["LOCK"])
            del lock["result_sha256"]
            w.paths["LOCK"].write_text(json.dumps(lock), "utf-8")
            with w.around(), self.assertRaises(SystemExit) as stop:
                late.run()
            self.assertIn("is gone", str(stop.exception))
            self.assertEqual(len(w.asked), 3)

    @staticmethod
    def stop_at(target, real=Path.replace):
        def replace(self, to):
            if to == target:
                raise KeyboardInterrupt
            return real(self, to)
        return replace

    def test_a_changed_table_or_a_second_scoring_is_refused(self):
        with world() as w, w.around():
            late.run()
            w.issued = None
            for gone in ((), ("RESULT",)):
                for key in gone:
                    w.paths[key].unlink()
                with self.assertRaises(SystemExit) as stop:
                    late.run()
                self.assertIn("already happened", str(stop.exception))
            lock = late.read(w.paths["LOCK"])
            del lock["result_sha256"]
            w.paths["LOCK"].write_text(json.dumps(lock), "utf-8")
            w.paths["RESERVED"].write_text(w.paths["RESERVED"].read_text("utf-8").replace("5.1", "5.2"), "utf-8")
            with self.assertRaises(SystemExit) as stop:
                late.run()
            self.assertIn("differ", str(stop.exception))
            self.assertIsNone(w.issued)

    def test_a_run_makes_its_own_forecasts_from_the_frozen_files(self):
        with world() as w, w.around():
            (w.paths["CACHE"] / "rehearsal").mkdir(parents=True)
            (w.paths["CACHE"] / "rehearsal" / "about.json").write_text("{}", "utf-8")
            late.run()
            soon, earlier, shares, ledger, replace, window, events, out = w.issued
            self.assertEqual((soon, earlier, shares, ledger), (late.SOON / "2027", late.NEXT / "2027", late.SHARES, late.LEDGER))
            self.assertEqual((replace, window, events), ("2026-09-01", ("2027-01-01", "2028-01-01"), w.paths["RESERVED"]))
            self.assertNotIn(w.paths["CACHE"], (out, *out.parents))
            self.assertFalse(out.exists())

    def test_one_report_with_only_errors_counts_as_unread_and_a_silent_service_stops_the_run(self):
        with world({"b": lambda: failure(500)}) as w, w.around():
            with mock.patch.object(late, "UNREAD", 0.5):
                late.run()
            self.assertEqual([(h["id"], h["listed"] is None) for h in w.kept()], [("a", False), ("c", False), ("b", True)])
            self.assertEqual(late.read(w.paths["LOCK"])["unread"], ["b"])
            self.assertIn("b,2027-02-01T10:00:00.123Z,1.5,-179.25,4.2,2027-02-01T10:00:00.123Z", w.paths["RESERVED"].read_text("utf-8"))
        with world({"b": lambda: failure(500), "c": lambda: failure(500)}) as w, w.around():
            with self.assertRaises(SystemExit) as stop:
                late.run()
            self.assertIn("does not answer", str(stop.exception))
            self.assertEqual([h["id"] for h in w.kept()], ["a"])

    def test_a_service_without_earlier_versions_stops_the_run(self):
        one = {str(k): {"id": str(k), "listed": 1, "versions": 1} for k in range(200)}
        self.assertTrue(late.changed_service(one))
        self.assertFalse(late.changed_service(dict(list(one.items())[:199])))
        self.assertFalse(late.changed_service(one | {str(k): {"id": str(k), "listed": 1, "versions": 3} for k in range(100, 200)}))


class Verdict(unittest.TestCase):
    def rows(self, n, big, days=0.01):
        at = datetime(2027, 3, 1, tzinfo=timezone.utc)
        return [{"id": str(k), "time": late.stamp(at), "listed": late.stamp(at + timedelta(days=days)), "mag": "5.0" if k < big else "4.1"} for k in range(n)]

    def test_more_than_one_in_a_hundred_unread_allows_no_verdict(self):
        rows = self.rows(1000, 200)
        self.assertIsNone(late.unfit(rows, {str(k) for k in range(990, 1000)}))
        self.assertIn("11 of 1000", late.unfit(rows, {str(k) for k in range(989, 1000)}))
        # Those of M5 and above count for themselves.
        self.assertIsNone(late.unfit(rows, {"0", "1"}))
        self.assertIn("3 of 200", late.unfit(rows, {"0", "1", "2"}))

    def test_listing_times_that_were_all_made_anew_allow_no_verdict(self):
        self.assertIn("again", late.unfit(self.rows(100, 50, days=200), set()))

    def test_the_scores_are_written_without_verdicts(self):
        with world({"b": Reply(b"", 204)}) as w, w.around():
            late.run()
            result = late.read(w.paths["RESULT"])
            self.assertEqual((result["protocol"]["unread"], "verdicts" in result["protocol"]), (1, False))
            self.assertIn("1 of 3", result["protocol"]["no_verdict"])
            self.assertEqual(result["horizons"][0]["days"], 1)
            self.assertIn("No verdict", w.printed.getvalue())
            with mock.patch.object(late, "REHEARSAL", w.folder / "absent"):
                late.check()
            # The result is part of what the check guards.
            w.paths["RESULT"].write_text(json.dumps(result), "utf-8")
            with mock.patch.object(late, "REHEARSAL", w.folder / "absent"), self.assertRaises(AssertionError):
                late.check()


class Rehearsal(unittest.TestCase):
    def test_the_command_names_every_input_in_the_agreed_order(self):
        calls = []
        with tempfile.TemporaryDirectory() as folder, mock.patch.object(late.subprocess, "run", side_effect=lambda c, **_: calls.append(c)):
            out = Path(folder) / "out"
            late.issue(Path("soon"), Path("next"), Path("shares"), Path("ledger"), "2025-09-01", ("2026-01-01", "2026-12-22"), Path("events"), out)
        self.assertEqual(calls[1], [str(late.LATE / "target/release/issue"), "soon", "next", "shares", "ledger", "2025-09-01", "2026-01-01", "2026-12-22", "events", str(out)])

    def test_the_older_table_stops_where_the_new_one_begins(self):
        with tempfile.TemporaryDirectory() as folder:
            out, events = Path(folder) / "older.csv", Path(folder) / "events.csv"
            start = late.moment("2025-09-01T00:00:00Z")
            late.write(events, [])
            late.before(start, events, out)
            rows = late.table(out)
            self.assertEqual(list(rows[0]), ["id", "time", "latitude", "longitude", "mag"])
            last = max(rows, key=lambda r: r["time"])
            self.assertTrue("2025-08-25" < last["time"] < "2025-09-01")
            # The last one now has a time after the cut, so the old row goes.
            late.write(events, [[last["id"], "2025-09-01T00:00:01.000Z", "0", "0", "5", "2025-09-01T00:00:01.000Z"]])
            late.before(start, events, out)
            self.assertEqual(late.table(out), [r for r in rows if r != last])

    def test_only_whole_forecasts_can_be_scored_again(self):
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder)
            self.assertFalse(late.finished(path, 2))
            (path / "about.json").write_text(json.dumps({"starts": [1, 2], "cells": 3}), "utf-8")
            for arm in ("aware", "unchanged", "large", "complete"):
                (path / f"{arm}.bin").write_bytes(bytes(24))
            self.assertTrue(late.finished(path, 2))
            self.assertFalse(late.finished(path, 3))
            (path / "large.bin").write_bytes(bytes(20))
            self.assertFalse(late.finished(path, 2))


class Promptness(unittest.TestCase):
    def test_reports_are_set_against_the_share_for_their_size_place_and_time(self):
        curve = lambda v: [[0, v, 1]] * 3 + [[0, 1, 1]]
        shares = {"ages_days": [0.5, 1, 2], "classes": [[4, 4.45], [4.45, 4.75], [4.75, 4.95], [4.95, 99]],
                  "regions": {"west": {"boxes": [[-90, 90, -180, 0]]}, "east": {"boxes": [[-90, 90, 0, 180]]}},
                  "share": {"west": curve(0.2), "east": curve(0.4)}, "after_large": {"west": curve(0), "east": curve(0)}, "after_large_later": {"west": curve(0.1), "east": curve(0.1)},
                  "after_large_rule": {"least_mag": 5.95, "km": 300, "to_days": 1 / 24}, "after_large_later_rule": {"least_mag": 5.95, "km": 300, "to_days": 0.25}}

        def row(hour, lat, lon, mag, wait, key="x"):
            at = datetime(2027, 1, 1, tzinfo=timezone.utc) + timedelta(hours=hour)
            return {"id": key, "time": late.stamp(at), "latitude": str(lat), "longitude": str(lon), "mag": str(mag), "listed": late.stamp(at + timedelta(days=wait))}
        rows = [row(-0.5, 0, 179.9, 6, 0), row(0, 0, -179.9, 4, 3), row(0.5, 0, 181, 4.4, 1), row(2, 0, -10, 4, 0.1), row(3, 0, 10, 4, 5), row(8, 0, -179.9, 4, 5), row(9, 0, 1, 4, 0, "no")]
        window = [datetime(2027, 1, d, tzinfo=timezone.utc) for d in (1, 2)]
        got = late.promptness(rows, shares, *window, {"no"})
        # In turn: within an hour, exactly an hour after, far off twice and nine hours after.
        self.assertEqual(got[0], {"from_magnitude": 4, "reports": 5, "listed_within_a_day": 0.4, "expected": round((0 + 0 + 0.2 + 0.4 + 0.2) / 5, 4)})
        self.assertEqual([g["reports"] for g in got], [5, 0, 0, 0])

    def test_the_real_table_reads_in_the_same_way(self):
        rows = [{"id": "x", "time": "2027-01-01T00:00:00.000Z", "latitude": "38", "longitude": "142", "mag": "5", "listed": "2027-01-01T00:10:00.000Z"}]
        got = late.promptness(rows, late.read(late.SHARES), late.moment("2027-01-01T00:00:00Z"), late.moment("2027-01-02T00:00:00Z"))
        self.assertTrue(0.9 < got[3]["expected"] < 1)


if __name__ == "__main__":
    unittest.main()
