"""Local solar time, matched metadata and measurement-quality selection."""
from importlib.util import find_spec
from types import SimpleNamespace
import unittest

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_east_network as net


@unittest.skipUnless(NUMPY,"NumPy required for loading comparisons")
class Network(unittest.TestCase):
    def test_solar_time_and_same_half(self):
        self.assertAlmostEqual(net.solar_hours(.75,120.),2.)
        self.assertAlmostEqual(net.solar_hours(.25,-120.),22.)
        lunar = np.array([2j,2.,-3.,-2j])
        np.testing.assert_allclose(net.clock_trials(lunar,1+1j),[0.,1.])
        np.testing.assert_allclose(net.clock_trials(-lunar,1+1j),[0.,-1.])
        self.assertEqual(net.key(1.,2,3,4,5),net.key(1.+1.e-10,2,3,4,5))

    def test_station_fields_and_missing_quality(self):
        info = b'EXAMPLE          B: 12   40  16 S:234  251  61'
        centroid = b'CENTROID:      4.3 0.2  4.23'
        self.assertEqual(net.ndk_fields(info,centroid),(12,234,.2))
        with self.assertRaises(ValueError):
            net.ndk_fields(b'',centroid)
        empty = net.catalog_summary([])
        self.assertEqual(empty["solar_6h"],[0]*4)
        self.assertIsNone(empty["mc"])
        self.assertIsNone(empty["mb45"]["magNst"]["median"])

    def test_quality_requires_every_field_and_only_five_are_dropped(self):
        g = np.repeat(np.eye(3,dtype=bool),6,axis=1)
        p = SimpleNamespace(cell=np.zeros(18,int),weight=np.array([1.]),g=g,
                            hit=np.tile([True,False],9)[:,None],
                            y=np.arange(18.)[:,None],u=np.exp(1j*np.arange(18.))[:,None])
        fields = dict(magNst=10,horizontalError=10.,depthError=10.,gap=180.,mag=4.2)
        meta = {1:fields,13:fields,15:dict(fields,magNst=None)}
        mask = np.isin(np.arange(18),[13,15])
        data = net.screens(p,np.ones(18,bool),mask,meta)["both"]["screens"]
        self.assertEqual(data["quality"]["n"],1)
        self.assertEqual(data["floor42"]["n"],2)
        self.assertEqual(data["floor44"]["phase_decrease"],0.)
