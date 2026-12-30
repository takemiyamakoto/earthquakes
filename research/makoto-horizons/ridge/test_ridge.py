"""Numerical and negative controls for the historical ridge diagnostics."""

import unittest
from unittest.mock import patch
import subprocess
import tempfile
from pathlib import Path

import checks
import increments

import numpy as np

import attribution as a
import contrast
import flat
import refits as r


class Accounting(unittest.TestCase):
    def test_alignment_minus_cost(self):
        mu = np.array([1.0, 2.0, 0.1, 50.0])
        n = np.array([0, 0, 2, 45])
        base = np.array([0.3, 0.0, -0.1, 0.25])
        alternative = np.array([-0.2, 0.1, 0.1, 0.0])

        def score(v):
            return n @ v - mu @ np.exp(v)

        align, cost = increments.terms(mu, n, base, alternative)
        self.assertGreater(cost, 0)
        self.assertAlmostEqual(
            align - cost, score(alternative) - score(base), places=12
        )
        self.assertEqual(increments.terms(mu, n, base, base), (0.0, 0.0))

    def test_signed_path_and_clipping(self):
        z = np.array([-2.0, -0.8, -0.1, 0, 0.1, 0.8, 2])
        mu = np.array([0.5, 3.0, 0.1, 1.0, 2.0, 1.0, 1.0])
        n = np.array([1, 2, 1, 0, 0, 1, 2])
        g = a.path_gradient(z, mu, n)
        d = a.log_rate(z)
        np.testing.assert_allclose(g * z, n * d - mu * np.expm1(d), rtol=1e-13)
        np.testing.assert_allclose(d[[0, -1]], [-0.64, 0.64])
        self.assertEqual(g[3], -0.8)

    def test_intercept_and_all_features_accounted(self):
        for part, groups in a.GROUPS.items():
            p = sum(len(v) for v in groups.values())
            self.assertEqual(sorted(sum(groups.values(), [])), list(range(p)))
            rng = np.random.default_rng(19)
            data = rng.normal(size=(43, p))
            m = dict(beta=rng.normal(size=p + 1), center=np.zeros(p), sd=np.ones(p))
            mu = np.ones(len(data))
            obs = rng.integers(0, 4, len(data)).astype(float)
            total = a.account(part, m, data, mu, obs)
            z = a.model.design(a.model.standardized(data, m))
            d = a.log_rate(z @ m["beta"])
            self.assertAlmostEqual(
                sum(total["groups"].values()), obs @ d - mu @ np.expm1(d), places=12
            )

    def test_block_denominator_and_partial_year(self):
        v = a.resample([1, 2, 3, 4, 5, 6], [10, 20, 30, 40, 50, 60])
        np.testing.assert_allclose(v["interval"], [0.1, 0.1])
        self.assertEqual(v["wins"], 6)
        self.assertEqual(a.resample([-4], [10]), dict(wins=0, gain=-0.4))

    def test_disagreement_and_flat_encoding(self):
        z = np.array([-2, -1, -0.5, 0, 0.5, 1, 2])
        np.testing.assert_array_equal(contrast.split(z), [0, 0, 1, 1, 1, 2, 2])
        np.testing.assert_array_equal(flat.encode(np.exp(z), np.ones(7)), 32 * z)
        np.testing.assert_array_equal(
            flat.encode(np.exp(np.array([-10.0, 10.0])), np.ones(2)), [-127, 127]
        )
        with self.assertRaises(AssertionError):
            flat.encode(np.ones(1), np.zeros(1))

    def test_two_decoders_and_channels(self):
        raw = np.arange(5 * 3 * 4, dtype="<u4").reshape(5, 3, 4)
        r.CACHE.mkdir(exist_ok=True, parents=True)
        with (
            tempfile.TemporaryDirectory(dir=r.CACHE) as folder,
            patch.object(a.ar, "N", 3),
        ):
            path = Path(folder) / "small.zst"
            path.write_bytes(
                subprocess.check_output(["zstd", "-cq"], input=raw.tobytes())
            )
            np.testing.assert_array_equal(flat.grids(path, 4), raw)
            with patch.object(flat, "decoder", return_value=None):
                np.testing.assert_array_equal(flat.grids(path, 4), raw)
            with self.assertRaises(ValueError):
                flat.grids(path, 3)

    def test_flat_training_bytes(self):
        raw = np.zeros(4, dtype=a.ar.DYN)
        raw["n"] = [0, 1, 2, 20]
        raw["mu"] = [1.0, 2.0, 0.05, 120.0]
        raw["z"][:, 21] = [-127, -1, 5, 127]
        r.CACHE.mkdir(exist_ok=True, parents=True)
        with tempfile.TemporaryDirectory(dir=r.CACHE) as folder:
            path = Path(folder) / "rows.zst"
            path.write_bytes(
                subprocess.check_output(["zstd", "-cq"], input=raw.tobytes())
            )
            with patch.object(a.ar, "path", return_value=path):
                np.testing.assert_array_equal(flat.history(2014, 0, len(raw)), raw)
                with patch.object(flat, "decoder", return_value=None):
                    np.testing.assert_array_equal(flat.history(2014, 0, len(raw)), raw)

    def test_independent_percentiles(self):
        x = [0.1, -2.0, 5.1, 0.03, 1.0, 0.0]
        n = [124, 201, 300, 222, 402, 152]
        v = a.resample(x, n)
        checks.check(v, x, n)
        with self.assertRaises(ValueError):
            checks.check(dict(v, wins=6), x, n)

    def test_block_boundary(self):
        with self.assertRaises(AssertionError):
            a.info(1, 2025, "dynamic")
        with self.assertRaises(AssertionError):
            flat.tag(1998, 1)


class Solver(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        r.compile_kernel()
        rng = np.random.default_rng(3)
        cls.mu = rng.uniform(0.2, 1, 1027)
        cls.n = rng.poisson(cls.mu).astype(float)
        cls.x = rng.normal(size=(len(cls.n), 6))
        cls.x[:, 1] = 1.0

    def test_native_matches_objective_gradient(self):
        m = dict(center=np.zeros(6), sd=np.ones(6))
        z, gram, g = r.matrix(self.x, self.mu, self.n, m, 1)
        X = a.model.design(a.model.standardized(self.x, m))
        np.testing.assert_allclose(gram, X.T @ (X * self.mu[:, None]), rtol=1e-12)
        np.testing.assert_allclose(g, X.T @ self.n, rtol=1e-12)
        beta = np.array([0.1, 0.5, 0.0, -0.2, -1.0, 0.0, 0.04])
        active = np.ones(len(beta), np.int32)
        obj, grad = r.step(z, self.mu, self.n, beta, active)
        raw = X @ beta
        d = raw.clip(-0.8, 0.8)
        self.assertAlmostEqual(obj, self.n @ d - self.mu @ np.expm1(d), places=10)
        target = X.T @ ((self.n - self.mu * np.exp(d)) * (abs(raw) <= 0.8))
        np.testing.assert_allclose(grad, target, rtol=1e-12, atol=1e-12)

    def test_native_boundary_rejects_wrong_shape(self):
        m = dict(center=np.zeros(6), sd=np.ones(6))
        z, _, _ = r.matrix(self.x, self.mu, self.n, m, 1)
        with self.assertRaises(AssertionError):
            r.step(z[:1], self.mu, self.n, np.zeros(7), np.ones(7, np.int32))

    def test_reduced_against_original_and_deleted_features(self):
        for part in ("fixed", "dynamic"):
            x = (
                self.x
                if part == "fixed"
                else np.clip(np.rint(self.x * 32), -127, 127).astype("i1")
            )
            scale = 1 if part == "fixed" else 32
            archived, _, _ = a.model.ridge(x, self.mu, self.n, part)
            z, gram, moments = r.matrix(x, self.mu, self.n, archived, scale)
            for drop in ([], [1, 4], list(range(6))):
                keep = [j for j in range(6) if j not in drop]
                ref, _, _ = a.model.ridge(x[:, keep], self.mu, self.n, part)
                b, trace = r.fit(z, self.mu, self.n, gram, moments, drop)
                np.testing.assert_allclose(
                    b[[0] + [j + 1 for j in keep]], ref["beta"], atol=1e-11, rtol=1e-11
                )
                self.assertTrue(all(b[j + 1] == 0 for j in drop))
                self.assertTrue(np.all(np.diff(trace) >= 0))


if __name__ == "__main__":
    unittest.main()
