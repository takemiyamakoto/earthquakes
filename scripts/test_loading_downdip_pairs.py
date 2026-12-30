"""Support, sign, alignment and no-reuse checks for the down-dip pairs."""
from importlib.util import find_spec
from itertools import product
import json
from types import SimpleNamespace
import unittest

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_downdip_pairs as pairs


@unittest.skipUnless(NUMPY,"NumPy required for matching")
class PairTests(unittest.TestCase):
    def panel(self,n):
        return SimpleNamespace(slab=np.full(n,"a"),lat=np.zeros(n),lon=np.zeros(n),
            year=np.full(n,2015),depth=np.full(n,100.),mw=np.full(n,5.),stress=np.zeros(n),
            fault=np.zeros(n,int),t=np.full(n,10.),p=np.full(n,75.),opp=np.ones(n,bool),
            small=np.arange(n)%2==0,cos=np.zeros(n),pa=np.zeros(n))

    def take(self,x,strict=False):
        up = pairs.frame(x.lat,x.lon)[:,0]
        return pairs.make_pairs(x,np.ones(len(up),bool),up,strict)

    def test_assignment_agrees_with_exhaustive_search(self):
        rng = np.random.default_rng(84710)
        for n,m in product(range(5),repeat=2):
            for _ in range(5):
                a = rng.random((n,m))
                a[a<.5] = np.inf
                i,j = pairs.assign(a)
                self.assertEqual(len(i),len(set(i)))
                self.assertEqual(len(j),len(set(j)))
                best = (0,0.)
                for cols in product(range(-1,m),repeat=n):
                    keep = [(k,c) for k,c in enumerate(cols) if c>=0]
                    if len(keep)==len({c for k,c in keep}) and all(np.isfinite(a[k,c]) for k,c in keep):
                        best = min(best,(-len(keep),sum(a[k,c] for k,c in keep)))
                self.assertEqual(-len(i),best[0])
                self.assertAlmostEqual(a[i,j].sum(),best[1])
        i,j = pairs.assign(np.array([[0.,5.],[5.,np.inf]]))
        self.assertEqual(set(zip(i,j)),{(0,1),(1,0)})

    def test_geographic_time_depth_limits_and_exact_groups(self):
        x = self.panel(2)
        x.lon[:] = [179.7,-179.7]
        x.year[1] = 2018
        x.depth[1] = 125.
        self.assertEqual(len(self.take(x)[0]),1)
        for key,bad in (("lon",-178.),("year",2019),("depth",125.001),("slab","b"),("opp",False)):
            field = getattr(x,key)
            original = field[1]
            field[1] = bad
            self.assertEqual(len(self.take(x)[0]),0)
            field[1] = original
        for key,bad in (("fault",1),("t",80.)):
            field = getattr(x,key)
            original = field[1]
            field[1] = bad
            self.assertEqual(len(self.take(x)[0]),1)
            self.assertEqual(len(self.take(x,True)[0]),0)
            field[1] = original

    def test_stress_in_strict_cost_and_no_use_of_outcomes(self):
        x = self.panel(3)
        x.small[:] = [True,False,False]
        x.lon[2] = .1
        x.stress[1] = 100.
        self.assertEqual(self.take(x)[1].item(),1)
        self.assertEqual(self.take(x,True)[1].item(),2)
        x.pa[:] = np.nan
        x.cos[:] = np.nan
        self.assertEqual(self.take(x,True)[1].item(),2)

    def test_sign_subgroups_leave_year_and_absent_support(self):
        x = self.panel(6)
        x.opp[2:4] = False
        x.t[4:] = 80.
        x.year[4] = 2016
        x.cos[:] = [-1.,.5,.1,-.1,.4,.3]
        x.pa = 500*x.cos
        use = np.ones(6,bool)
        result = pairs.compare(x,use)
        json.dumps(result,allow_nan=False)
        table = result["strict"]
        self.assertEqual(table["pairs"],3)
        self.assertAlmostEqual(table["all"]["opposing"]["cosine"],-.7)
        self.assertAlmostEqual(table["all"]["gap"]["cosine"],-.9)
        self.assertAlmostEqual(table["t_closer"]["gap"]["pa"],-850.)
        self.assertIsNone(table["p_closer"]["gap"]["cosine"])
        self.assertAlmostEqual(table["without_2016"]["all"]["gap"]["cosine"],-1.7)
        self.assertEqual(table["all"]["gap"]["cosine_omit_year"]["valid"],1)
        self.assertEqual(table["balance"]["same_alignment"],1.)
        x.cos[4] = np.nan
        with self.assertRaises(ValueError):
            pairs.compare(x,use)
        empty = pairs.compare(x,~use)
        self.assertEqual(empty["strict"]["pairs"],0)
        self.assertIsNone(empty["local"]["all"]["gap"]["pa"])
        json.dumps(empty,allow_nan=False)
