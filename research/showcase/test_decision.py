"""Boundary and negative-control tests for the prespecified gates."""

import copy
import unittest
from decision import judge


class GateTests(unittest.TestCase):
    def setUp(self):
        self.sample = {}
        for h, gain in [(1, 0.005), (7, 0), (30, -0.005)]:

            def group(k):
                return {"candidate": {"overSoon": k}}

            self.sample[h] = dict(
                candidate="history",
                pairs={
                    "candidate over Soon": dict(
                        gain=gain, interval=[0.00001, 0.02], withoutLargest=0.001
                    )
                },
                years={y: group(1 if y < 8 else -1) for y in range(12)},
                longitudeQuadrants=[group(1), group(-1), group(1), group(1)],
                models={
                    "candidate": dict(
                        counts=dict(expected=105, events=100), brier=0.0001, calibration=0.02
                    ),
                    "Soon": dict(brier=0.0001, calibration=0.01),
                },
                trials={
                    k + "-history": dict(candidateOverRange=[1e-6, 0.002])
                    for k in ["ridge", "boost"]
                },
            )

    def test_gates(self):
        self.assertTrue(judge(self.sample)["makotoWin"])
        for h, val in [(1, 0.004999), (7, -1e-9), (30, -0.0050001)]:
            x = copy.deepcopy(self.sample)
            x[h]["pairs"]["candidate over Soon"]["gain"] = val
            self.assertFalse(judge(x)["passed"])

    def test_controls(self):
        for key in ["ridge-history", "boost-history"]:
            x = copy.deepcopy(self.sample)
            x[1]["trials"][key]["candidateOverRange"][0] = 0
            result = judge(x)
            self.assertTrue(result["passed"])
            self.assertFalse(result["makotoWin"])

    def test_common_failure_modes(self):
        d = self.sample[1]
        a = d["models"]["candidate"]
        a["counts"]["expected"] = 106
        a["brier"] = 0.000101
        a["calibration"] = 0.031
        d["years"][3]["candidate"]["overSoon"] = 0
        d["longitudeQuadrants"][0]["candidate"]["overSoon"] = 0
        d["pairs"]["candidate over Soon"]["interval"][0] = 0
        d["pairs"]["candidate over Soon"]["withoutLargest"] = 0
        r = judge(self.sample)
        self.assertEqual(
            {k for k, v in r["checks"].items() if not v},
            {
                "positiveYears",
                "positiveSectors",
                "lower",
                "withoutLargest",
                "brier",
                "calibration",
                "expected",
            },
        )
        self.assertFalse(r["makotoWin"])


if __name__ == "__main__":
    unittest.main()
