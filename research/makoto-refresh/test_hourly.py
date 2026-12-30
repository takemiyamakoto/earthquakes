"""Clocks, geometry and leaks."""

import unittest

import numpy as np

import events as ev
import hourly
import physics as ph


class Clock(unittest.TestCase):
    def test_a_report_never_informs_its_own_hour(self):
        for mode in ev.MODES:
            b = ev.block(2010)
            e, i, _, bin0 = ph.causes(b, mode)
            t = b[f"{mode}_trig"]
            start = np.floor(b["e_time"][e]) + b["e_hour"][e] / 24
            self.assertTrue((t[i, 5] < start).all())
            self.assertTrue((t[i, 0] < b["e_time"][e]).all())
            self.assertTrue((np.floor(t[i, 0]) == np.floor(b["e_time"][e])).all())
            self.assertGreater(bin0.min(), 0)

    def test_on_the_hour_and_slower_updates(self):
        use = np.array([0, 1 / 24, 1.01 / 24, 5.5 / 24, 6 / 24, 23.5 / 24])
        self.assertEqual(ev.first_hour(use, 0).tolist(), [1, 2, 2, 6, 7, 24])
        self.assertEqual(ev.first_hour(use, 0, 6).tolist(), [6, 6, 6, 6, 12, 24])

    def test_prompt_reports_wait_an_hour_and_are_perturbed(self):
        x, y = ev.reports("ideal"), ev.reports("prompt")
        self.assertGreaterEqual(y[:, 4].min(), 5 - 1e-9)
        np.testing.assert_allclose(y[:, 5] - y[:, 0], 1 / 24)
        same = np.isin(x[:, 0], y[:, 0])
        self.assertTrue(same.sum() >= len(y))


class Geometry(unittest.TestCase):
    def test_cells_tile_and_hold_their_centers(self):
        lat, lon, wide, high = ev.cells()
        np.testing.assert_array_equal(ev.cell(lat, lon), np.arange(ev.N))
        np.testing.assert_allclose(4 * wide * high, ev.AREA)

    def test_mass_sums_to_nearly_one_across_the_date_line(self):
        for lat, lon in ((0.0, 179.99), (-20.0, -179.99), (55.0, 10.0)):
            i, c = ev.nearby(np.array([lat]), np.array([lon]), [1500.0])
            box = ev.offsets(np.full(len(c), lat), np.full(len(c), lon), c)
            total = ev.mass(box, np.full(len(c), 100.0)).sum()
            self.assertAlmostEqual(total, 1 - 10 / np.hypot(10, 1500), delta=0.004)

    def test_omori_matches_a_sum(self):
        for p in (0.9, 1.0, 1.2):
            x = (np.arange(200000) + 0.5) / 200000
            self.assertAlmostEqual(ph.omori(1.0, 0.01, p), ((x + 0.01) ** -p).mean(), places=5)


class Rates(unittest.TestCase):
    def test_hours_share_the_midnight_count(self):
        b = ev.block(2010)
        s = ph.shares(b["base"][:5000], b["total"][:5000], b["hours"][:5000], 30.0)
        np.testing.assert_allclose(s.sum(1), 1, atol=2e-6)
        self.assertGreater(s.min(), 0)

    def test_later_reports_change_nothing_earlier(self):
        """Delete every report after a moment. Earlier rates must not move."""
        for mode in ev.MODES:
            b, fit = ev.block(2010), ph.model(2010, mode)
            before, _ = hourly.updated(b, mode, fit)
            for cut in np.quantile(b["e_time"], [0.2, 0.5, 0.9]):
                t = b[f"{mode}_trig"].copy()
                t[t[:, 0] > cut, 5] = 1e9
                after, _ = hourly.updated(b | {f"{mode}_trig": t}, mode, fit)
                old = b["e_time"] <= cut
                np.testing.assert_array_equal(before[old], after[old])
                self.assertTrue((before[~old] != after[~old]).any())

    def test_exposure_matches_brute_force(self):
        b, fit = ev.block(2010), ph.model(2010, "prompt")
        v = np.array(fit["v"])
        got = hourly.exposure(b, "prompt", v)
        t, want = b["prompt_trig"], 0.0
        for j in range(0, len(t), 97):
            ids = b["spots"][b["prompt_spot"][b["prompt_i"] == j]] % ev.N
            box = ev.offsets(np.full(len(ids), t[j, 1]), np.full(len(ids), t[j, 2]), ids)
            day = np.floor(t[j, 0])
            share = ev.mass(box, np.full(len(ids), ph.scale2(t[j, 4], v))).sum()
            for k in range(ev.HOURS):
                if day + k / 24 > t[j, 5] + 1e-9:
                    x = day + k / 24 - t[j, 0]
                    c = np.exp(v[2])
                    want += ph.yields(t[j, 4], v) * share * (ph.omori(x + 1 / 24, c, v[3]) - ph.omori(x, c, v[3]))
        some = t.copy()
        some[np.arange(len(t)) % 97 != 0, 5] = 1e9
        got = hourly.exposure(b | {"prompt_trig": some}, "prompt", v)
        self.assertAlmostEqual(got.sum(), want, places=8)


if __name__ == "__main__":
    unittest.main()
