from unittest import TestCase
import numpy as np
import trail as t
import learner as l
import sequence_report as sr


class Sequence(TestCase):
    def test_quantization(self):
        values = np.linspace(-3.5, 4, 16)
        x = np.array([np.roll(values, k) for k in range(t.K)])
        ids = t.encode(x)
        np.testing.assert_array_equal(t.decode(ids), x.T)
        for g in t.GROUPS:
            np.testing.assert_array_equal(l.COORDS[t.index(ids, g)], x.T[:, g])
        v = t.decode(t.encode([np.array([-9.0, 9.0])] * t.K))
        np.testing.assert_array_equal(v[:, 0], [-3.5, 4.0])

    def test_matured_only(self):
        def feed(perturb):
            w = t.Window(2)
            dates = []

            def labels(d):
                dates.append(d["t"])
                assert d["t"] <= 82
                return np.array([1, 0])

            rows = np.zeros(2, t.a.DYN)
            rows["cell"] = [0, 1]
            rows["mu"] = [1.0, 2.0]
            for day in range(85):
                rows["day"] = day
                rows["n"] = int(perturb and day >= 83)
                w.push(dict(t=day, ends=day + 1), rows["mu"], [rows, rows], labels)
            self.assertEqual(dates, list(range(83)))
            np.testing.assert_array_equal(w.observed, [28, 0])
            np.testing.assert_allclose(w.expected, [28.0, 56.0])
            with self.assertRaises(ValueError):
                w.state(85, 1, 0, rows, np.ones(2))
            with self.assertRaises(ValueError):
                w.push(dict(t=86, ends=87), rows["mu"], [rows, rows])
            return w.state(84, 1, 0, rows, np.ones(2))

        np.testing.assert_array_equal(feed(False), feed(True))

    def test_report_scenarios(self):
        w = t.Window(2)
        rows = np.zeros(2, t.a.DYN)
        rows["cell"] = [0, 1]
        rows["mu"] = [0.03, 0.04]
        for day in range(85):
            rows["day"] = day
            early = rows.copy()
            if 0 < day <= 77:
                early["z"][:, 24] = 32
                early["z"][:, 4] = 0
            w.push(
                dict(t=day, ends=day + 1),
                rows["mu"],
                [early, rows],
                lambda d: np.zeros(2),
            )
        x, y = [t.decode(w.state(84, 1, i, rows, np.ones(2))) for i in range(2)]
        np.testing.assert_array_equal(x[:, :10], y[:, :10])
        self.assertTrue(np.all(x[:, 10:12] > y[:, 10:12]))

    def test_information(self):
        rows = t.inputs(7, 2010, 0)[:6000]
        A, g, z = l.arrays()
        l.add(rows, A, g, z)
        x = np.column_stack([np.ones(len(rows)), t.decode(rows["state"])])
        m = rows["mass"] / 6
        e = (rows["n"] - rows["mass"]) / 6
        for j, axes in enumerate(t.GROUPS):
            phi = np.sin(l.COORDS.sum(axis=1))
            v = np.sin(x[:, np.array(axes) + 1].sum(axis=1))
            np.testing.assert_allclose(
                z[j, :, :-1].T @ phi, x.T @ (m * v), atol=1.0e-10
            )
            self.assertAlmostEqual(z[j, :, -1] @ phi, e @ v)

    def test_unique(self):
        self.assertEqual(len(set(sr.NAMES)), len(sr.NAMES))
        self.assertEqual(sr.pick({"half": [0.0, 1.0], "full": [0.0, 2.0]}), "half")
        self.assertEqual(sr.pick({"half": [0.0, 1.0], "full": [0.1, 0.1]}), "full")

    def test_history_refit(self):
        model = t.c.read(l.modelpath(2012))
        lookup = l.compile_lookups(model)
        self.assertEqual(model["through"], 2011)
        rows = t.inputs(30, 2012, 0)[:400]
        a = l.adjustments(rows, lookup)
        rows["state"] ^= np.uint64((1 << 60) - (1 << 24))
        b = l.adjustments(rows, lookup)
        self.assertLessEqual(abs(a).max(), 0.58)
        np.testing.assert_array_equal(a[:, 3::4], b[:, 3::4])
        self.assertGreater(abs(a - b).max(), 1.0e-6)
