//! Conditional distance correction for matched starts. The mixture treats
//! association as latent, and makes no causal assignment to a catalog pair.
//! Fit years train the distance model. Separate gate years measure whether
//! its previously issued corrections improve the observed location score.
use crate::{relief::Field, Start};
use curved_patches::regress;
use serde::{Deserialize, Serialize};

const EDGES: [usize; 6] = [0, 4, 16, 36, 64, 100];
const NEAR: Rings = [1., 0.45, 0., -0.5, -1.];
type Rings = [f64; 5];

fn dot<const D: usize>(x: [f64; D], y: [f64; D]) -> f64 {
    x.iter().zip(y).map(|(a, b)| a * b).sum()
}

fn ring(label: usize) -> usize {
    assert!(label < 100);
    EDGES.partition_point(|&v| v <= label) - 1
}

fn masses(p: &[f64]) -> Rings {
    std::array::from_fn(|i| p[EDGES[i]..EDGES[i + 1]].iter().sum())
}

fn normalized(p: Rings) -> Rings {
    let total = p.iter().sum::<f64>();
    p.map(|x| x / total)
}

// Makoto solves the ridge working regression on a square root of its
// sufficient statistics. Each signed pair cancels the affine intercept.
// The diagonal floor is a pooling prior, including for sparse contexts.
pub(crate) struct Moments<const D: usize> {
    xx: [[f64; D]; D],
    xy: [f64; D],
}
impl<const D: usize> Moments<D> {
    pub(crate) fn new() -> Self {
        Self {
            xx: [[0.; D]; D],
            xy: [0.; D],
        }
    }
    pub(crate) fn observe(&mut self, x: [f64; D], gradient: f64, information: f64) {
        for j in 0..D {
            self.xy[j] += x[j] * gradient;
            for k in j..D {
                self.xx[j][k] += information * x[j] * x[k];
            }
        }
    }
    pub(crate) fn solve(mut self, ridge: [f64; D]) -> [f64; D] {
        if self.xy.iter().all(|v| v.abs() < 1e-12) {
            return [0.; D];
        }
        let mut rows = Vec::with_capacity(4 * D);
        let mut response = vec![0.; 2 * D];
        let floor = ridge.map(|r| (0.5 * r).sqrt());
        let unit = (0..D)
            .map(|j| self.xy[j].abs() / floor[j])
            .fold(1., f64::max);
        let scale = 1000. / unit;
        for j in 0..D {
            for k in j..D {
                let mut v = self.xx[j][k];
                for l in 0..j {
                    v -= self.xx[l][j] * self.xx[l][k];
                }
                self.xx[j][k] = if j == k {
                    (v + floor[j] * floor[j]).sqrt()
                } else {
                    v / self.xx[j][j]
                };
            }
            let r = self.xx[j].map(|a| 4. * a);
            rows.extend([r, r.map(|a| -a)]);
        }
        for j in 0..D {
            let mut r = [0.; D];
            r[j] = 4. * floor[j];
            rows.extend([r, r.map(|a| -a)]);
            let y = scale * self.xy[j] / floor[j];
            response.extend([y, -y]);
        }
        let n = rows.len();
        let (b, _) = regress::fit(&rows, &response, &vec![1.; n], [0.; D], n)
            .expect("Makoto conditional distance fit");
        b.map(|v| 4. * v / scale)
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Roll {
    fit_cases: usize,
    association: [f64; 8],
    distance: [f64; 16],
    // Normal equations accumulated only from forecasts made before gate
    // labels became available. Cold start is zero trust.
    gate_xx: [[f64; 6]; 6],
    gate_xy: [f64; 6],
    gate: [f64; 6],
}

#[derive(Clone, Copy)]
struct Context {
    m: f64,
    activity: f64,
    quality: f64,
    slope: f64,
    width: f64,
    z: f64,
    sd: f64,
}
impl Context {
    fn new(mag: f64, f: Field) -> Self {
        Self {
            m: ((mag - 5.3) / 0.8).clamp(-1., 2.),
            activity: 2. * f64::from(f.density) - 1.,
            quality: f64::from(f.reliability * f.support).sqrt(),
            slope: f64::from(f.east.hypot(f.north)).min(1.5),
            width: f64::from(f.spread) / (f64::from(f.spread) + 30.),
            z: f64::from(f.depth),
            sd: f64::from(f.spread),
        }
    }
    fn gate(self) -> [f64; 6] {
        [
            1.,
            self.m,
            self.activity,
            self.quality,
            self.width,
            self.slope,
        ]
    }
    // Three-point quadrature over source depth, in km positive down.
    // The inputs are moments of pre-issue reports, never the start depth.
    fn depths(self) -> [(f64, f64); 3] {
        let a = 3_f64.sqrt() * self.sd;
        [(-a, 1. / 6.), (0., 2. / 3.), (a, 1. / 6.)].map(|(x, w)| {
            let z = (self.z + x).clamp(0., 700.);
            ((z - 35.) / (z + 35.), w)
        })
    }
    fn composition(self, d: f64) -> [f64; 8] {
        [
            1.,
            self.m,
            self.activity,
            d,
            self.quality * d,
            self.width,
            self.m * d,
            self.slope * d,
        ]
    }
    fn features(self, r: usize, d: f64, mix_log: f64) -> [f64; 16] {
        let t = NEAR[r];
        let z = d * self.quality;
        // Share the smooth radial basis across rings, but permit a
        // separate shrunken residual at each radius (outer ring reference).
        [
            t,
            t * self.m,
            t * self.activity,
            t * z,
            t * z * self.m,
            t * z * self.activity,
            t * self.slope * self.quality,
            t * self.width,
            t * self.quality,
            t * t * z,
            mix_log,
            mix_log * self.m,
            if r == 0 { z } else { 0. },
            if r == 1 { z } else { 0. },
            if r == 2 { z } else { 0. },
            if r == 3 { z } else { 0. },
        ]
    }
}

// Each component tilts the same issued prior toward short or long offsets.
// Centering under the prior makes both densities integrate exactly to one.
fn components(p: Rings) -> [Rings; 2] {
    let mean = dot(p, NEAR);
    [0.45, -0.45].map(|v| std::array::from_fn(|r| p[r] * (1. + v * (NEAR[r] - mean))))
}

// Lag densities on [0,30] are 1/((t+0.1) ln(301)) and 1/30.
// They integrate out completely at prediction. The ratio only appears
// in fitting the latent association responsibilities on known pairs.
fn lag_ratio(days: f64) -> f64 {
    assert!((0.0..=30.).contains(&days));
    30. / ((days + 0.1) * 301_f64.ln())
}

impl Roll {
    fn mixture(&self, c: Context, p: Rings) -> (f64, [f64; 8], [f64; 5], [[f64; 16]; 5]) {
        let [close, diffuse] = components(p);
        let mut a = 0.;
        let mut context = [0.; 8];
        let mut x = [[0.; 16]; 5];
        for (d, w) in c.depths() {
            let m = c.composition(d);
            let share = (0.5 + dot(m, self.association)).clamp(0.03, 0.97);
            a += w * share;
            for j in 0..8 {
                context[j] += w * m[j];
            }
            for r in 0..5 {
                let v = (share * close[r] + (1. - share) * diffuse[r]) / p[r];
                let features = c.features(r, d, v.ln());
                for j in 0..16 {
                    x[r][j] += w * features[j];
                }
            }
        }
        // Retain a substantial share of the calibrated marginal forecast.
        let base =
            std::array::from_fn(|r| 0.75 * p[r] + 0.25 * (a * close[r] + (1. - a) * diffuse[r]));
        (a, context, base, x)
    }

    pub fn fit_year(&mut self, starts: &[Start], fields: &[Field], prior: &[f64]) {
        assert_eq!(prior.len(), starts.len() * 100);
        if starts.is_empty() {
            return;
        }
        let mut mixture = Moments::<8>::new();
        let mut radial = Moments::<16>::new();
        let mut cases = 0;
        for (s, q) in starts.iter().zip(prior.chunks_exact(100)) {
            // An unsupported patch has no depth estimate. Its default
            // zero must never stand in for a shallow source.
            if fields[s.cell].support == 0. {
                continue;
            }
            cases += 1;
            let c = Context::new(s.mag, fields[s.cell]);
            let p = masses(q);
            let (a, features, base, x) = self.mixture(c, p);
            let observed = ring(s.label);
            let [close, diffuse] = components(p);
            let u = a * close[observed] * lag_ratio(s.lag);
            let prob = u / (u + (1. - a) * diffuse[observed]);
            mixture.observe(features, prob - 0.5, 1.);
            let mean: [f64; 16] = std::array::from_fn(|k| (0..5).map(|r| base[r] * x[r][k]).sum());
            for r in 0..5 {
                let row = std::array::from_fn(|k| x[r][k] - mean[k]);
                radial.observe(row, f64::from(r == observed) - base[r], base[r]);
            }
        }
        // Sample-count-weighted pooling of regularized annual fits.
        if cases == 0 {
            return;
        }
        self.fit_cases += cases;
        let alpha = cases as f64 / self.fit_cases as f64;
        let update = |b: &mut f64, v: f64| *b += alpha * (v - *b);
        let a = mixture.solve([8., 24., 24., 24., 36., 36., 36., 36.]);
        for (b, v) in self.association.iter_mut().zip(a) {
            update(b, v);
        }
        let f = radial.solve([
            60., 80., 80., 35., 45., 45., 50., 60., 70., 45., 15., 20., 50., 50., 50., 50.,
        ]);
        for (b, v) in self.distance.iter_mut().zip(f) {
            update(b, v);
        }
    }

    fn raw(&self, c: Context, p: Rings) -> Rings {
        if self.fit_cases == 0 {
            return p;
        }
        let (_, _, base, x) = self.mixture(c, p);
        normalized(std::array::from_fn(|r| {
            base[r] * dot(x[r], self.distance).clamp(-0.2, 0.2).exp()
        }))
    }

    pub fn gate_year(&mut self, starts: &[Start], fields: &[Field], prior: &[f64]) {
        assert_eq!(prior.len(), starts.len() * 100);
        if self.fit_cases == 0 || starts.is_empty() {
            return;
        }
        let mut trust = Moments {
            xx: self.gate_xx,
            xy: self.gate_xy,
        };
        for (s, q) in starts.iter().zip(prior.chunks_exact(100)) {
            if fields[s.cell].support == 0. {
                continue;
            }
            let c = Context::new(s.mag, fields[s.cell]);
            let p = masses(q);
            let raw = self.raw(c, p);
            // For the convex blend of raw and prior, these are the score
            // and expected curvature of log probability at zero trust.
            let change: Rings = std::array::from_fn(|r| raw[r] / p[r] - 1.);
            trust.observe(
                c.gate(),
                change[ring(s.label)],
                dot(p, change.map(|v| v * v)),
            );
        }
        self.gate_xx = trust.xx;
        self.gate_xy = trust.xy;
        self.gate = trust.solve([1., 2., 2., 2., 2., 2.]);
    }

    fn forecast(&self, starts: &[Start], fields: &[Field], prior: &[f64], gated: bool) -> Vec<f64> {
        assert_eq!(prior.len(), starts.len() * 100);
        let mut out = prior.to_vec();
        for (s, q) in starts.iter().zip(out.chunks_exact_mut(100)) {
            if fields[s.cell].support == 0. {
                continue;
            }
            let c = Context::new(s.mag, fields[s.cell]);
            let weight = if gated {
                dot(c.gate(), self.gate).clamp(0., 1.)
            } else {
                1.
            };
            if weight == 0. || self.fit_cases == 0 {
                continue;
            }
            let p = masses(q);
            let raw = self.raw(c, p);
            for r in 0..5 {
                let multiplier = 1. + weight * (raw[r] / p[r] - 1.);
                for tile in &mut q[EDGES[r]..EDGES[r + 1]] {
                    *tile *= multiplier;
                }
            }
        }
        out
    }
    pub fn predict(&self, starts: &[Start], fields: &[Field], prior: &[f64]) -> Vec<f64> {
        self.forecast(starts, fields, prior, true)
    }
    pub fn predict_raw(&self, starts: &[Start], fields: &[Field], prior: &[f64]) -> Vec<f64> {
        self.forecast(starts, fields, prior, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn starts(n: usize, label: usize, lag: f64) -> Vec<Start> {
        (0..n)
            .map(|i| Start {
                cell: 0,
                mag: 4.8 + (i % 5) as f64 / 5.,
                sector: 0,
                label,
                lag,
            })
            .collect()
    }

    fn field() -> [Field; 1] {
        [Field {
            depth: 65.,
            spread: 8.,
            support: 0.8,
            reliability: 0.75,
            density: 0.3,
            east: 0.04,
            north: 0.05,
            ..Field::default()
        }]
    }

    #[test]
    fn concentrated_and_diffuse_are_normalized_and_lag_is_days() {
        let p = [0.3, 0.2, 0.2, 0.15, 0.15];
        let [c, d] = components(p);
        for q in [c, d] {
            assert!((q.iter().sum::<f64>() - 1.).abs() < 1e-12);
            assert!(q.iter().all(|v| *v > 0.));
        }
        assert!(c[0] > p[0] && p[0] > d[0]);
        assert!(lag_ratio(0.01) > 1. && lag_ratio(30.) < 1.);
        assert_eq!(
            [0, 3, 4, 15, 16, 35, 36, 63, 64, 99].map(ring),
            [0, 0, 1, 1, 2, 2, 3, 3, 4, 4]
        );
        let mut f = field()[0];
        f.spread = 500.;
        let q = Context::new(5., f).depths();
        assert!((q.iter().map(|(_, w)| w).sum::<f64>() - 1.).abs() < 1e-12);
        assert_eq!(q[0].0, -1.);
        assert_eq!(q[2].0, 665. / 735.);
    }

    #[test]
    fn makoto_moment_fit_matches_diagonal_ridge() {
        let mut m = Moments::<6>::new();
        m.observe([1., 0., 0., 0., 0., 0.], 2., 3.);
        m.observe([0., 1., 0., 0., 0., 0.], -1., 4.);
        let b = m.solve([1.; 6]);
        // The integer affine search approximates the analytic slopes.
        for (actual, expected) in b[..2].iter().zip([0.5_f64, -0.2]) {
            assert!((actual / expected - 1.).abs() < 0.005);
        }
        assert!(b[2..].iter().all(|v| v.abs() < 1e-3));
    }

    #[test]
    fn only_past_errors_train_trust_and_predictions_ignore_the_match() {
        let f = field();
        let prior: Vec<_> = (0..100).map(|j| (1 + j) as f64 / 5050.).collect();
        let mut r = Roll::default();
        let unseen = starts(1, usize::MAX, f64::NAN);
        r.fit_year(&[], &[], &[]);
        r.fit_year(&unseen, &[Field::default()], &prior);
        assert_eq!(r.fit_cases, 0);
        assert_eq!(r.predict_raw(&unseen, &f, &prior), prior);
        // Show a strong distance signal in fit cases, then separately
        // validate its presence or absence in a different gate cohort.
        r.fit_year(&starts(96, 1, 0.1), &f, &prior.repeat(96));
        let raw = r.predict_raw(&unseen, &f, &prior);
        assert!(masses(&raw)[0] > masses(&prior)[0]);
        assert_eq!(r.predict(&unseen, &f, &prior), prior);
        let mut failed = r.clone();
        failed.gate_year(&starts(55, 99, 28.), &f, &prior.repeat(55));
        assert_eq!(failed.predict(&unseen, &f, &prior), prior);
        r.gate_year(&starts(55, 0, 0.1), &f, &prior.repeat(55));
        assert_eq!(r.predict_raw(&unseen, &f, &prior), raw);
        let p = r.predict(&unseen, &f, &prior);
        assert_eq!(r.predict(&unseen, &[Field::default()], &prior), prior);
        assert_eq!(r.predict_raw(&unseen, &[Field::default()], &prior), prior);
        assert!(p[0] > prior[0]);
        assert_eq!(p, r.predict(&starts(1, 75, 25.), &f, &prior));
        assert!((p.iter().sum::<f64>() - 1.).abs() < 1e-12);
        for pair in EDGES.windows(2) {
            let k = pair[0];
            for j in k..pair[1] {
                assert!((p[j] / prior[j] - p[k] / prior[k]).abs() < 1e-12);
            }
        }
    }
}
