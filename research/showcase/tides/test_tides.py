"""Clock, conditioning, support, selection, and held-out preprocessing tests."""
from types import SimpleNamespace
import json
import re
from xml.etree import ElementTree

import view
import unittest

import numpy as np

import circular as ci
import common as cm
import intensity as fit
from panel import HERE, STORE, dd, digest, clock, links, load, month_grid, pairs
import selection as se


class TimingTests(unittest.TestCase):
    def test_month_wrap_leap_days_censoring_and_archive_limit(self):
        times = np.array([np.datetime64(s, 'D').astype(int) + .95 for s in
                          ('1990-01-08', '1999-02-22', '2000-02-29', '2025-12-31')])
        trials, days, ok = month_grid(times)
        np.testing.assert_array_equal(days, [31, 28, 29, 31])
        np.testing.assert_array_equal(ok.sum(1), [192, 224, 232, 248])
        np.testing.assert_allclose(trials[:, 0], times)
        for i, n in enumerate(days):
            self.assertEqual(len(np.unique(trials[i, :8*n])), n*8)
        z = clock(trials)
        np.testing.assert_allclose(z[:, 8, 1], z[:, 0, 1], atol=1.e-9)
        with self.assertRaises(ValueError):
            clock(np.array([dd.m.com.END]))

    def test_neighbor_closed_week_open_ten_minutes_dateline_and_self(self):
        point = SimpleNamespace(time=np.array([100.]), lat=np.zeros(1), lon=np.array([179.9]),
                                depth=np.array([100.]), trial=np.array([[100., 101.]]))
        def hit(lag, depth=125.):
            catalog = np.array([[100.-lag, 0., -179.9, depth, 4.]])
            return links(point, catalog, 10/1440., 50., 25.)[0][0]
        self.assertTrue(hit(7.)[0])
        self.assertFalse(hit(7.01)[0])
        self.assertFalse(hit(1., 125.01)[0])
        self.assertFalse(hit(10/1440.)[0])
        self.assertTrue(hit(11/1440.)[0])
        self.assertFalse(hit(0.).any())

    def test_phase_rotation_wrap_zero_amplitude_and_two_peaks(self):
        u = np.exp(1j*np.deg2rad(179))
        v = np.exp(-1j*np.deg2rad(179))
        d = ci.change(np.full(30, .7*u), np.full(30, .4*v), True)
        self.assertAlmostEqual(d["rotation_hours"], 2/ci.RATE)
        self.assertAlmostEqual(d["delta_cos"], d["strength_term"]+d["direction_term"])
        self.assertEqual(set(ci.peaks(np.array([1., -1.]), np.ones(2))), {0, -180})
        with self.assertRaises(ValueError):
            cm.waves(np.zeros((2, 1, 2), complex))

    def test_rate_sign_interference_and_dependence(self):
        x = SimpleNamespace(clock=np.array([[[1j, 1.], [-1., 1.]]]),
                            response=np.array([[1.e3, 1.e3]]),
                            shear=np.array([[-1., 0.]]), neighbor=np.zeros((1, 2)))
        fields, delta = fit.columns(x, False)
        np.testing.assert_allclose(fields["rate_kpa_per_hour"], [[-np.deg2rad(ci.RATE), 0.]])
        np.testing.assert_allclose(fields["envelope_kpa"], [[np.sqrt(2), 0.]])
        np.testing.assert_allclose(fields["interference_kpa2"], [[0., -2.]])
        self.assertGreater(fields["shear_direction"][0, 1], 0.)
        self.assertTrue(delta.real[0, 1] < 0.)

    def test_weight_sharing_and_absent_cells(self):
        x = SimpleNamespace(weight=np.array([.2, .8]), cell=np.array([0, 0, 1, 1]),
                            era=np.zeros(4, int))
        out = ci.balance(x, np.array([[1., 1., 0., 1.], [0., 0., 1., 1.]]))
        np.testing.assert_allclose(out, [[.1, .1, 0., .8], [0., 0., .4, .4]])
        values, supported = ci.pair(np.array([[[.1], [.5]], [[np.nan], [.5]],
                                              [[np.nan], [np.nan]]]), x.weight)
        np.testing.assert_allclose(values[:, 0], [.42, .5, np.nan])
        np.testing.assert_array_equal(supported.sum(1), [2, 1, 0])
        stat, _ = ci.direction(np.ones(2), np.ones((10, 2)), np.array([1993, 1995]))
        self.assertFalse(stat["direction_resolved"])

    def test_leave_slab_buffer_sequence_and_preprocessing(self):
        x = SimpleNamespace(slab=np.array(["a", "b", "b", "b", "b", "b"]),
                            family=np.array([0, 1, 0, 3, 4, 5]),
                            up=pairs.frame(np.zeros(6), np.array([179., -179., -20., -15., -10., 5.]))[:, 0])
        key, train, test = next(fit.partitions(x, False))
        self.assertEqual(key, "a")
        np.testing.assert_array_equal(train, [False, False, False, True, True, True])
        feature = np.array([[.5, .2, 1.], [4., .5, 1.], [1., 2., 3.], [1., 0., 1.],
                            [1., .75, 1.], [.5, 0., 1.]])
        valid = np.ones_like(feature, bool)
        before = fit.prepare({"a": feature}, valid)
        beta, scale, _ = fit.fit(before, train)
        self.assertGreater(beta[0], 0.)
        np.testing.assert_allclose(fit.score(before, test, np.zeros(1)), 0.)
        feature[~train] = np.array([42., 1.e5, -3000.])
        valid[~train, 2] = False
        after = fit.prepare({"a": feature}, valid)
        altered, scale2, _ = fit.fit(after, train)
        np.testing.assert_array_equal(scale, scale2)
        np.testing.assert_array_equal(beta, altered)
        self.assertNotEqual(fit.score(before, test, beta)[0], fit.score(after, test, beta)[0])

    def test_calibration_drops_constant_or_unsupported_designs(self):
        n = np.array([[0., 2., 1.], [1., np.nan, 1.], [-1., np.nan, 1.]])
        _, z, top = se.calibrate(n)
        self.assertTrue(np.isnan(z[:, 1:]).all())
        np.testing.assert_allclose(top, [0., 1., 1.])
        self.assertEqual(se.tail(1., top), .75)
        self.assertIsNone(se.tail(np.nan, top))

    def test_injected_effect_and_clock_eligibility(self):
        x = SimpleNamespace(era=np.array([2]), neighbor=np.array([[1, 1, 1]], bool),
                            ok=np.array([[1, 1, 0]], bool), time=np.zeros(1))
        phase = {0: (np.array([[1., -1., -1.]]), np.array([[-1., -1., -1.]]))}
        indices = se.synthetic(x, phase, np.random.default_rng(1), 2000, 2.)
        self.assertGreater((indices == 1).mean(), .95)
        self.assertFalse((indices == 2).any())

    def test_replay_and_plan_lock(self):
        self.assertEqual(digest(HERE / "PLAN.md"), (HERE / "PLAN.sha256").read_text().split()[0])
        d = json.loads((HERE / "results/circular.json").read_text())
        self.assertAlmostEqual(d["sensitivity"]["margin_10"]["north"]["cos"]["estimate"], .0589, places=4)
        delta = d["circles"]["local"]["opposing"]["changes"]["0-2"]
        self.assertAlmostEqual(delta["rotation_hours"], .2348479065473224)
        self.assertFalse(delta["rotation_resolved"])
        s = json.loads((HERE / "results/selection.json").read_text())
        self.assertEqual(s["calendar"]["tested"], (13*2 + 2)*4*3)
        self.assertGreaterEqual(s["calendar"]["tail"], s["calendar"]["rows"][s["calendar"]["winner"]]["fixed_tail"])

    def test_paired_gain_partition_and_frozen_decision(self):
        for label, n in (("original", 272), ("external", 1630)):
            fits = json.loads((HERE / f"results/{label}.json").read_text())
            for group, models in fits.items():
                for model in models.values():
                    rows = model["vs_uniform"]["n"]
                    self.assertEqual(rows + model["unsupported"], n)
                    self.assertEqual(sum(v["test"] for v in model["folds"].values()), rows)
                    for fold in model["folds"].values():
                        self.assertEqual(fold["test"]+fold["train"]+fold["purged"], rows)
                    if "vs_neighbor" in model:
                        base = models.get("neighbor", fits["0_0"]["neighbor"])
                        diff = model["vs_uniform"]["gain"]-base["vs_uniform"]["gain"]
                        self.assertAlmostEqual(diff, model["vs_neighbor"]["gain"])
                        for key in ("regions", "years", "neighbor", "opposing"):
                            parts = model["vs_neighbor"][key].values()
                            self.assertAlmostEqual(sum(q["n"]*q["gain"] for q in parts)/rows, diff)
            if label == "external":
                d = fit.verdict(fits)
                self.assertEqual(d, json.loads((HERE / "results/verdict.json").read_text()))
                self.assertFalse(d["passes"])
                self.assertEqual(d["positive_slabs"], 2)

    def test_link_targets_generated_page_and_svg(self):
        for source in HERE.glob("*.md"):
            for target in re.findall(r"\]\(([^)]+)\)", source.read_text()):
                if not target.startswith("https://"):
                    file, _, anchor = target.partition("#")
                    path = HERE / file
                    self.assertTrue(path.exists(), f"missing link {target}")
                    if anchor:
                        self.assertIn("## "+anchor.replace("-", " "), path.read_text().lower())
        page, svg = view.build()
        self.assertEqual(page, (HERE / "viewer.html").read_text())
        self.assertEqual(svg, (HERE / "sensitivity.svg").read_text())
        self.assertNotIn("__SUMMARY__", page)
        self.assertNotIn("fetch(", page)
        self.assertNotIn(" src=", page)
        ElementTree.fromstring(svg)
        data = view.inputs()
        self.assertEqual(len(data["cases"]), 7)
        self.assertEqual(data["gaps"][2]["n"], 71)
        self.assertEqual(data["samples"]["external"][1][0], 25)

    @unittest.skipUnless((STORE / "panel.npz").exists(), "prepare archived inputs with panel.py")
    def test_actual_eligible_times_and_disjoint_masks(self):
        panel = load()
        self.assertEqual(panel.ok.sum(), 450654)
        self.assertTrue(panel.ok[:, 0].all())
        self.assertFalse((panel.original & panel.external).any())
        self.assertEqual((panel.cases & panel.original).sum(), 7)
        self.assertEqual((panel.cases & panel.external).sum(), 27)
        self.assertEqual((panel.cases & panel.local).sum(), 5)
        self.assertEqual((panel.cases & panel.external & (panel.cos < 0.)).sum(), 13)


if __name__ == "__main__":
    unittest.main()
