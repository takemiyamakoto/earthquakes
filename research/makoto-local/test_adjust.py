import unittest
import json
from datetime import datetime, timezone
from tempfile import TemporaryDirectory
from pathlib import Path
import numpy as np
import adjust
import capture
from adjust import d, kernel
import compare

RECEIPT = d.OUT / "receipt.json"


class Adjustment(unittest.TestCase):
    def test_bounds(self):
        for clock in ("2026-12-21", "2026-12-31", "2027-01-01", "2028-01-01"):
            with self.assertRaises(ValueError):
                capture.parameters(
                    datetime.fromisoformat(clock).replace(tzinfo=timezone.utc)
                )
        self.assertIn(
            "endtime=2026-12-29",
            capture.parameters(datetime(2026, 12, 30, tzinfo=timezone.utc))[0],
        )
        r = json.loads(RECEIPT.read_bytes())
        t, x = adjust.validate(r)
        self.assertLess(x[:, 0].max(), t)
        bad = [
            dict(events=[], rows=0),
            dict(rows=999),
            dict(issue="2026-12-31T00:00:00Z"),
            dict(received=r["issue"]),
            dict(since=r["cut"]),
            dict(events=r["events"] * 2, rows=2 * r["rows"]),
            dict(events=[[r["issue"], 0, 0, 4, "x"]], rows=1),
            dict(events=[[r["since"], 91, 0, 4, "x"]], rows=1),
        ]
        for kwargs in bad:
            with self.assertRaises(ValueError):
                adjust.validate({**r, **kwargs})
        with TemporaryDirectory() as tmp:
            with self.assertRaises(FileNotFoundError):
                adjust.generate(RECEIPT, Path(tmp))

    def test_parity(self):
        x = d.raw()
        hist = d.coverage(x, 2026)
        np.testing.assert_array_equal(hist, d.tape(2026)[1])
        model = kernel.model(2026)
        for h in d.DAYS:
            issue, soon, _ = next(d.a.grids(h, 2026, False))
            t = issue["t"]
            near = adjust.triggers(x, t)
            np.testing.assert_array_equal(
                near,
                adjust.triggers(
                    np.vstack([x[x[:, 0] < t], [t, 1, 2, 3.9], [t + 1, 2, 3, 3.5]]), t
                ),
            )
            with np.load(compare.path(h, 2026)) as f:
                daily = f["daily"]
            for s in (0, 1):
                _, m = adjust.adjust(soon, near, t, h, hist, model, s)
                y = d.a.actual(issue)
                p = -np.expm1(-d.o.c.curves(h, 2026)[s, 0] * m)
                z = (y > 0).astype(float)
                winners = np.argsort(-m, kind="stable")[:6520]
                check = daily[s, 0, compare.NAMES.index("halfTransfer")]
                np.testing.assert_allclose(
                    [
                        m.sum(),
                        (y * np.log(m / soon) - m + soon).sum(),
                        ((p - z) ** 2).sum(),
                        y[winners].sum(),
                    ],
                    check[[0, 1, 4, 6]],
                    rtol=0,
                    atol=1e-8,
                )

    def test_empty(self):
        near = adjust.triggers(np.array([[1, 1, 2, 4.0]]), 2)
        w = np.ones(d.N)
        ix, m = adjust.adjust(w, near, 2, 7, w, kernel.model(2026))
        self.assertEqual(0, len(ix))
        np.testing.assert_array_equal(m, w)
        w[0] = np.nan
        with self.assertRaises(ValueError):
            adjust.adjust(w, near, 2, 7, w, None)

    def test_snapshot(self):
        original = json.loads((d.OUT / "snapshot.json").read_bytes())
        self.assertEqual(adjust.generate(RECEIPT, d.TMP / "run"), original)
        for name, record in original["days"].items():
            base = np.fromfile(d.TMP / f"run/base-{name}.f64", dtype="<f8")
            from base64 import b64decode

            np.testing.assert_allclose(
                np.frombuffer(b64decode(record["raw"]), dtype="<f4"), base, rtol=6e-8
            )
            base[record["cells"]] = record["updates"]
            self.assertAlmostEqual(record["expected"], float(base.sum()), places=10)


if __name__ == "__main__":
    unittest.main()
