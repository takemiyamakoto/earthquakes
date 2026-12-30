"""Geographic exclusion, interaction signs and conditional support."""
from importlib.util import find_spec
from itertools import product
from pathlib import Path
from types import SimpleNamespace
from xml.etree import ElementTree
import hashlib
import json
import unittest

from scripts import loading_downdip_plot as plot

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_downdip as d, loading_downdip_stats as s, loading_downdip_seven as seven

ROOT = Path(__file__).resolve().parents[1]
STUDY = ROOT/"research/loading"


@unittest.skipUnless(NUMPY,"requires the numerical study environment")
class Design(unittest.TestCase):
    def test_geography_crosses_date_line(self):
        lat = np.zeros(4)
        lon = np.array([-179.9,179.8,171.,-179.4])
        original,km,key = d.geography(lat,lon,[[0,-180]])
        np.testing.assert_array_equal(original,[True,True,False,False])
        self.assertEqual(key[0],key[1])
        self.assertNotEqual(key[0],key[3])
        self.assertLess(km[1],23.)
        self.assertGreater(km[2],700.)

    def test_opposition_gap_interaction_and_clock_columns(self):
        t,o,f = np.array(list(product([False,True],repeat=3))).T
        y = np.where(t&o&f,-.8,np.where(~t&~o&f,.2,0.))
        clock = np.column_stack([o,~o])
        y = np.column_stack([y,y])
        raw = s.totals(t,f,clock,y,1000.*y)
        v = s.contrasts(raw)
        np.testing.assert_allclose(v["t_closer_gap"][:,0],[-.8,.8])
        np.testing.assert_allclose(v["interaction"][:,1],[-600.,600.])
        np.testing.assert_allclose(v["all_gap"][:,0],[-.5,.5])
        np.testing.assert_array_equal(raw[...,0],1)
        x = SimpleNamespace(extension=t,opp=o,small=f,cos=y[:,0],pa=1000.*y[:,0])
        for g in (t,~t,t&~t):
            out = s.observed(x,g)
            self.assertIsNone(out["interaction"]["cosine"])
            self.assertEqual(out["n"],int(g.sum()))

    def test_constant_annual_blocks_and_unsupported_shifts(self):
        t,o,f = np.tile(np.array(list(product([False,True],repeat=3))),(2,1)).T
        y = -(t&o&f).astype(float)
        def clocks(z):
            return np.column_stack([z,z])
        x = SimpleNamespace(year=np.repeat([2016,2017],8),slab=np.repeat(["a","b"],8),
                            extension=t,small=f,cos=y,opp=o,pa=10*y,
                            phases=clocks(y),oppositions=clocks(o),excess=clocks(10*y))
        result = s.inference(x,np.ones(len(y),bool))["interaction"]["cosine"]
        for k in ("years","slabs","clock"):
            self.assertEqual(result[k]["central_95"],[-1.,-1.])
        self.assertEqual(result["clock_tail"],1.)
        x.oppositions[:,1] = False
        bad = s.inference(x,np.ones(len(y),bool))["interaction"]["cosine"]
        self.assertLess(bad["clock"]["draws"],s.DRAWS)
        self.assertGreater(bad["clock"]["draws"],0)

    def test_equal_place_endpoints_drop_one_sided_middle(self):
        region,era,opp = np.array(list(product(range(2),range(3),[False,True]))).T
        opp = opp.astype(bool)
        keep = ~((region==1)&(era==1)&opp)
        y = np.where((era==2)&opp,-1.,0.)
        x = SimpleNamespace(year=1995+10*era,era=era,opp=opp,cos=y,pa=y*200.,
                            small=(region==1)&(era==2)&opp,extension=region==1)
        v = s.endpoints(x,keep,region)
        self.assertEqual(v["all"]["counts"],[[2,2],[1,1],[2,2]])
        self.assertEqual(v["all"]["middle_places"],1)
        self.assertEqual(v["all"]["contrast"]["cosine"]["value"],1.)
        self.assertEqual(v["no_small"]["places"],1)
        self.assertEqual(v["no_small"]["change"]["pa"]["value"],0.)
        self.assertEqual(s.endpoints(x,keep&~opp,region)["all"]["places"],0)

    def test_seven_subsets_mix_and_unique_analogues(self):
        n = 15
        g = np.arange(n)<7
        t = np.ones(n,bool)
        t[[0,7]] = False
        y = np.arange(n,dtype=float)
        x = SimpleNamespace(cases=g,extension=t,cos=np.where(g,-1.,1.),pa=y,year=np.array(
            [2016,2016,2016,2018,2020,2021,2024]*2+[2025]),t=y,p=y,depth=y,offset=y,mw=y,
            stress=y,slab=y,fault=t)
        v = seven.subsets(x,~g)
        self.assertEqual(v["any"]["sets"],8)
        self.assertEqual(v["alignment"]["sets"],7)
        self.assertEqual(v["alignment_years"]["sets"],5)
        a = seven.analogues(x,~g)
        self.assertEqual((a["grids"],a["n"],a["mean"]),(7,7,1.))
        with self.assertRaises(ValueError):
            seven.subsets(x,np.ones(n,bool))


class Report(unittest.TestCase):
    def test_replay_and_coverage(self):
        v = json.loads((STUDY/"downdip-results.json").read_text())
        for k,path in [("plan","downdip-plan.md"),("previous","seven-results.json"),
                       ("checks","downdip-checks.md")]:
            self.assertEqual(v[k+"_sha256"],hashlib.sha256((STUDY/path).read_bytes()).hexdigest())
        svg = plot.figure(v)
        ElementTree.fromstring(svg)
        self.assertEqual(svg+"\n",(ROOT/"docs/downdip.svg").read_text())
        x = v["coverage"]
        self.assertEqual(sum(x[k] for k in ("no_grid","overlap","flat","no_tide","nearby",
                                            "original_grid","external")),x["n"])
        self.assertEqual(x["original"],272)
        self.assertEqual(sum(g["total"] for g in v["grid"].values()),x["external"])
        original = v["screens"]["original"]["all_opposing"]
        self.assertEqual(original["n"],7)
        self.assertAlmostEqual(original["cosine"],-.8106,places=4)
        for key in ("all_gap","t_closer_gap","interaction"):
            self.assertAlmostEqual(v["screens"]["external"][key]["cosine"],
                                   v["tests"][key]["cosine"]["value"])
