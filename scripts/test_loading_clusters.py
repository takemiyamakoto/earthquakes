"""Point-process exposure, sequence membership and reweighted tidal contrasts."""
import hashlib
from importlib.util import find_spec
import json
from pathlib import Path
from types import SimpleNamespace
import unittest
from xml.etree import ElementTree

from scripts import loading_clusters_plot as plot

NUMPY = find_spec("numpy") is not None
if NUMPY:
    import numpy as np
    from scripts import loading_clusters as c, loading_cluster_rate as rate, loading_cluster_links as links

ROOT = Path(__file__).resolve().parents[1]
STUDY = ROOT/"research/loading"


@unittest.skipUnless(NUMPY,"NumPy required for the sequence fit")
class Rates(unittest.TestCase):
    def test_omori_normalization_and_domain(self):
        for p in (1.,1.1):
            density,cdf = rate.omori(np.array([-1.,0.,.5,1.,365.,366.]),p=p)
            np.testing.assert_allclose(cdf[[0,1,4,5]],[0,0,1,1])
            np.testing.assert_allclose(density[[0,1,5]],0.)
            self.assertGreater(density[2],density[3])
            self.assertGreater(density[4],0.)
            x = np.geomspace(1.e-8,365,10001)
            y,_ = rate.omori((x[1:]+x[:-1])*.5,p=p)
            self.assertAlmostEqual(y @ np.diff(x),1.,places=5)

    def test_space_time_integral_includes_empty_years_and_crosses_dateline(self):
        center = np.array([[0.,-180.]])
        t = rate.BOUND[10]-.25
        a = np.array([[t,0.,179.8,110.,5.]])
        b = np.array([[t+1.,0.,-179.8,110.,5.]])
        v = rate.fields(a,center)
        self.assertEqual(v.history[0],0.)
        self.assertEqual(len(v.exposure),49)
        self.assertEqual(np.count_nonzero(v.exposure),2)
        xyz,h = rate.coordinates(a,center[0])
        self.assertAlmostEqual(xyz[0,1],-.2*rate.KM)
        mass = np.prod([rate.mass(x,y,15.)[0] for x,y in zip(xyz.T,h)])
        self.assertAlmostEqual(v.exposure.sum(),mass)
        self.assertAlmostEqual(v.exposure[9,0],mass*rate.omori(.25)[1])
        both = rate.fields(np.vstack([a,b]),center,average=True)
        np.testing.assert_allclose(both.history,[0.,mass*rate.omori(1.)[0]])
        self.assertAlmostEqual(both.exposure.sum(),2.*mass)
        np.testing.assert_allclose(both.recent,both.history)

    def test_rolling_uses_only_preceding_fit_and_includes_compensator(self):
        v = SimpleNamespace(ids=np.arange(3),cell=np.array([0,0,0]),year=np.array([1984,1986,1987]),
                            history=np.array([.5,.9,.1]),recent=np.array([.4,.7,.01]),
                            exposure=np.ones((49,1)))
        z,week,report = rate.rolling(v)
        self.assertLess(week[1],z[1])
        self.assertEqual(z[0],0.)
        first = report["by_year"][0]
        self.assertAlmostEqual(sum(first["gain_by_cell"]),first["log_ratio"]-first["integral"]+first["baseline"])
        v.history[-1] = 100.
        v.exposure[10:] = 500.
        later,_,other = rate.rolling(v)
        self.assertEqual(first,other["by_year"][0])
        self.assertEqual(z[1],later[1])
        self.assertEqual(first["k"],rate.estimate(np.array([0]),np.array([.5]),
                         rate.BOUND[9]-rate.BOUND[0],np.array([9.]))[-1])

    def test_links_use_all_events_including_an_unselected_bridge(self):
        e = np.array([[0,0,179.8,90.,5.6],[7,0,-179.8,115.,5.2],
                      [13,0,-179.7,150.,5.1],[14,0,-179.8,112.,4.9],[21,0,-179.8,111.,5.]])
        q = links.links(e,np.array([0,1,2,4]))
        np.testing.assert_array_equal(q.quiet,[True,False,True,True])
        np.testing.assert_array_equal(q.quiet5,[True,False,False,True])
        np.testing.assert_array_equal(q.compact,[False,True,False,False])
        np.testing.assert_array_equal(q.families["wide"],[0,0,0,4])
        w,first,info = links.family_weights(q.families["wide"],q.quiet)
        np.testing.assert_allclose(w,[.5,0,.5,1.])
        np.testing.assert_array_equal(first,[True,False,False,True])
        self.assertEqual(info["largest"],2)
        self.assertEqual(info["families"],2)

    def test_fractional_background_votes_keep_cell_shares(self):
        p = SimpleNamespace(cell=np.tile([0,0,1],3),g=np.repeat(np.eye(3,dtype=bool),3,axis=1),
                            weight=np.array([.2,.8]))
        row = c.balance(p,np.tile([.1,.3,.2],3))[0]
        np.testing.assert_allclose(row,np.tile([.05,.15,.8],3))
        with self.assertRaises(ValueError):
            c.balance(p,-row)

    def test_shuffle_keeps_half_membership_and_constant_votes(self):
        g = np.repeat(np.eye(3,dtype=bool),8,axis=1)
        p = SimpleNamespace(g=g,era=g.argmax(axis=0),cell=np.zeros(24,int),weight=np.ones(1),
                            hit=np.tile([True,False],12)[:,None],y=np.arange(24.)[:,None],
                            u=np.ones((24,1),complex))
        q = SimpleNamespace(quiet=np.ones(24,bool),quiet5=np.arange(24)%3!=0)
        v = c.shuffle(p,q,np.full(24,.125))
        self.assertEqual(v["strict"]["pa"]["draws"],1999)
        self.assertEqual(v["background"]["pa"]["central_95"],[0.,0.])
        self.assertEqual(v["strict"]["projection"]["central_95"],[0.,0.])


class Published(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.r = json.loads((STUDY/"clusters-results.json").read_text())

    def test_prior_panels_and_distribution_controls(self):
        r = self.r
        for name,k in (("magnitude-results.json","previous_sha256"),("clusters-plan.md","plan_sha256"),
                       ("clusters-checks.md","checks_sha256")):
            self.assertEqual(hashlib.sha256((STUDY/name).read_bytes()).hexdigest(),r[k])
        prior = json.loads((STUDY/"magnitude-results.json").read_text())
        self.assertEqual(r["centers"],sum((v["cells"] for v in prior["regions"]),[]))
        for k in ("projection","pa"):
            self.assertAlmostEqual(r["samples"]["original"][k],prior["samples"]["expanded"][k])
            self.assertAlmostEqual(r["controlled"]["original"]["adjusted"][k],prior["mix"]["magnitude"][k])
            for old,new in (("quiet5","strict"),("all","all")):
                self.assertAlmostEqual(r["samples"][new][k],prior["checks"][old]["observed"][k])
            self.assertAlmostEqual(sum(v[k] for v in r["split"].values()),
                  r["samples"]["strict"][k]-r["samples"]["original"][k])
            for v in r["shifts"].values():
                for name,data in v.items():
                    self.assertAlmostEqual(data[k]["observed"],r["samples"][name][k])

    def test_score_and_counts(self):
        s = self.r["score"]
        self.assertEqual(sum(v["n"] for v in s["by_year"]),310)
        self.assertEqual([v["year"] for v in s["by_year"]],list(range(1986,2026)))
        self.assertAlmostEqual(s["gain_nats"]*310,sum(s["gain_by_cell"]))
        self.assertAlmostEqual(s["gain_nats"]*310,sum(v["gain_nats"]*v["n"] for v in s["regions"]))
        self.assertEqual(sum(v["n"] for v in self.r["groups"].values()),310)
        for v in self.r["groups"].values():
            self.assertTrue(0.<=v["week"]<=v["prob"]<=1.)
        for v in self.r["samples"].values():
            self.assertEqual(v["n"],sum(map(sum,v["counts"])))
            for key in ("pa","projection"):
                a,b = [v["halves"][h][key] for h in ("reinforcing","opposing")]
                self.assertAlmostEqual(v[key],a[2]-a[0]-b[2]+b[0])

    def test_plot(self):
        svg = plot.figure(self.r)
        ElementTree.fromstring(svg)
        self.assertEqual(svg,(ROOT/"docs/clusters.svg").read_text())


if __name__=="__main__":
    unittest.main()
