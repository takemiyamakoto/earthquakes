"""Synthetic checks on down-dip receiver routing and static histories."""
from importlib.util import find_spec
from types import SimpleNamespace
import unittest
from unittest.mock import patch

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_downdip_history as dh, loading_transfer as tr


@unittest.skipUnless(NUMPY, "NumPy needed for the stress solver")
class Stress(unittest.TestCase):
    def setUp(self):
        self.x = SimpleNamespace(time=np.array([tr.JAN[1990]+7., tr.JAN[2026]-.1]),
                                 lat=np.array([0., 0.]), lon=np.array([-179.9, 90.]),
                                 depth=np.array([71., 150.]), mw=np.array([5., 5.5]),
                                 planes=np.tile(np.eye(3)[:2], (2, 1, 1)))

    def test_geometry_units_and_signed_normals(self):
        pos, planes = dh.receivers(self.x)
        np.testing.assert_allclose(np.linalg.norm(pos, axis=1), [6300000., 6221000.])
        np.testing.assert_allclose(planes[1], [[0., 1., 0.], [0., 0., -1.]], atol=1.e-10)
        self.x.planes[1, 1] *= -1.
        _, flipped = dh.receivers(self.x)
        np.testing.assert_allclose(flipped[1, 1], -planes[1, 1])

    def test_bad_samples(self):
        x = self.x
        for field, values in (("time", x.time[::-1]), ("time", x.time+1.),
                              ("depth", [70., 150.]), ("depth", [71., 151.]),
                              ("lat", [np.nan, 1.]), ("mw", [4.9, 5.]),
                              ("planes", x.planes[:, ::-1]), ("planes", x.planes*2),
                              ("planes", x.planes[:1])):
            with self.subTest(field=field), self.assertRaises(ValueError):
                dh.receivers(SimpleNamespace(**{**vars(x), field: values}))

    def test_strictly_prior_across_dateline_and_empty_support(self):
        x = self.x
        def source(days):
            return [x.time[0]+days, 0., 179.7, 90., 1.e18, 6., 0., 40., 0., 130.]
        catalog = tr.Catalog(np.array([source(dt) for dt in (-400., -5., 0., 1.)]))
        with patch.object(tr, "archive", return_value=catalog):
            h = dh.calculate(x)
        np.testing.assert_array_equal(h.used, [2, 0])
        np.testing.assert_array_equal(h.year_used, [1, 0])
        np.testing.assert_array_equal(h.omitted, [0, 0])
        np.testing.assert_allclose(h.decade[0], 2*h.year[0])
        np.testing.assert_allclose(h.decade, h.far)
        self.assertEqual(h.recent_days[0], 5.)
        self.assertTrue(np.isnan(h.recent_days[1]))
        pos, planes = dh.receivers(x)
        _, stress = tr.elastic(catalog.moment[0], pos[0]-catalog.pos[0])
        self.assertAlmostEqual(h.year[0].mean(), tr.resolve(stress, planes[0])/1000.)
