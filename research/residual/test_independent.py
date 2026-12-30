"""Run python3.11 -B -m unittest research.residual.test_independent from the root."""

import hashlib
import math
import struct
import unittest
from unittest.mock import patch
import numpy as np

from research.residual import independent as check


class Independent(unittest.TestCase):
    def test_grid_and_clock(self):
        # Digest of little-endian u16 region IDs from the original ring formulas.
        digest = hashlib.sha256(check.regions().astype("<u2").tobytes()).hexdigest()
        self.assertEqual(
            digest, "54feba2674130302346256c8330e8e5c2ec93c9d56e975932de89cde6696f991"
        )
        self.assertEqual(check.daynum(2004), 12418)
        self.assertEqual(check.daynum(2026, 12, 22) - check.daynum(2026), 355)

    def test_wire_format_and_penalty(self):
        a = struct.pack("<IIId16f", 12418, 75, 0, 2.0, *range(16))
        b = struct.pack("<IIId16f", 12418, 76, 3, 4.0, *range(16))
        rows = np.frombuffer(a + b, dtype=check.ROW)
        self.assertEqual(rows[1]["cell"], 76)
        self.assertEqual(rows[0]["x"][15], 15)
        # The first cell doubles its count despite being empty. The second halves it.
        gain = check.score(rows, np.log([2.0, 0.5]))
        self.assertAlmostEqual(gain, -3 * math.log(2.0))

    def test_rounding_and_fold(self):
        q = check.quantize(np.array([[-1.5, -0.5, -0.2, 0.5, 1.5]]) / 512.0)
        np.testing.assert_array_equal(q, [[-2, -1, 0, 1, 2]])
        node = {
            "Split": {
                "first": {"bias": 0, "terms": [[0, 1]]},
                "second": {"bias": 0, "terms": [[0, -1]]},
                "threshold": 1,
                "left": {"Leaf": {"slot": 0}},
                "right": {"Leaf": {"slot": 1}},
            }
        }
        np.testing.assert_array_equal(check.leaf_indices(node, q), [1, 0, 0, 0, 1])

    def test_chain_and_caps(self):
        fit = {
            "basis": {
                "Makoto": {
                    "family": "Deep",
                    "input_scale": 512,
                    "width": 2,
                    "proposal": {
                        "Chain": {
                            "units": [
                                {"bias": 0, "terms": [[0, 1]]},
                                {"bias": -256, "terms": [[16, 1], [1, 1]]},
                            ]
                        }
                    },
                }
            },
            "alpha": [0.1, 0.2],
            "remove": [0.01] + [0.0] * 16,
        }
        z = np.zeros((4, 16))
        z[:, 0] = [-1, 1, 1, 4]
        z[:, 1] = [1, 0, -1, 1]
        residual = check.nonlinear(fit, "deep", z, check.quantize(z))
        np.testing.assert_allclose(residual, [0.09, 0.19, 0.09, 0.35])

    def test_local_totals(self):
        groups = np.array([0, 1, 0, 3, 3])
        mu = np.array([0.4, 2.1, 0.6, 0.2, 0.3])
        d = np.log([2.0, 0.8, 0.5, 1.2, 1.2])
        actual = check.conserve(mu, d, groups)
        np.testing.assert_allclose(np.exp(actual), [2 / 1.1, 1.0, 0.5 / 1.1, 1.0, 1.0])

    def test_decimal_boundary(self):
        center = -0.33268147030646766
        sd = 0.41621793230647364
        cut = 0.7992963408926466
        x = np.array([[0.0]])
        split = {"Fork": [0, cut, {"Leaf": 4}, {"Leaf": 5}]}
        self.assertEqual(check.cart(split, (x - center) / sd)[0], 4)
        self.assertEqual(check.cart(split, (x - center) / math.nextafter(sd, 0))[0], 5)

    def test_float_cart_and_partitions(self):
        def term(family):
            basis = {
                "Makoto": {
                    "family": family,
                    "width": 0,
                    "input_scale": 512,
                    "proposal": "None",
                }
            }
            return {"basis": basis, "alpha": [], "remove": [0.0] * 17}

        cart = {
            "basis": {"Cart": [{"Fork": [0, 0.0, {"Leaf": 0}, {"Leaf": 1}]}, 2]},
            "alpha": [-0.2, 0.2],
            "remove": [0.0] * 17,
        }
        deep = {
            "basis": {
                "Makoto": {
                    "family": "Deep",
                    "width": 2,
                    "input_scale": 512,
                    "proposal": {
                        "Chain": {
                            "units": [
                                {"bias": 512, "terms": []},
                                {"bias": 0, "terms": [[16, 1]]},
                            ]
                        }
                    },
                }
            },
            "alpha": [0.2, 0.2],
            "remove": [0.0] * 17,
        }
        model = {
            "center": [0.0] * 16,
            "sd": [1.0] * 16,
            "beta": [0.5] + [0.0] * 16,
            "extra": [
                [cart, cart],
                [term("Tree")] * 2,
                [term("Geometry")] * 2,
                [term("Deep"), deep],
            ],
        }
        pred = check.predict(model, np.array([[-1.0] * 16, [0.0] * 16, [0.00001] * 16]))
        # CART keeps its floating split, even where integer inputs round to zero.
        np.testing.assert_allclose(pred["cart"], [0.225, 0.225, 0.525])
        np.testing.assert_allclose(pred["deep-a"], [0.375] * 3)
        np.testing.assert_allclose(pred["deep-b"], [0.6] * 3)
        np.testing.assert_allclose(pred["deep"], [0.50625] * 3)

    def test_moment_check_excludes_predicted_block(self):
        one = np.ones(16)
        fit = {
            "rows": 100,
            "events": 12,
            "expected": 20.0,
            "center": 2 * one,
            "sd": one,
        }
        with patch.object(
            check, "moments", return_value=(50, 6, 10.0, 20 * one, 50 * one)
        ) as prior:
            self.assertEqual(check.training(fit, "active", 1, 2004), 0.0)
            self.assertEqual([a.args[-1] for a in prior.call_args_list], [2000, 2002])
            fit["sd"][3] += 1.0
            with self.assertRaisesRegex(ValueError, "Training moments"):
                check.training(fit, "active", 1, 2004)


if __name__ == "__main__":
    unittest.main()
