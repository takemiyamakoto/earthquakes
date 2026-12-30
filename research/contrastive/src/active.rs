//! Ring probabilities and conditional bearings for a matched follow-up.
//! Distance calibration has a common part that is identical for every depth
//! assignment and a smaller geometry term. Only complete pre-issue matches
//! contribute to training. A forecast uses neither observed depth nor lag.
use crate::{
    inputs::{ring, RINGS},
    spatial::Field,
    stable::ridge,
    Start,
};
use serde::{Deserialize, Serialize};

type Rings = [f64; 5];
const NEAR: Rings = [1., 0.45, 0., -0.5, -1.];
// The 100 tiles have equal area. The outer two rings contain 64 of them.
const AREA: Rings = [0.04, 0.12, 0.20, 0.28, 0.36];
const ADJUST: f64 = 0.10;
const N: usize = 100;

fn dot<const D: usize>(x: [f64; D], b: [f64; D]) -> f64 {
    x.into_iter().zip(b).map(|(u, v)| u * v).sum()
}

fn masses(p: &[f64]) -> Rings {
    std::array::from_fn(|r| p[RINGS[r]..RINGS[r + 1]].iter().sum())
}

fn tilt<const D: usize>(p: Rings, x: [[f64; D]; 5], b: [f64; D], limit: f64) -> Rings {
    let v: Rings = std::array::from_fn(|r| p[r] * dot(x[r], b).clamp(-limit, limit).exp());
    let z = v.iter().sum::<f64>();
    v.map(|a| a / z)
}

// Annual ridge working regressions on the gradient and information of the
// conditional log score. Only the upper triangle is used by the solver.
struct Moments<const D: usize> {
    xx: [[f64; D]; D],
    xy: [f64; D],
}
impl<const D: usize> Moments<D> {
    fn new() -> Self {
        Self {
            xx: [[0.; D]; D],
            xy: [0.; D],
        }
    }
    fn observe(&mut self, x: [f64; D], gradient: f64, information: f64) {
        for j in 0..D {
            self.xy[j] += gradient * x[j];
            for k in j..D {
                self.xx[j][k] += information * x[j] * x[k];
            }
        }
    }
    fn multinomial(&mut self, x: &[[f64; D]], p: &[f64], y: usize) {
        let mut center = [0.; D];
        let mass = p.iter().sum::<f64>();
        for (&a, row) in p.iter().zip(x) {
            for (v, f) in center.iter_mut().zip(row) {
                *v += a * f / mass;
            }
        }
        for (j, (&a, row)) in p.iter().zip(x).enumerate() {
            let v = a / mass;
            let centered = std::array::from_fn(|k| row[k] - center[k]);
            self.observe(centered, f64::from(j == y) - v, v);
        }
    }
    fn pool(&self, dest: &mut [f64; D], penalty: [f64; D], fraction: f64) {
        let estimate = ridge(self.xx, self.xy, penalty);
        for (u, b) in dest.iter_mut().zip(estimate) {
            *u += fraction * (b - *u);
        }
    }
}

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Roll {
    fit_cases: usize,
    gate_cases: usize,
    association: [f64; 6],
    distance: [f64; 15],
    geometry: [f64; 10],
    bearing: [f64; 14],
    gate: [f64; 6],
    gate_xx: [[f64; 6]; 6],
    gate_xy: [f64; 6],
    adjustment: [f64; 5],
    adjustment_xx: [[f64; 5]; 5],
    adjustment_xy: [f64; 5],
}

// All covariates of the common model are unchanged under both nulls.
// The shared summary is an offset, identical before fitting any correction.
#[derive(Clone, Copy)]
struct Common {
    m: f64,
    large: f64,
    density: f64,
    support: f64,
    defaults: f64,
}

impl Common {
    fn new(mag: f64, f: Field) -> Self {
        Self {
            m: ((mag - 5.3) / 0.8).clamp(-1., 2.),
            large: ((mag - 5.5) / 1.5).clamp(0., 1.),
            density: 2. * f64::from(f.density) - 1.,
            support: f64::from(f.support),
            defaults: 2. * f64::from(f.pinned_share) - 1.,
        }
    }

    fn predictors(self) -> [f64; 6] {
        [
            1.,
            self.m,
            self.large,
            self.density,
            self.support,
            self.defaults,
        ]
    }

    // Both tilts integrate to one. Open a second, area-distributed tail
    // in the diffuse component as magnitude increases, retaining at least
    // 65% of its prior-based mass even at the largest magnitudes.
    fn components(self, p: Rings) -> [Rings; 2] {
        let mean = dot(p, NEAR);
        let short = std::array::from_fn(|r| p[r] * (1. + 0.45 * (NEAR[r] - mean)));
        let tail = 0.35 * self.large;
        let long = std::array::from_fn(|r| {
            (1. - tail) * p[r] * (1. - 0.45 * (NEAR[r] - mean)) + tail * AREA[r]
        });
        [short, long]
    }

    // Radial trend and changes in the outer 40 km are partially pooled.
    // Four ring-specific large-start deviations shrink toward the same
    // smooth magnitude trend. The outermost ring is the reference level.
    fn features(self, r: usize) -> [f64; 15] {
        let t = NEAR[r];
        let tail = f64::from(r >= 3);
        [
            t,
            t * self.m,
            t * self.density,
            t * self.support,
            t * self.defaults,
            t * t,
            t * t * self.m,
            t * self.large,
            tail,
            tail * self.large,
            tail * self.density,
            f64::from(r == 0) * self.large,
            f64::from(r == 1) * self.large,
            f64::from(r == 2) * self.large,
            f64::from(r == 3) * self.large,
        ]
    }
}

fn squash(v: f64, scale: f64) -> f64 {
    v / (scale + v.abs())
}

#[derive(Clone, Copy)]
struct Shape {
    z: f64,
    width: f64,
    slope: f64,
    depth_residual: f64,
    slope_residual: f64,
    bend_residual: f64,
    quality: f64,
}

impl Shape {
    fn new(f: Field) -> Self {
        let shared = f64::from(f.shared_east.hypot(f.shared_north));
        let slope = f64::from(f.east.hypot(f.north));
        let quality = f64::from(f.reliability * f.support).sqrt();
        Self {
            z: squash(f64::from(f.shared_depth) - 35., 35.),
            width: squash(f64::from(f.spread), 30.),
            slope: squash(shared, 0.25),
            depth_residual: squash(f64::from(f.residual_depth), 8.),
            slope_residual: squash(slope - shared, 0.08),
            bend_residual: squash(f64::from(f.residual_bend), 0.08),
            quality,
        }
    }

    fn features(self, c: Common, r: usize) -> [f64; 10] {
        let t = self.quality * NEAR[r];
        [
            t * self.z,
            t * self.width,
            t * self.slope,
            t * self.z * c.m,
            t * self.depth_residual,
            t * self.depth_residual * c.m,
            t * self.slope_residual,
            t * self.bend_residual,
            t * self.depth_residual * NEAR[r],
            t * self.slope_residual * (1. - c.large),
        ]
    }
    fn gate(self) -> [f64; 5] {
        [
            self.z,
            self.slope,
            self.depth_residual,
            self.slope_residual,
            self.bend_residual,
        ]
        .map(|x| x * self.quality)
    }
}

// Conditional on a given ring, conditional bearings can only redistribute
// its mass. Offsets are in the tangent frame at the original fitted cell.
// Evaluate the quadratic separately at the start and each candidate tile.
fn bearing_features(s: &Start, patch: Field, start: Field, i: usize) -> [f64; 14] {
    let step = s.offsets[i];
    let tile = patch.tile(s.origin, step);
    let km = f64::from(step[0].hypot(step[1])).max(1.);
    let [e, n] = step.map(|v| f64::from(v) / km);
    let along = |x: f32, y: f32| f64::from(x) * e + f64::from(y) * n;
    let gradient = squash(along(start.shared_east, start.shared_north), 0.25);
    let contrast = squash(along(start.residual_east, start.residual_north), 0.08);
    let dz = f64::from(tile.shared_depth - start.shared_depth);
    let residual = f64::from(tile.residual_depth - start.residual_depth);
    let signed = squash(dz, 15.);
    let delta = squash(residual, 5.);
    let alignment = squash((dz + residual).abs() - dz.abs(), 5.);
    let span = (ring(i) as f64 - 2.) / 2.;
    let m = ((s.mag - 5.3) / 0.8).clamp(-1., 2.);
    let q = f64::from(start.reliability * start.support).sqrt();
    let bend = f64::from(start.residual_bend);
    [
        gradient,
        gradient.abs(),
        signed,
        signed.abs(),
        signed * m,
        signed.abs() * m,
        contrast,
        delta,
        alignment,
        delta * m,
        alignment * m,
        delta * span,
        alignment * span,
        contrast * bend,
    ]
    .map(|x| x * q)
}

#[derive(Clone, Copy)]
enum Mode {
    Full,
    Common,
    SharedGate,
    Raw,
}

impl Roll {
    fn mixture(&self, c: Common, p: Rings) -> (f64, Rings, Rings, Rings) {
        let [a, b] = c.components(p);
        let share = (0.5 + dot(c.predictors(), self.association)).clamp(0.03, 0.97);
        let base =
            std::array::from_fn(|r| 0.75 * p[r] + 0.25 * (share * a[r] + (1. - share) * b[r]));
        (share, a, b, base)
    }
    fn common(&self, c: Common, p: Rings) -> Rings {
        if self.fit_cases == 0 {
            return p;
        }
        let (_, _, _, base) = self.mixture(c, p);
        tilt(
            base,
            std::array::from_fn(|r| c.features(r)),
            self.distance,
            0.20,
        )
    }
    fn adjusted(&self, c: Common, f: Shape, p: Rings) -> Rings {
        if self.fit_cases == 0 {
            return p;
        }
        tilt(
            p,
            std::array::from_fn(|r| f.features(c, r)),
            self.geometry,
            0.10,
        )
    }
    fn weight(&self, c: Common) -> f64 {
        dot(c.predictors(), self.gate).clamp(0., 1.)
    }

    pub fn fit_year(&mut self, starts: &[Start], fields: &[Field], prior: &[f64]) {
        assert_eq!(prior.len(), starts.len() * N);
        let mut mix = Moments::new();
        let mut radial = Moments::new();
        let mut geo = Moments::new();
        let mut angle = Moments::new();
        let mut count = 0;
        for (s, p) in starts.iter().zip(prior.chunks_exact(N)) {
            let patch = fields[s.cell];
            if patch.support == 0. {
                continue;
            }
            count += 1;
            let f = patch.at(s.origin);
            let c = Common::new(s.mag, patch);
            let shape = Shape::new(f);
            let r = ring(s.label);
            let q = masses(p);
            let (share, a, b, base) = self.mixture(c, q);
            assert!((0.0..=30.).contains(&s.lag));
            // A decreasing density versus a uniform one on the same 30 days.
            // The lag is integrated out when issuing a forecast.
            let u = share * a[r] * 30. / ((s.lag + 0.1) * 301_f64.ln());
            let posterior = u / (u + (1. - share) * b[r]);
            mix.observe(c.predictors(), posterior - 0.5, 1.);
            radial.multinomial(&std::array::from_fn::<_, 5, _>(|j| c.features(j)), &base, r);
            // Fit the shape residual against the common model as it stood
            // before this year. The common model never consumes shape errors.
            let common = self.common(c, q);
            geo.multinomial(
                &std::array::from_fn::<_, 5, _>(|j| shape.features(c, j)),
                &common,
                r,
            );
            let lo = RINGS[r];
            let hi = RINGS[r + 1];
            let mut rows = [[0.; 14]; 36];
            for j in lo..hi {
                rows[j - lo] = bearing_features(s, patch, f, j);
            }
            angle.multinomial(&rows[..hi - lo], &p[lo..hi], s.label - lo);
        }
        if count == 0 {
            return;
        }
        self.fit_cases += count;
        let ratio = count as f64 / self.fit_cases as f64;
        mix.pool(&mut self.association, [8., 24., 32., 24., 24., 24.], ratio);
        radial.pool(
            &mut self.distance,
            [
                60., 75., 80., 80., 80., 80., 90., 65., 65., 65., 85., 110., 110., 110., 110.,
            ],
            ratio,
        );
        geo.pool(
            &mut self.geometry,
            [35., 50., 55., 45., 60., 80., 60., 75., 75., 85.],
            ratio,
        );
        angle.pool(
            &mut self.bearing,
            [
                30., 35., 30., 35., 45., 45., 45., 45., 45., 60., 60., 60., 60., 65.,
            ],
            ratio,
        );
    }

    pub fn gate_year(&mut self, starts: &[Start], fields: &[Field], prior: &[f64]) {
        assert_eq!(prior.len(), starts.len() * N);
        if self.fit_cases == 0 {
            return;
        }
        let mut shared = Moments {
            xx: self.gate_xx,
            xy: self.gate_xy,
        };
        let mut extra = Moments {
            xx: self.adjustment_xx,
            xy: self.adjustment_xy,
        };
        for (s, p) in starts.iter().zip(prior.chunks_exact(N)) {
            let patch = fields[s.cell];
            if patch.support == 0. {
                continue;
            }
            self.gate_cases += 1;
            let c = Common::new(s.mag, patch);
            let shape = Shape::new(patch.at(s.origin));
            let q = masses(p);
            let observed = ring(s.label);
            let common = self.common(c, q);
            let change: Rings = std::array::from_fn(|r| common[r] / q[r] - 1.);
            shared.observe(
                c.predictors(),
                change[observed],
                dot(q, change.map(|x| x * x)),
            );
            // Score and expected curvature for a small weight perturbation
            // around the *previously issued* common gate. Do not feed
            // this year's update back into its own residuals.
            let over = self.adjusted(c, shape, common);
            let w = self.weight(c);
            let now: Rings = std::array::from_fn(|r| q[r] + w * (over[r] - q[r]));
            let slope: Rings = std::array::from_fn(|r| (over[r] - q[r]) / now[r]);
            extra.observe(
                shape.gate(),
                slope[observed],
                dot(now, slope.map(|x| x * x)),
            );
        }
        self.gate_xx = shared.xx;
        self.gate_xy = shared.xy;
        self.gate = ridge(shared.xx, shared.xy, [1., 2., 2., 2., 2., 2.]);
        self.adjustment_xx = extra.xx;
        self.adjustment_xy = extra.xy;
        self.adjustment = ridge(extra.xx, extra.xy, [32.; 5]);
    }

    fn forecast(&self, starts: &[Start], fields: &[Field], prior: &[f64], mode: Mode) -> Vec<f64> {
        assert_eq!(prior.len(), starts.len() * N);
        let mut out = prior.to_vec();
        if self.fit_cases == 0 {
            return out;
        }
        for (s, p) in starts.iter().zip(out.chunks_exact_mut(N)) {
            let patch = fields[s.cell];
            if patch.support == 0. {
                continue;
            }
            let c = Common::new(s.mag, patch);
            let shape = Shape::new(patch.at(s.origin));
            let base = self.weight(c);
            let w = match mode {
                Mode::Raw => 1.,
                Mode::Common | Mode::SharedGate => base,
                Mode::Full => {
                    (base + dot(shape.gate(), self.adjustment).clamp(-ADJUST, ADJUST)).clamp(0., 1.)
                }
            };
            if w == 0. {
                continue;
            }
            let q = masses(p);
            let common = self.common(c, q);
            let adjusted = match mode {
                Mode::Common => common,
                _ => self.adjusted(c, shape, common),
            };
            for r in 0..5 {
                let gain = 1. + w * (adjusted[r] / q[r] - 1.);
                for v in &mut p[RINGS[r]..RINGS[r + 1]] {
                    *v *= gain;
                }
            }
        }
        out
    }

    pub fn predict(&self, starts: &[Start], fields: &[Field], p: &[f64]) -> Vec<f64> {
        self.forecast(starts, fields, p, Mode::Full)
    }
    pub fn predict_raw(&self, starts: &[Start], fields: &[Field], p: &[f64]) -> Vec<f64> {
        self.forecast(starts, fields, p, Mode::Raw)
    }
    pub fn predict_shared(&self, starts: &[Start], fields: &[Field], p: &[f64]) -> Vec<f64> {
        self.forecast(starts, fields, p, Mode::SharedGate)
    }
    pub fn predict_common(&self, starts: &[Start], fields: &[Field], p: &[f64]) -> Vec<f64> {
        self.forecast(starts, fields, p, Mode::Common)
    }
    pub fn direction(&self, starts: &[Start], fields: &[Field], prior: &[f64]) -> Vec<f64> {
        assert_eq!(prior.len(), starts.len() * N);
        let mut out = prior.to_vec();
        if self.fit_cases == 0 {
            return out;
        }
        for (s, p) in starts.iter().zip(out.chunks_exact_mut(N)) {
            let patch = fields[s.cell];
            if patch.support == 0. {
                continue;
            }
            let start = patch.at(s.origin);
            for edge in RINGS.windows(2) {
                let lo = edge[0];
                let hi = edge[1];
                let q = &mut p[lo..hi];
                let total = q.iter().sum::<f64>();
                for (j, v) in q.iter_mut().enumerate() {
                    *v *= dot(bearing_features(s, patch, start, j + lo), self.bearing)
                        .clamp(-0.15, 0.15)
                        .exp();
                }
                let gain = total / q.iter().sum::<f64>();
                for v in q {
                    *v *= gain;
                }
            }
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn start(label: usize) -> Start {
        Start {
            mag: 5.5,
            cell: 0,
            sector: 2,
            origin: [16., -12.],
            offsets: crate::sequences::offsets().try_into().unwrap(),
            label,
            lag: 2.,
        }
    }

    fn field() -> Field {
        Field {
            depth: 70.,
            east: 0.22,
            north: 0.05,
            rise: 4.,
            shared_depth: 64.,
            shared_east: 0.1,
            shared_north: 0.06,
            shared_rise: 1.,
            support: 0.85,
            reliability: 0.74,
            shared_reliability: 0.7,
            spread: 20.,
            density: 0.4,
            pinned_share: 0.35,
            ..Field::default()
        }
    }

    fn prior() -> Vec<f64> {
        (0..100).map(|j| (j + 1) as f64 / 5050.).collect()
    }

    #[test]
    fn higher_magnitude_opens_a_broader_tail() {
        let p = [0.5, 0.2, 0.1, 0.1, 0.1];
        let lo = Common::new(4.8, field()).components(p);
        let hi = Common::new(7.5, field()).components(p);
        for q in lo.into_iter().chain(hi) {
            assert!((q.iter().sum::<f64>() - 1.).abs() < 1e-12);
            assert!(q.iter().all(|&t| t > 0.));
        }
        assert_eq!(lo[0], hi[0]);
        assert!(hi[1][4] > lo[1][4] && lo[1][4] > p[4]);
        assert_eq!(RINGS, [0, 4, 16, 36, 64, 100]);
    }

    #[test]
    fn changing_the_assignment_leaves_the_common_model_and_gate_identical() {
        let f = field();
        let other = Field {
            depth: 110.,
            shared_depth: 112.,
            east: -0.18,
            shared_east: -0.19,
            reliability: 0.4,
            rise: -4.,
            shared_rise: -6.,
            ..f
        };
        let starts: Vec<_> = (0..48)
            .map(|i| Start {
                mag: 4.8 + (i % 15) as f64 / 5.,
                ..start(i % 8)
            })
            .collect();
        let p = prior().repeat(starts.len());
        let trained = |patch: Field| {
            let mut fit = Roll::default();
            fit.fit_year(&starts, &[patch], &p);
            assert_eq!(fit.predict(&starts, &[patch], &p), p);
            fit.gate_year(&starts, &[patch], &p);
            fit
        };
        let a = trained(f);
        let b = trained(other);
        assert_eq!(a.gate_cases, 48);
        assert_eq!(a.association, b.association);
        assert_eq!(a.distance, b.distance);
        assert_eq!(a.gate, b.gate);
        assert_eq!(a.gate_xx, b.gate_xx);
        assert_eq!(a.gate_xy, b.gate_xy);
        assert_ne!(a.geometry, b.geometry);
        assert_ne!(a.bearing, b.bearing);
        assert_ne!(a.adjustment, b.adjustment);
        let common = a.predict_common(&starts, &[f], &p);
        assert_ne!(common, p);
        assert_eq!(common, b.predict_common(&starts, &[other], &p));
    }

    #[test]
    fn a_small_gate_adjustment_cannot_move_mass_within_rings() {
        let mut model = Roll {
            fit_cases: 1,
            ..Default::default()
        };
        model.gate[0] = 0.45;
        model.adjustment[0] = 1000.;
        model.distance[0] = 0.2;
        model.geometry[4] = 0.8;
        let p = prior();
        let query = [start(65).blind()];
        let f = [field()];
        let raw = model.predict_raw(&query, &f, &p);
        let shared = model.predict_shared(&query, &f, &p);
        let predicted = model.predict(&query, &f, &p);
        assert_ne!(raw, p);
        assert_ne!(shared, predicted);
        assert_eq!(model.predict(&[start(1)], &f, &p), predicted);
        for j in 0..100 {
            assert!((shared[j] - p[j] - 0.45 * (raw[j] - p[j])).abs() < 1e-12);
            assert!((predicted[j] - p[j] - 0.55 * (raw[j] - p[j])).abs() < 1e-12);
            let lo = RINGS[ring(j)];
            assert!((predicted[j] / p[j] - predicted[lo] / p[lo]).abs() < 1e-12);
        }
        assert!((predicted.iter().sum::<f64>() - 1.).abs() < 1e-12);
    }

    #[test]
    fn direction_uses_the_actual_start_and_tile_but_preserves_all_ring_masses() {
        let f = field();
        let mut fit = Roll {
            fit_cases: 1,
            ..Default::default()
        };
        fit.bearing[7] = 0.2;
        let s = start(2);
        let q = fit.direction(&[s.blind()], &[f], &[0.01; 100]);
        assert_eq!(q, fit.direction(&[s], &[f], &[0.01; 100]));
        assert!(q[0] > q[3]);
        let displaced = Start {
            origin: [-25., 20.],
            ..s
        };
        assert_ne!(q, fit.direction(&[displaced], &[f], &[0.01; 100]));
        let flat = fit.direction(&[s], &[f.shared()], &[0.01; 100]);
        assert_eq!(flat, vec![0.01; 100]);
        for r in 0..5 {
            assert!((masses(&q)[r] - AREA[r]).abs() < 1e-12);
        }
    }

    #[test]
    fn unsupported_starts_leave_the_summary_untouched() {
        let mut model = Roll {
            fit_cases: 5,
            ..Default::default()
        };
        model.bearing[0] = 0.1;
        model.distance[1] = 0.2;
        let f = [Field::default()];
        let p = prior();
        let s = [start(0).blind()];
        model.fit_year(&s, &f, &p);
        model.gate_year(&s, &f, &p);
        assert_eq!(model.fit_cases, 5);
        assert_eq!(model.gate_cases, 0);
        assert_eq!(model.predict(&s, &f, &p), p);
        assert_eq!(model.predict_raw(&s, &f, &p), p);
        assert_eq!(model.direction(&s, &f, &p), p);
    }
}
