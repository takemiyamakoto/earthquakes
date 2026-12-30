//! A separate multinomial residual learner for each representation.
//! No observed-vs-negative pairs or cutoff labels enter the slope fit.
//! Each validation forecast uses earlier slopes trained on the other
//! geographic half. Shared prior probabilities remain issued forecasts.
use crate::{
    hierarchy::{Choice, X},
    ISSUE, SECOND, VALIDATE,
};
use curved_patches::{regress, rng::Rng};
use serde::{Deserialize, Serialize};

type B = [f64; 16];
const DRAWS: usize = 1024;
const RIDGE: f64 = 0.5;
const LIMIT: f64 = 0.7;
const STEPS: [f64; 5] = [0., 0.25, 0.5, 0.75, 1.];
const AREAS: [usize; 5] = [2, 4, 5, 6, 10];

#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub weights: Vec<B>,
    pub factor: Vec<f64>,
    pub gradient: Vec<f64>,
    pub information: Vec<f64>,
    pub heterogeneity: Vec<f64>,
    pub blend: Vec<f64>,
    pub log_gain: [f64; 5],
    pub coverage: [f64; 5],
    pub selected: usize,
}

fn logit(row: &X, beta: &B) -> f64 {
    row.iter()
        .zip(beta)
        .map(|(&a, b)| f64::from(a) * b)
        .sum::<f64>()
        .clamp(-LIMIT, LIMIT)
}

pub fn predict(c: &Choice, x: &[Vec<X>], m: &Model) -> Vec<f64> {
    if m.weights.is_empty() || m.factor.iter().all(|v| *v == 0.) {
        return c.prior.clone();
    }
    assert_eq!(m.weights.len(), x.len());
    assert_eq!(m.factor.len(), x.len());
    let mut q = vec![0.; c.prior.len()];
    for ((features, b), &w) in x.iter().zip(&m.weights).zip(&m.factor) {
        if w == 0. {
            continue;
        }
        assert_eq!(features.len(), q.len());
        for (v, row) in q.iter_mut().zip(features) {
            *v += w * logit(row, b);
        }
    }
    for (v, &p) in q.iter_mut().zip(&c.prior) {
        *v = p * v.exp();
    }
    for a in q.chunks_exact_mut(c.size) {
        let total = a.iter().sum::<f64>();
        for v in a {
            *v /= total;
        }
    }
    q
}

// Entire caps stay on the same side of the geographic split. On the globe,
// renormalize among the cells on each side independently, retaining empties.
struct Split {
    order: Vec<usize>,
    prob: Vec<f64>,
    size: usize,
    totals: Vec<f64>,
    draws: Vec<usize>,
}
impl Split {
    fn new(c: &Choice, half: usize, issue: i64) -> Self {
        let order: Vec<_> = c
            .sectors
            .iter()
            .enumerate()
            .filter_map(|(i, &k)| (k % 2 == half).then_some(i))
            .collect();
        let size = if c.size == 100 {
            c.size
        } else {
            order.len().max(1)
        };
        assert_eq!(order.len() % size, 0);
        let mut prob = Vec::with_capacity(order.len());
        let mut totals = vec![];
        for g in order.chunks_exact(size) {
            let total = g.iter().map(|&i| c.prior[i]).sum::<f64>();
            assert!(total > 0.);
            prob.extend(g.iter().map(|&i| c.prior[i] / total));
            totals.push(g.iter().map(|&i| c.mass[i]).sum::<f64>());
        }
        // Sample only the Fisher matrix, with one shared stratified draw
        // per interval for all expert groups and all depth assignments.
        let mut draws = Vec::with_capacity(DRAWS);
        let total = totals.iter().sum::<f64>();
        if total > 0. {
            let mut rng = Rng::new(1048331 + 2 * issue as u64 + half as u64);
            let mut t = rng.unit();
            let mut edge = 0.;
            for (i, p) in prob.iter().enumerate() {
                edge += p * totals[i / size] * (DRAWS as f64 / total);
                while t < edge && draws.len() < DRAWS {
                    draws.push(i);
                    t = draws.len() as f64 + rng.unit();
                }
            }
            assert_eq!(draws.len(), DRAWS);
        }
        Self {
            order,
            prob,
            size,
            totals,
            draws,
        }
    }

    fn fit(&self, c: &Choice, x: &[X]) -> B {
        if self.draws.is_empty() {
            return [0.; 16];
        }
        let mut grad = [0.; 16];
        let mut means = vec![[0.; 16]; self.totals.len()];
        let total = self.totals.iter().sum::<f64>();
        for (g, rows) in self.order.chunks_exact(self.size).enumerate() {
            for (j, &i) in rows.iter().enumerate() {
                let p = self.prob[g * self.size + j];
                let delta = c.mass[i] - p * self.totals[g];
                for k in 0..16 {
                    let v = f64::from(x[i][k]);
                    grad[k] += delta * v;
                    means[g][k] += p * v;
                }
            }
        }
        let mut sample = Vec::<B>::with_capacity(DRAWS);
        let mut squares = [0.; 16];
        for &i in &self.draws {
            let r = &x[self.order[i]];
            let d = std::array::from_fn(|k| {
                let v = f64::from(r[k]) - means[i / self.size][k];
                squares[k] += v * v;
                v
            });
            sample.push(d);
        }
        let n = DRAWS as f64;
        let scales = squares.map(|v| (v / n).sqrt().max(0.025));
        for row in &mut sample {
            for j in 0..16 {
                row[j] = (row[j] / scales[j]).clamp(-8., 8.);
            }
        }
        // Represent the sampled Fisher matrix by a square root, keeping
        // its normal equations but avoiding a 2048-row affine search for
        // every fold. Put half the ridge inside the square root for
        // numerical stability. Makoto alone fits the slopes.
        let mut fisher = [[0.; 16]; 16];
        for row in &sample {
            for j in 0..16 {
                for k in j..16 {
                    fisher[j][k] += row[j] * row[k];
                }
            }
        }
        sample.clear();
        const SCALE: f64 = 6.;
        let d = (RIDGE * 0.5).sqrt();
        for j in 0..16 {
            for k in j..16 {
                let mut v = fisher[j][k] / n;
                for a in 0..j {
                    v -= fisher[a][j] * fisher[a][k];
                }
                fisher[j][k] = if j == k {
                    (v + d * d).sqrt()
                } else {
                    v / fisher[j][j]
                };
            }
            let r = fisher[j].map(|v| v * SCALE);
            sample.push(r);
            sample.push(r.map(|v| -v));
        }
        // Paired +/- pseudo-observations encode the likelihood gradient
        // and remaining ridge. X'X=2*SCALE²*(F+ridge I), X'y=2*SCALE*unit*g
        // before Makoto's integer quantization. Sign pairs cancel bias.
        let mut y = vec![0.; sample.len()];
        let max = grad
            .iter()
            .zip(scales)
            .map(|(g, s)| g.abs() / (total * s))
            .fold(0., f64::max);
        let unit = (1800. * d / max.max(1e-12)).min(16384.);
        for j in 0..16 {
            let mut r = [0.; 16];
            r[j] = d * SCALE;
            let z = unit * grad[j] / (total * scales[j] * d);
            sample.push(r);
            sample.push(r.map(|v| -v));
            y.push(z);
            y.push(-z);
        }
        let count = sample.len();
        let (b, _) = regress::fit(&sample, &y, &vec![1.; count], [0.; 16], count)
            .expect("normalized Makoto expert");
        std::array::from_fn(|k| SCALE * b[k] / (unit * scales[k]))
    }
}

// A validation half-window. Logits use the opposite half's slopes, before
// either half has been updated for this window. Each outcome is counted once.
struct Held {
    size: usize,
    probability: Vec<f64>,
    labels: Vec<f64>,
    directions: Vec<Vec<f32>>,
}
#[derive(Default)]
struct Statistic {
    g: f64,
    info: f64,
}
#[derive(Default)]
struct Calibration {
    time: [Statistic; 4],
    region: [Statistic; 6],
}
fn heterogeneity(a: &[Statistic]) -> f64 {
    let info = a.iter().map(|v| v.info).sum::<f64>();
    if info <= 1e-12 {
        return 0.;
    }
    let rate = a.iter().map(|v| v.g).sum::<f64>() / info;
    let mut df = 0.;
    let mut q = 0.;
    for s in a {
        if s.info > 1e-12 {
            // Under a common effect, expected gain scales with information.
            // Discount very weak strata, including their expected noise.
            q += (s.g - rate * s.info).powi(2) / (s.info + 0.1);
            df += (1. - s.info / info) * s.info / (s.info + 0.1);
        }
    }
    ((q - df) / df.max(1.)).max(0.)
}

#[derive(Default)]
pub struct Roll {
    folds: usize,
    sums: [Vec<B>; 2],
    calibration: Vec<Calibration>,
    fisher: Vec<Vec<f64>>,
    held: Vec<Held>,
}

impl Roll {
    fn observe(&mut self, c: &Choice, x: &[Vec<X>], s: &Split, train: usize, issue: i64) {
        if s.order.is_empty() {
            return;
        }
        let period = ((issue - VALIDATE) / 2) as usize;
        let mut directions = Vec::<Vec<f32>>::new();
        let labels = s.order.iter().map(|&i| c.y[i]).collect::<Vec<_>>();
        let totals = labels
            .chunks_exact(s.size)
            .map(|y| y.iter().sum::<f64>())
            .collect::<Vec<_>>();
        for (k, expert) in x.iter().enumerate() {
            let beta = self.sums[train][k].map(|v| v / self.folds as f64);
            let mut z = Vec::with_capacity(s.order.len());
            let cc = &mut self.calibration[k];
            for (g, group) in s.order.chunks_exact(s.size).enumerate() {
                let start = g * s.size;
                let mut mu = 0.;
                for (j, &i) in group.iter().enumerate() {
                    let v = logit(&expert[i], &beta);
                    mu += s.prob[start + j] * v;
                    z.push(v as f32);
                }
                for (j, &i) in group.iter().enumerate() {
                    let h = start + j;
                    let v = f64::from(z[h]) - mu;
                    z[h] = v as f32;
                    let w = s.prob[h] * totals[g];
                    let delta = (labels[h] - w) * v;
                    for stat in [&mut cc.time[period], &mut cc.region[c.sectors[i]]] {
                        stat.g += delta;
                        stat.info += w * v * v;
                    }
                }
            }
            for (l, other) in directions.iter().enumerate() {
                let mut value = 0.;
                for (g, a) in z.chunks_exact(s.size).enumerate() {
                    let start = g * s.size;
                    let mut sum = 0.;
                    for (j, &v) in a.iter().enumerate() {
                        sum += f64::from(v) * f64::from(other[start + j]) * s.prob[start + j];
                    }
                    value += totals[g] * sum;
                }
                self.fisher[k][l] += value;
                self.fisher[l][k] += value;
            }
            directions.push(z);
        }
        self.held.push(Held {
            size: s.size,
            probability: s.prob.clone(),
            labels,
            directions,
        });
    }
    pub fn advance(&mut self, issue: i64, c: &Choice, x: &[Vec<X>]) {
        assert_eq!(issue, SECOND + 2 * self.folds as i64);
        assert!(issue < ISSUE);
        assert!(!x.is_empty() && x.iter().all(|e| e.len() == c.prior.len()));
        assert_eq!(c.prior.len(), c.sectors.len());
        if c.size == 100 {
            assert!(c
                .sectors
                .chunks_exact(c.size)
                .all(|g| g.iter().all(|&k| k == g[0])));
        } else {
            assert_eq!(c.size, c.prior.len());
        }
        if self.folds == 0 {
            self.sums = std::array::from_fn(|_| vec![[0.; 16]; x.len()]);
            self.fisher = vec![vec![0.; x.len()]; x.len()];
            self.calibration = (0..x.len()).map(|_| Calibration::default()).collect();
        }
        assert_eq!(self.calibration.len(), x.len());
        let split = [0, 1].map(|h| Split::new(c, h, issue));
        if issue >= VALIDATE {
            for (h, s) in split.iter().enumerate() {
                self.observe(c, x, s, 1 - h, issue);
            }
        }
        for (h, s) in split.iter().enumerate() {
            for (k, expert) in x.iter().enumerate() {
                let b = s.fit(c, expert);
                for (sum, w) in self.sums[h][k].iter_mut().zip(b) {
                    *sum += w;
                }
            }
        }
        self.folds += 1;
    }
    pub fn model(&self) -> Model {
        if self.folds == 0 {
            return Model::default();
        }
        let n = self.calibration.len();
        let mut m = Model {
            weights: self.sums[0]
                .iter()
                .zip(&self.sums[1])
                .map(|(a, b)| std::array::from_fn(|k| (a[k] + b[k]) / (2 * self.folds) as f64))
                .collect(),
            ..Default::default()
        };
        for c in &self.calibration {
            m.gradient.push(c.time.iter().map(|v| v.g).sum());
            m.information.push(c.time.iter().map(|v| v.info).sum());
            m.heterogeneity
                .push(heterogeneity(&c.time).max(heterogeneity(&c.region)));
        }
        if self.held.is_empty() {
            // Fixed conservative step before any forward calibration data.
            m.selected = 4;
            m.blend = vec![0.25 / n as f64; n];
        } else {
            m.blend = vec![0.; n];
            // Coordinate updates for the joint nonnegative quadratic score.
            // Retain cross terms so similar experts do not double count
            // the same improvement. Instability raises the ridge penalty.
            for _ in 0..32 {
                for j in 0..n {
                    let cross: f64 = self.fisher[j]
                        .iter()
                        .zip(&m.blend)
                        .map(|(a, b)| a * b)
                        .sum();
                    let h = m.information[j] + 2. * (1. + m.heterogeneity[j]);
                    m.blend[j] = ((m.gradient[j] - cross) / h).clamp(0., 1.);
                }
            }
            let weight = m.blend.iter().sum::<f64>().max(1.);
            for b in &mut m.blend {
                *b /= weight;
            }
            if m.blend.iter().any(|&b| b > 0.) {
                for held in &self.held {
                    held.evaluate(&m.blend, &mut m.log_gain, &mut m.coverage);
                }
                m.selected = choose(m.log_gain, m.coverage);
            }
        }
        m.factor = m.blend.iter().map(|b| b * STEPS[m.selected]).collect();
        m
    }
    pub fn finish(&self) -> Model {
        assert_eq!(self.folds as i64 * 2 + SECOND, ISSUE);
        self.model()
    }
}

fn choose(gains: [f64; 5], coverage: [f64; 5]) -> usize {
    let best = gains.iter().copied().fold(0., f64::max);
    if best <= 1e-10 {
        return 0;
    }
    (1..5)
        .filter(|&j| gains[j] >= 0.75 * best)
        .max_by(|&i, &j| {
            coverage[i]
                .total_cmp(&coverage[j])
                .then(gains[i].total_cmp(&gains[j]))
        })
        .unwrap()
}

fn count(p: &[f64], y: &[f64]) -> [f64; 5] {
    if p.len() == 100 {
        // Each matched sequence has exactly one follow-up.
        let Some(i) = y.iter().position(|&v| v > 0.) else {
            return [0.; 5];
        };
        let rank = 1 + p
            .iter()
            .enumerate()
            .filter(|&(j, &q)| q > p[i] || (q == p[i] && j < i))
            .count();
        return AREAS.map(|k| f64::from(rank <= k));
    }
    let mut order: Vec<_> = (0..p.len()).collect();
    let mut hits = [0.; 5];
    for j in (0..AREAS.len()).rev() {
        let k = (p.len() * AREAS[j]).div_ceil(100);
        if k < order.len() {
            order.select_nth_unstable_by(k - 1, |&a, &b| p[b].total_cmp(&p[a]).then(a.cmp(&b)));
            order.truncate(k);
        }
        hits[j] = order.iter().map(|&i| y[i]).sum();
    }
    hits
}

impl Held {
    fn evaluate(&self, blend: &[f64], gain: &mut [f64; 5], coverage: &mut [f64; 5]) {
        let mut z = vec![0.; self.labels.len()];
        for (&b, x) in blend.iter().zip(&self.directions) {
            if b == 0. {
                continue;
            }
            for (v, &d) in z.iter_mut().zip(x) {
                *v += b * f64::from(d);
            }
        }
        let mut q = vec![0.; self.size];
        let mut totals = [[0.; 5]; 5];
        let mut events = 0.;
        for ((p, y), v) in self
            .probability
            .chunks_exact(self.size)
            .zip(self.labels.chunks_exact(self.size))
            .zip(z.chunks_exact(self.size))
        {
            let n = y.iter().sum::<f64>();
            if n == 0. {
                continue;
            }
            events += n;
            let g = y.iter().zip(v).map(|(a, b)| a * b).sum::<f64>();
            // Compute the exact log normalizer over every eligible cell
            // or tile. Ranking can omit this common positive divisor.
            for (j, &step) in STEPS.iter().enumerate() {
                let scores = if j == 0 {
                    p
                } else {
                    let mut denom = 0.;
                    for i in 0..self.size {
                        q[i] = p[i] * (step * v[i]).exp();
                        denom += q[i];
                    }
                    gain[j] += step * g - n * denom.ln();
                    &q
                };
                for (sum, hit) in totals[j].iter_mut().zip(count(scores, y)) {
                    *sum += hit;
                }
            }
        }
        // Equal voice per time x geographic block and budget. Limit the
        // influence of one burst moving across a cutoff in a single block.
        let scale = (0.1 * events.sqrt()).max(1.);
        for j in 1..5 {
            for k in 0..5 {
                coverage[j] += ((totals[j][k] - totals[0][k]) / scale).tanh() / 5.;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> (Choice, Vec<Vec<X>>) {
        let c = Choice {
            size: 4,
            groups: 2,
            group: vec![0, 0, 1, 1],
            sectors: vec![0, 0, 1, 1],
            prior: vec![0.25; 4],
            y: vec![3., 1., 4., 0.],
            mass: vec![3., 1., 4., 0.],
        };
        let mut x = vec![[0.; 16]; 4];
        x[0][0] = 1.;
        x[1][0] = -1.;
        x[2][0] = 1.;
        x[3][0] = -1.;
        (c, vec![x])
    }

    #[test]
    fn normalized_fisher_step_matches_binary_solution_and_excludes_other_regions() {
        let (mut c, x) = example();
        let fit = |c: &Choice| Split::new(c, 0, SECOND).fit(c, &x[0]);
        let w = fit(&c);
        // score derivative = 1/2 per event, information = 1.
        assert!((w[0] - 0.5 / (1. + RIDGE)).abs() < 1e-4);
        c.mass[3] = 500.;
        c.y[3] = 500.;
        assert_eq!(fit(&c), w);
    }

    #[test]
    fn validation_direction_comes_from_earlier_opposite_half_only() {
        let (c, x) = example();
        let mut roll = Roll::default();
        for issue in (SECOND..VALIDATE).step_by(2) {
            roll.advance(issue, &c, &x);
        }
        let beta: [f64; 2] = std::array::from_fn(|h| roll.sums[h][0][0] / roll.folds as f64);
        assert!(beta[1] > beta[0]);
        roll.advance(VALIDATE, &c, &x);
        let v = roll.held[0].directions[0][0] as f64;
        assert!((v - beta[1]).abs() < 1e-6);
        let a = roll.model();
        assert!(a.factor[0] > 0.);
        assert!(a.log_gain[a.selected] > 0.);
    }

    #[test]
    fn held_loss_normalizes_empty_alternatives_and_coverage_cannot_override_likelihood() {
        let h = Held {
            size: 2,
            probability: vec![0.25, 0.75],
            labels: vec![2., 0.],
            directions: vec![vec![0.5, -0.5]],
        };
        let mut log = [0.; 5];
        let mut coverage = [0.; 5];
        h.evaluate(&[1.], &mut log, &mut coverage);
        let prob = 1.0 / (1. + 3. * (-1_f64).exp());
        assert!((log[4] - 2. * (prob / 0.25).ln()).abs() < 1e-12);
        assert_eq!(choose([0., -1., 0., -2., 0.], [0., 5., 3., 10., 2.]), 0);
        assert_eq!(choose([0., 0.2, 0.8, 1., 0.5], [0., 5., 3., 1., 2.]), 2);
    }

    #[test]
    fn correction_does_not_use_test_labels_or_other_caps() {
        let mut c = Choice {
            size: 100,
            groups: 10,
            group: vec![0; 200],
            sectors: (0..200).map(|i| i / 100).collect(),
            y: vec![0.; 200],
            mass: vec![0.; 200],
            prior: vec![0.01; 200],
        };
        let m = Model {
            weights: vec![[0.5; 16]],
            factor: vec![0.5],
            ..Default::default()
        };
        let mut x = vec![vec![[0.; 16]; 200]];
        x[0][0][0] = 1.;
        let q = predict(&c, &x, &m);
        assert!(q[0] > q[1]);
        assert!(q
            .chunks(100)
            .all(|g| (g.iter().sum::<f64>() - 1.).abs() < 1e-12));
        c.y[5] = 1.;
        c.mass[5] = 1.;
        x[0][105][0] = 2.;
        assert_eq!(q[..100], predict(&c, &x, &m)[..100]);
        assert_eq!(count(&[0.01; 100], &c.y[..100]), [0., 0., 0., 1., 1.]);
    }

    #[test]
    fn concentration_in_proportion_to_information_has_no_excess_penalty() {
        let mut s = [
            Statistic { g: 2., info: 2. },
            Statistic { g: 50., info: 50. },
        ];
        assert_eq!(heterogeneity(&s), 0.);
        s[0].g = -10.;
        assert!(heterogeneity(&s) > 1.);
    }

    #[test]
    #[should_panic]
    fn refuses_test_window() {
        let (c, x) = example();
        let mut r = Roll {
            folds: 10,
            ..Default::default()
        };
        r.advance(ISSUE, &c, &x);
    }
}
