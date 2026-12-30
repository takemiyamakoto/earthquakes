import unittest
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from decision import assess
from study import select, CANDIDATES


class Rule(unittest.TestCase):
    def setUp(self):
        design = "deep-local"
        self.d = {
            "chosen": design,
            "gains": {
                design: {
                    "gain": 0.005,
                    "range": [1e-6, 0.007],
                    "withoutLargest": 0.001,
                },
                "ridge-local": {"pairedRange": [0.001, 0.002]},
                "cart-local": {"pairedRange": [0.001, 0.002]},
            },
            "years": {str(i): {design: 1 if i < 8 else -1} for i in range(12)},
            "sectors": [{design: v} for v in (1, -1, 1, 1)],
            "Soon": {"brier": 0.0001, "calibration": 0.09},
            "forecast": {
                "counts": {"events": 100, "expected": 97},
                "brier": 0.0001,
                "calibration": 0.08,
            },
        }
        self.w = {"chosen": design, "gains": {design: {"gain": 0}}}
        self.m = {"chosen": design, "gains": {design: {"gain": -0.005}}}

    def test_decision(self):
        self.assertTrue(assess(self.d, self.w, self.m)["passesBoth"])
        self.d["gains"]["ridge-local"]["pairedRange"][0] = 0
        self.assertFalse(assess(self.d, self.w, self.m)["beatsBothControls"])
        self.assertTrue(assess(self.d, self.w, self.m)["passesSoon"])
        self.w["gains"]["deep-local"]["gain"] = -1e-9
        self.assertFalse(assess(self.d, self.w, self.m)["passesSoon"])

    def test_development_only(self):
        v = {"1": {"gains": {k: 0 for k in CANDIDATES}}}
        self.assertEqual(select(v), "geometry")
        v["1"]["gains"]["deep-local"] = 0.01
        v["1"]["gains"]["cart"] = 0.7
        self.assertEqual(select(v), "deep-local")

    def test_single_choice(self):
        self.m["chosen"] = "deep"
        with self.assertRaises(ValueError):
            assess(self.d, self.w, self.m)
