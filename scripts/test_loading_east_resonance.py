"""Synthetic checks for the independent barotropic frequency sweep."""
from importlib.util import find_spec
import unittest

READY = find_spec("numpy") is not None and find_spec("scipy") is not None
if READY:
    import numpy as np
    from scripts import loading_east_resonance as r


@unittest.skipUnless(READY,"NumPy and SciPy required for the forced shallow-water calculation")
class RegionalTides(unittest.TestCase):
    def test_constant_height_zero_flux_and_rotation_skew(self):
        depth = np.array([[5.,0.,5.],[2.,1.,4.],[6.,0.,1.]])
        a,b = r.operators(depth,2.,3.)
        np.testing.assert_allclose(a.toarray(),a.T.toarray(),atol=1.e-14)
        np.testing.assert_allclose(b.toarray(),-b.T.toarray(),atol=1.e-14)
        self.assertGreater(abs(b.toarray()).max(),0.)
        for m in (a,b):
            np.testing.assert_allclose(m @ np.ones(a.shape[0]),0.,atol=1.e-14)
        coast = np.zeros_like(depth,bool)
        coast[0,:] = True
        model = r.Basin(depth,2.,3.,.001,coast)
        np.testing.assert_allclose(model.forced(model.laplace,0.,np.array([2j,2j])),2j)

    def test_damped_channel_phasor_units_and_convergence(self):
        # Constant depth. At the closed end the derivative vanishes
        # half a grid step beyond the last node.
        frequency,drag,h = 1.93,20.,120.
        w = frequency*2*np.pi/86400.
        k = np.sqrt((w*w-1j*w/(drag*3600))/(9.81*h))
        errors = []
        for n in (20,80):
            step = 900000./n
            z = np.full((1,n+1),h)
            edge = np.zeros_like(z,bool)
            edge[:,0] = True
            model = r.Basin(z,step,step,0.,edge)
            value = model.solve(frequency,drag,np.array([[1.,2j]]))
            length = (n+.5)*step
            analytic = np.cos(k*(length-np.arange(n+1)*step))/np.cos(k*length)
            errors.append(abs(value[:,0]-analytic).max())
            np.testing.assert_allclose(value[:,1],2j*value[:,0],atol=1.e-11)
        self.assertLess(errors[1],errors[0]/10)
        self.assertLess(errors[1],.0004)

    def test_resonance_and_no_cross_coast_flux(self):
        # Two basins separated by land. A channel of quarter-wavelength
        # should peak at the tuned frequency. The unforced channel stays still.
        h,n = 100.,50
        f = 2.
        step = np.sqrt(9.81*h)*86400./(4*f*(n+.5))
        z = np.full((3,n+1),h)
        z[1,:] = 0.
        edge = np.zeros_like(z,bool)
        edge[:,0] = True
        model = r.Basin(z,step,step,0.,edge)
        def gain(freq):
            v = model.solve(freq,72.,np.array([1.,0.]))
            np.testing.assert_allclose(v[n+1:],0.)
            return abs(v[n])
        self.assertGreater(gain(f),4*max(gain(1.8),gain(2.2)))
        with self.assertRaises(ValueError):
            model.solve(2.,0.,np.array([1.,0.]))
        with self.assertRaises(ValueError):
            model.solve(2.,72.,np.array([1.]))

    def test_frequency_control_and_phase_sign(self):
        ref = np.ones(6,complex)
        mean = 1j*(1+(r.FREQUENCY-r.M2))
        v = r.diagnostic(r.M2,ref,1j*ref,mean,abs(mean))
        self.assertAlmostEqual(v["phase_error_deg"],90.)
        np.testing.assert_allclose(v["model_to_got"],[0.,1.])
        np.testing.assert_allclose(v["smooth_to_model"],[1.,0.])
        self.assertAlmostEqual(v["gain_over_shoulders"],1.)
