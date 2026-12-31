"""Listing times never precede an earthquake, repeat exactly, and ignore what came later."""

import json
import unittest
from functools import cache

import numpy as np

import delays as dl
import sample

RNG = np.random.default_rng(5)


@cache
def base():
    t = dl.table()
    return t, dl.sources(t), dl.sources(t, largest=True)


@cache
def drawn(seed):
    t, _, every = base()
    return dl.draw(t, every, seed)


def forget(t):
    """The same reports as if none had a history, and so early that none was cut short."""
    return t | dict(wait=np.full(len(t["wait"]), np.nan))


class Dates(unittest.TestCase):
    def test_nothing_after_21_december_2026_is_asked_or_kept(self):
        for late in ("2026-12-22T00:00:00.000Z", "2027-01-01", "2027-06-01T00:00:00+00:00"):
            self.assertRaises(ValueError, sample.allowed, late)
        answer = dict(properties=dict(time=dl.when("2027-01-02"), products={}, mag=5, status="x"))
        self.assertRaises(ValueError, sample.history, "us0", lambda **_: answer)
        self.assertLess(base()[0]["time"].max(), dl.when("2026-12-22"))

    def test_no_depth_is_kept(self):
        self.assertNotIn("depth", sample.FIELDS)
        for path in (sample.KEPT, sample.PROBE):
            self.assertNotIn('"depth"', path.read_text())


class Real(unittest.TestCase):
    def test_no_report_is_listed_before_its_earthquake(self):
        t, _, _ = base()
        known, _ = dl.histories()
        for seed in dl.SEEDS:
            self.assertGreaterEqual(np.nanmin(drawn(seed)), 0)
            self.assertTrue((dl.told(t, drawn(seed), known) >= t["time"]).all())

    def test_real_histories_come_back_exactly(self):
        t, _, _ = base()
        known, _ = dl.histories()
        at = dict(zip(t["id"].tolist(), dl.told(t, drawn(1), known).tolist()))
        time = dict(zip(t["id"].tolist(), t["time"].tolist()))
        for k, v in known.items():
            self.assertEqual(at[k], max(v, time[k]))
        with dl.ARRIVALS.open() as f:
            for r in dl.csv.DictReader(f):
                self.assertLess(abs(at[r["id"]] - max(dl.when(r["first_indexed"]), time[r["id"]])), 1000)

    def test_the_saved_tables_are_these(self):
        t, _, _ = base()
        known, _ = dl.histories()
        for seed in dl.SEEDS:
            rows = [r.split(",") for r in (dl.TMP / f"listed-{seed}.csv").read_text().split()[1:]]
            self.assertEqual([r[0] for r in rows], t["id"].tolist())
            self.assertEqual([r[1] for r in rows], dl.stamps(dl.told(t, drawn(seed), known)))


class Draws(unittest.TestCase):
    def test_a_seed_repeats_and_another_differs(self):
        t, _, every = base()
        w = np.arange(0, len(t["id"]), 40)
        some = dl.pick(t, w)
        a = dl.draw(some, every, 1)
        np.testing.assert_array_equal(a, dl.draw(some, every, 1))
        np.testing.assert_array_equal(a, drawn(1)[w])
        self.assertGreater(np.mean(a != drawn(2)[w]), 0.5)

    def test_later_earthquakes_change_no_earlier_draw(self):
        _, _, every = base()
        r, cut = dl.reports(), dl.when("2011-03-11T06:00:00")
        early, late = np.flatnonzero(r["time"] < cut), np.flatnonzero(r["time"] >= cut)
        keep = np.sort(np.concatenate((early, RNG.choice(late, len(late) // 2, replace=False))))
        other = {k: v[keep].copy() for k, v in r.items()}
        after = other["time"] >= cut
        other["mag"][after] = RNG.choice([4.0, 5.0, 7.5, 9.0], after.sum())
        other["lat"][after] = RNG.uniform(-80, 80, after.sum())
        got = dl.draw(forget(dl.table(other)), every, 1)
        np.testing.assert_array_equal(got[~after], dl.draw(forget(dl.table(r)), every, 1)[early])

    def test_draws_look_like_the_real_ones(self):
        _, s, every = base()
        for seed in dl.SEEDS:
            x = dl.draw(forget(s), every, seed)
            for c in range(len(dl.CLASSES)):
                w = s["cls"] == c
                for age in dl.SHOWN.values():
                    a, b = (s["wait"][w] <= age).mean(), (x[w] <= age).mean()
                    self.assertLess(abs(a - b), 3.5 * np.sqrt(2 * max(a * (1 - a), 1e-3) / w.sum()), (seed, c, age, a, b))

    def test_a_catalog_loaded_years_later_is_not_known_before(self):
        t, s, _ = base()
        known, _ = dl.histories()
        real = [v for k, v in known.items() if k.startswith(sample.LOADED)]
        self.assertGreater(len(real), 4)
        self.assertGreaterEqual(dl.told(t, drawn(1), known)[t["loaded"]].min(), min(real))
        self.assertLess(s["wait"].max(), 120)
        self.assertLessEqual(np.max(drawn(1)[~t["loaded"]]), s["wait"].max())

    def test_the_largest_are_late_as_rarely_as_the_real_ones(self):
        t, _, every = base()
        top = len(dl.FINE) - 1
        bound = every["wait"][every["fine"] == top].max()
        for seed in dl.SEEDS:
            x, need = drawn(seed), np.isnan(t["wait"]) & ~t["loaded"]
            self.assertLessEqual(x[need & (t["fine"] == top)].max(), bound)
            for hidden in (0, 1, 2):
                w, real = need & (t["fine"] >= top - 1) & (t["behind"] == hidden), (every["fine"] >= top - 1) & (every["behind"] == hidden)
                a, b = (every["wait"][real] > dl.LATE).mean(), (x[w] > dl.LATE).mean()
                q = (a * real.sum() + b * w.sum()) / (real.sum() + w.sum())
                self.assertLess(abs(a - b), 3 * np.sqrt(max(q * (1 - q), 1e-3) * (1 / real.sum() + 1 / w.sum())), (seed, hidden, a, b))


class Shares(unittest.TestCase):
    def test_tables_rise_with_age_and_have_the_agreed_shape(self):
        for name in ("2000", "2021", "2026", "wrong"):
            x = json.loads((dl.TMP / f"shares-{name}.json").read_text())
            for key in ("share", "after_large", "after_large_later"):
                v = np.array([x[key][k] for k in x["regions"]])
                self.assertEqual(v.shape, (len(dl.NAMES), len(dl.CLASSES), len(x["ages_days"])))
                self.assertTrue((np.diff(v) >= 0).all() and v.min() >= 0 and v.max() <= 1)

    def test_the_table_for_2026_has_not_seen_2026(self):
        _, s, _ = base()
        x = json.loads((dl.TMP / "shares-2026.json").read_text())
        changed = dl.pick(s, s["year"] < 2026)
        self.assertEqual(x, json.loads(json.dumps(dl.book(changed, x["about"], dl.weights(base()[0]), dl.SINCE))))

    def test_boxes_cover_the_globe_once_and_give_the_same_regions(self):
        x = json.loads((dl.TMP / "shares-2000.json").read_text())["regions"]
        self.assertEqual(list(x), list(dl.NAMES))
        all_ = np.array([(j, *b) for j, v in enumerate(x.values()) for b in v["boxes"]])

        def holding(lat, lon):
            held = (all_[:, 1:2] <= lat) & (lat <= all_[:, 2:3]) & (all_[:, 3:4] <= lon) & (lon <= all_[:, 4:5])
            self.assertTrue((held.sum(0) == 1).all())
            return all_[held.argmax(0), 0].astype(int)

        t, _, _ = base()
        w = RNG.choice(len(t["id"]), 50000, replace=False)
        np.testing.assert_array_equal(holding(t["lat"][w], (t["lon"][w] + 180) % 360 - 180), t["region"][w])
        holding(RNG.uniform(-90, 90, 50000), RNG.uniform(-180, 180, 50000))
        self.assertAlmostEqual(sum(v["weight"] for v in x.values()), 1, places=2)


if __name__ == "__main__":
    unittest.main()
