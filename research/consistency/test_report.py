import unittest

import numpy as np

import report


def made(effect, seed=1, n=4000, shuffles=20):
    rng = np.random.default_rng(seed)
    year = np.sort(rng.integers(2014, 2024, n)).astype(float)
    d = dict(year=year, lat=rng.uniform(-60, 60, n), lon=rng.uniform(-180, 180, n))
    noise = rng.normal(0, 0.01, n)
    d["gain"] = np.vstack((noise + effect, rng.normal(0, 1e-6, (shuffles, n))))
    return d


class Report(unittest.TestCase):
    def score(self, effect, seed=1):
        d = made(effect, seed)
        every = np.ones(len(d["year"]), bool)
        others = np.arange(21) > 0
        return report.summary(report.gap(d, every, others), report.blocks(d))

    def test_a_planted_gain_is_found_and_noise_is_not(self):
        self.assertGreater(self.score(0.001)["range95"][0], 0)
        low, high = self.score(0.0)["range95"]
        self.assertTrue(low < 0 < high)

    def test_the_error_is_that_of_a_mean_when_cases_are_independent(self):
        self.assertAlmostEqual(self.score(0.0)["se"] / (0.01 / 4000**0.5), 1, delta=0.1)

    def test_clustered_cases_widen_the_error(self):
        d = made(0.0)
        b = np.repeat(np.arange(400), 10)
        x = np.repeat(np.random.default_rng(2).normal(0, 0.01, 400), 10)
        self.assertAlmostEqual(report.summary(x, b)["se"] / (0.01 / 400**0.5), 1, delta=0.15)
        self.assertEqual(len(d["year"]), len(b))

    def test_a_block_is_one_square_in_one_year(self):
        d = dict(
            year=np.array([2014.0, 2014, 2015, 2014]),
            lat=np.array([1.0, 9, 1, 11]),
            lon=np.array([179.0, 171, 179, 179]),
        )
        a, b, c, e = report.blocks(d)
        self.assertEqual(a, b)
        self.assertEqual(len({a, c, e}), 3)

    def test_shuffles_that_learn_nothing_turn_the_rank_into_a_sign(self):
        beaten = []
        for seed in range(40):
            d = made(0.0, seed, n=420)
            g = d["gain"].mean(1)
            beaten.append((g[0] > g[1:]).mean())
        self.assertGreater(np.mean([b in (0, 1) for b in beaten]), 0.95)


if __name__ == "__main__":
    unittest.main()
