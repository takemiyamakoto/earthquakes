"""Tests use synthetic observations except the archived identity checks."""
import json
import tempfile
import unittest
from pathlib import Path
import numpy as np

import archive
import labels
import lag
import availability
import injections
import waveforms as w


class Archive(unittest.TestCase):
    def test_plan_and_request_scope(self):
        self.assertEqual(len(archive.verify_plan()),64)
        book=json.loads(archive.MANIFEST.read_bytes())['files']
        tasks=dict(archive.requests(archive.selected()))
        self.assertEqual(set(tasks),set(book))
        self.assertEqual(len(set(k.casefold() for k in tasks)),len(tasks))
        for k,url in tasks.items():
            self.assertEqual(book[k]['url'],url)
            self.assertNotIn("2027",url)
            if k.endswith('.mseed'):
                self.assertIn('endtime=',url)
        with self.assertRaises(ValueError):
            next(archive.catalog([(2027,1)]))

    def test_later_windows(self):
        book=json.loads(lag.MANIFEST.read_bytes())['files']
        tasks=dict(lag.requests(archive.selected()))
        self.assertEqual({k:r['url'] for k,r in book.items()},tasks)
        self.assertEqual(len(tasks),5)
        self.assertTrue(all("1995-04-23" in u or "2016-04-18" in u or "2016-10-12" in u
                            for u in tasks.values()))

    def test_no_digest_drift(self):
        with tempfile.TemporaryDirectory(dir=archive.CACHE) as tmp:
            path=Path(tmp)/'x'
            path.write_bytes(b'abc')
            rec=dict(status=200,sha256=archive.sha(b'abc'),bytes=3)
            self.assertTrue(archive.verify(path,rec))
            path.write_bytes(b'xyz')
            with self.assertRaises(ValueError):
                archive.verify(path,rec)

    def test_days_missing_and_duplicate(self):
        lines=['Percent Availability Metric','value,target,start,end,lddate',
               '100,IU.GUMO..BHZ.M,1993/10/01 00:00:00,1993/10/01 23:59:59,unknown']
        day=availability.date(1993,10,1)
        self.assertEqual(availability.parse(lines,day)['IU.GUMO..BHZ.M'],[1.]+[None]*7)
        with self.assertRaises(ValueError):
            availability.parse(lines+lines[-1:],day)


class Sensitivity(unittest.TestCase):
    def test_lag_uses_past_only(self):
        data=np.array([[0.,2.,127.,100.,5.8],[3.,7.,127.,100.,6.],[4.,2.,127.,100.,5.7]])
        got=labels.colocated_lag(data,data)
        np.testing.assert_array_equal(got,[np.inf,np.inf,4.])

    def test_size_law(self):
        self.assertAlmostEqual(float(labels.relative_reporting(9,1,3.8,4.8)),1.)
        self.assertTrue(np.isnan(labels.relative_reporting(0,0,4.,4.75)))

    def test_screen(self):
        prior=np.array([[[-7.,2.,127.,95.,4.],[-10/1440,2.,127.,120.,4.5],
                         [-1.,2.,127.,120.,4.75],[-1.,2.,127.,94.99,4.2],
                         [-1.,2.,127.6,120.,4.2]]])
        after=np.broadcast_to([0.,2.,127.,120.,5.],prior.shape)
        np.testing.assert_array_equal(labels.close(prior,after),[[True,False,False,False,False]])

    def test_uncertainty_units(self):
        base=np.array([[10.,0.,127.,95.,4.]])
        result=labels.jitter(base,np.array([[2/86400.,10.,4.,.12]]),np.ones((1,1,5)))[0,0]
        self.assertAlmostEqual(86400*(result[0]-10.),2.)
        self.assertAlmostEqual(6371*np.radians(np.hypot(result[1],result[2]-127)),10.)
        self.assertAlmostEqual(result[3],99.)
        self.assertAlmostEqual(result[4],4.12)


class Detector(unittest.TestCase):
    def test_windows_mask_duplicates_and_outage(self):
        t=w.SAMPLE
        y=np.array([np.sin(t*8)*(1+20*((t>phase)&(t<phase+1))) for phase in (-9,-6,-3,8)])
        active,ratios,_=w.detector(y)
        self.assertTrue((ratios>3.).all())
        self.assertTrue(w.coincide(active,[0,1,2]))
        self.assertFalse(w.coincide(active,[0,1,3]))
        self.assertIsNone(w.coincide(active,[1,2]))
        self.assertIsNone(w.coincide(active,[1,1,2]))
        self.assertFalse(w.detector(np.zeros_like(y))[0].any())
        y[0,0]=np.nan
        with self.assertRaises(ValueError):
            w.detector(y)

    def test_blind_key_and_paired_background(self):
        noise=np.broadcast_to(np.sin(w.SAMPLE*8),(2,3,len(w.SAMPLE)))
        trials,key=injections.blind(noise,np.ones(3)*1000,100.,np.random.default_rng(914117))
        self.assertFalse(np.array_equal(key,np.arange(len(key))))
        restored=trials[key].reshape(2,len(injections.LEVELS),3,-1)
        np.testing.assert_array_equal(restored[:,0],noise)
        decision=injections.observed(trials,list('xyz'),{'all':set('xyz'),'two':set('xy')})
        matched=decision[key].reshape(2,-1,2)
        self.assertTrue((matched[:,0,0]==0).all())
        self.assertTrue((matched[:,-1,0]==1).all())
        self.assertTrue((matched[:,:,1]==-1).all())

    def test_paired_mask_reference_is_order_independent(self):
        observed=np.array([[[0,1]],[[0,1]]])
        groups=[(n,'early',6,80,'night','day1','after') for n in ('A','B')]
        summary=injections.summarize(observed,groups,{'common':[], 'full':[]})
        self.assertEqual(summary['all']['networks']['common']['full_minus_mask_95'],[[1.,1.]])
        self.assertNotIn('full_minus_mask_95',summary['all']['networks']['full'])

    def test_network_intersection_uses_controls(self):
        sample=lambda s:dict(traces={k:None for k in s})
        obs={('93',0):sample('abc'),('95',0):sample('abc'),('93',-1):sample('ab'),
             ('95',-1):sample('bc')}
        networks=w.stations(obs)
        self.assertEqual(networks['common'],{'b'})
        self.assertEqual(networks['as_1993'],set('ab'))


if __name__=='__main__':
    unittest.main()
