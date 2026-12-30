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
const RING_TERMS: [usize; 4] = [2, 8, 9, 11];

pub struct Choice {
    pub prior: Vec<f64>,
    pub y: Vec<f64>,
    pub mass: Vec<f64>,
    pub group: Vec<usize>,
    pub size: usize,
    pub groups: usize,
    pub sectors: Vec<usize>,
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
    smooth: Vec<f64>,
}

// Gradient with respect to log probabilities of a soft coverage score.
// At each nominal cutoff let the threshold move so the sum of soft
// memberships stays fixed. Its implicit derivative subtracts the mean
// outcome count weighted by sigmoid slopes. No replay labels enter here.
fn smooth_gradient(prior: &[f64], labels: &[f64], size: usize) -> Vec<f64> {
    const TEMP: f64 = 0.18;
    let mut output = vec![0.; prior.len()];
    let mut slopes = vec![0.; size];
    for ((p, y), out) in prior
        .chunks_exact(size)
        .zip(labels.chunks_exact(size))
        .zip(output.chunks_exact_mut(size))
    {
        let mut sorted = p.to_vec();
        sorted.sort_unstable_by(|a, b| b.total_cmp(a));
        for pct in [2, 4, 5, 6, 10] {
            let k = (size * pct).div_ceil(100);
            if k >= size || sorted[k] <= 0. {
                continue;
            }
            let threshold = 0.5 * (sorted[k - 1].ln() + sorted[k].ln());
            let (mut sum, mut weighted) = (0., 0.);
            for i in 0..size {
                let q = 1. / (1. + ((threshold - p[i].ln()) / TEMP).exp());
                slopes[i] = q * (1. - q) / TEMP;
                sum += slopes[i];
                weighted += slopes[i] * y[i];
            }
            if sum > 0. {
                for i in 0..size {
                    out[i] += 0.2 * slopes[i] * (y[i] - weighted / sum);
                }
            }
        }
    }
    output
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
        assert_eq!(n, c.sectors.len());
        let mut mass = vec![0.; c.groups];
        let mut events = vec![0.; c.groups];
        for i in 0..n {
            mass[c.group[i]] += c.prior[i];
            events[c.group[i]] += c.y[i];
        }
        let conditional = (0..n)
            .map(|i| {
                if c.prior[i] == 0. {
                    0.
                } else {
                    c.prior[i] / mass[c.group[i]]
                }
            })
            .collect();
        let smooth = if (VALIDATE..ISSUE).contains(&issue) {
            smooth_gradient(&c.prior, &c.y, c.size)
        } else {
            vec![]
        };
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
                let mut order: Vec<_> = (0..c.size).filter(|&i| prior[i] > 0.).collect();
                order.sort_unstable_by(|&a, &b| prior[b].total_cmp(&prior[a]).then(a.cmp(&b)));
                for percent in [2, 4, 5, 6, 10] {
                    let k = (order.len() * percent).div_ceil(100);
                    if k + k.div_ceil(3) > order.len() {
                        continue;
                    }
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
            smooth,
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
    // The entire 5-degree region either qualifies or is outside the
    // auxiliary training population. Exclude its mass even for negatives.
    pub fn restrict(&self, issue: i64, aux: &crate::small::Aux) -> Self {
        let c = &self.choice;
        assert_eq!(aux.covered.len(), c.size);
        let mut prior = c.prior.clone();
        for (i, p) in prior.iter_mut().enumerate() {
            if !aux.covered[i] {
                *p = 0.;
                assert_eq!(aux.y[i], 0.);
            }
        }
        crate::previous::normalize(&mut prior, c.size);
        Self::new(
            Choice {
                prior,
                y: aux.y.clone(),
                mass: aux.mass.clone(),
                group: c.group.clone(),
                size: c.size,
                groups: c.groups,
                sectors: c.sectors.clone(),
            },
            issue,
        )
    }
    pub fn pretrain(&self, x: &[X]) -> [B; 2] {
        let avg = self.averages(x);
        // Conservative warm start. Main fit estimates deviations from this
        // smaller-event model, with the ridge centered on its coefficients.
        std::array::from_fn(|h| self.fit(x, &avg, h, [0.; 16]).map(|v| 0.25 * v))
    }
    fn ring_fits(&self, x: &[X], shared: &B) -> [[f64; 4]; 5] {
        // Learn deviations from the common angular fit only on within-ring
        // pairs. A fixed ridge in each ring shrinks sparse fits more.
        let mut rows: [Vec<[f64; 4]>; 5] = Default::default();
        let mut y: [Vec<f64>; 5] = Default::default();
        for pair in self.pairs[1].iter().filter(|q| !q.rank) {
            let (a, b) = (pair.a, pair.b);
            let ring = self.choice.group[a] % 5;
            let delta = RING_TERMS.map(|j| f64::from(x[a][j] - x[b][j]));
            rows[ring].push(delta);
            y[ring].push(
                100. * (pair.response - dot(&x[a], shared) + dot(&x[b], shared)).clamp(-4., 4.),
            );
        }
        std::array::from_fn(|r| {
            let n = rows[r].len();
            if n < 16 {
                return [0.; 4];
            }
            let scales: [f64; 4] = std::array::from_fn(|j| {
                (rows[r].iter().map(|q| q[j] * q[j]).sum::<f64>() / n as f64)
                    .sqrt()
                    .max(0.04)
            });
            for row in &mut rows[r] {
                for j in 0..4 {
                    row[j] = (row[j] / scales[j]).clamp(-5., 5.);
                }
            }
            let (b, _) =
                regress::fit(&rows[r], &y[r], &vec![1.; n], [1024.; 4], n).expect("ring residual");
            std::array::from_fn(|j| b[j] / (100. * scales[j]))
        })
    }

    fn fit(&self, x: &[X], avg: &[X], head: usize, init: B) -> B {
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
            let offset = rows
                .last()
                .unwrap()
                .iter()
                .zip(init)
                .map(|(d, v)| d * v)
                .sum::<f64>();
            y.push(100. * (response - offset).clamp(-5., 5.));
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
        std::array::from_fn(|j| init[j] + b[j] / (100. * scales[j]))
    }

    fn logits(&self, x: &[X], avg: &[X], m: &Model) -> [Vec<f64>; 2] {
        let b = &m.weights;
        let coarse: Vec<_> = avg.iter().map(|v| dot(v, &b[0]).clamp(-MAX, MAX)).collect();
        let centers: Vec<_> = avg.iter().map(|v| dot(v, &b[1])).collect();
        let fine = x
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let g = self.choice.group[i];
                let mut z = dot(v, &b[1]) - centers[g];
                if self.choice.size == 100 {
                    for (w, j) in m.ring_weights[g % 5].iter().zip(RING_TERMS) {
                        z += w * f64::from(v[j] - avg[g][j]);
                    }
                }
                z.clamp(-MAX, MAX)
            })
            .collect();
        [coarse, fine]
    }
    fn forecast(&self, x: &[X], avg: &[X], m: &Model) -> Vec<f64> {
        let [coarse, fine] = self.logits(x, avg, m);
        let c = &self.choice;
        let mut totals = vec![0.; c.groups];
        let mut p = Vec::with_capacity(x.len());
        for (i, z) in fine.iter().enumerate() {
            let j = if c.size == 100 { 2 + c.group[i] % 5 } else { 1 };
            let q = c.prior[i] * (m.factor[j] * z).exp();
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
#[serde(rename_all = "camelCase")]
pub struct Model {
    pub weights: [B; 2],
    pub ring_weights: [[f64; 4]; 5],
    // Region/distance, pooled local/angle, then five partially pooled angles.
    pub factor: [f64; 7],
    // Log-score gradient, information, smooth coverage gradient, instability.
    pub calibration: [[f64; 4]; 7],
    pub coverage_weight: [f64; 7],
}

#[derive(Default)]
pub struct Roll {
    folds: usize,
    sums: [B; 2],
    rings: [[f64; 4]; 5],
    stats: [[f64; 3]; 7],
    time: [[f64; 4]; 7],
    sector: [[f64; 6]; 7],
}

// Leave-one-block influence: discount a component if its benefit is
// concentrated in one two-year window or one longitude sector.
fn instability(a: &[f64]) -> f64 {
    let mean = a.iter().sum::<f64>() / a.len() as f64;
    (a.iter().map(|v| (v - mean).powi(2)).sum::<f64>()).sqrt()
}

fn calibrate([gain, info, soft, penalty]: [f64; 4], parent: f64, strength: f64) -> (f64, f64) {
    // Maximize a local likelihood plus a linearized smooth coverage term.
    // Select the largest coverage coefficient that retains at least 75%
    // of the optimum penalized likelihood utility on the earlier folds.
    let g = gain - penalty + strength * parent;
    let h = info + strength;
    let log = |step: f64| step * (g - 0.5 * h * step);
    let pure = (g / h).clamp(0., 1.);
    if pure == 0. {
        return (0., 0.);
    }
    for w in [0.5, 0.25, 0.125] {
        let step = ((g + w * soft) / h).clamp(0., 1.);
        if log(step) >= 0.75 * log(pure) {
            return (step, w);
        }
    }
    (pure, 0.)
}

impl Roll {
    pub fn model(&self) -> Model {
        if self.folds == 0 {
            return Model::default();
        }
        let mut m = Model {
            weights: self.sums.map(|w| w.map(|v| v / self.folds as f64)),
            ring_weights: self.rings.map(|w| w.map(|v| v / self.folds as f64)),
            ..Default::default()
        };
        for j in 0..7 {
            let [gain, info, soft] = self.stats[j];
            let penalty = 0.25 * instability(&self.time[j]).max(instability(&self.sector[j]));
            m.calibration[j] = [gain, info, soft, penalty];
            let (parent, strength) = if j < 2 { (0.25, 4.) } else { (m.factor[1], 2.) };
            (m.factor[j], m.coverage_weight[j]) = calibrate(m.calibration[j], parent, strength);
        }
        m
    }
    fn validate(&mut self, issue: i64, p: &Plan, x: &[X], avg: &[X], m: &Model) {
        let [coarse, fine] = p.logits(x, avg, m);
        let c = &p.choice;
        let mut means = vec![0.; c.prior.len() / c.size];
        let mut local = vec![0.; c.groups];
        for i in 0..x.len() {
            let g = c.group[i];
            means[i / c.size] += c.prior[i] * coarse[g];
            local[g] += p.conditional[i] * fine[i];
        }
        let active = c.size == 100;
        let total = if active {
            1.
        } else {
            p.events.iter().sum::<f64>()
        };
        let period = ((issue - VALIDATE) / 2) as usize;
        for i in 0..x.len() {
            let g = c.group[i];
            let mut record = |j: usize, v: f64, w: f64| {
                let gain = c.y[i] * v;
                self.stats[j][0] += gain;
                self.stats[j][1] += w * v * v;
                self.stats[j][2] += p.smooth[i] * v;
                self.time[j][period] += gain;
                self.sector[j][c.sectors[i]] += gain;
            };
            record(0, coarse[g] - means[i / c.size], total * c.prior[i]);
            let z = fine[i] - local[g];
            let w = p.conditional[i] * p.events[g];
            record(1, z, w);
            if active {
                record(2 + g % 5, z, w);
            }
        }
    }
    pub fn advance(
        &mut self,
        issue: i64,
        p: &Plan,
        x: &[X],
        predict: bool,
        init: [B; 2],
    ) -> Vec<f64> {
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
            self.validate(issue, p, x, &avg, &m);
        }
        // All calibration above precedes both smaller and larger label updates.
        for (h, start) in init.into_iter().enumerate() {
            let beta = p.fit(x, &avg, h, start);
            if h == 1 && p.choice.size == 100 {
                for (sum, w) in self.rings.iter_mut().zip(p.ring_fits(x, &beta)) {
                    for (v, d) in sum.iter_mut().zip(w) {
                        *v += d;
                    }
                }
            }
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
            sectors: vec![0; 4],
        };
        (Plan::new(c, ISSUE), x)
    }
    #[test]
    fn fine_preserves_group_probability_coarse_preserves_within_group_odds() {
        let (p, x) = example();
        let mut m = Model {
            factor: [1.; 7],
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
            sectors: vec![0; 200],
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
            factor: [0.3; 7],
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
        r.advance(ISSUE, &p, &x, false, [[0.; 16]; 2]);
    }

    #[test]
    fn ring_corrections_change_only_the_selected_azimuths() {
        let p = Plan::new(
            Choice {
                prior: vec![0.01; 100],
                mass: vec![0.; 100],
                y: vec![0.; 100],
                group: (0..100).map(crate::inputs::ring).collect(),
                groups: 5,
                sectors: vec![3; 100],
                size: 100,
            },
            ISSUE,
        );
        let mut x = vec![[0.; 16]; 100];
        x[0][2] = 1.;
        x[36][2] = 1.;
        let mut m = Model::default();
        m.ring_weights[0][0] = 1.;
        m.ring_weights[3][0] = 1.;
        m.factor[2] = 1.;
        let q = p.predict(&x, &m);
        assert!(q[0] > q[1]);
        assert!((q[..4].iter().sum::<f64>() - 0.04).abs() < 1e-12);
        assert!(q[4..].iter().all(|v| (*v - 0.01).abs() < 1e-12));
    }
    #[test]
    fn flat_coverage_cannot_add_a_uniform_logit_offset() {
        let mut y = vec![0.; 200];
        y[4] = 1.;
        y[105] = 1.;
        let s = smooth_gradient(&[0.01; 200], &y, 100);
        for chunk in s.chunks(100) {
            assert!(chunk.iter().sum::<f64>().abs() < 1e-12);
        }
        assert!(s[4] > 0. && s[105] > 0. && s[5] < 0.);
    }
    #[test]
    fn stability_and_coverage_adjust_the_step_under_a_likelihood_guard() {
        assert_eq!(instability(&[1.; 4]), 0.);
        let penalty = instability(&[4., 0., 0., 0.]);
        let base = calibrate([4., 6., 0., 0.], 0.25, 4.).0;
        assert!(calibrate([4., 6., 0., penalty], 0.25, 4.).0 < base);
        assert!(calibrate([4., 6., 2., 0.], 0.25, 4.).0 > base);
        assert_eq!(calibrate([4., 6., -100., 0.], 0.25, 4.), (base, 0.));
        assert_eq!(calibrate([-4., 6., 100., 0.], 0.25, 4.), (0., 0.));
        assert_eq!(calibrate([0.; 4], 0.35, 2.).0, 0.35);
    }
    #[test]
    fn auxiliary_contrasts_cannot_sample_uncovered_negatives() {
        let (p, _) = example();
        let aux = crate::small::Aux {
            y: vec![1., 2., 0., 0.],
            mass: vec![1., 1., 0., 0.],
            covered: vec![true, true, false, false],
            cases: vec![],
            trace: serde_json::Value::Null,
        };
        let s = p.restrict(SECOND, &aux);
        assert!(s.pairs.iter().flatten().all(|p| p.a < 2 && p.b < 2));
        assert!(s.conditional.iter().all(|p| p.is_finite()));
        assert_eq!(&s.choice.prior[2..], &[0., 0.]);
    }
}
