//! One-way pressure diffusion for exp(i k x + i ω t), depth positive down.
//! Within each homogeneous isotropic elastic layer without body forces,
//! taking the divergence of the Navier equations gives ∇² tr(σ) = 0.
//! Thus pᵤ = −B tr(σ)/3 solves (iω − D∇²)p = iω pᵤ inside the layer.
//! Add only the homogeneous solution that restores the boundary and
//! interface conditions. Assume uniform diffusivity and conductivity.
//! See Crone & Wilcock (2005), doi:10.1029/2004GC000905, for the uniform
//! column limit. These are scenarios, not measured properties of faults.
use num_complex::Complex64 as C;
use std::f64::consts::{PI, TAU};

/// Hydraulic diffusivity in square metres per second.
pub const DIFFUSIVITIES: [f64; 3] = [0.1, 1., 10.];
/// Mean periods of M2, S2, K1, O1 in the same order as the ocean grid.
pub const PERIOD_HOURS: [f64; 4] = [12.420601, 12., 23.934470, 25.819342];

/// Below minus above for undrained pressure per unit ocean pressure.
#[derive(Default, Clone, Copy, Debug)]
pub struct Jump {
    pub depth: f64, // km below the loading surface
    pub value: f64,
    pub derivative: f64, // pressure gradient per km
}

/// E-folding length for a horizontally uniform oscillating boundary.
pub fn skin_km(d: f64, period_hours: f64) -> f64 {
    (d * period_hours * 3600. / PI).sqrt() / 1000.
}

/// Positive-real-part root of k² + iω/D, with k and q in rad/km.
fn wavenumber(k: f64, d: f64, period_hours: f64) -> C {
    let beta = TAU * 1e6 / (period_hours * 3600. * d);
    let k2 = k * k;
    let real = (0.5 * ((k2 * k2 + beta * beta).sqrt() + k2)).sqrt();
    C::new(real, beta / (2. * real))
}

/// Complex correction to add to local pᵤ for unit ocean pressure.
/// The result is indexed by diffusivity and tidal constituent. The
/// receiver lies on the lower side of an interface at exactly z.
pub fn correction(k: f64, z: f64, surface_undrained: f64, jumps: &[Jump]) -> [[C; 4]; 3] {
    correction_for(k, z, surface_undrained, jumps, DIFFUSIVITIES)
}

pub(crate) fn correction_for<const N: usize>(
    k: f64,
    z: f64,
    surface_undrained: f64,
    jumps: &[Jump],
    diffusivities: [f64; N],
) -> [[C; 4]; N] {
    let nearest = jumps.iter().fold(z, |r, j| r.min((z - j.depth).abs()));
    // The largest skin length in these scenarios is 0.544 km. A nonzero
    // horizontal wavenumber only shortens it. Skip propagators smaller
    // than exp(−80) ≈ 1.8e−35, before multiplication by jump amplitudes.
    const LIMIT: f64 = 80.;
    let max_d = diffusivities.iter().copied().fold(0., f64::max);
    if nearest > LIMIT * skin_km(max_d, PERIOD_HOURS[3]) {
        return [[C::default(); 4]; N];
    }
    diffusivities.map(|d| {
        PERIOD_HOURS.map(|period| {
            if nearest > LIMIT * skin_km(d, period) {
                return C::default();
            }
            let q = wavenumber(k, d, period);
            let decay = |r: f64| C::from_polar((-q.re * r).exp(), -q.im * r);
            let mut out = C::default();
            if z * q.re <= LIMIT {
                out = (1. - surface_undrained) * decay(z);
            }
            for j in jumps {
                let dz = z - j.depth;
                if dz.abs() * q.re > LIMIT {
                    continue;
                }
                // A exp(−q|dz|) supplies a derivative jump −2qA. The
                // antisymmetric term supplies the pressure jump −J.
                let a = (0.5 * j.derivative) / q;
                let half = 0.5 * j.value;
                let above = a + half;
                out += (if dz < 0. { above } else { a - half }) * decay(dz.abs());
                // Opposite image at −depth keeps surface pressure fixed.
                if (z + j.depth) * q.re <= LIMIT {
                    out -= above * decay(z + j.depth);
                }
            }
            out
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn column_solution_preserves_the_instantaneous_part() {
        let skin = skin_km(1., PERIOD_HOURS[0]);
        assert!((skin - 0.119302).abs() < 1e-6);
        let p = correction(0., skin, 0.4, &[])[1][0] + 0.4;
        let expected = C::from_polar(0.6 / std::f64::consts::E, -1.) + 0.4;
        assert!((p - expected).norm() < 1e-12);
        assert_eq!(correction(0., 70., 0.4, &[]), [[C::default(); 4]; 3]);
        assert!(DIFFUSIVITIES
            .into_iter()
            .all(|d| PERIOD_HOURS.into_iter().all(|t| skin_km(d, t) < 0.545)));
    }

    #[test]
    fn images_keep_unit_pressure_at_the_surface() {
        let jumps = [
            Jump {
                depth: 0.05,
                value: -0.34,
                derivative: 0.3,
            },
            Jump {
                depth: 0.11,
                value: 0.12,
                derivative: -0.7,
            },
        ];
        for v in correction(1.2, 0., 0.35, &jumps).into_iter().flatten() {
            assert!((v + 0.35 - 1.).norm() < 1e-12);
        }
    }

    #[test]
    fn interface_restores_pressure_and_flux() {
        // Piecewise harmonic pᵤ with independent pressure and slope jumps.
        let k: f64 = 0.6;
        let h: f64 = 0.15;
        let j = Jump {
            depth: h,
            value: 0.3,
            derivative: -0.36,
        };
        let pressure = |z: f64| {
            let x = k * (z - h);
            let u = if z < h {
                0.5 * x.cosh() - 0.2 * x.sinh()
            } else {
                0.8 * (-x).exp()
            };
            let top = 0.5 * (k * h).cosh() + 0.2 * (k * h).sinh();
            correction(k, z, top, &[j])[2][0] + u
        };
        let step = 1e-5;
        let p = pressure(h);
        let extrapolated = 2. * pressure(h - step) - pressure(h - 2. * step);
        assert!((p - extrapolated).norm() < 1e-8);
        let slope = |dx: f64| (-3. * p + 4. * pressure(h + dx) - pressure(h + 2. * dx)) / (2. * dx);
        assert!((slope(step) - slope(-step)).norm() < 1e-7);
    }

    #[test]
    fn local_interface_survives_far_below_the_seabed() {
        let j = Jump {
            depth: 75.,
            value: 0.2,
            derivative: 0.,
        };
        let c = correction(0.8, j.depth, 0., &[j]);
        for v in c.into_iter().flatten() {
            assert!((v + 0.1).norm() < 1e-12);
        }
        let q = wavenumber(0.8, 1., PERIOD_HOURS[0]);
        assert!((q * q - C::new(0.64, TAU * 1e6 / (PERIOD_HOURS[0] * 3600.))).norm() < 1e-11);
    }
}
