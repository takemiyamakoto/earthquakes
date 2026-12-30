//! Factor each choice into region then cell, or radius then direction.
//! A local correction cannot silently alter any parent's probability.
use crate::{ISSUE, SECOND, VALIDATE};
use curved_patches::{regress, rng::Rng};
use serde::{Deserialize, Serialize};
pub type X = [f32; 16];
type B = [f64; 16];
const DRAWS: usize = 1536;
const CONTESTS: usize = 512;
const MAX: f64 = 0.65;

pub struct Choice {
    pub prior: Vec<f64>,
    pub y: Vec<f64>,
    pub mass: Vec<f64>,
    pub group: Vec<usize>,
    pub size: usize,
    pub groups: usize,
}
#[derive(Clone, Copy)]
struct Pair {
    a: usize,
    b: usize,
    response: f64,
    rank: bool,
}
pub struct Plan {
    pub choice: Choice,
    conditional: Vec<f64>,
    mass: Vec<f64>,
    events: Vec<f64>,
    pairs: [Vec<Pair>; 2],
}

fn cdf(weights: &[f64]) -> Vec<f64> {
    let mut s = 0.;
    weights
        .iter()
        .map(|w| {
            s += w;
            s
        })
        .collect()
}
fn pick(cdf: &[f64], u: f64) -> usize {
    let t = u * cdf[cdf.len() - 1];
    cdf.partition_point(|v| *v <= t).min(cdf.len() - 1)
}

// Freeze the candidates and pair draws before looking at any geometry.
// Case-control sampling uses the baseline distribution for negatives.
// A true/prior pair has target log odds log(p_true/p_prior)_a minus
// log(p_true/p_prior)_b. Its logistic working response at zero is 2.
impl Plan {
    pub fn new(c: Choice, issue: i64) -> Self {
        let n = c.prior.len();
        assert_eq!(n % c.size, 0);
        assert_eq!(n, c.group.len());
        assert_eq!(n, c.mass.len());
        assert_eq!(n, c.y.len());
        let mut mass = vec![0.; c.groups];
        let mut events = vec![0.; c.groups];
        for i in 0..n {
            mass[c.group[i]] += c.prior[i];
            events[c.group[i]] += c.y[i];
        }
        let conditional = (0..n).map(|i| c.prior[i] / mass[c.group[i]]).collect();
        let mut pairs: [Vec<Pair>; 2] = [vec![], vec![]];
        if issue < ISSUE {
            assert!(c.mass.iter().sum::<f64>() > 0.);
            let mut rng = Rng::new(73453 + issue as u64);
            let mut region = vec![vec![]; c.groups];
            for i in 0..n {
                region[c.group[i]].push(i);
            }
            let regions: Vec<_> = region
                .iter()
                .map(|r| cdf(&r.iter().map(|&j| c.prior[j]).collect::<Vec<_>>()))
                .collect();
            let all: Vec<_> = c.prior.chunks_exact(c.size).map(cdf).collect();
            let pos = cdf(&c.mass);
            for k in 0..DRAWS {
                let i = pick(&pos, (k as f64 + rng.unit()) / DRAWS as f64);
                let cap = i / c.size;
                let g = c.group[i];
                let j = cap * c.size + pick(&all[cap], rng.unit());
                let l = region[g][pick(&regions[g], rng.unit())];
                for (p, b) in pairs.iter_mut().zip([j, l]) {
                    p.push(Pair {
                        a: i,
                        b,
                        response: 2.,
                        rank: false,
                    });
                }
            }
            // Pairs straddling each budget are chosen by prior ranks alone.
            // Sample a contest proportional to the number of observed winners.
            let mut pool = vec![];
            let mut exposure = vec![];
            for (cap, prior) in c.prior.chunks_exact(c.size).enumerate() {
                let mut order: Vec<_> = (0..c.size).collect();
                order.sort_unstable_by(|&a, &b| prior[b].total_cmp(&prior[a]).then(a.cmp(&b)));
                for percent in [2, 4, 5, 6, 10] {
                    let k = (c.size * percent).div_ceil(100);
                    for d in 0..k.div_ceil(3) {
                        let a = cap * c.size + order[k - 1 - d];
                        let b = cap * c.size + order[k + d];
                        let count = c.mass[a] + c.mass[b];
                        if count == 0. {
                            continue;
                        }
                        let q = c.prior[a] / (c.prior[a] + c.prior[b]);
                        let response = (c.mass[a] / count - q) / (q * (1. - q)).max(0.12);
                        pool.push(Pair {
                            a,
                            b,
                            response: response.clamp(-4., 4.),
                            rank: true,
                        });
                        exposure.push(count);
                    }
                }
            }
            if !pool.is_empty() {
                let weights = cdf(&exposure);
                for k in 0..CONTESTS {
                    let pair = pool[pick(&weights, (k as f64 + rng.unit()) / CONTESTS as f64)];
                    for p in &mut pairs {
                        p.push(pair);
                    }
                }
            }
            for p in &mut pairs {
                for v in p {
                    if rng.draw() & 1 == 1 {
                        std::mem::swap(&mut v.a, &mut v.b);
                        v.response = -v.response;
                    }
                }
            }
        }
        Self {
            choice: c,
            conditional,
            mass,
            events,
            pairs,
        }
    }

    fn averages(&self, x: &[X]) -> Vec<X> {
        let mut avg = vec![[0.; 16]; self.choice.groups];
        for (i, row) in x.iter().enumerate() {
            let g = &mut avg[self.choice.group[i]];
            let w = self.conditional[i] as f32;
            for j in 0..16 {
                g[j] += row[j] * w;
            }
        }
        avg
    }
    fn fit(&self, x: &[X], avg: &[X], head: usize) -> B {
        let pairs = &self.pairs[head];
        let mut rows = Vec::<B>::with_capacity(pairs.len());
        let mut y = Vec::with_capacity(pairs.len());
        let mut squares = [0.; 16];
        for &Pair {
            a,
            b,
            response,
            rank,
        } in pairs
        {
            let (ga, gb) = (self.choice.group[a], self.choice.group[b]);
            rows.push(std::array::from_fn(|j| {
                let coarse = avg[ga][j] - avg[gb][j];
                let d = if head == 0 {
                    coarse
                } else if rank {
                    x[a][j] - x[b][j] - coarse
                } else {
                    x[a][j] - x[b][j]
                };
                squares[j] += f64::from(d).powi(2);
                f64::from(d)
            }));
            y.push(100. * response);
        }
        // Each feature has its own training-only scale and effective ridge.
        // Clip standardized outliers. More shrinkage for sparse interactions.
        let n = rows.len();
        let scales = squares.map(|v| (v / n as f64).sqrt().max(0.025));
        for row in &mut rows {
            for j in 0..16 {
                row[j] = (row[j] / scales[j]).clamp(-5., 5.);
            }
        }
        let ridge = std::array::from_fn(|j| n as f64 * if j < 8 { 0.12 } else { 0.32 });
        let (b, _) = regress::fit(&rows, &y, &vec![1.; n], ridge, n).expect("Makoto pairwise fit");
        std::array::from_fn(|j| b[j] / (100. * scales[j]))
    }

    fn logits(&self, x: &[X], avg: &[X], b: &[B; 2]) -> [Vec<f64>; 2] {
        let coarse: Vec<_> = avg.iter().map(|v| dot(v, &b[0]).clamp(-MAX, MAX)).collect();
        let centers: Vec<_> = avg.iter().map(|v| dot(v, &b[1])).collect();
        let fine = x
            .iter()
            .enumerate()
            .map(|(i, v)| (dot(v, &b[1]) - centers[self.choice.group[i]]).clamp(-MAX, MAX))
            .collect();
        [coarse, fine]
    }
    fn forecast(&self, x: &[X], avg: &[X], m: &Model) -> Vec<f64> {
        let [coarse, fine] = self.logits(x, avg, &m.weights);
        let c = &self.choice;
        let mut totals = vec![0.; c.groups];
        let mut p = Vec::with_capacity(x.len());
        for (i, z) in fine.iter().enumerate() {
            let q = c.prior[i] * (m.factor[1] * z).exp();
            totals[c.group[i]] += q;
            p.push(q);
        }
        let ratios: Vec<_> = coarse
            .iter()
            .enumerate()
            .map(|(g, z)| {
                if totals[g] > 0. {
                    self.mass[g] * (m.factor[0] * z).exp() / totals[g]
                } else {
                    0.
                }
            })
            .collect();
        for (q, &g) in p.iter_mut().zip(&c.group) {
            *q *= ratios[g];
        }
        for t in p.chunks_mut(c.size) {
            let sum = t.iter().sum::<f64>();
            for v in t {
                *v /= sum;
            }
        }
        p
    }
    pub fn predict(&self, x: &[X], m: &Model) -> Vec<f64> {
        self.forecast(x, &self.averages(x), m)
    }
    pub fn take(self, prior: Vec<f64>) -> Choice {
        Choice {
            prior,
            ..self.choice
        }
    }
}
fn dot(x: &X, b: &B) -> f64 {
    x.iter().zip(b).map(|(a, b)| *a as f64 * b).sum()
}
#[derive(Serialize, Deserialize, Clone, Copy, Default)]
pub struct Model {
    pub weights: [B; 2],
    pub factor: [f64; 2],
    pub calibration: [[f64; 2]; 2],
}

#[derive(Default)]
pub struct Roll {
    folds: usize,
    sums: [B; 2],
    stats: [[f64; 2]; 2],
}
impl Roll {
    fn model(&self) -> Model {
        if self.folds == 0 {
            return Model::default();
        }
        let weights = self.sums.map(|w| w.map(|x| x / self.folds as f64));
        // Shrink a Newton calibration step toward a conservative quarter step.
        // A component can fall back to zero if its earlier score deteriorates.
        let factor = self
            .stats
            .map(|[gain, info]| ((gain + 1.) / (info + 4.)).clamp(0., 1.));
        Model {
            weights,
            factor,
            calibration: self.stats,
        }
    }
    pub fn advance(&mut self, issue: i64, p: &Plan, x: &[X], predict: bool) -> Vec<f64> {
        assert_eq!(issue, SECOND + 2 * self.folds as i64);
        assert!(issue < ISSUE);
        let avg = p.averages(x);
        let m = self.model();
        let prior = if predict {
            p.forecast(x, &avg, &m)
        } else {
            vec![]
        };
        if issue >= VALIDATE {
            // Score gradients of each held-forward conditional log likelihood.
            let [coarse, fine] = p.logits(x, &avg, &m.weights);
            let c = &p.choice;
            let mut likelihood = [0.; 2];
            let mut information = [0.; 2];
            let mut means = vec![0.; c.prior.len() / c.size];
            let mut local = vec![0.; c.groups];
            for i in 0..x.len() {
                let g = c.group[i];
                means[i / c.size] += c.prior[i] * coarse[g];
                local[g] += p.conditional[i] * fine[i];
            }
            let total = if c.size == 100 {
                1.
            } else {
                p.events.iter().sum::<f64>()
            };
            for i in 0..x.len() {
                let g = c.group[i];
                let v = [coarse[g] - means[i / c.size], fine[i] - local[g]];
                let w = [c.prior[i] * total, p.conditional[i] * p.events[g]];
                for h in 0..2 {
                    likelihood[h] += c.y[i] * v[h];
                    information[h] += w[h] * v[h] * v[h];
                }
            }
            for h in 0..2 {
                self.stats[h][0] += likelihood[h];
                self.stats[h][1] += information[h];
            }
        }
        for h in 0..2 {
            let beta = p.fit(x, &avg, h);
            for (s, b) in self.sums[h].iter_mut().zip(beta) {
                *s += b;
            }
        }
        self.folds += 1;
        prior
    }
    pub fn finish(&self) -> Model {
        assert_eq!(self.folds as i64 * 2 + SECOND, ISSUE);
        self.model()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn example() -> (Plan, Vec<X>) {
        let mut x = vec![[0.; 16]; 4];
        for (i, r) in x.iter_mut().enumerate() {
            r[0] = [0., 0.4, 0.3, -0.2][i];
        }
        let c = Choice {
            prior: vec![0.1, 0.3, 0.2, 0.4],
            mass: vec![0.; 4],
            y: vec![0.; 4],
            size: 4,
            group: vec![0, 0, 1, 1],
            groups: 2,
        };
        (Plan::new(c, ISSUE), x)
    }
    #[test]
    fn fine_preserves_group_probability_coarse_preserves_within_group_odds() {
        let (p, x) = example();
        let mut m = Model {
            factor: [1., 1.],
            ..Default::default()
        };
        m.weights[1][0] = 1.;
        let a = p.predict(&x, &m);
        assert!((a[0] + a[1] - 0.4).abs() < 1e-12 && a[0] < 0.1);
        m.weights.swap(0, 1);
        let b = p.predict(&x, &m);
        assert!((b[1] / b[0] - 3.).abs() < 1e-12 && b[0] > 0.1);
        assert!((b.iter().sum::<f64>() - 1.).abs() < 1e-12);
    }
    #[test]
    fn pair_draws_respect_forecast_boundaries_and_train_at_all_cutoffs() {
        let c = Choice {
            prior: vec![0.01; 200],
            y: vec![1.; 200],
            mass: vec![1.; 200],
            group: (0..200)
                .map(|i| 5 * (i / 100) + crate::inputs::ring(i))
                .collect(),
            groups: 10,
            size: 100,
        };
        let p = Plan::new(c, SECOND);
        for pairs in &p.pairs {
            assert_eq!(pairs.len(), DRAWS + CONTESTS);
            assert!(pairs.iter().all(|q| q.a / 100 == q.b / 100));
            for k in [2, 4, 5, 6, 10] {
                assert!(pairs
                    .iter()
                    .any(|q| q.rank && q.a.min(q.b) % 100 == k - 1 && q.a.max(q.b) % 100 == k));
            }
        }
        assert!(p.pairs[1]
            .iter()
            .filter(|q| !q.rank)
            .all(|q| p.choice.group[q.a] == p.choice.group[q.b]));
    }
    #[test]
    fn different_labels_do_not_change_predictions() {
        let (mut p, x) = example();
        let m = Model {
            factor: [0.7, 0.3],
            weights: [[0.2; 16]; 2],
            ..Default::default()
        };
        let a = p.predict(&x, &m);
        p.choice.y[2] = 1.;
        p.events[1] = 2.;
        p.choice.mass[3] = 8.;
        assert_eq!(a, p.predict(&x, &m));
        assert!(p.pairs.iter().all(Vec::is_empty));
    }
    #[test]
    #[should_panic]
    fn cannot_update_from_replay() {
        let (p, x) = example();
        let mut r = Roll {
            folds: 10,
            ..Default::default()
        };
        r.advance(ISSUE, &p, &x, false);
    }
}
