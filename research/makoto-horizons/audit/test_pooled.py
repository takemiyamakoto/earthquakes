"""Checks for the independent aggregate validator."""

from itertools import product
import unittest

import numpy as np
import pooled


class ExactWeights(unittest.TestCase):
    def test_all_window_draws(self):
        # Brute force is small here. Verify both the 3^3 and 6^6 distributions.
        for n in (3, 6):
            events = np.arange(1, n + 1) ** 2
            gain = np.array([1, -1, 4, 8, -11, 7][:n])
            brute = np.array(list(product(range(n), repeat=n)))
            exact = gain[brute].sum(1) / events[brute].sum(1)
            draws = pooled.multiplicities(n)
            m = np.array([a for a, _ in draws])
            frequency = np.array([b for _, b in draws])
            population = m @ gain / (m @ events)
            np.testing.assert_allclose(
                pooled.limits(population, frequency),
                np.quantile(exact, [0.025, 0.975]),
                rtol=0,
                atol=1e-13,
            )

    def test_no_interval_on_one_window(self):
        record = {"candidate": {"rangeWindow": None, "pairedWindow": None}}
        self.assertIsNone(pooled.intervals([[1.0]], "Soon", record))
        record["candidate"]["rangeWindow"] = [0.0, 0.0]
        with self.assertRaisesRegex(ValueError, "one-window"):
            pooled.intervals([[1.0]], "Soon", record)

    def test_tied_scores(self):
        np.testing.assert_array_equal(
            pooled.limits(np.array([3.0, 2.0, 1.0]), np.array([1, 254, 1])), [2.0, 2.0]
        )
        for n in (0, 1, 7):
            with self.assertRaises(ValueError):
                pooled.multiplicities(n)


if __name__ == "__main__":
    unittest.main()
