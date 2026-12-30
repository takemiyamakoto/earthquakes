"""Input joins, issue selection and score signs without any archived outcomes."""

from unittest import TestCase
import numpy as np
import sensitivity as s
import clock_check as clock


class TestClocks(TestCase):
    def test_half_tenth(self):
        t, u = s.clocks("2014-01-19T15:58:01.850Z")
        self.assertEqual(clock.jitters(t)[1], 1)
        self.assertEqual(clock.jitters(u)[1], -1)
        self.assertIsNone(clock.visible(t, 5.1, 16090, -1, False))
        self.assertAlmostEqual(clock.visible(t, 5.1, 16090, 1, False), 5.3)
        self.assertAlmostEqual(clock.visible(t, 5.1, 16091, -1, False), 4.9)
        self.assertEqual(clock.visible(t, 5.1, 16092, 1, False), 5.1)

    def test_replace(self):
        z = np.array(
            [[4, 10, 0, 5.2], [4, 11, 0, 5.2], [4, 12, 1, 4.2], [5, 12, 2, 5.2]]
        )
        a = z.copy()
        case = (4, 5, 1, -1, False)
        w = s.corrected(z, [case, case])
        np.testing.assert_array_equal(a, z)
        np.testing.assert_array_equal(a[:, :3], w[:, :3])
        np.testing.assert_array_equal(w[:, 3], [4.8, 4.8, 4.2, 5.2])
        with self.assertRaises(ValueError):
            s.corrected(z, [(4, 5, -1, 1, False)])
        with self.assertRaises(ValueError):
            s.corrected(z, [(4, 5, 1, 1, False)])

    def test_schedule(self):
        raw = s.read(s.HERE / "changes.json")
        blocks = list(s.jobs(raw))
        self.assertEqual(len(blocks), 21)
        for phase, years in s.PHASES.items():
            for h in s.HORIZONS:
                seen = {}
                for limit, y, days in blocks:
                    if y not in years or limit != h:
                        continue
                    for d, cases in days.items():
                        self.assertEqual((d - clock.day(y)) % h, 0)
                        self.assertLessEqual(
                            d + h, min(clock.day(2026, 12, 22), clock.day(y + 2))
                        )
                        self.assertNotIn(str(d), seen)
                        seen[str(d)] = cases
                        for t, m, a, b, gate in cases:
                            self.assertLess(t, d)
                            self.assertLess(d - t, 2)
                            self.assertEqual(a, -b)
                            first = clock.visible(t, m, d, a, False)
                            second = clock.visible(t, m, d, b, False)
                            self.assertNotEqual(first, second)
                            self.assertEqual(gate, None in (first, second))
                self.assertEqual(raw["schedules"][f"{phase}-{h}"], seen)

    def test_signs_and_scales(self):
        x = np.zeros((1, 12))
        y = np.array([[0, 3, 7, -4, -2, 6, -1, -1, 3, 2, -3, 1]])
        row = s.difference(y, x)
        result = s.totals([row, row], 0, [4, 8, 6, 1, 1, 1, 1, 1, 1])
        self.assertEqual(
            result,
            dict(gain=1.5, brierSaved=0.5, logGain=2, hits=[-2, -2, 6, 4, -6, 2]),
        )
