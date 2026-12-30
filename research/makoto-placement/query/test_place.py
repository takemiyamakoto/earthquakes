"""Synthetic checks only. These tests do not read any archived forecasts."""

from datetime import date
from types import SimpleNamespace
from unittest.mock import patch
import unittest

import numpy as np
import place as p


class Examples(unittest.TestCase):
    def test_days(self):
        for h, last in [(1, "2026-12-21"), (7, "2026-12-10"), (30, "2026-10-28")]:
            day = p.resolve(0, 0, h, "2026-12-21", True)
            self.assertEqual(str(day), last)
            self.assertEqual(p.resolve(0, 0, h, last, False), day)
        self.assertEqual(p.resolve(0, 0, 30, "2026-10-01", True), date(2026, 9, 28))
        for d in [
            "2027-01-01",
            "2025-12-31",
            "2026-12-22",
            "2026-12-21",
            "2026-01-01T12:00",
            "20260101",
        ]:
            self.assertRaises(ValueError, p.resolve, 0, 0, 7, d, False)
        self.assertRaises(ValueError, p.resolve, 0, 0, 7, "2027-01-01", True)
        self.assertRaises(ValueError, p.resolve, 0, 0, 28, "2026-01-01", True)
        for lat, lon in [
            (91, 0),
            (-91, 0),
            (0, 181),
            (0, -181),
            (float("nan"), 0),
            (0, np.inf),
        ]:
            self.assertRaises(ValueError, p.resolve, lat, lon, 7, "2026-01-01", False)

    def test_distance(self):
        widths = np.rint(640 * np.sin(np.pi * (np.arange(320) + 0.5) / 320)).astype(int)
        self.assertSetEqual(
            set(p.circle(0, 180, widths)), set(p.circle(0, -180, widths))
        )
        self.assertSetEqual(
            set(p.circle(90, -90, widths)), set(p.circle(90, 80, widths))
        )
        self.assertAlmostEqual(p.distance(0, 179, 0, -179), p.EARTH * np.deg2rad(2))
        self.assertAlmostEqual(p.distance(90, 0, 90, 180), 0)
        self.assertAlmostEqual(p.distance(0, 0, 0, np.rad2deg(150 / p.EARTH)), 150)

    def test_outcomes(self):
        events = [
            ["2026-01-01T00:00:00Z", 0, 179.9, 5],
            ["2026-01-01T00:01:01Z", 0, 179.9, 4.9],
            ["2026-01-03T00:00:00Z", 0, -179.9, 5],
            ["2026-01-04T00:00:00Z", 0, 170, 7],
            ["2026-01-08T00:00:00Z", 0, 180, 8],
        ]
        self.assertEqual(p.labels(events, 0, 180, p.START, date(2026, 1, 8)), 2)
        self.assertRaises(
            ValueError, p.labels, events, 0, 180, p.START, date(2027, 1, 1)
        )

    def test_prefix(self):
        origins = np.array([[a, 1, 5, 4.9, 2, 0, 0.2, 1] for a in [2, 3, 9.9, 10, 11]])
        source = {"revised": origins, "small": np.empty((0, 4))}
        out = p.prefix(source, 10)
        np.testing.assert_array_equal(out["revised"][:, 0], [3, 9.9])
        origins[-2:, 1:] = 99
        np.testing.assert_array_equal(p.prefix(source, 10)["revised"], out["revised"])
        self.assertEqual(out["small"].shape, (0, 4))

    def test_chance(self):
        m = np.array([0.001, 0.01, 0.05, 0.2])
        z = p.log_void(m, np.ones(4))
        self.assertAlmostEqual(p.probability(z), 1 - np.exp(-m.sum()))
        self.assertAlmostEqual(p.probability(p.log_void(m, 10)), 1 - np.prod(1 - m))
        self.assertEqual(p.probability(p.log_void(np.array([100.0]), 0.8)), 1.0)
        for v in [0, -1, float("nan")]:
            self.assertRaises(ValueError, p.log_void, m, v)

    def synthetic(self):
        return dict(
            means=dict(
                soon=np.array([0.2, 0.3, 0.4]),
                sequence=np.array([0.1, 0.2, 0.3]),
                placement=np.array([0.15, 0.15, 0.3]),
                ridge=np.array([0.12, 0.18, 0.3]),
                cart=np.array([0.09, 0.21, 0.3]),
            ),
            factors=np.full(3, 0.7),
            groups={4: np.array([0, 1])},
            bycell={0: 4, 1: 4},
            meta={4: dict(hoursBeforeIssue=21.5, reportedMagnitude=5.1)},
        )

    def test_boundary(self):
        data = self.synthetic()
        p0 = (0, 0, 1.0)
        whole = p.summarize(data, {0: p0, 1: p0}, 0.8)
        self.assertAlmostEqual(whole["change"], 0.0)
        half = p.summarize(data, {0: p0}, 0.8)
        self.assertAlmostEqual(half["change"], 0.05)
        g = half["groups"][0]
        self.assertEqual(g["size"], 2)
        self.assertEqual(g["inside"], 1)
        self.assertAlmostEqual(g["linearChange"], 0.02)
        self.assertAlmostEqual(g["nonlinearChange"], 0.03)
        unchanged = p.summarize(data, {2: p0}, 0.8)
        self.assertEqual(unchanged["groups"], [])
        self.assertEqual(unchanged["change"], 0)
        self.assertEqual(unchanged["supported"], 0)
        self.assertEqual(
            unchanged["forecasts"]["placement"], unchanged["forecasts"]["sequence"]
        )

    def test_assignment(self):
        base = self.synthetic()
        d = base["means"]
        x = dict(sequence=d["sequence"], p=np.full(3, 0.1), two=np.full(3, 0.2))
        rows = np.array(
            [(0, 4, 0, 1), (1, 4, 0, 2)],
            dtype=[("cell", int), ("group", int), ("n", int), ("x", int)],
        )
        allocation = SimpleNamespace(headings=lambda *args: rows)
        shifts = np.column_stack([d[k][:2] for k in ("cart", "placement", "ridge")])
        learner = SimpleNamespace(
            predict=lambda *args: shifts,
            terms=lambda x, *args: x,
            METHODS=["cart", "makoto", "ridge"],
            intervals=lambda rows: (np.array([0]), np.array([2])),
        )
        origins = np.array([[9.5, 0, 4, 5.2], [10, 0, 9, 9]])
        neighbors = SimpleNamespace(
            reported=lambda table, t, s: (table["revised"], None)
        )
        table = p.prefix({"revised": origins}, 10)

        def evaluate():
            return p.effect(
                d["soon"],
                x,
                7,
                0,
                10,
                table,
                None,
                {"full": None},
                (None, allocation, learner, neighbors),
            )

        result = evaluate()
        for method in p.METHODS:
            np.testing.assert_array_equal(result["means"][method], d[method])
        self.assertEqual(result["meta"][1]["hoursBeforeIssue"], 12)
        self.assertEqual(result["meta"][1]["reportedMagnitude"], 5.2)
        self.assertEqual(result["meta"][1]["rawNonlinearRange"], (0.125, 0.25))
        self.assertEqual(result["bycell"], {0: 1, 1: 1})
        rows[0]["n"] = 1
        self.assertRaisesRegex(ValueError, "label inputs", evaluate)
        rows[0]["n"] = 0
        shifts[1, 0] = 0.2
        self.assertRaisesRegex(ValueError, "Group count drift", evaluate)

    def test_clipping(self):
        for raw, shared, count in [
            ([-1.2, -0.5], "lower", 2),
            ([0.5, 0.6], "upper", 2),
            ([-1.2, 0.6], None, 2),
            ([-1.2, 0.05], None, 1),
        ]:
            x = p.clipping(np.array(raw), np.array([1.0, 1.0 + 1e-15]))
            self.assertEqual(x["sharedLimit"], shared)
            self.assertEqual(x["clipped"], count)
            self.assertTrue(x["matchesRidge"])
        # Final clipping can reintroduce differences even with a shared limit.
        self.assertFalse(
            p.clipping(np.array([-0.8, -0.9]), np.array([0.99, 1.01]))["matchesRidge"]
        )

    def test_no_group(self):
        seq = np.array([0.2])
        rows = np.empty(0, dtype=[("cell", int), ("group", int), ("n", int)])
        allocation = SimpleNamespace(headings=lambda *args: rows)
        learner = SimpleNamespace(
            METHODS=("ridge", "cart", "makoto"),
            predict=lambda model, r: np.empty((0, 3)),
            intervals=lambda rows: (np.empty(0, int), np.empty(0, int)),
        )
        neighbors = SimpleNamespace(reported=lambda *args: (np.empty((0, 8)), None))
        data = p.effect(
            seq,
            dict(sequence=seq, p=seq, two=seq),
            30,
            1,
            10,
            {},
            None,
            None,
            (None, allocation, learner, neighbors),
        )
        self.assertEqual(data["groups"], {})
        for method in p.METHODS:
            np.testing.assert_array_equal(data["means"][method], seq)

    def test_disclosure(self):
        fixture = self.synthetic()
        output = ([3], {s: (fixture, 0.7) for s in p.MODES})
        with (
            patch.object(p, "frame", return_value=output),
            patch.object(
                p, "archived", return_value=[["2026-01-02", 0, 0, 5]]
            ) as labels,
        ):
            a = p.query(0, 0, 7, "2026-01-01")
            labels.assert_not_called()
            self.assertNotIn("observed", a)
            b = p.query(0, 0, 7, "2026-01-01", observed=True)
            self.assertEqual(b.pop("observed"), {"epicenters": 1})
            self.assertEqual(a, b)

    def test_cli_error(self):
        with patch.object(p, "frame") as frames:
            self.assertRaises(ValueError, p.query, 0, 0, 7, "2026-12-17")
            frames.assert_not_called()


if __name__ == "__main__":
    unittest.main()
