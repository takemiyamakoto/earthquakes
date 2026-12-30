"""Offline synthetic and, where cached, mesh checks for slab temperatures."""
import base64
from importlib.util import find_spec
import json
from pathlib import Path
import struct
import tempfile
import unittest
from unittest.mock import patch
import zlib

from scripts import loading_slab_temperature as temp

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np


class ThermalInventory(unittest.TestCase):
    def test_footprint_and_missing_sites(self):
        old = json.loads((temp.ROOT/"research/loading/transfer-results.json").read_text())
        rows = temp.BOOK["assignments"]
        self.assertEqual([s[1] for s in rows], [c["center"] for c in old["cells"]])
        self.assertEqual({s[2] for s in rows if s[2]}, set(temp.BOOK["segments"]))
        self.assertEqual(temp.segment_for("ker", (-24,184)), "35_Tonga")
        self.assertEqual(temp.segment_for("ker", [-30,-178]), "36_Kermadec")
        self.assertIsNone(temp.segment_for("phi", [3,128]))
        self.assertIsNone(temp.segment_for("hal", [2,127]))
        self.assertIsNone(temp.temperature(None,100,10))
        self.assertIsNone(temp.temperature("35_Tonga",100,-1))
        self.assertIsNone(temp.temperature("35_Tonga",float("nan"),5))
        with self.assertRaises(ValueError):
            temp.temperature("35_Tonga",75,4,mode="annual")

    def test_reject_changed_inputs(self):
        with tempfile.TemporaryDirectory() as d, patch.object(temp,"CACHE",Path(d)):
            (Path(d)/temp.CONFIG).write_bytes(b'{}')
            with self.assertRaises(ValueError):
                temp.read(temp.CONFIG)

    def test_multiple_compressed_blocks(self):
        blocks = [zlib.compress(x) for x in (b'abcdefgh', b'ij')]
        header = struct.pack("<5I",2,8,2,*map(len,blocks))
        text = base64.b64encode(header)+base64.b64encode(b''.join(blocks))
        self.assertEqual(temp._block("prefix"+text.decode()+"next",6), b'abcdefghij')


@unittest.skipUnless(NUMPY, "NumPy required for interpolation")
class ThermalSection(unittest.TestCase):
    def test_normal_coordinates_and_adiabatic_gradient(self):
        # For z=x, a positive perpendicular distance s puts the query
        # at x=z-s*sqrt(2), independent of any earthquake outcome.
        model = {"slabpoints":[[0,0],[100,-100],[200,-200]],
                 "ztrench":6, "xcoast":100}
        with patch.object(temp, "_config", return_value={"synthetic":model}), \
                patch.dict(temp.BOOK["segments"], synthetic={}), \
                patch.object(temp, "_mesh", return_value=None), \
                patch.object(temp, "_sample", return_value=500.):
            self.assertAlmostEqual(temp._position("synthetic",70,10*np.sqrt(2)),50.)
            self.assertAlmostEqual(temp.temperature("synthetic",70,10*np.sqrt(2)),500+0.3*67)
            self.assertIsNone(temp.temperature("synthetic",210,0))
        temp._spline.cache_clear()

    def test_native_triangles_and_outside_mask(self):
        mesh = (np.array([[0.,1.,0.]]),np.array([[0.,0.,1.]]),np.array([[0.,400.,600.]]))
        self.assertAlmostEqual(temp._sample(mesh,.25,.5),400.)
        self.assertAlmostEqual(temp._sample(mesh,.5,.5),500.)
        self.assertIsNone(temp._sample(mesh,.75,.75))

    @unittest.skipUnless(all((temp.CACHE/key).exists() for key in temp.BOOK["files"]),
                         "Published temperature mesh is not cached")
    def test_published_anchors_and_model_variants(self):
        for segment,p in temp.BOOK["segments"].items():
            # Different spatial resolution and solver. Use an independent
            # tolerance to catch sign, distance or temperature-unit errors.
            hot = temp.temperature(segment,p["arc_km"],0.,mode="transient")
            self.assertLess(abs(hot-p["arc_c"]),25.,segment)
            cold = temp.temperature(segment,100.,10.,mode="steady")
            self.assertTrue(0 < cold < hot)
            self.assertIsNone(temp.temperature(segment,400.,5.))
