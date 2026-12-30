"""Check retrospective source timing, signed mechanisms and paired exclusions."""
from importlib.util import find_spec
from types import SimpleNamespace
import unittest

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_m4_activity as act


@unittest.skipUnless(NUMPY,"NumPy required for the local rate comparison")
class Activity(unittest.TestCase):
    def test_prior_disjoint_windows_across_dateline(self):
        t = 10000.
        def event(age,z=100.,m=5.5,lon=-179.9):
            return [t-age,0.,lon,z,m]
        events = np.array([event(act.HISTORY+1.),event(act.HISTORY),
                           event(act.GAP+act.YEAR+1.),event(act.GAP+act.YEAR),
                           event(10.,141.),event(10.,m=5.49),event(10.,lon=178.),
                           event(8.,140.),event(act.GAP),event(0.),event(-1.)])
        target = np.array([[t,0.,179.9,100.]])
        np.testing.assert_array_equal(act.counts(events,target,100.,40.),[[2,2]])
        np.testing.assert_array_equal(act.counts(events,target,50.,25.),[[1,2]])

    def test_compare_only_available_prior_mechanisms(self):
        t = act.FIRST+act.HISTORY
        x = SimpleNamespace(time=np.array([t-500.,t-100.,t-1.,t,t+1.]),
                            lat=np.zeros(5),lon=np.zeros(5),depth=np.full(5,100.),
                            dc=np.eye(6)[[3]*5],deep=np.ones(5,bool),mw=np.full(5,6.))
        x.dc[0] *= -1
        p = SimpleNamespace(ids=np.array([1,3]),g=np.array([[True,False],[False,False],[False,True]]))
        v = act.mechanisms(x,p,np.array([True,False]))
        self.assertEqual(v["all"]["targets"],1)
        self.assertEqual(v["all"]["paired_targets"],1)
        self.assertEqual(v["all"]["previous"]["paired_share"],0.)
        self.assertEqual(v["all"]["recent"]["paired_share"],1.)
        self.assertEqual(v["all"]["recent"]["comparisons"],1)
        self.assertIsNone(v["flagged"]["recent"]["paired_share"])

    def test_explained_change_with_fixed_and_movable_flags(self):
        g = np.repeat(np.eye(3,dtype=bool),4,axis=1)
        hit = np.tile([True,True,False,False],3)
        p = SimpleNamespace(g=g,era=g.argmax(axis=0),cell=np.zeros(12,int),weight=np.ones(1),
                            hit=hit[:,None],y=np.zeros((12,1)),u=np.zeros((12,1),complex))
        flag = np.arange(12)==11
        p.y[11,0] = -10.
        p.u[11,0] = -1.
        key = 2*p.era+(~hit)
        loose = act.conditional(p,flag,key)
        self.assertEqual(loose["movable_endpoint_flags"],1)
        self.assertAlmostEqual(loose["pa"]["change"],-5.)
        self.assertAlmostEqual(loose["projection"]["expected_change"],0.)
        fixed = act.conditional(p,flag,2*key+flag)
        self.assertEqual(fixed["movable_endpoint_flags"],0)
        self.assertAlmostEqual(fixed["projection"]["expected_change"],-.5)
        self.assertEqual(fixed["pa"]["central_95"],[-5.,-5.])


if __name__=="__main__":
    unittest.main()
