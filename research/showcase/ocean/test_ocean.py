"""Run after building the two aggregate files. No network or live catalog required."""
import unittest
import numpy as np
from scipy import sparse
from scipy.interpolate import RegularGridInterpolator

from shared import HOURS, NAMES, OMEGA, RESULTS, read, sha, as_complex, check_inputs
import records
import spatial
import transfer
import volume


class WaterLevels(unittest.TestCase):
    def test_clock(self):
        # UTide comparison in research/loading/src/elastic.rs.
        utc = np.datetime64("2000-01-01","D").astype(float)
        x = records.nodal(np.array([utc,utc+.25]))
        expected = [-.719258+.726324j,.998821+.001802j,.942494+.033441j,-.660249+.626432j]
        np.testing.assert_allclose(x[0],expected,atol=.015)
        self.assertAlmostEqual(x[1,1].real,-1)

    def test_uneven_sampling_and_datum_reset(self):
        t = np.arange(24*365)
        t = t[(t%17!=0)&((t<2200)|(t>=3200))]
        h = np.datetime64("1995-01-01","h").astype(int)+t
        truth = np.array([.21+.19j, .09-.2j, -.1j, .08, .03j, .01, -.01,.02-.02j])
        z = (records.basis(h/24)@truth).real+10*(t>4005)
        coef,_,_,diagnostics = records.fit(h,z)
        self.assertEqual(diagnostics["steps_over_3m"],1)
        np.testing.assert_allclose(coef,truth,atol=1e-10)

    def test_wrapped_delay_and_clock_offset(self):
        old = np.full((6,4),np.exp(np.deg2rad(179)*1j))
        new = np.full((6,4),np.exp(-np.deg2rad(179)*1j))
        v = records.change(old,new)
        np.testing.assert_allclose(v["delay_minutes"],-2*HOURS/6)
        np.testing.assert_allclose(np.diff(v["clock_sensitivity_minutes_95"]),24)

    def test_constant_ocean_and_rigid_coast(self):
        z = np.array([[10., 0., 10.],[20., 0., 30.],[10., 0., 45.]])
        edge = np.zeros_like(z,dtype=bool)
        edge[0] = True
        m = spatial.water.Basin(z,1.e3,1.e3,1.e-5,edge)
        fixed = m.forced(m.laplace,0,np.array([1j,0.]))
        np.testing.assert_allclose(fixed,[1j,0.,1j,0.,1j,0.],atol=1e-12)
        self.assertAlmostEqual(spatial.PA_PER_M,10055.25)


class Volume(unittest.TestCase):
    def test_recovery_agrees_with_reference(self):
        axes = (np.array([-5.,-2.,0,2,5]),)*2+(np.arange(0,12,3),)
        rng = np.random.default_rng(101)
        m = rng.uniform(4,30,size=(4,4,3))
        u = rng.normal(size=(5*5*4*3,4))
        positions = np.array([[.3,.3,3.2],[-.5,-2.5,5.8]])
        ip = volume.interpolation(axes,positions)
        actual = volume.stresses(ip,u,1.1*m,m)
        tensor = volume.fem.stress(axes,u,1.1*m,m)
        expected = RegularGridInterpolator(volume.fem.centers(axes),tensor)(positions)
        np.testing.assert_allclose(actual,expected,atol=1e-12)

    def test_complex_equilibrium(self):
        k = sparse.csr_matrix(np.array([[4.,1.],[1.,5.]]))
        mass = np.array([.5,1.])
        delta = 1j*1e-3*k
        force = np.array([[1+2j],[2-3j]])
        w = .01
        u,diag = volume.solve_dynamic(k,volume.factor(k),delta,mass,w,force)
        expected = np.linalg.solve((k+delta).toarray()-np.diag(mass*w*w),force)
        np.testing.assert_allclose(u,expected,atol=1e-10)
        self.assertLess(diag["relative_residual"],1e-10)

    def test_maxwell_limits(self):
        self.assertEqual(volume.maxwell(50.,0.,1e17),0)
        self.assertAlmostEqual(volume.maxwell(50.,1.,1e30).real,50.)
        # At ωτ=1 the loss modulus peaks. Positive under +iωt.
        self.assertEqual(volume.maxwell(50.,1.,5e10),25+25j)

    def test_hydrostatic_and_pure_shear(self):
        plane = np.array([[[0.,0.,1.],[0.,1.,0.]]])
        compression = -np.eye(3)[None,:,:,None]*np.full((1,1,1,4),1000.)
        c,p,u = transfer.resolve(compression,plane)
        np.testing.assert_allclose(c,-300.)
        np.testing.assert_allclose(p,500.)
        np.testing.assert_allclose(u,-500.)
        np.testing.assert_allclose(transfer.resolve(compression,plane,law="dry")[0],-600.)
        shear = np.zeros_like(compression)
        shear[:,0,1] = shear[:,1,0] = 25
        np.testing.assert_allclose(transfer.resolve(shear,plane)[0],25.)

    def test_diffusion_limits_and_degeneracy(self):
        D = transfer.local_response
        self.assertTrue(np.all(D(OMEGA,1e-30)==1))
        np.testing.assert_allclose(D(OMEGA,3e-17,0.),0)
        np.testing.assert_allclose(D(OMEGA,3e-17),D(OMEGA,12e-17,2))
        self.assertGreater(abs(D(OMEGA,3e-17)[1]),abs(D(OMEGA,3e-17)[3]))
        with self.assertRaises(ValueError):
            D(OMEGA,-1)

    def test_drained_walls_against_finite_differences(self):
        # Independent 1D pressure balance on [-1,1] m, at the four tidal periods.
        n = 160
        lap = sparse.diags([1.,-2.,1.],[-1,0,1],shape=(n-1,n-1))*(n/2)**2
        for w in OMEGA:
            x = sparse.linalg.spsolve((1j*w*sparse.eye(n-1)-1.e-4*lap).tocsc(),np.full(n-1,1j*w))
            self.assertLess(abs(x[n//2-1]-transfer.local_response(w,3e-17)),3e-5)

    def test_small_vectors_hidden(self):
        a = np.array([[0.,1.,1.,49.],[99.,50.,100.,50.]])
        b = a.astype(complex)*1j
        z = transfer.discrepancy(a,b)
        self.assertEqual(z["median_deg"],[None,90.,90.,90.])


class Replay(unittest.TestCase):
    def test_provenance_and_replay(self):
        g = read(RESULTS/"gauge-results.json")
        s = read(RESULTS/"stress-results.json")
        for k,v in check_inputs().items():
            self.assertEqual(g[k],v)
            self.assertEqual(s[k],v)
        self.assertEqual(s["gauge_results_sha256"],sha(RESULTS/"gauge-results.json"))
        self.assertAlmostEqual(s["prior"]["both"],.06839403865788343)
        self.assertEqual(s["prior_common_support"]["n"],78)
        self.assertLess(s["atlas_prior_max_abs_pa"],.001)
        self.assertEqual(s["order"],list(NAMES))
        for key,v in s["ocean"].items():
            for sim in v.values():
                self.assertLess(sim["continuity_relative_norm"],1e-6)
            self.assertEqual(len(v),10)
        self.assertEqual(len(s["scenarios"]),94)
        for case,v in s["scenarios"].items():
            if "_field_" in case:
                self.assertIn(case.replace("_field_","_disk_"),s["scenarios"])
        self.assertGreater(s["scenarios"]["w3_d18_field_100"]["stable"],70)

    def test_reference_not_assumed_continuous(self):
        g = read(RESULTS/"gauge-results.json")
        for code in ("033a","372a"):
            self.assertEqual(g["stations"][code]["hours_on_utc_dates"]["1993-10-08"],0)
        self.assertLess(max(g["paired"]["6"]["epochs"]["early"]["years"]),1998)
        self.assertFalse(g["stations"]["52405"]["years"]["2020"]["accepted"])
        for s in g["stations"].values():
            accepted = [int(y) for y,v in s["years"].items() if v["accepted"]]
            self.assertEqual(s["last_year"]["year"],max(accepted))
            self.assertEqual(s["last_year"]["training_years"],len(accepted)-1)

    def test_independent_inventory(self):
        import inventory
        s = read(RESULTS/"inventory.json")
        self.assertEqual(s["sources_sha256"],sha(inventory.PIN))
        self.assertEqual(len(s["passes"]),14)
        self.assertEqual(s["gauges"]["1993-10-08"]["extra_hours"],0)
        self.assertEqual(s["passes"][0]["centers"]["6"]["within_100"],0)
        self.assertEqual(s["passes"][3]["centers"]["6"]["within_100"],19)
        for r in s["passes"]:
            for v in r["centers"].values():
                self.assertLessEqual(v["within_100"],v["within_250"])

    def test_phase_discrimination_requires_support(self):
        for v in read(RESULTS/"stress-results.json")["simultaneous"].values():
            if sum(v["target"]["resolved"])<2:
                self.assertTrue(all(u["compatible"] is None for u in v["scenarios"].values()))


if __name__=="__main__":
    unittest.main()
