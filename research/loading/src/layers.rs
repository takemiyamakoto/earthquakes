//! Quasistatic plane strain for a sinusoidal unit pressure exp(i k x).
//! Depth z is down, stresses tensile positive. With t=kz let the Airy
//! function be φ(t)/k². Then σzz=−φ, σxx=φ'', σxz=−iφ', σyy=ν(φ''−φ).
//! Each layer solves (∂tt−1)²φ=0. Reference decaying waves to the top
//! and growing waves to the bottom to avoid exponentiating +k times depth.
use crate::{coupled::B, crust::Layer, diffusion::Jump};
use std::ops::{Add, Mul, Sub};

type Pair = [f64; 2];
#[derive(Default, Clone, Copy)]
struct Matrix([Pair; 2]);

impl Matrix {
    fn inv(self) -> Self {
        let [[a, b], [c, d]] = self.0;
        let det = a * d - b * c;
        assert!(det.is_finite() && det != 0.);
        Self([[d / det, -b / det], [-c / det, a / det]])
    }
    fn apply(self, [x, y]: Pair) -> Pair {
        self.0.map(|[a, b]| a * x + b * y)
    }
}
impl Mul for Matrix {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        let [[a, b], [c, d]] = rhs.0;
        Self(self.0.map(|[x, y]| [x * a + y * c, x * b + y * d]))
    }
}
impl Add for Matrix {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(std::array::from_fn(|i| {
            std::array::from_fn(|j| self.0[i][j] + rhs.0[i][j])
        }))
    }
}
impl Sub for Matrix {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self(std::array::from_fn(|i| {
            std::array::from_fn(|j| self.0[i][j] - rhs.0[i][j])
        }))
    }
}

/// Map the two coefficients of (a+bt) exp(−t) to [φ,φ'] and
/// [i k ux,k uz] respectively. 's' denotes propagation from top (+1)
/// or bottom (−1). Displacements use the same stress units as G.
fn basis(layer: Layer, t: f64, s: f64) -> (Matrix, Matrix) {
    let e = (-t).exp();
    let u = e / (2. * layer.shear_gpa);
    (
        Matrix([[e, t * e], [-s * e, s * (1. - t) * e]]),
        Matrix([
            [u, (t - 2. + 2. * layer.nu) * u],
            [s * u, s * (t + 1. - 2. * layer.nu) * u],
        ]),
    )
}

#[derive(Default, Clone, Copy)]
struct Transfer {
    down: Matrix,
    up: Matrix,
    below: Matrix,
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Stress {
    pub zz: f64,
    pub xx: f64,
    pub yy: f64,
    pub phi_prime: f64, // up-x stress = i φ'
}

pub fn homogeneous(k: f64, z: f64, nu: f64) -> Stress {
    let t = k * z;
    let e = (-t).exp();
    Stress {
        zz: -(1. + t) * e,
        xx: (t - 1.) * e,
        yy: -2. * nu * e,
        phi_prime: -t * e,
    }
}

// Six CRUST1.0 boundaries plus two optional slab intersections.
const MAX_INTERFACES: usize = 8;

#[derive(Default)]
pub struct Response {
    pub stress: Stress,
    pub surface_pressure: f64,
    jumps: [Jump; MAX_INTERFACES],
    count: usize,
}
impl Response {
    pub fn jumps(&self) -> &[Jump] {
        &self.jumps[..self.count]
    }
}

/// Stiffness recursion for a column of up to eight bonded solid layers
/// above a half-space. The two tractions and both displacements are
/// continuous. At the surface, φ=1 and φ'=0 (no shear).
pub fn solve(profile: &[Layer], k: f64, z: f64) -> Response {
    let n = profile.len() - 1;
    assert!(n <= MAX_INTERFACES && profile[n].thickness_km.is_infinite() && k > 0. && z >= 0.);
    let (q, u) = basis(profile[n], 0., 1.);
    let mut compliance = u * q.inv();
    let mut steps = [Transfer::default(); MAX_INTERFACES];
    for i in (0..n).rev() {
        let layer = profile[i];
        let h = k * layer.thickness_km;
        let (qt, ut) = basis(layer, 0., 1.);
        let (qb, ub) = basis(layer, h, 1.);
        let (rt, vt) = basis(layer, h, -1.);
        let (rb, vb) = basis(layer, 0., -1.);
        // Match to the compliance of the entire stack below this layer.
        let reflection = (vb - compliance * rb).inv() * (compliance * qb - ub);
        let down = (qt + rt * reflection).inv();
        let up = reflection * down;
        compliance = ut * down + vt * up;
        steps[i] = Transfer {
            down,
            up,
            below: qb * down + rb * up,
        };
    }
    let mut out = Response {
        count: n,
        ..Response::default()
    };
    let mut traction = [1., 0.];
    let mut top = 0.;
    let mut previous = [0.; 2];
    for (i, &layer) in profile.iter().enumerate() {
        let bottom = top + layer.thickness_km;
        let ([a, b], [c, d]) = if i == n {
            ([traction[0], traction[0] + traction[1]], [0., 0.])
        } else {
            let step = steps[i];
            (step.down.apply(traction), step.up.apply(traction))
        };
        // φ''−φ is −2 times the two linear coefficients after decay.
        // The pressure gradient at an interface is per km.
        let scale = 2. * B * (1. + layer.nu) / 3.;
        let p = |down: f64, up: f64| [scale * (down + up), k * scale * (up - down)];
        let attenuation = (-k * layer.thickness_km).exp();
        let current = p(b, d * attenuation);
        if i == 0 {
            out.surface_pressure = current[0];
        } else {
            out.jumps[i - 1] = Jump {
                depth: top,
                value: current[0] - previous[0],
                derivative: current[1] - previous[1],
            };
        }
        if top <= z && z < bottom {
            let t = k * (z - top);
            let u = if i == n { 0. } else { k * (bottom - z) };
            let (et, eu) = ((-t).exp(), (-u).exp());
            let down = (a + b * t) * et;
            let up = (c + d * u) * eu;
            let trace = -2. * (b * et + d * eu);
            out.stress = Stress {
                zz: -down - up,
                xx: down + up + trace,
                yy: layer.nu * trace,
                phi_prime: b * et - down + up - d * eu,
            };
        }
        if i < n {
            previous = p(b * attenuation, d);
            traction = steps[i].below.apply(traction);
        }
        top = bottom;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rock(thickness_km: f64, shear_gpa: f64, nu: f64) -> Layer {
        Layer {
            thickness_km,
            shear_gpa,
            nu,
        }
    }
    #[test]
    fn splitting_identical_material_preserves_solution() {
        let layers = [0.1, 3., 30., f64::INFINITY].map(|h| rock(h, 30., 0.25));
        for k in [1e-5, 0.01, 1., 100.] {
            for z in [0., 0.1, 2., 15., 100.] {
                let ref_s = homogeneous(k, z, 0.25);
                let r = solve(&layers, k, z);
                let s = r.stress;
                assert!(
                    (s.zz - ref_s.zz).abs()
                        + (s.xx - ref_s.xx).abs()
                        + (s.yy - ref_s.yy).abs()
                        + (s.phi_prime - ref_s.phi_prime).abs()
                        < 1e-10
                );
                assert!(r
                    .jumps()
                    .iter()
                    .all(|j| j.value.abs() + j.derivative.abs() < 1e-10));
            }
        }
    }
    #[test]
    fn independent_global_airy_system() {
        // Direct dense solve with both exponentials referred to each
        // layer's top instead of the bounded compliance recursion.
        let layers = [
            rock(3., 5., 0.35),
            rock(27., 30., 0.25),
            rock(f64::INFINITY, 65., 0.28),
        ];
        for (z, expected) in [
            (
                2.,
                [
                    -0.998913850606,
                    -0.594210637681,
                    -0.557593570900,
                    0.036057002322,
                ],
            ),
            (
                15.,
                [
                    -0.946689236632,
                    -0.306634631167,
                    -0.313330966950,
                    0.210947295549,
                ],
            ),
            (
                100.,
                [
                    -0.231711745321,
                    0.107376249186,
                    -0.034813938918,
                    0.169543997253,
                ],
            ),
        ] {
            let s = solve(&layers, 0.03, z).stress;
            for (got, want) in [s.zz, s.xx, s.yy, -s.phi_prime].into_iter().zip(expected) {
                assert!(
                    (got - want).abs() < 1e-10,
                    "depth {z}, got {got}, expected {want}"
                );
            }
        }
    }
    #[test]
    fn surface_and_interface_tractions_are_continuous() {
        let layers = [rock(4., 0.01, 0.499), rock(f64::INFINITY, 70., 0.28)];
        let s = solve(&layers, 0.05, 0.).stress;
        assert!((s.zz + 1.).abs() + s.phi_prime.abs() < 1e-10);
        let a = solve(&layers, 0.05, 4. - 1e-8).stress;
        let b = solve(&layers, 0.05, 4.).stress;
        assert!((a.zz - b.zz).abs() + (a.phi_prime - b.phi_prime).abs() < 1e-7);
    }
}
