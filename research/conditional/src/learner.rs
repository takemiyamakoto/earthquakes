//! Same ranking budget and rolling training folds for every treatment.
use crate::{
    sequences::{Case, N},
    shape::Field,
    ISSUE, VALIDATE,
};
use curved_patches::regress;
use serde::{Deserialize, Serialize};

type Row = [f64; 16];
type Pair = [Row; 2];
const DRAWS: usize = 4000;
const RATE: f64 = 0.65;
const HISTORY_STEPS: usize = 5;

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
pub enum Arm {
    History,
    Horizontal,
    Summary,
    Surface,
}
impl Arm {
    pub fn at(i: usize) -> Self {
        match i {
            1 => Self::History,
            103 => Self::Horizontal,
            3 => Self::Summary,
            _ => Self::Surface,
        }
    }
}
pub struct Point {
    pub cell: usize,
    pub sector: usize,
    pub common: [f32; 8],
    pub extra: [f32; 8],
    pub origin: [f32; 2],
    pub offset: [f32; 2],
}

impl Point {
    // The two candidate experts separately test dip and nonlinear relief.
    // In a cap every 3-D term is directional or interacts with radius.
    fn features(&self, arm: Arm, field: &Field, variant: usize) -> Row {
        let mut x = [0.; 16];
        for i in 0..8 {
            x[i] = self.common[i] as f64
        }
        if arm == Arm::History {
            for i in 0..8 {
                let v = self.extra[i] as f64;
                x[8 + i] = if variant == 0 {
                    v
                } else {
                    v * (self.common[i] as f64).clamp(-2., 2.)
                };
            }
            return x;
        }
        let [e, n] = self.offset.map(f64::from);
        let r2 = e * e + n * n;
        let cap = r2 > 0.;
        let radial = if cap { x[0] } else { 1. };
        let [a, b] = field.summary.map(f64::from);
        if arm == Arm::Horizontal {
            x[8] = self.extra[0] as f64;
            x[9] = self.extra[1] as f64;
        } else {
            x[8] = a * radial;
            x[9] = b * radial;
        }
        for k in 0..2 {
            let scale = field.scales[k];
            let [u, v] = scale.fabric.map(f64::from);
            let axis = if cap {
                (u * (e * e - n * n) + v * 2. * e * n) / r2
            } else {
                (u * u + v * v).sqrt()
            };
            let mut signal = if variant == 0 {
                axis
            } else {
                axis * radial * (1. + x[3].clamp(-1., 1.))
            };
            if arm == Arm::Surface {
                let bend = scale.bend as f64;
                // Translate the quadratic to the actual sequence start.
                let east = scale.slope[0] as f64 + bend * self.origin[0] as f64;
                let north = scale.slope[1] as f64 + bend * self.origin[1] as f64;
                let confidence = scale.reliability as f64;
                let explained = scale.fit as f64;
                let slope2 = east * east + north * north;
                signal = confidence
                    * match (cap, variant) {
                        (true, 0) => {
                            // Projection onto the axis of maximum local depth change.
                            let along = (east * e + north * n).powi(2) / r2;
                            (2. * along - slope2) / (0.0225 + slope2)
                        }
                        (true, _) => {
                            ((east * e + north * n + 0.5 * bend * r2) / 25.)
                                .abs()
                                .min(3.)
                                * explained.sqrt()
                        }
                        (false, 0) => (slope2.sqrt() * 3.).atan() * explained.sqrt(),
                        (false, _) => (bend * [45., 90.][k] * 3.).atan() * explained.sqrt(),
                    };
            }
            let mix = if arm == Arm::Horizontal {
                [1., x[0].clamp(-2., 2.), x[3].clamp(-2., 2.)]
            } else {
                field.mix.map(f64::from)
            };
            for j in 0..3 {
                x[10 + 3 * k + j] = signal * mix[j];
            }
        }
        x
    }
}

pub struct Task {
    pub points: Vec<Point>,
    pub prior: Vec<f64>,
    pub y: Vec<f64>,
    pub mass: Vec<f64>,
    pub size: usize,
}
fn dot(a: &Row, b: &Row) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}
pub fn normalize(p: &mut [f64], size: usize) {
    assert_eq!(p.len() % size, 0);
    for group in p.chunks_mut(size) {
        let sum = group.iter().sum::<f64>();
        assert!(sum > 0. && sum.is_finite());
        for q in group {
            *q /= sum;
        }
    }
}

pub fn caps(cases: &[Case], base: &Row) -> Task {
    let mut points = Vec::with_capacity(cases.len() * N);
    let mut prior = Vec::with_capacity(cases.len() * N);
    let mut y = Vec::with_capacity(cases.len() * N);
    for c in cases {
        for j in 0..N {
            let common = c.features[j];
            let extra = std::array::from_fn(|i| common[i] * common[(i + 3) % 8]);
            let pt = Point {
                cell: c.cell,
                sector: c.sector,
                common,
                extra,
                origin: c.origin,
                offset: c.offsets[j],
            };
            let l = dot(base, &pt.features(Arm::History, &Field::default(), 0)).clamp(-2.5, 2.5);
            prior.push((0.85 * common[2] as f64 + l).exp());
            points.push(pt);
            y.push(f64::from(j == c.label));
        }
    }
    normalize(&mut prior, N);
    Task {
        points,
        prior,
        mass: y.clone(),
        y,
        size: N,
    }
}

// Half model probability and half observed mass, sampled systematically.
// Train the likelihood increment on every group, including all empty cells.
// A common offset cancels in each normalized predictive distribution.
fn draw(task: &Task, p: &[f64]) -> Vec<(usize, f64)> {
    let sum = task.mass.iter().sum::<f64>();
    let factor = if task.size == N { 1. } else { sum };
    let mut draws = Vec::with_capacity(DRAWS);
    let mut acc = 0.;
    for (i, &q) in p.iter().enumerate() {
        let model = q * factor;
        let weight = 0.5 * (model + task.mass[i]);
        acc += weight;
        while draws.len() < DRAWS && acc > (draws.len() as f64 + 0.5) * sum / DRAWS as f64 {
            draws.push((i, 100. * (task.mass[i] - model) / weight));
        }
    }
    assert_eq!(draws.len(), DRAWS);
    draws
}

fn regression(
    task: &Task,
    draws: &[(usize, f64)],
    arm: Arm,
    fields: &[Field],
    variant: usize,
) -> Row {
    let mut x = Vec::with_capacity(DRAWS);
    let mut y = Vec::with_capacity(DRAWS);
    let empty = Field::default();
    for &(i, response) in draws {
        let point = &task.points[i];
        x.push(point.features(arm, fields.get(point.cell).unwrap_or(&empty), variant));
        y.push(response);
    }
    let (v, _) = regress::fit(&x, &y, &vec![1.; DRAWS], [0.012 * DRAWS as f64; 16], DRAWS)
        .expect("Makoto affine");
    v.map(|x| x / 100.)
}

// Fit one historical cap model per completed pair. Only earlier models
// contribute to the base at any subsequent issue.
pub fn local_history(cases: &[Case]) -> Row {
    let task = caps(cases, &[0.; 16]);
    let mut b = [0.; 16];
    for _ in 0..HISTORY_STEPS {
        let mut p: Vec<_> = task
            .points
            .iter()
            .zip(&task.prior)
            .map(|(pt, q)| {
                let x = pt.features(Arm::History, &Field::default(), 0);
                q * dot(&x, &b).clamp(-2.5, 2.5).exp()
            })
            .collect();
        normalize(&mut p, task.size);
        let delta = regression(&task, &draw(&task, &p), Arm::History, &[], 0);
        for j in 0..16 {
            b[j] += 0.6 * delta[j];
        }
    }
    b
}
pub fn average(rows: &[Row]) -> Row {
    assert!(!rows.is_empty());
    std::array::from_fn(|i| rows.iter().map(|r| r[i]).sum::<f64>() / rows.len() as f64)
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Model {
    pub fingerprint: String,
    pub arm: Arm,
    pub base: Row,
    pub coefficients: Pair,
    pub shares: [[f64; 2]; 6],
    pub validation_gain: [[f64; 2]; 6],
    pub validation_events: [usize; 6],
}
pub fn predict(task: &Task, fields: &[Field], model: &Model) -> Vec<f64> {
    let mut map = task.prior.clone();
    for (p, pt) in map.iter_mut().zip(&task.points) {
        let mut gain = 0.;
        for (variant, &share) in model.shares[pt.sector].iter().enumerate() {
            if share == 0. {
                continue;
            }
            let x = pt.features(model.arm, &fields[pt.cell], variant);
            gain += share * dot(&x, &model.coefficients[variant]).clamp(-0.8, 0.8);
        }
        *p *= gain.exp();
    }
    normalize(&mut map, task.size);
    map
}

fn top(p: &[f64]) -> Vec<bool> {
    let k = p.len().div_ceil(20);
    let mut idx: Vec<_> = (0..p.len()).collect();
    idx.select_nth_unstable_by(k - 1, |&i, &j| p[j].total_cmp(&p[i]).then(i.cmp(&j)));
    let mut hit = vec![false; p.len()];
    for &i in &idx[..k] {
        hit[i] = true;
    }
    hit
}

#[derive(Default)]
pub struct Roll {
    past: Vec<Pair>,
    gain: [[f64; 2]; 6],
    events: [usize; 6],
}
impl Roll {
    fn coefficients(&self) -> Pair {
        assert!(!self.past.is_empty());
        std::array::from_fn(|k| {
            std::array::from_fn(|j| {
                RATE * self.past.iter().map(|p| p[k][j]).sum::<f64>() / self.past.len() as f64
            })
        })
    }
    pub fn advance(&mut self, issue: i64, task: &Task, arm: Arm, fields: &[Field]) {
        assert_eq!(issue, crate::SECOND + 2 * self.past.len() as i64);
        assert!(issue + 2 <= ISSUE);
        if issue >= VALIDATE {
            let mut model = Model {
                arm,
                base: [0.; 16],
                coefficients: self.coefficients(),
                shares: [[0.; 2]; 6],
                fingerprint: String::new(),
                validation_gain: [[0.; 2]; 6],
                validation_events: [0; 6],
            };
            for k in 0..2 {
                model.shares = [[f64::from(k == 0), f64::from(k == 1)]; 6];
                let p = predict(task, fields, &model);
                for (g, (before, after)) in task
                    .prior
                    .chunks(task.size)
                    .zip(p.chunks(task.size))
                    .enumerate()
                {
                    let old = top(before);
                    let new = top(after);
                    let start = g * task.size;
                    let count = task.y[start..start + task.size].iter().sum::<f64>();
                    for j in 0..task.size {
                        let s = task.points[start + j].sector;
                        let y = task.y[start + j];
                        if k == 0 {
                            self.events[s] += y as usize;
                        }
                        // Subtract probability imported from other sectors so that
                        // lifting an entire region cannot earn artificial local skill.
                        self.gain[s][k] += y
                            * ((after[j] / before[j]).ln() + f64::from(new[j]) - f64::from(old[j]))
                            - count * (after[j] - before[j]);
                    }
                }
            }
        }
        let rows = draw(task, &task.prior);
        self.past.push(std::array::from_fn(|k| {
            regression(task, &rows, arm, fields, k)
        }));
    }
    pub fn finish(&self, arm: Arm, base: Row, fingerprint: String) -> Model {
        assert_eq!(self.past.len() as i64 * 2 + crate::SECOND, ISSUE);
        let total = self.events.iter().sum::<usize>() as f64;
        let global: [f64; 2] =
            std::array::from_fn(|j| self.gain.iter().map(|g| g[j]).sum::<f64>() / total);
        let shares = std::array::from_fn(|s| {
            let support = total / 6.;
            let strengths: [f64; 2] = std::array::from_fn(|k| {
                ((self.gain[s][k] + support * global[k]) / (self.events[s] as f64 + support))
                    .max(0.)
            });
            let sum = strengths.iter().sum::<f64>();
            strengths.map(|g| g / (sum + 0.0005))
        });
        Model {
            arm,
            base,
            coefficients: self.coefficients(),
            shares,
            fingerprint,
            validation_gain: self.gain,
            validation_events: self.events,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point() -> Point {
        Point {
            cell: 0,
            sector: 0,
            common: [1.; 8],
            extra: [0.5; 8],
            origin: [30., 0.],
            offset: [20., 0.],
        }
    }

    #[test]
    fn fixed_is_the_same_surface_model_and_history_does_not_see_depth() {
        let p = point();
        let mut field = Field {
            mix: [0.2, 0.3, 0.5],
            summary: [0.2, 1.],
            ..Default::default()
        };
        field.scales[0].slope = [0.8, -0.3];
        field.scales[0].fit = 1.;
        field.scales[0].reliability = 1.;
        assert_eq!(Arm::at(0), Arm::at(2));
        for k in 0..2 {
            assert_eq!(
                p.features(Arm::History, &field, k),
                p.features(Arm::History, &Field::default(), k)
            );
            let flat = Field {
                mix: [1., 0., 0.],
                ..Default::default()
            };
            assert_eq!(p.features(Arm::at(2), &flat, k)[8..], [0.; 8]);
            assert_ne!(p.features(Arm::at(0), &field, k)[10..], [0.; 6]);
        }
    }
    #[test]
    fn anchor_displacement_and_stability_change_the_regime_terms() {
        let mut p = point();
        let mut field = Field {
            mix: [0., 0., 1.],
            ..Default::default()
        };
        field.scales[0].bend = 0.01;
        field.scales[0].fit = 1.;
        field.scales[0].reliability = 0.5;
        // 0.5 * .01 * (50² - 30²) = 8 km, halved, divided by 25.
        let x = p.features(Arm::Surface, &field, 1);
        assert!((x[12] - 0.16).abs() < 1e-7);
        assert_eq!(x[10..12], [0.; 2]);
        p.origin = [0.; 2];
        assert!((p.features(Arm::Surface, &field, 1)[12] - 0.04).abs() < 1e-7);
        field.scales[0].reliability = 0.;
        assert_eq!(p.features(Arm::Surface, &field, 1)[10..], [0.; 6]);
    }

    #[test]
    fn nonpositive_prior_skill_falls_back_and_labels_never_enter_predictions() {
        let mut roll = Roll {
            past: vec![[[1.; 16]; 2]; 10],
            gain: [[-1., -2.]; 6],
            events: [50; 6],
        };
        roll.gain[2] = [3., -1.];
        let mut model = roll.finish(Arm::Surface, [0.; 16], String::new());
        assert_eq!(model.shares[0], [0., 0.]);
        assert!(model.shares[2][0] > 0. && model.shares[2][0] < 1.);
        assert_eq!(model.shares[2][1], 0.);
        let mut task = Task {
            points: vec![point(), point()],
            prior: vec![0.7, 0.3],
            y: vec![0., 1.],
            mass: vec![0., 1.],
            size: 2,
        };
        let fields = [Field::default()];
        assert_eq!(predict(&task, &fields, &model), task.prior);
        model.shares[0] = model.shares[2];
        task.points[0].common.fill(0.);
        let before = predict(&task, &fields, &model);
        assert_ne!(before, task.prior);
        task.mass.reverse();
        task.y.reverse();
        assert_eq!(before, predict(&task, &fields, &model));
    }
    #[test]
    fn coverage_uses_integer_ceiling_and_stable_index_ties() {
        let selected = top(&[0.5; 21]);
        assert_eq!(selected.iter().filter(|&&v| v).count(), 2);
        assert!(selected[0] && selected[1]);
    }
}
