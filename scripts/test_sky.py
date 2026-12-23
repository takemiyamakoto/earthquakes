"""Offline tests for the table of solar, magnetic and rotation records."""

import csv
import unittest
from datetime import date, timedelta

from scripts import sky


def kp_line(day, kp="0.333 0.667 1.000 2.000 0.667 1.000 2.333 1.667", ap=5, sunspots=42, flux="83.9 81.2"):
    return f"{day:%Y %m %d} 34686 34686.5 2637  1 {kp} 2 3 4 7 3 4 9 6 {ap} {sunspots} {flux} 0"


def omni_line(year, day, **words):
    """A daily OMNI2 record of 55 words, made of fill values but for `words`."""
    row = ["0"] * 55
    row[:4] = [str(year), str(day), "0", "9999"]
    for name, fill in {"imf": "999.9", "proton_density": "999.9", "wind_speed": "9999.", "pressure": "99.99", "dst": "99999"}.items():
        row[sky.OMNI[name][0] - 1] = fill
    for name, text in words.items():
        row[sky.OMNI[name][0] - 1] = text
    return " ".join(row)


# Two observed days and a prediction, copied from the file. The last observed day has no LOD yet.
FINALS = """\
261216 61390.00 I  0.089190 0.000043  0.345320 0.000043  I-0.1050881 0.0000142  1.2277 0.0105  P     0.434    0.128
261217 61391.00 I  0.088283 0.000041  0.345652 0.000041  I-0.1064926 0.0000156                 P     0.431    0.128
261218 61392.00 P  0.087000 0.000300  0.346000 0.000300  P-0.1077000 0.0001000                 P     0.429    0.128
28 212 61813.00
""".splitlines()


class ParserTests(unittest.TestCase):
    def test_kp_thirds_do_not_accumulate_rounding(self):
        self.assertEqual(sky.thirds(["3.333"] * 3 + ["0.000"] * 5), ("3.333", "10.000"))
        self.assertEqual(sky.thirds(["5.333", "4.667", *["0.000"] * 6]), ("5.333", "10.000"))
        self.assertEqual(sky.thirds(["9.000"] * 8), ("9.000", "72.000"))
        self.assertEqual(sky.thirds(["9.000"] * 7 + ["-1.000"]), ("", ""))
        for wrong in ("5.5", "9.333", "-2"):
            with self.assertRaises(ValueError):
                sky.thirds([wrong] * 8)

    def test_kp_file_columns_and_fill_values(self):
        a, b = date(2024, 2, 29), date(2024, 3, 1)
        out = sky.gfz(["# a comment", kp_line(a), kp_line(b, "-1.000 " * 8, -1, -1, "-1.0 -1.0")])
        self.assertEqual(out[a], {"sunspots": "42", "f107": "81.2", "ap": "5", "kp_max": "2.333", "kp_sum": "9.667"})
        self.assertEqual(set(out[b].values()), {""})
        with self.assertRaises(ValueError):
            sky.gfz([kp_line(a) + " 1"])

    def test_omni_words_fill_values_and_leap_days(self):
        out = sky.omni([omni_line(2024, 60, wind_speed="378.", proton_density="3.0", pressure="1.50", imf="5.7", dst="-8", wind_hours="24", imf_hours="7"),
                        omni_line(2024, 366)])
        self.assertEqual(out[date(2024, 2, 29)], {"wind_speed": "378", "proton_density": "3.0", "pressure": "1.50", "imf": "5.7", "dst": "-8",
                                                  "wind_hours": "24", "imf_hours": "7"})
        self.assertEqual(set(out[date(2024, 12, 31)].values()), {""})
        with self.assertRaises(ValueError):
            sky.omni([omni_line(2024, 60) + " 1"])

    def test_rotation_keeps_observed_days_only(self):
        out = sky.finals(FINALS)
        self.assertEqual(out[date(2026, 12, 16)], {"pole_x": "0.089190", "pole_y": "0.345320", "lod": "1.2277"})
        self.assertEqual(out[date(2026, 12, 17)]["lod"], "")
        self.assertEqual((out[date(2026, 12, 18)], out[date(2028, 2, 12)]), ({}, {}))
        with self.assertRaises(ValueError):
            sky.finals([FINALS[0].replace("61390", "61391")])

    def test_first_length_of_day_is_a_placeholder(self):
        first = "73 1 2 41684.00 I  0.120733 0.009786  0.136966 0.015902  I 0.8084178 0.0002710  0.0000 0.1916  P"
        self.assertEqual(sky.finals([first]), {date(1973, 1, 2): {"pole_x": "0.120733", "pole_y": "0.136966"}})

    def test_rows_are_daily_and_stop_at_the_last_value(self):
        end = date(1932, 3, 1)
        rows = sky.merge({sky.START: {"ap": "15"}, end: {"ap": "4"}, end + timedelta(days=9): {"ap": ""}}, {end: {"lod": "1.5"}})
        self.assertEqual((rows[0][0], rows[59][0], rows[-1][0], len(rows)), ("1932-01-01", "1932-02-29", "1932-03-01", 61))
        self.assertEqual(dict(zip(sky.COLUMNS, rows[-1])), {**dict.fromkeys(sky.COLUMNS, ""), "date": "1932-03-01", "ap": "4", "lod": "1.5"})
        self.assertEqual(set(rows[1][1:]), {""})


def table(path):
    with path.open(encoding="utf-8", newline="") as stream:
        return {r["date"]: r for r in csv.DictReader(stream)}


@unittest.skipUnless(sky.OUT.exists(), "data/sky.csv has not been derived")
class TableTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = table(sky.OUT)

    def values(self, name, start="", end="9"):
        return [float(r[name]) for d, r in self.rows.items() if start <= d < end and r[name]]

    def mean(self, name, year):
        found = self.values(name, str(year), str(year + 1))
        return sum(found) / len(found)

    def test_columns_and_dates(self):
        self.assertEqual(sky.COLUMNS[:14], ("date", "sunspots", "f107", "ap", "kp_max", "kp_sum", "dst", "wind_speed", "proton_density",
                                            "pressure", "imf", "lod", "pole_x", "pole_y"))
        days = list(self.rows)
        self.assertEqual(tuple(self.rows[days[0]]), sky.OPEN)
        self.assertFalse(set(sky.OPEN) & set(sky.RESTRICTED))
        self.assertEqual(days, [(sky.START + timedelta(days=i)).isoformat() for i in range(len(days))])
        self.assertTrue(any(list(self.rows[days[-1]].values())[1:]))

    def test_known_magnetic_storms(self):
        for day in ("2003-10-29", "2003-10-30", "2024-05-11", "1989-03-13"):
            self.assertEqual(self.rows[day]["kp_max"], "9.000", day)
        self.assertEqual(self.rows["2024-05-11"]["ap"], "271")
        self.assertEqual(max(self.values("ap", "1961")), 271)

    def test_known_solar_cycles(self):
        for low, high in ((1996, 2001), (2008, 2001), (2009, 2014), (2019, 2024)):
            self.assertGreater(self.mean("f107", high), 1.8 * self.mean("f107", low))

    def test_known_rotation(self):
        # Milliseconds. Days ran more than 2 ms long in 1993 and short of 24 hours in 2022.
        self.assertAlmostEqual(self.mean("lod", 1993), 2.36, delta=0.05)
        self.assertAlmostEqual(self.mean("lod", 2022), -0.25, delta=0.05)
        self.assertAlmostEqual(float(self.rows["2022-06-29"]["lod"]), -1.59, delta=0.05)
        self.assertTrue(all(abs(v) < 5 for v in self.values("lod")))
        self.assertTrue(all(-0.3 < v < 0.4 for v in self.values("pole_x")))
        self.assertTrue(all(0 < v < 0.65 for v in self.values("pole_y")))

    def test_solar_wind_is_physical(self):
        self.assertTrue(all(150 < v < 1200 for v in self.values("wind_speed")))
        self.assertTrue(all(0 < v < 100 for name in ("proton_density", "pressure", "imf") for v in self.values(name)))
        self.assertTrue(all(0 < v <= 24 for name in ("wind_hours", "imf_hours") for v in self.values(name)))
        self.assertGreater(float(self.rows["2003-10-31"]["wind_speed"]), 900)

    @unittest.skipUnless(sky.FULL.exists(), "The full table is not in the cache")
    def test_full_table_adds_only_the_restricted_columns(self):
        full = table(sky.FULL)
        self.assertEqual(tuple(full["1932-01-01"]), sky.COLUMNS)
        self.assertEqual({d: {k: r[k] for k in sky.OPEN} for d, r in full.items()}, self.rows)
        for day in ("2003-11-20", "1989-03-14", "2024-05-11"):
            self.assertLess(float(full[day]["dst"]), -150)

        def spots(year):
            found = [float(r["sunspots"]) for d, r in full.items() if d[:4] == str(year) and r["sunspots"]]
            return sum(found) / len(found)

        self.assertTrue(all(spots(year) < 10 for year in (2008, 2009, 2019, 2020)))
        self.assertTrue(all(spots(year) > 100 for year in (2000, 2001, 2002, 2014, 2023, 2024)))


if __name__ == "__main__":
    unittest.main()
