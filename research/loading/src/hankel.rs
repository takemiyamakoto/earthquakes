//! Resolve a circular pressure footprint into horizontal wavenumbers.
//! For isotropic plane layers only angular orders 0, 1 and 2 enter the
//! stress tensor at the center. Keep the complex tidal lags throughout.
use crate::coupled::{Resolved, FRICTION};
use crate::crust::Layer;
use crate::diffusion;
use crate::elastic::{offset, Ocean, Tensor, Wave, NU};
use crate::layers::{self, Stress};
use crate::Event;
use num_complex::Complex64 as C;
use std::f64::consts::TAU;

pub type Waves = [C; 4];
const RADIUS: f64 = 500.;
type Moments = [Waves; 5];

/// Composite four-point Gauss-Legendre rule, including the polar Jacobian.
fn nodes(end: f64, panels: usize) -> Vec<(f64, f64)> {
    let mut points = Vec::with_capacity(4 * panels);
    let half = end / (2 * panels) as f64;
    for i in 0..panels {
        for (t, w) in [
            (-0.8611363115940526, 0.34785484513745385),
            (-0.3399810435848563, 0.6521451548625461),
            (0.3399810435848563, 0.6521451548625461),
            (0.8611363115940526, 0.34785484513745385),
        ] {
            let x = (2. * i as f64 + 1. + t) * half;
            points.push((x, w * half * x));
        }
    }
    points
}

struct Kernel {
    k: f64,
    // J0, J1, J2 times k dk r dr, one row per radius.
    weights: Vec<[f64; 3]>,
}

pub struct Grid {
    radii: Vec<f64>,
    directions: Vec<[f64; 5]>,
    modes: Vec<Kernel>,
}

impl Grid {
    pub fn new(refined: bool) -> Self {
        let (nr, na, nk, limit) = if refined {
            (160, 128, 320, 1.6)
        } else {
            (80, 64, 160, 1.28)
        };
        let radial = nodes(RADIUS, nr);
        let modes = nodes(limit, nk)
            .into_iter()
            .map(|(k, w)| {
                let weights = radial
                    .iter()
                    .map(|&(r, v)| {
                        let x = k * r;
                        let j0 = libm::j0(x);
                        let j1 = libm::j1(x);
                        let j2 = if x < 0.1 {
                            libm::jn(2, x)
                        } else {
                            2. * j1 / x - j0
                        };
                        [j0, j1, j2].map(|b| b * w * v)
                    })
                    .collect();
                Kernel { k, weights }
            })
            .collect();
        let directions = (0..na)
            .map(|i| {
                let (e, s) = (TAU * (i as f64 + 0.5) / na as f64).sin_cos();
                [1., s, e, s * s - e * e, 2. * s * e]
            })
            .collect();
        Self {
            modes,
            directions,
            radii: radial.iter().map(|x| x.0).collect(),
        }
    }

    fn rings(&self, mut load: impl FnMut(f64, f64) -> Waves) -> Vec<Moments> {
        self.radii
            .iter()
            .map(|&r| {
                let mut m = Moments::default();
                for &dir in &self.directions {
                    let value = load(r * dir[1], r * dir[2]);
                    for (sum, weight) in m.iter_mut().zip(dir) {
                        add(sum, &value, weight);
                    }
                }
                for x in m.iter_mut().flatten() {
                    *x /= self.directions.len() as f64;
                }
                m
            })
            .collect()
    }

    /// Both the footprint and the local column stay fixed when we move
    /// the receiver to 15 km. The depth cut only discards decayed modes.
    pub fn spectrum(&self, e: &Event, ocean: &Ocean, min_depth: f64) -> Spectrum {
        self.custom(min_depth, |s, w| {
            let (lat, lon) = offset(e.lat, e.lon, s, w);
            ocean.pressure(lat, lon)
        })
    }
    pub(crate) fn custom(&self, min_depth: f64, load: impl FnMut(f64, f64) -> Waves) -> Spectrum {
        self.transform(&self.rings(load), min_depth)
    }
    fn transform(&self, rings: &[Moments], min_depth: f64) -> Spectrum {
        let mut spectrum = Vec::new();
        for mode in self.modes.iter().take_while(|m| m.k * min_depth <= 25.) {
            let mut output = Moments::default();
            for (x, &[a, b, c]) in rings.iter().zip(&mode.weights) {
                add(&mut output[0], &x[0], a);
                add(&mut output[1], &x[1], b);
                add(&mut output[2], &x[2], b);
                add(&mut output[3], &x[3], c);
                add(&mut output[4], &x[4], c);
            }
            spectrum.push((mode.k, output));
        }
        Spectrum(spectrum)
    }
}

#[inline]
fn add(sum: &mut Waves, x: &Waves, weight: f64) {
    for i in 0..4 {
        sum[i] += x[i] * weight;
    }
}

fn tensor(s: Stress, m: [f64; 5]) -> Tensor {
    let [p, us, ue, diff, se] = m;
    let avg = (s.xx + s.yy) * 0.5 * p;
    let a = (s.yy - s.xx) * 0.5;
    // Angular average of exp(−i k·r) contributes (−i)^n Jn.
    // The up-x shear is i φ', so its order-one coefficient is +φ'.
    [
        s.zz * p,
        avg + a * diff,
        avg - a * diff,
        s.phi_prime * us,
        s.phi_prime * ue,
        a * se,
    ]
}

#[derive(Default)]
pub struct Transfer {
    /// Full layered tensor before choosing a receiver plane or pore response.
    pub stress: [Wave; 4],
    pub uniform: Waves,
    pub layered: Waves,
    pub shear: Waves,
    pub normal: Waves,
    pub extra: [[C; 4]; 3],
}

pub struct Spectrum(Vec<(f64, Moments)>);

impl Spectrum {
    pub fn at(&self, e: &Event, profile: &[Layer], z: f64) -> Transfer {
        self.with_pressure(e, profile, z, []).0
    }

    /// Additional host pressure corrections for the same layer solve.
    /// These omit friction and are in kPa, unlike Transfer::extra.
    pub(crate) fn with_pressure<const N: usize>(
        &self,
        e: &Event,
        profile: &[Layer],
        z: f64,
        extra_d: [f64; N],
    ) -> (Transfer, [Waves; N]) {
        let mut pressure = [Waves::default(); N];
        let mut out = Transfer::default();
        for &(k, ref m) in self.0.iter().take_while(|(k, _)| k * z <= 25.) {
            let response = layers::solve(profile, k, z);
            let uniform = layers::homogeneous(k, z, NU);
            if N != 0 {
                let extra = diffusion::correction_for(
                    k,
                    z,
                    response.surface_pressure,
                    response.jumps(),
                    extra_d,
                );
                for (total, single) in pressure.iter_mut().zip(extra) {
                    for i in 0..4 {
                        total[i] += single[i] * m[0][i];
                    }
                }
            }
            let corrections =
                diffusion::correction(k, z, response.surface_pressure, response.jumps());
            for i in 0..4 {
                let resolve = |s, mm| Resolved::new(tensor(s, mm), e.planes);
                let re = std::array::from_fn(|j| m[j][i].re);
                let im = std::array::from_fn(|j| m[j][i].im);
                let real = tensor(response.stress, re);
                let imag = tensor(response.stress, im);
                for ((v, x), y) in out.stress[i].iter_mut().zip(real).zip(imag) {
                    *v += C::new(x, y);
                }
                let a = Resolved::new(real, e.planes);
                let b = Resolved::new(imag, e.planes);
                out.uniform[i] += C::new(
                    resolve(uniform, re).coupled(),
                    resolve(uniform, im).coupled(),
                );
                out.layered[i] += C::new(a.coupled(), b.coupled());
                out.shear[i] += C::new(a.shear, b.shear);
                out.normal[i] += C::new(a.dry - a.shear, b.dry - b.shear);
                for (effect, correction) in out.extra.iter_mut().zip(&corrections) {
                    effect[i] += FRICTION * correction[i] * m[0][i];
                }
            }
        }
        (out, pressure)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pressure_correction_omits_friction_and_replays_the_original_grid() {
        let event = crate::tests::example(0., 0.);
        let profile = [Layer {
            thickness_km: f64::INFINITY,
            shear_gpa: 32.,
            nu: NU,
        }];
        let mut moments = Moments::default();
        moments[0] = [C::new(0.1, -0.8); 4];
        let field = Spectrum(vec![(0.1, moments)]);
        let (host, p) = field.with_pressure(&event, &profile, 0.01, diffusion::DIFFUSIVITIES);
        for (old, raw) in host.extra.iter().flatten().zip(p.iter().flatten()) {
            assert!(raw.norm() > 0.1);
            assert!((*old - FRICTION * raw).norm() < 1e-12);
        }
        assert_eq!(host.extra, field.at(&event, &profile, 0.01).extra);
    }

    #[test]
    fn uniform_disk_and_directional_loading_match_real_space() {
        let grid = Grid::new(false);
        // Unit pressure, plus independent dipole and quadrupole patterns.
        let rings = grid.rings(|s, e| {
            let x = s / RADIUS;
            let y = e / RADIUS;
            [1., x, y, x * x - y * y].map(C::from)
        });
        let spectrum = grid.transform(&rings, 10.);
        for z in [10., 40., 100., 150.] {
            let mut spectral = [[0.; 6]; 4];
            for (k, m) in &spectrum.0 {
                for (i, sum) in spectral.iter_mut().enumerate() {
                    let t = tensor(
                        layers::homogeneous(*k, z, NU),
                        std::array::from_fn(|j| m[j][i].re),
                    );
                    for (v, u) in sum.iter_mut().zip(t) {
                        *v += u;
                    }
                }
            }
            let c = z / z.hypot(RADIUS);
            let horizontal = -0.5 * (1. + 2. * NU - 2. * (1. + NU) * c + c.powi(3));
            assert!(
                (spectral[0][0] + 1. - c.powi(3)).abs() < 0.0002,
                "{z} {:?}",
                spectral[0]
            );
            assert!((spectral[0][1] - horizontal).abs() < 0.0002);
            let mut event = crate::tests::example(0., 0.);
            event.depth = z;
            let mut real = [[0.; 6]; 4];
            crate::elastic::sectors(&event, RADIUS, 500, 64, |lat, lon, t| {
                let (y, x) = (lat.to_radians(), lon.to_radians());
                let dist = (y.cos() * x.cos()).clamp(-1., 1.).acos();
                let factor = if dist == 0. { 1. } else { dist / dist.sin() } * 6371. / RADIUS;
                let s = -y.sin() * factor;
                let e = y.cos() * x.sin() * factor;
                for (sum, v) in real.iter_mut().zip([1., s, e, s * s - e * e]) {
                    for (u, w) in sum.iter_mut().zip(t) {
                        *u += v * w;
                    }
                }
            });
            for (x, y) in spectral.iter().flatten().zip(real.iter().flatten()) {
                assert!((x - y).abs() < 0.0002, "z={z}, spectral={x}, real={y}");
            }
        }
    }
}
