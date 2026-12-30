"""Offline aggregate checks and optional NumPy tests using synthetic sites."""
import hashlib
import json
import tempfile
import unittest
from importlib.util import find_spec
from pathlib import Path
from types import SimpleNamespace

if find_spec("numpy"):
    import numpy as np
    from scripts import loading_cycle as cycle

STUDY = Path(__file__).resolve().parents[1] / "research" / "loading"


class CycleReport(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.r = json.loads((STUDY / "cycle-results.json").read_text())

    def test_replay_and_coverage(self):
        design = self.r["design"]
        self.assertEqual(design["plan_sha256"], hashlib.sha256((STUDY / "cycle-plan.md").read_bytes()).hexdigest())
        prior = json.loads((STUDY / "slab-results.json").read_text())["across_periods"]
        replay = self.r["replay"]
        self.assertEqual(replay["cells"], prior["shared_cells"])
        self.assertEqual(replay["events"], sum(prior["events"], []))
        for a, b in zip(prior["combined"]["actual"]["estimate"], replay["gaps"]+[replay["change"]], strict=True):
            self.assertAlmostEqual(a, b)
        self.assertEqual(self.r["panel"]["events"], self.r["fit"]["events"])
        self.assertEqual(self.r["panel"]["cells"], self.r["fit"]["cells"])
        for coverage in (self.r["coverage"], self.r["panel"]["coverage"]):
            self.assertEqual(coverage["total"]["events"], sum(g["events"] for g in coverage["by_group"]))
            for part in [coverage["total"], *coverage["by_group"]]:
                n = part["events"]
                for k in ("regime", "age", "ratio"):
                    self.assertEqual(sum(part[k].values()), n)
                self.assertLessEqual(part["age"]["no_match"], part["ratio"]["unknown"])
                self.assertLessEqual(part["regime_and_ratio"], min(n-part["ratio"]["unknown"], part["both"]))
                self.assertLessEqual(part["both"], n-part["regime"]["unknown"])
        self.assertEqual(self.r["panel"]["coverage"]["total"]["events"], sum(self.r["panel"]["events"]))

    def test_contrasts_and_predictor_accounting(self):
        for k in (self.r["panel"]["catalog"], self.r["chronological"], self.r["three_eras"]):
            means = k["means"]
            for i, gap in enumerate(k["gaps"]):
                self.assertAlmostEqual(means[2*i+1] - means[2*i], gap)
            self.assertAlmostEqual(k["gaps"][-1] - k["gaps"][0], k["change"])
        fit = self.r["fit"]
        self.assertAlmostEqual(fit["observed"], self.r["panel"]["catalog"]["change"])
        for output in [fit, self.r["chronological"], self.r["era_diagnostics"]["fit_end_to_end"],
                       *self.r["sensitivity"].values()]:
            for model in output["models"].values():
                self.assertAlmostEqual(output["observed"], model["residual"] + model["estimate"])
                self.assertAlmostEqual(model["delta_rmse"], model["rmse"]-output["models"]["controls"]["rmse"])
        add = fit["increment"]
        self.assertAlmostEqual(add["regime"]["estimate"] + add["recurrence"]["estimate"], add["both"]["estimate"])
        self.assertAlmostEqual(fit["models"]["interaction"]["estimate"], fit["models"]["controls"]["estimate"]
                               + add["both"]["estimate"] + add["interaction"]["estimate"])
        for state in self.r["state_balance"].values():
            self.assertLessEqual(state["cells"], self.r["panel"]["cells"])
            if state["cells"]:
                self.assertAlmostEqual(state["unbalanced"]["estimate"] - state["balanced"]["estimate"],
                                       state["removed"]["estimate"])


@unittest.skipUnless(find_spec("numpy"), "NumPy is installed with the ocean study inputs")
class CycleModels(unittest.TestCase):
    @staticmethod
    def sample():
        # Two depth groups, three eras and four locations. Every site
        # shifts by one feature unit in the middle era for deep events.
        cell, era, side, rep = np.indices((4, 3, 2, 2)).reshape(4, -1)
        d = SimpleNamespace(cell=cell, area=cell*10, era=era, side=side, period=(era == 1).astype(int),
                            year=1990 + 10*era + rep, valid=np.ones(len(cell), dtype=bool))
        x = rep + (era == 1)*side
        d.y = 10.*x + 200.*era + 5.*cell
        return d, x[:, None].astype(float)

    def test_signed_temporal_change_and_spatial_isolation(self):
        d, x = self.sample()
        p = cycle.Panel(d, d.valid, d.period)
        np.testing.assert_allclose(p.change(d.y), 10.)
        np.testing.assert_allclose(p.change_matrix @ d.y, 10.)
        op = cycle.influence(d, p, x, d.valid)
        np.testing.assert_allclose(op @ d.y, 10./1.1)
        for i, block in enumerate(p.areas):
            self.assertFalse(np.any(op[i, d.area == block]))
        # Actual temporal shifts cannot train the within-era slopes.
        y = d.y + (d.era*1e3 + d.cell)*d.side
        np.testing.assert_allclose(op @ y, op @ d.y, atol=1e-10)
        early = cycle.influence(d, p, x, d.era == 0)
        self.assertFalse(np.any(early[:, d.era > 0]))
        np.testing.assert_allclose(early @ d.y, 10./1.1)
        np.testing.assert_allclose(cycle.influence(d, p, x*20, d.valid), op)
        np.testing.assert_allclose(cycle.influence(d, p, np.ones_like(x), d.valid), 0.)

    def test_all_six_groups_needed_at_fixed_locations(self):
        d, _ = self.sample()
        d.y = d.era * d.side * 11.
        keep = ~((d.cell == 0) & (d.era == 1) & (d.side == 1))
        panel = cycle.Panel(d, keep, d.era, 3)
        self.assertEqual(panel.size, 3)
        np.testing.assert_allclose(panel.change(d.y), 22.)
        np.testing.assert_allclose(panel.change_matrix @ d.y, 22.)
        ids, areas = cycle.grid(np.zeros(4), np.array([-179.9, 179.9, 2.49, 2.5]))
        self.assertEqual(ids[0], ids[1])
        self.assertEqual(areas[0], areas[1])
        self.assertNotEqual(areas[2], areas[3])

    def test_state_mixing_and_lack_of_common_support(self):
        d, _ = self.sample()
        state = np.arange(len(d.year)) % 2
        d.y = state * 6.
        # Only the deep group sees a change in the mixture of the two
        # states. Balancing their weights must remove the entire change.
        keep = ~((state == 1) & (d.side == 1) & (d.era == 0))
        out = cycle.match(d, keep, state)
        self.assertAlmostEqual(out["unbalanced"]["estimate"], 1.)
        self.assertAlmostEqual(out["balanced"]["estimate"], 0.)
        self.assertEqual(cycle.match(d, d.valid, d.period), {"cells": 0})
        self.assertEqual(cycle.match(d, ~d.valid, state), {"cells": 0})

    def test_censored_features_and_incomplete_input(self):
        h = {"age_days": None, "log_age": None, "episodes": 0, "elapsed": None, "large_age_days": None}
        self.assertEqual(cycle.history_features(h), [0.]*7)
        self.assertEqual(cycle.history_features({**h, "age_days": 0.})[0], 1)
        with tempfile.TemporaryDirectory() as folder:
            f = Path(folder) / "short.jsonl"
            f.write_text('{"year":2001}\n')
            with self.assertRaisesRegex(ValueError, "incomplete"):
                cycle.read(f)
            f.write_text('{"count":0}\n')
            with self.assertRaisesRegex(ValueError, "corrupted"):
                cycle.read(f)
