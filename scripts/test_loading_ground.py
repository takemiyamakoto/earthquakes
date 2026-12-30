"""Tests use no network. The numerical checks run in the weather environment."""

import json
import math
import unittest
from datetime import date
from importlib.util import find_spec

from scripts import loading_ground as ground


class GroundTests(unittest.TestCase):
    def test_manifest_matches_weather_grid(self):
        book = json.loads(ground.MANIFEST.read_text(encoding="utf-8"))
        weather = json.loads(ground.weather.MANIFEST.read_text(encoding="utf-8"))
        self.assertEqual(book["grid"], weather["grid"])
        self.assertEqual(book["land_mask"]["sha256"], weather["outputs"]["land.bin"]["sha256"])
        self.assertEqual(book["outputs"]["ground.bin"]["bytes"], 73 * 144 * 8)
        self.assertEqual(book["months"], len(ground.MONTHS) - 1)
        self.assertEqual((ground.MONTHS[0], ground.MONTHS[-1]), (date(2000, 1, 1), date(2014, 1, 1)))
        self.assertEqual(set(book["inputs"]), {ground.MASK, ground.TEMP})

    def test_utc_epoch_sign_and_month_average(self):
        # Mean of exp(i omega t) over [0, d] has the midpoint phase and
        # attenuation sinc(omega d/2). Positive imaginary H multiplies -sin.
        half = math.pi * 31 / 365.2425
        weight = math.sin(half) / half
        one, a, b = ground.design(date(1970, 1, 1), date(1970, 2, 1))
        self.assertEqual(one, 1.)
        self.assertAlmostEqual(a, weight * math.cos(half))
        self.assertAlmostEqual(b, -weight * math.sin(half))


@unittest.skipUnless(find_spec("numpy"), "needs the optional weather environment")
class NumericalTests(unittest.TestCase):
    def test_annual_temperature_and_constant(self):
        import numpy as np

        basis = np.array([ground.design(a, b) for a, b in zip(ground.MONTHS, ground.MONTHS[1:])])
        samples = basis @ np.array([[290, 225], [-3, 0], [7, 0]])
        np.testing.assert_allclose(ground.harmonic(samples), [-3 + 7j, 0j], atol=1e-11)

    def test_renormalize_over_land_and_zero_water(self):
        import numpy as np

        lat = np.array([45., -45.])
        land = np.array([[True, False], [True, False]])
        wave = np.array([[1 + 2j, 99], [3 + 4j, 99]])
        target = np.zeros((73, 144), dtype=bool)
        target[36, [0, 36, 143]] = True
        result = ground.resample(lat, land, wave, target)
        self.assertEqual(result.dtype, np.dtype("<c8"))
        self.assertTrue(np.all(result[~target] == 0))
        np.testing.assert_allclose(result[target], 2 + 3j)
        target[36, 72] = True
        with self.assertRaisesRegex(ValueError, "No native land"):
            ground.resample(lat, land, wave, target)
