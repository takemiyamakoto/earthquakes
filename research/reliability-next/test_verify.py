"""Unit and failure-path tests for the separate count-score reconstruction."""

from pathlib import Path
from unittest import TestCase
from unittest.mock import patch
import math
import verify as v

np = v.np


def form(weights, b=0):
    return {"w": weights, "b": b}


def rule(basis, alpha, subtract=(0, 0, 0)):
    return {"basis": basis, "alpha": alpha, "subtract": subtract}


def pair():
    tree = {"a": form([1, -1]), "b": form([-1, 1]), "cut": 0.5, "left": 0, "right": 1}
    return {
        "axes": [0, 1],
        "rules": {
            "geometry": rule({"tree": tree}, [0.1, -0.1]),
            "cart": rule({"tree": None}, []),
            "deep": rule({"units": [form([0, 1]), form([1, 0, -1])]}, [0.0, 0.5]),
            "relu": rule({"units": [form([-1, 1])]}, [0.2]),
        },
    }


class InferenceTests(TestCase):
    def test_half_to_even_and_clips(self):
        model = {"center": [1.0, 0.0], "sd": [0.5, 1.0]}
        rows = [[1 + 0.5 / 64, -1.5 / 32], [1 - 0.5 / 64, 2.5 / 32], [4, -5]]
        np.testing.assert_array_equal(
            v.standardize(rows, model), [[0, -2], [0, 2], [128, -128]]
        )
        with self.assertRaises(ValueError):
            v.standardize(rows, {"center": [1, 0], "sd": [0, 1]})

    def test_oblique_boundary_half_integer_cart_threshold_and_empty_basis(self):
        x = np.array([-17, -16, 0, 16, 17], dtype=np.int32)
        y = np.zeros_like(x)
        rules = pair()["rules"]
        np.testing.assert_allclose(
            v.component(rules["geometry"], x, y), [-0.1, 0.1, 0.1, 0.1, -0.1]
        )
        np.testing.assert_allclose(v.component(rules["cart"], x, y), 0)
        tree = {"a": form([1, 0]), "b": None, "cut": -1 / 1024, "left": 0, "right": 1}
        np.testing.assert_allclose(
            v.component(rule({"tree": tree}, [0.1, 0.2]), x, y),
            [0.1, 0.1, 0.2, 0.2, 0.2],
        )

    def test_chain_relu_and_subtraction(self):
        x = np.array([32, 0, -32], dtype=np.int32)
        y = np.array([16, 16, 16], dtype=np.int32)
        r = pair()["rules"]["deep"]
        np.testing.assert_allclose(v.component(r, x, y), [0.25, 0, 0])
        r["subtract"] = [0, 0.1, 0.1]
        np.testing.assert_allclose(v.component(r, x, y), [0.1, -0.05, 0.05])
        q = rule({"units": [form([1, -1], 1 / 512)]}, [1.0])
        np.testing.assert_allclose(v.component(q, x, x), [1 / 512] * 3)

    def test_mixture_before_sum_cap(self):
        model = {
            "center": [0, 0],
            "sd": [1, 1],
            "beta": [0, 0, 0],
            "pairs": [pair() for _ in range(3)],
        }
        a = v.predict(model, [[1, 0], [0, 1]])
        np.testing.assert_allclose(a["ridge"], 0)
        np.testing.assert_allclose(a["cart"], 0)
        np.testing.assert_allclose(a["deep"], [0.8 * 0.55 * 0.55, 0])
        np.testing.assert_allclose(
            a["mixed"],
            0.8 * 0.55 * np.array([0.4 * 0.9 - 0.3 * 0.3, 0.3 * 0.6 - 0.3 * 0.3]),
        )
        model["beta"] = [10, 0, 0]
        a = v.predict(model, [[1, 0], [0, 1]])
        np.testing.assert_allclose(a["deep"], 0.64)
        np.testing.assert_allclose(a["geometry"], 0.8 * (0.8 - 0.3 * 0.55))

    def test_score_keeps_empty_cells(self):
        mu = np.array([1.0, 3.0, 1.0])
        y = np.array([2.0, 0.0, 1.0])
        z = np.array([0.1, 0.2, -0.5])
        target = (
            2 * 0.1
            - 0.5
            + (1 - math.exp(0.1))
            + 3 * (1 - math.exp(0.2))
            + 1
            - math.exp(-0.5)
        )
        self.assertAlmostEqual(v.score(y, mu, z), target)
        with self.assertRaises(ValueError):
            v.score(y, mu, 2 * z)

    def test_development_boundary_and_purging(self):
        with patch.object(v, "RESULTS", Path("nonexistent-lock-parent")):
            with self.assertRaises(ValueError):
                v.safe(2014, 1)
        for t, h in [(1998, 1), (2028, 30), (2000, 5)]:
            with self.assertRaises(ValueError):
                v.safe(t, h)
        for h in [1, 7, 30]:
            window = v.schedule(2012, h)
            self.assertLessEqual(window[-1] + h, v.day(2014))
            self.assertGreater(window[-1] + 2 * h, v.day(2014))

    def test_training_moment_guard(self):
        m = {
            "part": "fixed",
            "horizon": 7,
            "year": 2004,
            "lastBlock": 2002,
            "rows": 4,
            "observed": 3.5,
            "expected": 2,
            "center": [0.5],
            "sd": [0.5],
        }
        hist = {
            "rows": 4,
            "obs": 3.5,
            "mu": 2.0,
            "one": np.array([1.0]),
            "two": np.array([1.0]),
        }
        self.assertEqual(v.refit_check(m, "fixed", 7, 2004, hist), 0.0)
        m["center"] = [0.499]
        with self.assertRaises(ValueError):
            v.refit_check(m, "fixed", 7, 2004, hist)
