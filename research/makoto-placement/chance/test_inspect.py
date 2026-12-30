"""Independent scalar conversion checks against the sealed vector implementation."""

import unittest
import numpy as np
import inspect_cell as scalar
import coherent as c


class Inspect(unittest.TestCase):
    def test_scalar(self):
        rng = np.random.default_rng(47)

        def means(n):
            return np.exp(rng.uniform(-16, 1, n))

        n = 100
        m = means(n)
        p = -np.expm1(-m * rng.uniform(0.1, 0.98, n))
        b = -np.expm1(-m * rng.uniform(0.1, 1.1, n))
        a = m * np.exp(rng.uniform(-0.8, 0.8, n))
        seq = a * np.exp(rng.uniform(-0.25, 0.25, n))
        soon = means(n)
        daily = means(n)
        for year in (2014, 2016, 2018, 2020, 2022, 2024, 2026):
            rec = [scalar.model(year, k) for k in ("sequence", "activity")]
            moves = [c.tables(r) for r in rec]
            expected = np.array(
                c.convert(
                    p,
                    b,
                    soon / (7 * daily),
                    m,
                    a,
                    seq,
                    np.zeros(n),
                    np.zeros((2, c.SIZE, 2)),
                    moves,
                )
            )
            for i, z in enumerate(zip(p, m, b, a, seq, soon, daily, strict=True)):
                r = scalar.inspect(rec[0], *z)
                q = scalar.inspect(rec[1], *z)
                detail = [
                    r["start"],
                    r["ridge"]["chance"],
                    r["cart"]["chance"],
                    q["makoto"]["chance"],
                    r["makoto"]["chance"],
                ]
                np.testing.assert_allclose(
                    detail, expected[:, i], rtol=1e-12, atol=1e-16
                )

    def test_invalid(self):
        with self.assertRaises(ValueError):
            scalar.model(2027, "sequence")
        with self.assertRaises(ValueError):
            scalar.inspect(
                scalar.model(2014, "activity"), 0.7, 0.1, 0.2, 0.8, 0.4, 1, 1
            )
        with self.assertRaises(ValueError):
            scalar.inspect(
                scalar.model(2014, "sequence"), 0.7, 1, 0.2, 0.8, 0.4, 1, np.nan
            )


if __name__ == "__main__":
    unittest.main()
