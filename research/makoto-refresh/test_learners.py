"""Inputs that ignore the future, and fits that repeat exactly."""

import json
import unittest
from unittest import mock

import numpy as np

import events as ev
import learners as le
import physics as ph
import rows
import score


def built(block):
    kept = {}
    with mock.patch.object(ev, "block", lambda y: block), mock.patch.object(ev, "write", lambda path, **v: kept.update(v)):
        rows.build(2010, "prompt")
    return kept


class Inputs(unittest.TestCase):
    def test_deleting_later_reports_changes_no_earlier_row(self):
        b = ev.block(2010)
        full = built(b)
        # The day of the 2011 Tohoku earthquake, 05:46 UTC, cut at 12:00.
        cut = ev.a.daynum(2011, 3, 11) + 0.5
        t = b["prompt_trig"].copy()
        t[t[:, 0] >= cut, 5] = 1e9
        part = built(b | {"prompt_trig": t})
        # Bins that start by the cut. A report used there came before it.
        early = lambda r: r["day"] + r["hour"] / 24 <= cut + 1e-9
        for k in ("x", "rate", "day", "cell", "hour"):
            np.testing.assert_array_equal(full[k][early(full)], part[k][early(part)])
        self.assertGreater(len(full["rate"]), len(part["rate"]))

    def test_the_sample_keeps_events_and_expected_counts(self):
        r = rows.load(2006, "prompt")
        s = rows.sample(r)
        self.assertEqual(s["n"].sum(), r["n"].sum())
        self.assertAlmostEqual(s["rate"].sum() / r["rate"].sum(), 1, places=6)
        mean = [q["rate"] @ q["x"] / q["rate"].sum() for q in (r, s)]
        np.testing.assert_allclose(*mean, atol=0.02)

    def test_regional_record_reads_earlier_blocks_only(self):
        first = rows.load(2004, "prompt")
        self.assertTrue((first["x"][:, -1] == 0).all())


class Fits(unittest.TestCase):
    def test_a_refit_repeats_the_saved_model(self):
        for y in (2008, 2014):
            saved = json.loads(le.modelpath(y, "prompt").read_text())
            self.assertEqual(json.loads(json.dumps(le.train(y, "prompt"))), saved)

    def test_physics_repeats(self):
        fit = ph.fit(range(2000, 2008, 2), "prompt")
        self.assertEqual(json.loads(json.dumps(fit)), ph.model(2008, "prompt"))

    def test_the_cap_holds(self):
        up = le.factor(np.array([-9.0, 0.0, 0.4, 9.0]), 1.0)
        np.testing.assert_allclose(up, np.exp([-1, 0, 0.4, 1]))

    def test_unmatched_events_keep_the_physics(self):
        r = rows.load(2004, "prompt")
        at = score.match(r, r["day"][:5], r["cell"][:5], r["hour"][:5])
        self.assertEqual(at.tolist(), [0, 1, 2, 3, 4])
        self.assertEqual(score.match(r, r["day"][:1], r["cell"][:1], np.array([0])).tolist(), [-1])


if __name__ == "__main__":
    unittest.main()
