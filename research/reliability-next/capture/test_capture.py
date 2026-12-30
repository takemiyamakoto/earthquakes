"""Exactness and event-count tests for daily top-area capture."""

from unittest import TestCase
import capture as c

np = c.np


class CaptureTests(TestCase):
    def test_area_and_ties(self):
        self.assertEqual(c.K, 6520)
        take = c.top(np.array([1.0, 0.1, 1.0, 0.3, 1.0, 2.0]), 3)
        np.testing.assert_array_equal(np.flatnonzero(take), [0, 2, 5])
        np.testing.assert_array_equal(c.top(np.ones(4), 1), [True, False, False, False])

    def test_exact_shortlist(self):
        rng = np.random.default_rng(731)
        for _ in range(50):
            x = np.exp(rng.integers(-18, 3, size=200))
            k = int(rng.integers(1, len(x)))
            factors = np.exp(rng.choice([-0.64, 0.0, 0.64], size=len(x)))
            idx = c.candidates(x, k)
            selected = c.top(x[idx] * factors[idx], k)
            c.full_control(x * factors, k, idx, selected)

    def test_margin(self):
        mu = np.array([1.0, 0.269999, 0.275, 0.3, 1.0])
        rates = mu * np.exp([-0.64, 0.64, 0.64, 0.64, -0.64])
        idx = c.candidates(mu, 2)
        self.assertNotIn(1, idx)
        self.assertIn(2, idx)
        c.full_control(rates, 2, idx, c.top(rates[idx], 2))

    def test_empty_issues(self):
        result = c.record(np.array([], dtype=int), np.empty((0, 4), dtype=bool))
        np.testing.assert_array_equal(result, np.zeros((11, 2)))

    def test_counts_and_pairs(self):
        y = np.array([4, 2, 1])
        taken = np.array([[1, 1, 1, 1], [1, 0, 0, 0], [0, 1, 0, 1]], dtype=bool)
        values = c.record(y, taken)
        summary = c.summarize(1, np.stack([values, values]))
        r = summary["revised"]
        self.assertEqual(
            [r["mixed"][k] for k in ("hit", "miss", "occupiedHit", "occupiedMiss")],
            [5, 2, 2, 1],
        )
        self.assertEqual(
            [
                r["Soon"][k]
                for k in (
                    "mixedOnly",
                    "thisOnly",
                    "mixedOnlyOccupied",
                    "thisOnlyOccupied",
                )
            ],
            [1, 2, 1, 1],
        )
        self.assertEqual(r["ridge"]["thisOnly"], 0)
        self.assertEqual(r["cart"]["mixedOnly"], 1)
