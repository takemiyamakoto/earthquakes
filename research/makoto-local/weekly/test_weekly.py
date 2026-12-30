"""No third-party dependencies or historical caches needed for these tests."""

import math
from unittest import TestCase
import verify_weekly as v


class Weekly(TestCase):
    @classmethod
    def setUpClass(cls):
        cls.r = v.load(v.HERE / "results.json")
        cls.m = v.load(v.HERE / "maps.json")

    def test_panel(self):
        v.check(self.r, self.m)

    def test_grid_edge(self):
        self.assertTrue(v.inside(0, 179.9, 0, -179.9))
        self.assertFalse(v.inside(0, 179, 0, -179))
        self.assertTrue(v.inside(0.0, 0.0, math.degrees(149.999 / v.EARTH), 0.0))
        self.assertFalse(v.inside(0.0, 0.0, math.degrees(150.001 / v.EARTH), 0.0))
        self.assertEqual(v.bin_id(0, -180), v.bin_id(0, 180))
        self.assertLess(v.bin_id(90, 0), v.N)
        self.assertGreaterEqual(v.bin_id(-90, 0), 0)

    def test_boundaries(self):
        exact = self.r["counts"]
        grid = self.m["counts"]
        mismatches = sum(
            a != sum(b)
            for u, w in zip(exact, grid, strict=True)
            for a, b in zip(u, w, strict=True)
        )
        self.assertEqual(mismatches, 12)
        self.assertEqual(sum(sum(d) for d in exact), 38)
        self.assertEqual(sum(sum(sum(x) for x in d) for d in grid), 34)

    def test_missing_map_cell_fails(self):
        first = self.m["cells"][0]
        changed = {**self.m, "cells": [first[:-1], *self.m["cells"][1:]]}
        with self.assertRaises(AssertionError):
            v.check(self.r, changed)

    def test_full_score_includes_empty(self):
        for mode in ("revised", "delayed"):
            i, j, value = self.r["cases"][mode]["typical"]
            self.assertEqual(sum(self.m["counts"][i][j]), 0)
            self.assertAlmostEqual(value, sum(b - a for b, a in self.m[mode][i][j]))
