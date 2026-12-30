from unittest import TestCase
import numpy as np
import attribute as a
import run


class Attribution(TestCase):
    def test_signed(self):
        z = np.array([[1, -1, 1, -1], [2, 2, 0, 0], [-2, 1, 0, -3]], dtype=float)
        expected = np.array([[1, -1, 1, -1], [0.5, 0.5, 0, 0], [-0.5, 0.25, 0, -0.75]])
        np.testing.assert_allclose(a.proportional(z, 1.0), expected)

    def test_conserved(self):
        idx = np.array([0, 0, 2, 2, 4])
        before = np.array([1.0, 2.0, 3.0, 4.0, 5.0])
        terms = np.array(
            [[0.2, -0.1], [0.1, -0.3], [0.1, 0.2], [0.1, 0.2], [0.3, -0.2]]
        )
        ratio = run.conserve(before, np.exp(terms.sum(1)), idx)[0]
        after = before * ratio
        n = np.array([2, 3, 1, 0, 1])
        d = a.allocation(before, after, terms, n, idx)
        np.testing.assert_allclose(d.sum(), n @ np.log(ratio))
        np.testing.assert_allclose(d, -a.allocation(after, before, -terms, n, idx))
        np.testing.assert_allclose(
            d, a.allocation(before, after, terms + 17, n, idx), atol=1.0e-12
        )
