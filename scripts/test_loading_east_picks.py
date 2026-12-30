"""Station deduplication and original USGS product identity checks."""
import hashlib
import json
import unittest
from xml.etree import ElementTree as ET

from scripts import loading_east_picks as picks


class Picks(unittest.TestCase):
    def test_digest_and_allowlist(self):
        table = json.loads(picks.MANIFEST.read_bytes())
        self.assertEqual(set(table),set(picks.IDS))
        data = b"example"
        record = dict(bytes=len(data),sha256=hashlib.sha256(data).hexdigest())
        self.assertEqual(picks.verified(data,record),data)
        with self.assertRaises(ValueError):
            picks.verified(b"changed",record)
        with self.assertRaises(ValueError):
            picks.read(picks.IDS[0],dict(url="https://example.org/arbitrary"),True)

    def test_azimuth_wrap_duplicate_picks_and_zero_time_weight(self):
        event = ET.fromstring("""<event>
        <pick publicID="one"><waveformID networkCode="GE" stationCode="TNTI"/></pick>
        <pick publicID="two"><waveformID networkCode="XX" stationCode="TNTI"/></pick>
        <origin>
        <arrival><timeWeight>1</timeWeight><pickID>one</pickID><distance>1</distance><azimuth>350</azimuth></arrival>
        <arrival><timeWeight>0.4</timeWeight><pickID>one</pickID><distance>1</distance><azimuth>350</azimuth></arrival>
        <arrival><timeWeight>0</timeWeight><pickID>two</pickID><distance>1</distance><azimuth>120</azimuth></arrival>
        <arrival><timeWeight>1</timeWeight><pickID>two</pickID><distance>3</distance><azimuth>10</azimuth></arrival>
        </origin></event>""")
        v = picks.location(event,event.find("origin"))
        self.assertEqual((v["n"],v["positive"],v["arrivals"]),(2,3,4))
        self.assertEqual(v["gap_deg"],340)
        self.assertAlmostEqual(v["nearest_km"],111.195,places=3)
        self.assertEqual(v["without_focus"]["n"],1)
        self.assertEqual(v["focus_arrivals"]["GE.TNTI"],2)
        self.assertIsNone(picks.geometry({})["gap_deg"])

    def test_magnitude_amplitude_link_missing_weight_and_site_counts(self):
        event = ET.fromstring("""<event>
        <stationMagnitude publicID="one"><amplitudeID>a</amplitudeID></stationMagnitude>
        <stationMagnitude publicID="two"><waveformID networkCode="IU" stationCode="DAV"/></stationMagnitude>
        <amplitude publicID="a"><waveformID networkCode="GE" stationCode="TNTI"/></amplitude>
        <magnitude><stationCount>2</stationCount><mag><value>4</value></mag><type>mb</type>
        <stationMagnitudeContribution><stationMagnitudeID>one</stationMagnitudeID><weight>.75</weight></stationMagnitudeContribution>
        <stationMagnitudeContribution><stationMagnitudeID>one</stationMagnitudeID><weight>.25</weight></stationMagnitudeContribution>
        <stationMagnitudeContribution><stationMagnitudeID>two</stationMagnitudeID><weight>0</weight></stationMagnitudeContribution>
        <stationMagnitudeContribution><stationMagnitudeID>two</stationMagnitudeID></stationMagnitudeContribution>
        </magnitude></event>""")
        v = picks.magnitude(event,event.find("magnitude"))
        self.assertEqual(v["positive_entries"],2)
        self.assertEqual(v["positive"],1)
        self.assertEqual(v["focus_positive"],["GE.TNTI"])
        self.assertEqual(v["missing_weights"],1)
        self.assertEqual(v["listed"],2)

    @unittest.skipUnless(all((picks.CACHE/(uid+".xml")).exists() for uid in picks.IDS),
                         "requires locally cached USGS phase products")
    def test_pinned_records(self):
        events = picks.compare()["events"]
        cases = [r for r in events if r["case"]]
        self.assertEqual([r["location"]["n"] for r in cases],[27,23,14,34,46])
        self.assertEqual([r["magnitude"]["positive"] for r in cases],[10,7,5,45,12])
        self.assertTrue(all(not r["magnitude"]["focus_listed"] for r in cases))
        self.assertTrue(all(not r["magnitude"]["missing_weights"] for r in events))
        self.assertTrue(all(r["location"]["nearest"] in picks.FOCUS for r in cases))
