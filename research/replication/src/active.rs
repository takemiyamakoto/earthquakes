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
mod angular;

type Rings = [f64; 5];
const NEAR: Rings = [1., 0.45, 0., -0.5, -1.];
// The 100 tiles have equal area. The outer two rings contain 64 of them.
const AREA: Rings = [0.04, 0.12, 0.20, 0.28, 0.36];
const ADJUST: f64 = 0.03;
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
        self.weighted(x, p, y, 1.);
    }
    fn weighted(&mut self, x: &[[f64; D]], p: &[f64], y: usize, weight: f64) {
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
            self.observe(centered, weight * (f64::from(j == y) - v), weight * v);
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
    angles: angular::Angles,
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
        let quality = f64::from(f.shared_reliability * f.support).sqrt();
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
            t * self.z * self.depth_residual,
            t * self.width * self.depth_residual,
            t * self.slope * self.slope_residual,
            t * self.bend_residual * c.m,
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
            self.z * self.depth_residual,
            self.slope * self.slope_residual,
            self.depth_residual,
            self.slope_residual,
            self.bend_residual,
        ]
        .map(|x| x * self.quality)
    }
}

#[derive(Clone, Copy)]
enum Mode {
    Full,
    Common,
    SharedGate,
    Raw,
}

impl Roll {
    fn mixture(&self, c: Common, p: Rings, competition: f64) -> (f64, Rings, Rings, Rings) {
        let [a, b] = c.components(p);
        assert!(competition > 0. && competition < 1.);
        let share = (competition + dot(c.predictors(), self.association)).clamp(0.03, 0.97);
        let base =
            std::array::from_fn(|r| 0.75 * p[r] + 0.25 * (share * a[r] + (1. - share) * b[r]));
        (share, a, b, base)
    }
    fn common(&self, c: Common, p: Rings, competition: f64) -> Rings {
        if self.fit_cases == 0 {
            return p;
        }
        let (_, _, _, base) = self.mixture(c, p, competition);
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
            0.03,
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
        let mut angle = angular::Update::new(&self.angles);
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
            let (_, a, b, base) = self.mixture(c, q, s.competition);
            assert!((0.0..=30.).contains(&s.lag));
            // Conditional on the earlier training lag, survival cancels
            // between the causes. Use the unintegrated intensity ratio
            // here and the integrated first-arrival share at issue.
            assert!(s.intensity_share > 0. && s.intensity_share < 1.);
            let u = s.intensity_share * a[r] * 30. / ((s.lag + 0.1) * 301_f64.ln());
            let posterior = u / (u + (1. - s.intensity_share) * b[r]);
            mix.observe(c.predictors(), posterior - s.competition, 1.);
            radial.multinomial(&std::array::from_fn::<_, 5, _>(|j| c.features(j)), &base, r);
            // Fit the shape residual against the common model as it stood
            // before this year. The common model never consumes shape errors.
            let common = self.common(c, q, s.competition);
            geo.multinomial(
                &std::array::from_fn::<_, 5, _>(|j| shape.features(c, j)),
                &common,
                r,
            );
            angle.observe(s, patch, p, posterior);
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
        angle.finish(&mut self.angles, ratio);
    }

    pub fn gate_year(&mut self, starts: &[Start], fields: &[Field], prior: &[f64]) {
        assert_eq!(prior.len(), starts.len() * N);
        if self.fit_cases == 0 {
            return;
        }
        // Before changing any gate, generate the full earlier prediction
        // for each cap. The only uses of the label are recording held-out
        // gains for its ring and learning the conditional fifth-slot fit.
        let mut review = angular::Review::default();
        let b = self.direction_checked(starts, fields, prior, Some(&mut review));
        if self.gate_cases > 0 {
            let d = self.predict(starts, fields, prior);
            let issued = crate::train::combine(prior, &d, &b, 8);
            self.angles.fit_fifth(starts, fields, prior, &issued);
        }
        self.angles.accept(review);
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
            let common = self.common(c, q, s.competition);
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
            let common = self.common(c, q, s.competition);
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
    pub fn refine(&self, starts: &[Start], fields: &[Field], prior: &[f64], combined: &mut [f64]) {
        self.angles.refine(starts, fields, prior, combined);
    }

    pub fn direction(&self, starts: &[Start], fields: &[Field], prior: &[f64]) -> Vec<f64> {
        self.direction_checked(starts, fields, prior, None)
    }

    fn direction_checked(
        &self,
        starts: &[Start],
        fields: &[Field],
        prior: &[f64],
        mut review: Option<&mut angular::Review>,
    ) -> Vec<f64> {
        let nodes = self.angles.nodes();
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
            let q = masses(p);
            let (w, a, b, _) = self.mixture(Common::new(s.mag, patch), q, s.competition);
            for r in 0..5 {
                // Prior rapid fraction conditional on this ring. This
                // marginalizes over both unobserved component and delay.
                let rapid = (w * a[r]) / (w * a[r] + (1. - w) * b[r]);
                let lo = RINGS[r];
                let hi = RINGS[r + 1];
                let check = review
                    .as_deref_mut()
                    .filter(|_| (lo..hi).contains(&s.label));
                self.angles
                    .ring(s, patch, r, nodes[r], rapid, &mut p[lo..hi], check);
            }
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn start(label: usize) -> Start {
        Start {
            mag: 5.5,
            cell: 0,
            sector: 2,
            origin: [16., -12.],
            offsets: crate::sequences::offsets().try_into().unwrap(),
            label,
            lag: 2.,
            competition: 0.55,
            intensity_share: 0.5,
            radius: crate::sequences::offsets()[label][0]
                .hypot(crate::sequences::offsets()[label][1]) as f64,
        }
    }

    pub(super) fn field() -> Field {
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

    pub(super) fn prior() -> Vec<f64> {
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
        assert!(!a.angles.same_bearing(&b.angles));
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
            assert!((predicted[j] - p[j] - 0.48 * (raw[j] - p[j])).abs() < 1e-12);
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
        fit.angles.mock_polarity(0.2);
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
        model.angles.mock_polarity(0.1);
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
