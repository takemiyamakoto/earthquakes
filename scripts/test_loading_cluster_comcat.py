"""Checks for historical ComCat neighbor exclusions and paired weighting."""
import hashlib
from importlib.util import find_spec
from pathlib import Path
from tempfile import TemporaryDirectory
from types import SimpleNamespace
import unittest
from unittest.mock import patch

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_cluster_comcat as com


@unittest.skipUnless(NUMPY,"NumPy required for the ComCat sensitivity")
class Screening(unittest.TestCase):
    def test_prefix_dates_integrity_and_sort(self):
        header = b"id,time,latitude,longitude,depth,mag,place\n"
        first = header+b"one,1990-01-01T12:00:00Z,5,110,30,4.5,anywhere\n"
        second = header+b'two,2025-12-31T12:00:00Z,5,110,30,5.6,"a, b"\n'
        with TemporaryDirectory() as tmp:
            folder = Path(tmp)
            (folder/"a").write_bytes(first)
            (folder/"b").write_bytes(second+b"excluded trailing rows\n")
            expected = {"b":(1,hashlib.sha256(second).hexdigest()),"a":(1,hashlib.sha256(first).hexdigest())}
            with patch.object(com,"ROOT",folder),patch.object(com,"INPUTS",expected):
                np.testing.assert_allclose(com.catalog()[:,0],[com.START+.5,com.END-.5])
                (folder/"b").write_bytes(second.replace(b"5.6",b"5.7"))
                with self.assertRaisesRegex(ValueError,"prefix"):
                    com.catalog()
                (folder/"b").write_bytes(second.replace(b"2025",b"2026"))
                with self.assertRaisesRegex(ValueError,"interval"):
                    com.catalog()

    def test_prior_window_excludes_origin_and_future(self):
        target = np.array([[100.,0.,179.9,100.]])
        def flag(t,z=100.,m=5.,longitude=-179.9):
            row = np.array([[t,0.,longitude,z,m]])
            return tuple(bool(b[0]) for b in com.flags(row,target,10).values())
        for t in (92.99,100.-10./1440.,100.-1./1440.,100.,101.):
            self.assertEqual(flag(t),(False,False,False))
        self.assertEqual(flag(93.,125.,4.),(True,False,False))
        self.assertEqual(flag(99.,125.,4.8),(True,True,False))
        self.assertEqual(flag(99.,125.1),(False,False,True))
        self.assertEqual(flag(99.,longitude=179.),(False,False,True))
        self.assertEqual(flag(99.,longitude=175.),(False,False,False))
        with self.assertRaises(ValueError):
            com.flags(np.empty((0,5)),target,0)

    def test_weights_rebuilt_within_each_cell_and_half(self):
        # Both sites have both halves. In the late opposing half, a
        # decline at the first cell contributes only its quarter share.
        era = np.repeat(np.arange(3),4)
        p = SimpleNamespace(g=era==np.arange(3)[:,None],cell=np.tile([0,0,1,1],3),
                            weight=np.array([.25,.75]),hit=np.tile([True,False],6)[:,None],
                            y=np.zeros((12,1)),u=np.zeros((12,1),complex))
        p.y[9,0],p.u[9,0] = -100.,-.4
        draws = np.ones((3,12),int)
        draws[1,10:] = 0
        draws[2,9::2] = 0
        v = com.summaries(p,draws)
        np.testing.assert_allclose(v[:2],[[25.,.1],[100.,.4]])
        self.assertTrue(np.isnan(v[2]).all())


if __name__=="__main__":
    unittest.main()
