"""Offline checks on CRUST1.0 preparation."""

import json
import unittest

from scripts import loading_crust as crust


class CrustTests(unittest.TestCase):
    def test_output_size_and_lattice(self):
        book = json.loads(crust.MANIFEST.read_text())
        grid = book["grid"]
        cells = grid["rows"] * grid["columns"]
        self.assertEqual(cells, crust.CELLS)
        self.assertEqual(7 * crust.LAYER.size * cells, book["outputs"]["crust.bin"]["bytes"])
        self.assertEqual(grid["first_cell_center"], [89.5, -179.5])
        self.assertEqual(grid["step_degrees"], [-1, 1])

    def test_reference_surface_and_units(self):
        # Synthetic 2 km water, 1 km ice, 0.4 km sediment, 8.6 km basement.
        bounds = crust.values(b"0.00 -2.00 -3.00 -3.40 -3.40 -3.40 -4.00 -7.00 -12.00")
        speed = [0, 0, 200, 0, 0, 600, 650, 710, 810]
        slow = [0, 0, 55, 0, 0, 350, 370, 405, 450]
        density = [0, 0, 193, 0, 0, 272, 285, 305, 334]
        layers = list(crust.LAYER.iter_unpack(crust.profile(bounds, speed, slow, density)))
        self.assertEqual(layers[0], (40, 200, 55, 193))
        self.assertEqual(layers[3], (60, 600, 350, 272))
        self.assertEqual(layers[-1], (0, 810, 450, 334))
        self.assertEqual(sum(layer[0] for layer in layers), 900)

    def test_bad_parameters_or_interfaces(self):
        with self.assertRaises(ValueError):
            crust.values(b"1.00 2.00")
        with self.assertRaises(ValueError):
            crust.values(b"1.0 " * 9)
        with self.assertRaisesRegex(ValueError, "Inverted"):
            crust.profile(list(range(9)), [500]*9, [300]*9, [250]*9)
        with self.assertRaisesRegex(ValueError, "Nonphysical"):
            crust.profile([0]*9, [500]*9, [0]*9, [250]*9)
