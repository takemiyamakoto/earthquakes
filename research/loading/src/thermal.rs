//! Annual thermoelastic stress at depth. The direct heating term decays
//! within metres. We retain Berger's longer-range elastic term.
use crate::elastic::{complex, grid, offset, Tensor, Wave, NU};
use crate::{weather::Location, Error, Event};
use num_complex::Complex64 as C;
use std::f64::consts::TAU;
use std::path::Path;

const OMEGA: f64 = TAU / 365.2425; // radians per day
const DIFFUSIVITY: f64 = 1e-6; // m²/s
const EXPANSION: f64 = 1e-5; // /K
const YOUNG_KPA: f64 = 75e6;
const N: usize = 9;
const SPACING: f64 = 275e3; // m

pub struct Ground(Vec<u8>);

impl Ground {
    pub fn read(root: &Path) -> Result<Self, Error> {
        Ok(Self(grid(root, "ground", 73 * 144)?))
    }

    pub fn at(&self, e: &Event) -> Wave {
        let patch = std::array::from_fn(|j| {
            let delta = |i: usize| (i as f64 - (N / 2) as f64) * SPACING / 1000.;
            let (lat, lon) = offset(e.lat, e.lon, delta(j / N), delta(j % N));
            Location::new(lat, lon)
                .0
                .into_iter()
                .map(|(cell, w)| complex(&self.0, cell) * w)
                .sum()
        });
        stress(&patch, e.depth * 1000.)
    }
}

fn skin_depth() -> f64 {
    (2. * DIFFUSIVITY * 86400. / OMEGA).sqrt()
}

/// Transfer for one traveling wave, exp(i k·x + i ωt), x horizontal.
/// The shear changes sign on converting positive down to local up.
fn transfer(ks: f64, ke: f64, depth: f64) -> Wave {
    let k = ks.hypot(ke);
    if k == 0. {
        return [C::default(); 6];
    }
    let (s, e) = (ks / k, ke / k);
    let h = k * depth;
    let factor = YOUNG_KPA * EXPANSION * k * (-h).exp() * skin_depth() / (1. - NU) / C::new(1., 1.);
    let b = 2. * NU;
    let a = 2. - h - b;
    [
        C::from(h),
        C::from(b + a * s * s),
        C::from(b + a * e * e),
        C::new(0., (h - 1.) * s),
        C::new(0., (h - 1.) * e),
        C::from(a * s * e),
    ]
    .map(|v| v * factor)
}

/// A local, periodic two-dimensional Fourier series. The center is the
/// origin, so all spatial phases at the receiver are zero. Use odd N to
/// avoid an unpaired Nyquist wave contributing spurious shear.
fn stress(patch: &[C; N * N], depth: f64) -> Wave {
    let mut result = [C::default(); 6];
    let mid = N as i32 / 2;
    let step = TAU / (N as f64 * SPACING);
    let rotations: [C; N] = std::array::from_fn(|j| C::from_polar(1., -TAU * j as f64 / N as f64));
    for s in -mid..=mid {
        for e in -mid..=mid {
            if s == 0 && e == 0 {
                continue;
            }
            let coeff: C = patch
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    let m = s * ((i / N) as i32 - mid) + e * ((i % N) as i32 - mid);
                    t * rotations[m.rem_euclid(N as i32) as usize]
                })
                .sum::<C>()
                / (N * N) as f64;
            for (v, w) in
                result
                    .iter_mut()
                    .zip(transfer(step * f64::from(s), step * f64::from(e), depth))
            {
                *v += coeff * w;
            }
        }
    }
    result
}

pub fn evaluate(wave: Wave, time: f64) -> Tensor {
    let phase = C::from_polar(1., OMEGA * time);
    wave.map(|x| (x * phase).re)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniform_heating_drops_out_and_skin_depth_is_in_metres() {
        assert!((skin_depth() - 3.17).abs() < 0.01);
        let uniform = stress(&[C::new(10., 5.); N * N], 15000.);
        assert!(uniform.iter().all(|x| x.norm() < 1e-12));
    }

    #[test]
    fn cosine_crest_has_no_shear_and_a_45_degree_lag() {
        let phase = |i: usize| TAU * (i % N) as f64 / N as f64 - TAU * (N / 2) as f64 / N as f64;
        let crest = stress(&std::array::from_fn(|i| C::from(phase(i).cos())), 15000.);
        let east = transfer(0., TAU / (N as f64 * SPACING), 15000.);
        assert!((crest[2] - east[2]).norm() < 1e-12);
        assert!(crest[2].re > crest[1].re && crest[1].re > 0.);
        assert!((crest[2].arg() + TAU / 8.).abs() < 1e-12);
        assert!(crest[3..].iter().all(|x| x.norm() < 1e-12));
        let slope = stress(&std::array::from_fn(|i| C::from(phase(i).sin())), 15000.);
        assert!(slope[4].re < 0.);
        assert!(slope[..3].iter().all(|x| x.norm() < 1e-12));
    }

    #[test]
    fn stress_size_at_a_known_wavelength() {
        let w = transfer(TAU / 1.2e6, 0., 15e3);
        assert!((w[1].norm() * 1000. - 20.9).abs() < 0.2);
        assert!((evaluate(w, 365.2425 / 2.)[1] + w[1].re).abs() < 1e-12);
    }
}
