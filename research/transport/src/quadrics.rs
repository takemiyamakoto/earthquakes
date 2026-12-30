//! A local quadratic graph over the orthogonal least-squares plane.
//! Coordinates are east, north and positive-down depth, in kilometers.
use super::{Moments, Sample, LIMIT, WIDTH};
use curved_patches::{cross, dot, linalg::eigen, regress, scale, sub, V3};

#[derive(Clone, Copy, Default)]
pub struct Quad {
    pub normal: [f32; 3],
    pub z: f32,
    // Hessian terms (strike-strike, strike-dip, dip-dip) in inverse km.
    pub curvature: [f32; 3],
    pub support: f32,
    pub skill: f32,
    origin: [f32; 3],
    strike: [f32; 2],
    noise: f32,
}

impl Quad {
    pub fn axis(&self) -> [f32; 2] {
        self.strike
    }

    // Express the unit compass direction in the strike and dip axes.
    // The dip angle itself belongs to the normal, not this rotation.
    pub fn curve(&self, e: f32, n: f32) -> f32 {
        let [a, b] = self.strike;
        let (u, v) = (e * a + n * b, n * a - e * b);
        let [xx, xy, yy] = self.curvature;
        xx * u * u + 2. * xy * u * v + yy * v * v
    }

    // Return signed normal residual, derivative along depth and squared
    // tangent gradient of the normal height. Never divide by a dip cosine.
    fn frame(&self, e: f32, n: f32, z: f32) -> [f32; 3] {
        let [a, b] = self.strike;
        let [x, y, d] = self.normal;
        let [ex, ny, depth] = self.origin;
        let (e, n, z) = (e - ex, n - ny, z - depth);
        let dip_z = x * b - y * a;
        let (u, v) = (e * a + n * b, d * (n * a - e * b) + z * dip_z);
        let [xx, xy, yy] = self.curvature;
        let (gu, gv) = (xx * u + xy * v, xy * u + yy * v);
        [
            x * e + y * n + d * z - 0.5 * (gu * u + gv * v),
            d - gv * dip_z,
            gu * gu + gv * gv,
        ]
    }
    pub fn residual(&self, e: f32, n: f32, z: f32) -> f32 {
        let [r, _, g2] = self.frame(e, n, z);
        r / (1. + g2).sqrt()
    }
    // For reconstruction only. A vertical sheet gives an ambiguous
    // depth. Start at the weighted center and fall back there for an
    // unstable vertical intersection. No target depth selects a root.
    fn depth(&self, e: f32, n: f32) -> f32 {
        let mut z = self.origin[2].clamp(0., 700.);
        for _ in 0..3 {
            let [r, d, _] = self.frame(e, n, z);
            if d.abs() < 0.15 {
                return self.origin[2].clamp(0., 700.);
            }
            z = (z - r / d).clamp(0., 700.);
        }
        z
    }

    pub(super) fn bytes(self) -> [f32; 15] {
        let [nx, ny, nz] = self.normal;
        let [a, b, c] = self.curvature;
        let [x, y, z] = self.origin;
        [
            nx,
            ny,
            nz,
            self.z,
            a,
            b,
            c,
            self.support,
            self.skill,
            x,
            y,
            z,
            self.strike[0],
            self.strike[1],
            self.noise,
        ]
    }
    fn features(&self) -> [f64; 6] {
        let [a, b, c] = self.curvature;
        let bend = (a * a + 2. * b * b + c * c).sqrt();
        let [x, y, _] = self.origin;
        [
            self.support,
            self.normal[2],
            self.noise / (10. + self.noise),
            bend / (0.005 + bend),
            (self.z / 200.).min(1.),
            ((x * x + y * y) / 5625.).min(2.),
        ]
        .map(f64::from)
    }
}

fn axes(n: V3) -> (V3, V3) {
    let h = (n[0] * n[0] + n[1] * n[1]).sqrt();
    let u = if h > 1e-12 {
        [-n[1] / h, n[0] / h, 0.]
    } else {
        [1., 0., 0.]
    };
    (u, cross(n, u))
}

fn quadratic(u: f64, v: f64) -> V3 {
    [0.5 * u * u, u * v, 0.5 * v * v]
}

// Weighted orthogonal fit. The smallest covariance eigenvector minimizes
// squared orthogonal distance to a plane, including vertical orientations.
// Then alternate fitting the three Hessian terms and moving the latent
// tangent coordinates to the nearest point on the linearized graph.
pub(super) fn fit(samples: &[Sample], mut m: Moments, depths: &[f64]) -> Quad {
    let count = m.effective();
    if count < 8. {
        return Quad::default();
    }
    // Center at 30 km so fixed-depth normals are bit-exact.
    for p in samples {
        m.response(p, (depths[p.row] - 30.) / WIDTH);
    }
    let center = [m.x[0] / m.w, m.x[1] / m.w, m.z / m.w];
    let ez = m.xz[0] / m.w - center[0] * center[2];
    let nz = m.xz[1] / m.w - center[1] * center[2];
    let zz = (m.zz / m.w - center[2] * center[2]).max(0.);
    let xy = m.covariance(0, 1);
    let (values, frame) = eigen([
        [m.covariance(0, 0), xy, ez],
        [xy, m.covariance(1, 1), nz],
        [ez, nz, zz],
    ]);
    if values[1] < 1e-5 {
        return Quad::default();
    }
    let normal = if frame[2][2] < 0. {
        scale(frame[2], -1.)
    } else {
        frame[2]
    };
    let (strike, dip) = axes(normal);
    let mut points = [[0.; 3]; LIMIT];
    let mut gram = Moments::default();
    for (q, p) in points.iter_mut().zip(samples) {
        let xyz = sub([p.x[0], p.x[1], (depths[p.row] - 30.) / WIDTH], center);
        let (u, v, h) = (dot(strike, xyz), dot(dip, xyz), dot(normal, xyz));
        *q = [u, v, h];
        gram.observe(
            &Sample {
                x: quadratic(u, v),
                ..*p
            },
            h,
        );
    }
    let mut beta = [0.; 3];
    let mut shift = 0.;
    if let Some(first) = gram.fit() {
        beta = first.beta;
        shift = first.z;
        if dot(beta, beta) > 1e-8 {
            let mut corrected = Moments::default();
            for (&[u, v, h], p) in points.iter().zip(samples) {
                let a = beta[0] * u + beta[1] * v;
                let b = beta[1] * u + beta[2] * v;
                let r = (h - shift - 0.5 * (a * u + b * v)) / (1. + a * a + b * b);
                corrected.observe(
                    &Sample {
                        x: quadratic(u + a * r, v + b * r),
                        ..*p
                    },
                    h,
                );
            }
            if let Some(second) = corrected.fit() {
                beta = second.beta;
                shift = second.z;
            }
        }
    }
    let mut origin = center;
    for j in 0..3 {
        origin[j] += normal[j] * shift;
    }
    origin[2] += 30. / WIDTH;
    let offset = center[0] * center[0] + center[1] * center[1];
    let support = (count / (count + 8.))
        * ((values[1] - values[2]).max(0.) / (values[1] + 0.01))
        * ((values[0] + values[1]) / (values[0] + values[1] + offset));
    let mut q = Quad {
        normal: normal.map(|v| v as f32),
        z: 0.,
        curvature: beta.map(|v| (v / WIDTH) as f32),
        origin: origin.map(|v| (v * WIDTH) as f32),
        strike: [strike[0] as f32, strike[1] as f32],
        support: support.clamp(0., 1.) as f32,
        skill: 0.,
        noise: (WIDTH * values[2].max(0.).sqrt()) as f32,
    };
    q.z = q.depth(0., 0.);
    q
}

// A common assignment-specific pretext task, using only training reports.
// Remove every fifth assigned historical report throughout all pretraining
// fits. A report cannot be both a fit row and a target in another kernel.
#[derive(Default)]
pub(super) struct Pretrain {
    features: Vec<[f64; 6]>,
    quality: Vec<f64>,
    held: usize,
    absolute: f64,
}
impl Pretrain {
    pub(super) fn example(&mut self, samples: &[Sample], depths: &[f64]) {
        let mut rows = [Sample {
            row: 0,
            w: 0.,
            x: [0.; 3],
        }; LIMIT];
        let mut n = 0;
        let mut design = Moments::default();
        for p in samples.iter().filter(|p| !p.row.is_multiple_of(5)) {
            rows[n] = *p;
            n += 1;
            design.observe(p, 0.);
        }
        if samples.len() - n < 2 {
            return;
        }
        let q = fit(&rows[..n], design, depths);
        if q.support <= 0. {
            return;
        }
        let (mut total, mut target) = (0., 0.);
        for p in samples.iter().filter(|p| p.row.is_multiple_of(5)) {
            let predicted = q.depth((p.x[0] * WIDTH) as f32, (p.x[1] * WIDTH) as f32);
            let err = f64::from(predicted) - depths[p.row];
            self.held += 1;
            self.absolute += err.abs();
            target += p.w / (1. + (err / 20.).powi(2));
            total += p.w;
        }
        self.features.push(q.features());
        self.quality.push(100. * target / total);
    }
    pub(super) fn trace(&self) -> super::DepthTrace {
        let patches = self.quality.len();
        super::DepthTrace {
            patches,
            held: self.held,
            mae_km: self.absolute / self.held.max(1) as f64,
            mean_skill: self.quality.iter().sum::<f64>() / (100. * patches.max(1) as f64),
        }
    }
    pub(super) fn learn(&self) -> impl Fn(&Quad) -> f32 {
        let n = self.features.len();
        let (weight, intercept) = if n >= 32 {
            regress::fit(
                &self.features,
                &self.quality,
                &vec![1.; n],
                [0.02 * n as f64; 6],
                n,
            )
            .expect("Makoto held-depth reconstruction")
        } else {
            ([0.; 6], 50.)
        };
        move |q| {
            if q.support <= 0. {
                return 0.;
            }
            let sum = q
                .features()
                .into_iter()
                .zip(weight)
                .fold(intercept, |a, (x, b)| a + x * b);
            (sum * 0.01).clamp(0., 1.) as f32
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn synthetic(make: impl Fn(f64, f64) -> [f64; 3]) -> (Vec<Sample>, Moments, Vec<f64>) {
        let mut rows = Vec::new();
        let mut design = Moments::default();
        let mut depths = Vec::new();
        for i in [-60., -40., -20., 20., 40., 60.] {
            for j in [-60., -40., -20., 20., 40., 60.] {
                let [x, y, z] = make(i, j);
                let p = Sample {
                    w: 1.,
                    row: rows.len(),
                    x: [x / WIDTH, y / WIDTH, (x * x + y * y) / WIDTH.powi(2)],
                };
                design.observe(&p, 0.);
                depths.push(z);
                rows.push(p);
            }
        }
        (rows, design, depths)
    }

    #[test]
    fn vertical_sheet_keeps_a_horizontal_normal_and_finite_residuals() {
        let (rows, m, z) = synthetic(|y, h| [12., y, 150. + h]);
        let q = fit(&rows, m, &z);
        assert!(q.support > 0.5);
        assert!(q.normal[0].abs() > 0.999);
        assert!(q.axis()[1].abs() > 0.999);
        assert!(q.residual(12., 30., 110.).abs() < 1e-4);
        assert!((q.residual(18., 30., 110.).abs() - 6.).abs() < 1e-4);
        assert_eq!(q.depth(18., 30.), 150.);
    }

    #[test]
    fn anisotropic_hessian_and_cross_term_have_distinct_directions() {
        let (rows, m, z) =
            synthetic(|x, y| [x, y, 90. + 0.002 * x * x + 0.0025 * x * y - 0.001 * y * y]);
        let q = fit(&rows, m, &z);
        assert!(q.normal[2] > 0.999);
        assert!(q.curve(1., 0.) > 0.001);
        assert!(q.curve(0., 1.) < -0.0005);
        assert!(q.curve(0.707, 0.707) > q.curve(0.707, -0.707) + 0.002);
        assert!((q.depth(0., 0.) - 90.).abs() < 2.);
        assert_eq!(fit(&rows[..4], Moments::default(), &z).support, 0.);
    }

    #[test]
    fn held_depth_affects_pretraining_response_but_cannot_enter_its_fit() {
        let (rows, m, z) = synthetic(|x, y| [x, y, 110. + 0.01 * x - 0.02 * y]);
        let mut perturbed = z.clone();
        for value in perturbed.iter_mut().step_by(5) {
            *value += 100.;
        }
        let mut pretrain = Pretrain::default();
        for _ in 0..20 {
            pretrain.example(&rows, &z);
            pretrain.example(&rows, &perturbed);
        }
        assert_eq!(pretrain.features[0], pretrain.features[1]);
        assert!(pretrain.quality[0] > 99.);
        assert!(pretrain.quality[1] < 5.);
        assert_eq!(pretrain.trace().held, 320);
        let skill = pretrain.learn();
        assert!((0.45..0.55).contains(&skill(&fit(&rows, m, &z))));
    }
}
