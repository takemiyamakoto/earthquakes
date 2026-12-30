"""Checks for cross-magnitude comparisons at similar receivers."""
from importlib.util import find_spec
import json
from types import SimpleNamespace
import unittest

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_magnitude_pairs as pairs


@unittest.skipUnless(NUMPY, "NumPy required for receiver matching")
class MagnitudePairs(unittest.TestCase):
    def test_parallel_transport_sign_and_distance(self):
        basis = pairs.frame([0.,0.,90.,90.],[179.9,-179.9,0.,90.])
        # A unit double couple along the local south tangent. At the pole
        # east at longitude 90 is minus south at longitude 0.
        m = np.eye(6)[[3,3,3,4]]
        m[1] *= -1.
        m[3] *= -1.
        dc = pairs.tensors(m)
        g = pairs.geometry(basis,np.array([100.,115.,120.,125.]),dc,[0,2],[1,3])
        np.testing.assert_allclose(g[:,0],[6371*np.deg2rad(.2),0.],atol=1.e-6)
        np.testing.assert_allclose(g[:,1],[15.,5.])
        np.testing.assert_allclose(g[:,2],[-1.,1.])
        with self.assertRaises(ValueError):
            pairs.tensors(m/np.sqrt(2.))

    def test_maximize_count_then_minimize_cost_no_reuse(self):
        # The least expensive single edge (0,0) would block pair (1,0).
        g = np.array([[0.,0.,1.],[50.,25.,.7],[13.,0.,1.],[0.,0.,.699]])
        self.assertEqual(set(pairs.match(g,2,2)),{1,2})
        g[3,2] = 1.
        self.assertEqual(set(pairs.match(g,2,2)),{0,3})
        # Test either side as the smaller group.
        for n,m in ((1,4),(4,1)):
            g[0,0] = .5
            self.assertEqual(pairs.match(g,n,m).tolist(),[3])
        for ix,invalid in enumerate((50.01,25.01,-1.)):
            row = np.array([[50.,25.,.7]])
            row[0,ix] = invalid
            self.assertEqual(len(pairs.match(row,1,1)),0)

    def test_category_controls_centering_and_difference_sign(self):
        n = 12
        x = SimpleNamespace(mw=np.tile([5.,5.5],6),deep=np.ones(n,bool),
                            lat=np.zeros(n),lon=np.zeros(n),depth=np.full(n,100.),
                            unclamp=np.ones((n,1)),phase=np.ones((n,2,1),complex))
        p = SimpleNamespace(ids=np.arange(n),cell=np.zeros(n,int),weight=np.array([.6,.4]),
                            era=np.repeat(np.arange(3),4),u=np.ones((n,2),complex),
                            hit=np.tile([True,True,False,False],3)[:,None])
        # Only the last smaller opposing event changes. Centering across
        # two candidates gives -2 Pa before multiplying by friction.
        x.phase[-2,0,0] = -3.
        p.u[-2,0] = -1.
        m = np.tile(np.eye(6)[3],(n,1))
        a = pairs.compare(x,p,m)
        self.assertEqual(a["pairs"],6)
        self.assertEqual(a["common_endpoint_cells"],1)
        self.assertAlmostEqual(a["normal_pa"]["extra_decline_difference"],1.2)
        self.assertAlmostEqual(a["phase_projection"]["extra_decline_difference"],2.)
        # Moving the event to a different cell must leave an empty group.
        p.cell[-2] = 1
        b = pairs.compare(x,p,m)
        self.assertEqual(b["pairs"],5)
        self.assertEqual(b["common_endpoint_cells"],0)
        self.assertIsNone(b["normal_pa"]["small_minus_large"][-1][-1])
        self.assertNotIn("extra_decline_difference",b["normal_pa"])
        # No joint support, even if every time and mechanism agrees.
        p.cell[::2] = 1
        c = pairs.compare(x,p,m)
        self.assertEqual(c["pairs"],0)
        self.assertIsNone(c["after"])
        json.dumps(c,allow_nan=False)


if __name__=="__main__":
    unittest.main()
