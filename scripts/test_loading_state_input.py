"""Synthetic checks of the pre-year traction history in SI units."""
import unittest
from importlib.util import find_spec

HAVE_NUMPY = find_spec("numpy") is not None
if HAVE_NUMPY:
    import numpy as np
    from scripts import loading_state_input as state, loading_transfer as tr


@unittest.skipUnless(HAVE_NUMPY, "NumPy needed for the state input")
class StateInput(unittest.TestCase):
    def test_signed_shear_normal_and_pore_step(self):
        planes = np.eye(3)[:2]
        stress = np.array([[-2., 3., 0.], [3., 6., 0.], [0., 0., -10.]])*1000.
        shear, normal, mean = state.components(stress, planes)
        self.assertEqual((shear, normal, mean), (3000., 2000., -2000.))
        self.assertEqual(shear+.6*(normal-.5*mean), 4800.)
        self.assertEqual(state.components(stress, planes[::-1]), (shear, normal, mean))
        self.assertEqual(state.components(-stress, planes), (-shear, -normal, -mean))
        self.assertEqual(state.components(-np.eye(3), planes), (0., -1., -1.))

    @staticmethod
    def row(t, depth=15., moment=1e18):
        mw = (np.log10(moment)-9.1)*2/3
        return [t, 0., 0., depth, moment, mw, 0., 0., 0., 90.]

    def test_window_and_cutoffs_match_transfer(self):
        first, stop = tr.JAN[1990], tr.JAN[2000]
        row = self.row
        cat = tr.Catalog(np.array([
            row(first-1, 80.),        # too early
            row(first, 35.),          # exactly 20 km
            row(first+1, 34.),        # under 20 km
            row(first+2, 40., 4e19),  # Mw >= 7 within twice the source radius
            row(first+3, 516.),       # beyond 500 km
            row(stop-.5, 515.),       # exactly 500 km
            row(stop, 75.),           # first day of target year
            row(stop+90),             # receiver
            row(stop+91, 80.),        # later event
        ]))
        steps, counts = state.prior_steps(cat, 7)
        self.assertEqual(counts, (2, 2, 1))
        np.testing.assert_array_equal(steps[:, 0], [first, stop-.5])
        totals, _, old, _ = cat.history(7)
        self.assertEqual(counts, old)
        _, shear, normal, mean = steps.T
        self.assertAlmostEqual((shear+.6*normal).sum(), totals[0])
        self.assertAlmostEqual((shear+.6*(normal-.5*mean)).sum(), totals[1])

    def test_no_eligible_steps_is_an_empty_series(self):
        cat = tr.Catalog(np.array([self.row(tr.JAN[1986])]))
        steps, counts = state.prior_steps(cat, 0)
        self.assertEqual(steps.shape, (0, 4))
        self.assertEqual(counts, (0, 0, 0))

    def test_static_replay_checks_cell_links_and_kpa_scale(self):
        p = type("Panel", (), {"size": 1, "cell_index": np.array([0, 0]),
                               "means": staticmethod(lambda x: x[None, :])})
        counts = np.array([[2, 1, 0], [3, 0, 0]])
        links = [5, 1, 0]
        old = {"source_links": links, "targets_with_omissions": 1,
               "cells": [{"source_links": links, "receiver_cfs_kpa": [[1., -1.]]}]}
        stress = np.array([1000., -1000.])
        state.check_history(p, counts, stress, old)
        with self.assertRaises(ValueError):
            state.check_history(p, counts, stress/1000., old)
        with self.assertRaises(ValueError):
            state.check_history(p, counts+1, stress, old)
