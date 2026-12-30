//! Fixed-grain olivine creep after Kelemen & Hirth (2007), supplement
//! S1–S3, doi:10.1038/nature05717. These are the dislocation, diffusion
//! and grain-boundary sliding terms. We omit low-temperature plasticity,
//! pressure dependence of the activation energies and grain evolution.

/// Volumetric heat capacity in J/(m³ K) and diffusivity in m²/s.
/// Reference mantle properties as in doi:10.1029/2008GL036059.
pub const CAPACITY: f64 = 3300. * 1250.;
pub const KAPPA: f64 = 1e-6;
const R: f64 = 8.314;

pub struct Flow {
    /// Signed shear strain rate in 1/s. The work rate τ f is nonnegative.
    pub strain_rate: f64,
    /// Dimensionless ratio of thermal feedback to local damping.
    pub gain: f64,
}

/// Return f, ∂f/∂τ in 1/(Pa s) and ∂f/∂T in 1/(K s).
fn derivatives(tau_pa: f64, kelvin: f64, grain_um: f64) -> (f64, f64, f64) {
    assert!(kelvin > 0. && grain_um > 0.);
    // The experimental prefactors take MPa, micrometers and kelvin.
    // Factor out one power of signed stress so the derivative at zero
    // retains the linear diffusion term without division by stress.
    let s = tau_pa * 1e-6;
    let power = s * s * s.abs().sqrt();
    let rt = R * kelvin;
    let dislocation = 1e5 * power * (-530_000. / rt).exp();
    let diffusion = (1e9 / grain_um.powi(3)) * (-375_000. / rt).exp();
    let sliding = (6500. / grain_um.powi(2)) * power * (-400_000. / rt).exp();
    let f = s * (dislocation + diffusion + sliding);
    let stress = 1e-6 * (3.5 * (dislocation + sliding) + diffusion);
    let temperature =
        s * (530_000. * dislocation + 375_000. * diffusion + 400_000. * sliding) / (rt * kelvin);
    (f, stress, temperature)
}

/// For τ' = loading − k f and T' = τ f/C − β(T − T₀), the Jacobian
/// trace is τ f_T/C − (β + k f_τ). A gain above one means locally
/// positive trace. A transient crossing does not establish runaway.
/// k is spring stiffness times band width in Pa, β a cooling rate in 1/s.
pub fn flow(tau_pa: f64, kelvin: f64, grain_um: f64, stiffness_pa: f64, cooling_s: f64) -> Flow {
    assert!(stiffness_pa >= 0. && cooling_s >= 0.);
    let (strain_rate, stress, temperature) = derivatives(tau_pa, kelvin, grain_um);
    let damping = cooling_s + stiffness_pa * stress;
    assert!(damping > 0.);
    Flow {
        strain_rate,
        gain: tau_pa * temperature / (CAPACITY * damping),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(value: f64, expected: f64, tolerance: f64) {
        assert!(
            (value - expected).abs() <= tolerance * expected.abs(),
            "{value:e} vs {expected:e}"
        );
    }

    #[test]
    fn signed_stress_and_analytic_derivatives() {
        for tau in [-80e6, 0., 80e6] {
            let t = 973.15;
            let f = |s, k| derivatives(s, k, 50.).0;
            let (rate, ds, dt) = derivatives(tau, t, 50.);
            assert!(tau * rate >= 0. && ds > 0.);
            close(rate, -f(-tau, t), 1e-14);
            close(ds, (f(tau + 100., t) - f(tau - 100., t)) / 200., 1e-7);
            close(dt, (f(tau, t + 0.001) - f(tau, t - 0.001)) / 0.002, 1e-7);
        }
    }

    #[test]
    fn fixed_grain_reference_rates_and_feedback() {
        // One-meter band with a 100 m diffusion zone, τ = 80 MPa.
        let beta = KAPPA / (1. * 100.);
        for (celsius, grain, rate, gain) in [
            (700., 50., 8.79397681e-15, 8.37695731e-7),
            (800., 10., 5.47159006e-11, 0.00420520329),
            (950., 5., 7.16875279e-8, 2.64050271),
        ] {
            let f = flow(80e6, celsius + 273.15, grain, 5e6, beta);
            close(f.strain_rate, rate, 1e-8);
            close(f.gain, gain, 1e-8);
            close(
                flow(-80e6, celsius + 273.15, grain, 5e6, beta).gain,
                gain,
                1e-8,
            );
        }
        let cold = flow(0., 973.15, 50., 5e6, beta);
        assert_eq!(cold.strain_rate, 0.);
        assert_eq!(cold.gain, 0.);
    }

    #[test]
    fn work_and_slip_units() {
        let f = flow(80e6, 1073.15, 10., 5e6, KAPPA / 100.);
        let seconds = 365.25 * 86400.;
        let mm_per_year = f.strain_rate * seconds * 1000.; // one-meter band
        let kelvin_per_year = 80e6 * f.strain_rate * seconds / CAPACITY;
        close(mm_per_year, 1.72670250, 1e-8);
        close(kelvin_per_year, 0.0334875637, 1e-8);
    }
}
