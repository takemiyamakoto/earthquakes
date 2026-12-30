"""Synthetic checks for the trailing static stress histories."""
import unittest
from importlib.util import find_spec
from types import SimpleNamespace

NUMPY = find_spec("numpy") is not None
FINITE = NUMPY and find_spec("cutde") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_seven_history as history, loading_transfer as tr


@unittest.skipUnless(NUMPY, "NumPy needed for static stress calculations")
class History(unittest.TestCase):
    def setUp(self):
        self.stop = tr.JAN[2000] + .5
        frame = np.array(tr.frame(0., -179.9))
        self.pos = frame[0]*(tr.RADIUS - 90_000.)
        self.planes = frame[:2]

    def row(self, lag, depth=115., lon=-179.9, radius=10_000.):
        m0 = 16*4.e6*radius**3/7
        mw = (2./3.)*(np.log10(m0)-9.1)
        return [self.stop-lag, 0., lon, depth, m0, mw, 0., 0., 0., 90.]

    def test_two_plane_sign_units_and_order(self):
        planes = np.eye(3)[:2]
        stress = 1000*np.array([[1., -2., 0.], [-2., 5., 0.], [0., 0., -1.]])
        cfs = history.resolve_kpa(stress, planes)
        np.testing.assert_allclose(cfs, [-1.4, 1.])
        np.testing.assert_allclose(history.resolve_kpa(stress, planes[::-1]), cfs[::-1])
        np.testing.assert_allclose(history.resolve_kpa(stress, -planes), cfs)
        self.assertAlmostEqual(cfs.mean(), tr.resolve(stress, planes)/1000.)

    def test_trailing_windows_depth_dateline_and_core_exclusion(self):
        y = history.YEAR
        rows = [self.row(10*y+1), self.row(10*y, lon=179.7), self.row(y),
                self.row(300., depth=130., radius=30_000.), self.row(20., depth=100.),
                self.row(10., lon=-174.), self.row(1.e-9), self.row(0.), self.row(-1.)]
        cat = tr.Catalog(np.array(rows))
        h = history.prior(cat, self.stop, self.pos, self.planes)
        self.assertEqual((h["used"], h["far_used"], h["year_used"]), (2, 1, 1))
        self.assertEqual((h["omitted"], h["omitted_large"], h["year_omitted"]), (2, 1, 2))
        _, stress = tr.elastic(cat.moment[1:3], self.pos-cat.pos[1:3])
        expected = tr.resolve(stress, self.planes)/1000.
        self.assertAlmostEqual(h["far"].mean(), expected[0])
        self.assertAlmostEqual(h["year"].mean(), expected[1])
        self.assertAlmostEqual(h["decade"].mean(), expected.sum())
        self.assertEqual(h["recent_days"], y)
        k = np.argmax(abs(expected))
        self.assertAlmostEqual(h["peak"], expected[k])
        self.assertEqual(h["peak_days"], (10*y, y)[k])

    def test_empty_history_and_incomplete_window(self):
        cat = tr.Catalog(np.array([self.row(1., depth=90.)]))
        h = history.prior(cat, self.stop, self.pos, self.planes)
        self.assertEqual((h["used"], h["omitted"]), (0, 1))
        self.assertTrue(np.isnan([h["peak"], h["peak_days"], h["recent_days"]]).all())
        for key in ("far", "year", "decade"):
            np.testing.assert_array_equal(h[key], [0., 0.])
        for time in (tr.JAN[1985], tr.JAN[2026]):
            with self.assertRaises(ValueError):
                history.prior(cat, time, self.pos, self.planes)

    @unittest.skipUnless(FINITE, "cutde needed for finite rupture sensitivity")
    def test_finite_reinstates_core_and_sorts_source_planes(self):
        x = SimpleNamespace(time=np.array([self.stop]), lat=np.array([0.]),
                            lon=np.array([-179.9]), depth=np.array([90.]))
        source = self.row(450., depth=95., lon=-179.8)
        source[-4:] = [10., 50., 80., 230.]
        cat = tr.Catalog(np.array([source, self.row(-5.)]))

        def sums(include=True):
            return history.finite_sums(cat, x, np.array([0]), self.pos[None],
                                       self.planes[None], include)

        np.testing.assert_array_equal(sums(False), [[0., 0.]])
        finite = sums()
        self.assertFalse(np.isclose(finite[0, 0], finite[0, 1]))
        cat.planes = cat.planes[:, ::-1]
        np.testing.assert_allclose(sums(), finite)
        cat.pos[0] = self.pos
        with self.assertRaises(ValueError):
            sums()
