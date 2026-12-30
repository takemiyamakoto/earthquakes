"""Offline tests for historical velocity selection and projection."""
import json
import math
import unittest
from unittest.mock import patch

from scripts import loading_campaign as campaign


def select(rows, centers=((0, 0),), radius=300):
    records = list(campaign.parse(rows.strip().encode("ascii")))
    with patch.object(campaign, "read", return_value=records):
        return campaign.select(centers, radius)


class HistoricalVelocities(unittest.TestCase):
    def test_verified_cache_only(self):
        with patch.object(campaign, "PATH") as path, patch.object(campaign, "urlopen") as fetch:
            path.exists.return_value = True
            path.read_bytes.return_value = b"corrupted"
            with self.assertRaisesRegex(ValueError, "digest"):
                campaign.read(fetch=True)
            path.exists.return_value = False
            path.read_bytes.side_effect = FileNotFoundError
            with self.assertRaises(FileNotFoundError):
                campaign.read()
            fetch.assert_not_called()
            path.write_bytes.assert_not_called()

    def test_filter_uses_both_component_errors_and_source(self):
        rows = """
        0 0 1 2 10 10 0 A001 Lee_JGR_2010
        1 0 1 2 1 10.1 0 A002 Lee_JGR_2010
        1 0 1 2 10.1 1 0 A003 Lee_JGR_2010
        1 0 1 2 1 1 0 A004 Lee_JGR_2011
        1 0 1 2 1 1 0 A005 UNR
        1 1 1 2 1 1 0 A006 UNR
        1 0 1 2 1 1 0 A007 Lee_PersComm_2012
        1 1 1 2 1 1 0 A008 Lee_PersComm_2012
        """
        self.assertEqual(select(rows), [None])
        survey = select(rows+"1 0 1 2 1 1 0 A009 Lee_JGR_2010")[0]
        self.assertEqual(survey["sites"], ["A001", "A009"])
        self.assertEqual(survey["shortening_mm_yr"], 0.)

    def test_shortening_sign_units_and_uncertainty_across_date_line(self):
        rows = """
        180.5 0 5 0 3 1 0 E001 Lee_JGR_2010
        179.5 0 7 0 4 1 0 W001 Lee_JGR_2010
        """
        results = select(rows, [(0, -180), (0, 0), (0, 180)], radius=56)
        self.assertIsNone(results[1])
        self.assertEqual(select(rows, [(0, 180)], radius=55), [None])
        for row in (results[0], results[2]):
            self.assertEqual(row["sites"], ["E001", "W001"])
            length = math.pi*6371/180
            self.assertAlmostEqual(row["length_km"], length)
            self.assertAlmostEqual(row["shortening_mm_yr"], 2.)
            self.assertAlmostEqual(row["shortening_nstrain_yr"], 2000/length)
            self.assertAlmostEqual(row["sigma_mm_yr"], 5.)
            self.assertAlmostEqual(row["sigma_nstrain_yr"], 5000/length)
            self.assertTrue(row["independent_sites_assumed"])
            self.assertNotIn("east", row)
        json.dumps(results, allow_nan=False)

    def test_north_extension_and_correlated_components(self):
        a = "0 0 0 0 2 2 0.5 A X_JGR_2001"
        b = "0 1 0 4 1 1 0 B X_JGR_2001"
        self.assertAlmostEqual(select(a+"\n"+b)[0]["shortening_mm_yr"], -4)
        # Bearing 45 degrees from A. The covariance adds 2 to the variance.
        lat = math.degrees(math.atan(math.sin(math.radians(1.))))
        row = select(a+f"\n1 {lat} 0 0 1 1 0 C X_JGR_2001")[0]
        self.assertAlmostEqual(row["sigma_mm_yr"], math.sqrt(7))

    def test_nearest_then_sum_then_identifier(self):
        rows = """
        1 0 9 0 1 1 0 ZZZZ X_JGR_2003
        0 1 5 0 1 1 0 YYYY X_JGR_2003
        0 0 1 0 1 1 0 AAAA X_JGR_2003
        1.1 0 0 0 1 1 0 BBBB X_JGR_2003
        0.1 0 1 0 1 1 0 CCCC X_JGR_2003
        """
        # AAAA–CCCC is shorter than 30 km. CCCC–YYYY loses on the sum.
        # AAAA–ZZZZ has the same distances but a later name.
        self.assertEqual(select(rows)[0]["sites"], ["AAAA", "YYYY"])
        self.assertEqual(select("\n".join(reversed(rows.strip().splitlines())))[0]["sites"],
                         ["AAAA", "YYYY"])
        wide = "3 0 0 0 1 1 0 A X_JGR_2003\n357 0 0 0 1 1 0 B X_JGR_2003"
        self.assertEqual(select(wide, radius=500), [None])  # Over 600 km apart.

    def test_bad_input_and_empty_group(self):
        for row in (b"bad", b"0 0 0 0 1 1 1.2 A X_JGR_2003", b"0 0 nan 0 1 1 0 A X_JGR_2003"):
            with self.assertRaises(ValueError):
                list(campaign.parse(row))
        with self.assertRaises(ValueError):
            select("", radius=0)
        with self.assertRaises(ValueError):
            select("", [(91, 0)])
        self.assertEqual(select("", []), [])
        self.assertEqual(select("0 0 0 0 1 1 0 A X_JGR_2003"), [None])
