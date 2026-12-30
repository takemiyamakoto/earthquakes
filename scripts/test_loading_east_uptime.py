"""Calendar and coverage tests for archived station metadata."""
from datetime import date,datetime,timedelta,timezone
import unittest

from scripts import loading_east_uptime as u


class Uptime(unittest.TestCase):
    def test_fdsn_last_sample_and_midnight(self):
        rows = ["#first last",
                "GE TNTI -- BHZ D 20.0 2016-02-28T00:00:00Z 2016-02-28T23:59:59.950Z",
                "GE TNTI -- BHZ D 20.0 2016-02-29T06:00:00Z 2016-03-01T05:59:59.950Z"]
        self.assertEqual(u.fractions(u.spans(rows),date(2016,2,28),date(2016,3,2)),[1.,.75,.25])
        with self.assertRaises(ValueError):
            u.spans(["#",rows[1].replace("20.0 ","40.0 ")])

    def test_overlap_clip_and_zero(self):
        t = datetime(2016,1,1,tzinfo=timezone.utc)
        a = timedelta(days=1)
        spans = [(t-a,t+a/3),(t+a/4,t+a/2),(t+2*a,t+4*a)]
        values = u.fractions(spans,t.date(),(t+3*a).date())
        self.assertEqual(values,[.5,0.,1.])
        self.assertEqual(u.summarize(values,t.date())["longest_empty_days"],1)

    def test_missing_or_duplicate_metric_is_not_a_zero(self):
        headers = ["Percent Availability Metric","value,target,start,end,lddate"]
        row = "80,IU.DAV.00.BHZ.M,2016/03/01 00:00:00,2016/03/01 23:59:59,unused"
        other = row.replace("00.BHZ","10.BHZ").replace("80,","0,")
        start,stop = date(2016,3,1),date(2016,3,2)
        self.assertEqual(u.mustang(headers+[row,other],start,stop),[[.8],[0.]])
        for rows in ([row],[row,other,row]):
            with self.assertRaises(ValueError):
                u.mustang(headers+rows,start,stop)
