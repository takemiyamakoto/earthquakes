"""The new code repeats the locked scores and cannot see later versions."""

import json
import unittest

import numpy as np

import arrivals as ar
import judge
from arrivals import FROM, HOURS, MAG, TO, ev, score

DAY = 20500


def version(hour, mag, source="us", weight=100, status="UPDATE", lat=1.0):
    return (DAY + hour / 24, (source, "a"), status, weight, mag, (lat, 2.0, 10.0))


class Spells(unittest.TestCase):
    def at(self, *listed, least=5.0):
        return [(s[FROM], s[TO], s[MAG]) for s in ar.spells(DAY + 0.01, list(listed), least)]

    def test_a_report_is_read_from_the_next_full_hour(self):
        self.assertEqual(self.at(version(1.2, 5.5)), [(2, 24, 5.5)])

    def test_one_indexed_on_the_hour_waits_for_the_next(self):
        self.assertEqual(self.at(version(3, 5.5)), [(4, 24, 5.5)])

    def test_a_revision_ends_the_earlier_values(self):
        self.assertEqual(self.at(version(1.2, 5.5), version(6.5, 5.9)), [(2, 7, 5.5), (7, 24, 5.9)])

    def test_a_revision_below_the_threshold_ends_the_report(self):
        self.assertEqual(self.at(version(1.2, 5.0), version(6.5, 4.9)), [(2, 7, 5.0)])
        self.assertEqual(self.at(version(1.2, 4.9), version(6.5, 5.0)), [(7, 24, 5.0)])

    def test_the_heavier_source_wins_and_withdrawals_count(self):
        pt, us = version(0.5, 6.1, "pt", 6), version(1.5, 5.8)
        self.assertEqual(self.at(pt, us, version(2.5, 6.2, "pt", 6)), [(1, 2, 6.1), (2, 24, 5.8)])
        gone = version(4.5, None, status="DELETE")
        self.assertEqual(self.at(us, gone), [(2, 5, 5.8)])

    def test_reports_after_the_day_are_left_to_the_next_midnight(self):
        self.assertEqual(self.at(version(30, 6.0)), [])


class Repeats(unittest.TestCase):
    def test_simulated_arrivals_return_the_locked_scores(self):
        for mode in ev.MODES:
            got = ar.run(ar.simulated(mode), mode)
            with np.load(score.path(2026, mode)) as z:
                np.testing.assert_allclose(got["gain"], z["gain"][:4], rtol=1e-9, atol=1e-9)
                np.testing.assert_allclose(got["extra"], z["extra"][:4], rtol=1e-9, atol=1e-9)
                np.testing.assert_array_equal(got["inside"], z["inside"])
            told = json.loads((ev.OUT / "extension.json").read_text())[mode]
            mine = judge.summary(got)
            self.assertEqual(mine["events"], told["events"])
            for pair, v in mine["pairs"].items():
                self.assertAlmostEqual(v["gain"], told["pairs"][pair]["gain"], places=9)
                self.assertAlmostEqual(v["without_busiest"], told["pairs"][pair]["without_busiest"], places=9)
                np.testing.assert_allclose(v["region_quarter"], told["pairs"][pair]["region_quarter"], atol=1e-9)


class Clock(unittest.TestCase):
    @unittest.skipUnless(ar.collect.KEPT.exists(), "needs the collected histories")
    def test_deleting_later_versions_changes_no_earlier_rate(self):
        # Noon on the day of the largest earthquake with a history before its evening.
        ids, x = ar.table()
        known = ar.histories()
        have = [j for j, k in enumerate(ids) if k in known and x[j, 0] % 1 < 0.4]
        cut = np.floor(x[max(have, key=lambda j: x[j, 4]), 0]) + 0.5
        full, part = (ar.run(ar.recorded(5.0, before)[0], "prompt") for before in (np.inf, cut))
        early = full["e_day"] + full["e_hour"] / HOURS <= cut + 1e-9
        # Sums over fewer reports may round differently in the last digit.
        np.testing.assert_allclose(full["gain"][:, early], part["gain"][:, early], rtol=1e-12, atol=1e-12)
        self.assertGreater(np.count_nonzero(full["gain"] != part["gain"]), 0)


if __name__ == "__main__":
    unittest.main()
