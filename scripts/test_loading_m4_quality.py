"""Metadata completeness checks with no dependency on the external cache."""
from importlib.util import find_spec
import unittest
from unittest.mock import patch

NUMPY = find_spec("numpy") is not None
if NUMPY:
    from scripts import loading_m4_quality as quality


@unittest.skipUnless(NUMPY,"NumPy required for the historical ComCat reader")
class Quality(unittest.TestCase):
    @staticmethod
    def row(**values):
        return {**dict.fromkeys(quality.FIELDS,""),"time":"1990-02-01","latitude":"10",
                "longitude":"-180","depth":"90","mag":"4.5","magType":"mb",**values}

    def test_depth_limits_dateline_and_cell_edges(self):
        cells = {(10,-180)}
        self.assertTrue(quality.selected(9.5,179.5,150.,cells))
        self.assertFalse(quality.selected(10.,-180.,70.,cells))
        self.assertFalse(quality.selected(10.5,180.,90.,cells))
        self.assertFalse(quality.selected(10.,-179.5,110.,cells))

    def test_join_requires_same_event_geometry_and_magnitude(self):
        panel = {"a":("1990-02-01",10.,-180.,90.,4.5,"mb")}
        quality.verify(panel,{"a":self.row()})
        with self.assertRaisesRegex(ValueError,"id set"):
            quality.verify(panel,{})
        for values in ({"depth":"90.01"},{"magType":"mw"},{"time":"1990-02-02"}):
            with self.assertRaisesRegex(ValueError,"disagree"):
                quality.verify(panel,{"a":self.row(**values)})

    def test_metadata_missingness_and_reported_zero(self):
        rows = [self.row(magNst="3",depthError="0"),self.row(magNst="7",depth="92.4")]
        v = quality.summarize(rows)
        self.assertEqual(v["magNst"],{"n":2,"median":5.})
        self.assertEqual(v["depthError"],{"n":1,"median":0.})
        self.assertEqual(v["nst"],{"n":0,"median":None})
        self.assertEqual(v["whole_km"],1)
        self.assertEqual(quality.summarize([])["n"],0)

    def test_same_magnitude_and_era_controls(self):
        rows = {"a":self.row(),"b":self.row(time="2000-01-01",magType="mwc"),
                "c":self.row(time="2014-01-01",mag="4.8")}
        want = {uid:(r["time"],10.,-180.,90.,float(r["mag"]),r["magType"]) for uid,r in rows.items()}
        with patch.object(quality,"panel",return_value=want),patch.object(quality,"archive",return_value=rows):
            v = quality.compare([[10,-180]])
        self.assertEqual([z["n"] for z in v["small"]],[1,1,0])
        self.assertEqual([z["n"] for z in v["large"]],[0,0,1])
        self.assertEqual([z["n"] for z in v["mb45"]],[1,0,0])


if __name__=="__main__":
    unittest.main()
