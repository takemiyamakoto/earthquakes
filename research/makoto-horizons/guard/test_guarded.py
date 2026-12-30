import unittest
import numpy as np
import guarded


class GuardTests(unittest.TestCase):
    def test_fixed_tie(self):
        v = np.array([0.1, 0.2, 0.2, 0.2, 0.3])
        self.assertEqual(sorted(guarded.top(v, 3)), [1, 2, 4])

    def test_natural_ordering(self):
        v = np.random.default_rng(4).integers(1, 13, 1000)
        np.testing.assert_array_equal(
            np.sort(guarded.top(v, 71)), np.sort(np.argsort(-v, kind="stable")[:71])
        )

    def test_mass(self):
        m = np.array([1.0, 2.0])
        x = np.ones((2, 9))
        for mode in ("separate", "direct"):
            n = guarded.update(m, x, np.array([0.3, 0.4]), mode)
            np.testing.assert_allclose(n, np.tile(m[:, None], (1, 3)))
