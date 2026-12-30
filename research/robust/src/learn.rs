//! The same affine searches, loss, regularization, budget and stopping
//! rule for every arm. A training window must end before the forecast.
use crate::{grid::Grid, ISSUE, SECOND, VALIDATE};
use curved_patches::{parallel, regress};
use serde::Serialize;

pub const AREAS: [f64; 5] = [0.02, 0.04, 0.05, 0.06, 0.1];
pub const STEPS: [usize; 3] = [3, 8, 16];
pub const SCALES: [f64; 2] = [0.5, 1.];
pub type Row = [f64; 16];

pub struct Window {
    pub issue: i64,
    pub prior: Vec<f64>,
    pub counts: Vec<usize>,
    pub isolated: Vec<usize>,
    pub x: Vec<Row>,
}
impl Window {
    fn weight(&self, i: usize, discount: bool) -> f64 {
        if discount {
            0.25 * self.counts[i] as f64 + 0.75 * self.isolated[i] as f64
        } else {
            self.counts[i] as f64
        }
    }
}

#[derive(Clone, Copy, Default, Serialize)]
pub struct Fit(pub Row);
fn dot(x: &Row, b: &Row) -> f64 {
    x.iter().zip(b).map(|(x, b)| x * b).sum()
}

// Optimize a differentiable coverage term at fixed area. At temperature
// 1/4 the sigmoid in log probability can use fourth powers directly.
// The threshold is fitted to the MAP alone, including all empty cells.
// Its implicit derivative subtracts a slope-weighted mean of observed mass.
fn gradient(p: &[f64], y: &[f64], areas: &[f64]) -> Vec<f64> {
    let n = y.iter().sum::<f64>();
    let mut g: Vec<_> = p.iter().zip(y).map(|(p, y)| y - n * p).collect();
    let fourth: Vec<_> = p.iter().map(|v| v.powi(4)).collect();
    let mut sorted = p.to_vec();
    let mut slopes = vec![0.; p.len()];
    for &area in areas {
        let k = (area * p.len() as f64).ceil();
        let mut t = *sorted
            .select_nth_unstable_by(k as usize - 1, |a, b| b.total_cmp(a))
            .1;
        let mut converged = false;
        for _ in 0..30 {
            let v = t.powi(4);
            let (mut total, mut sum) = (0., 0.);
            for (a, &b) in slopes.iter_mut().zip(&fourth) {
                let s = b / (b + v);
                *a = 4. * s * (1. - s);
                total += s;
                sum += *a;
            }
            if (total - k).abs() < 1e-7 {
                converged = true;
                break;
            }
            t *= ((total - k) / sum.max(1e-12)).clamp(-1., 1.).exp();
        }
        assert!(converged);
        let mean = slopes.iter().zip(y).map(|(s, c)| s * c).sum::<f64>()
            / slopes.iter().sum::<f64>().max(1e-12);
        for i in 0..g.len() {
            g[i] += 2. * slopes[i] * (y[i] - mean) / areas.len() as f64;
        }
    }
    g
}

impl Fit {
    pub fn predict(&self, w: &Window, strength: f64) -> Vec<f64> {
        if strength == 0. {
            return w.prior.clone();
        }
        let mut p: Vec<_> = w
            .prior
            .iter()
            .zip(&w.x)
            .map(|(q, x)| q * (strength * dot(x, &self.0).clamp(-1.6, 1.6)).exp())
            .collect();
        let sum = p.iter().sum::<f64>();
        assert!(sum > 0. && sum.is_finite());
        for a in &mut p {
            *a /= sum;
        }
        p
    }
    fn direction(&self, w: &Window, second: bool) -> Row {
        let p = self.predict(w, 1.);
        let y: Vec<_> = (0..p.len()).map(|i| w.weight(i, second)).collect();
        let n = y.iter().sum::<f64>();
        assert!(n > 0.);
        let mut response = gradient(&p, &y, if second { &AREAS } else { &[0.05] });
        let wt: Vec<_> = p.iter().zip(y).map(|(q, y)| 0.5 * (n * q + y)).collect();
        for (i, r) in response.iter_mut().enumerate() {
            *r = if dot(&w.x[i], &self.0).abs() < 1.6 {
                100. * *r / wt[i]
            } else {
                0.
            };
        }
        let (s, _) =
            regress::fit(&w.x, &response, &wt, [0.02 * n; 16], 4000).expect("Makoto gradient");
        s.map(|v| v / 100.)
    }
    pub fn update(&mut self, train: &[&Window], issue: i64, step: usize, second: bool) {
        assert!(issue <= ISSUE && !train.is_empty());
        assert!(train
            .iter()
            .all(|w| w.issue + 2 <= issue && (!second || w.issue >= SECOND)));
        let directions = parallel::map(train, |w| self.direction(w, second));
        let mut delta = [0.; 16];
        for direction in directions {
            for j in 0..16 {
                delta[j] += direction[j] / train.len() as f64;
            }
        }
        let rms = (train
            .iter()
            .map(|w| {
                w.prior
                    .iter()
                    .zip(&w.x)
                    .map(|(h, x)| h * dot(x, &delta).powi(2))
                    .sum::<f64>()
            })
            .sum::<f64>()
            / train.len() as f64)
            .sqrt();
        let rate = (0.08 / rms.max(1e-8)).min(0.3) / (1. + 0.1 * step as f64).sqrt();
        for (v, d) in self.0.iter_mut().zip(delta) {
            *v += rate * d;
        }
    }
}

// Rank as actually exported, with the deterministic cell-index tie break.
fn selection(p: &[f64]) -> Vec<u8> {
    let mut indices: Vec<_> = (0..p.len()).collect();
    indices.sort_unstable_by(|&i, &j| (p[j] as f32).total_cmp(&(p[i] as f32)).then(i.cmp(&j)));
    let mut level = vec![0; p.len()];
    for (rank, &i) in indices.iter().enumerate() {
        level[i] = AREAS
            .iter()
            .filter(|a| rank < (**a * p.len() as f64).ceil() as usize)
            .count() as u8;
    }
    level
}

#[derive(Clone, Copy, Default, Serialize)]
struct Part {
    events: usize,
    mass: f64,
    raw: f64,
    weighted: f64,
}
impl Part {
    fn add(&mut self, b: &Part) {
        self.events += b.events;
        self.mass += b.mass;
        self.raw += b.raw;
        self.weighted += b.weighted;
    }
    fn value(self) -> f64 {
        assert!(self.events > 0 && self.mass > 0.);
        0.5 * (self.raw / self.events as f64 + self.weighted / self.mass)
    }
}
#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
struct Fold {
    issue: i64,
    sectors: [Part; 6],
    gain: f64,
    log_gain: f64,
    hit_change: [i64; 5],
}
impl Fold {
    fn without(&self, skip: Option<usize>) -> f64 {
        let mut total = Part::default();
        for (i, p) in self.sectors.iter().enumerate() {
            if Some(i) != skip {
                total.add(p);
            }
        }
        total.value()
    }
}
fn compare(grid: &Grid, w: &Window, base: &[u8], p: &[f64]) -> Fold {
    assert!((VALIDATE..ISSUE).contains(&w.issue));
    let rank = selection(p);
    let mut out = Fold {
        issue: w.issue,
        ..Fold::default()
    };
    for (i, &events) in w.counts.iter().enumerate().filter(|(_, c)| **c > 0) {
        let mass = w.weight(i, true);
        let log = (p[i] / w.prior[i]).ln();
        let u = log + 2. * (rank[i] as f64 - base[i] as f64) / AREAS.len() as f64;
        let j = ((grid.latlon[i][1] + 180.).rem_euclid(360.) / 60.) as usize;
        out.sectors[j].add(&Part {
            events,
            mass,
            raw: u * events as f64,
            weighted: u * mass,
        });
        out.log_gain += log * events as f64;
        for (z, h) in out.hit_change.iter_mut().enumerate() {
            let k = (AREAS.len() - z) as u8;
            *h += events as i64 * (i64::from(rank[i] >= k) - i64::from(base[i] >= k));
        }
    }
    out.gain = out.without(None);
    out.log_gain /= w.counts.iter().sum::<usize>() as f64;
    out
}

#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    pub steps: usize,
    pub strength: f64,
    folds: Vec<Fold>,
    mean: f64,
    worst_omission: f64,
    pub score: f64,
}
impl Candidate {
    fn finish(&mut self) {
        assert_eq!(self.folds.len(), 4);
        self.mean = self.folds.iter().map(|f| f.gain).sum::<f64>() / 4.;
        let period = self
            .folds
            .iter()
            .map(|f| (4. * self.mean - f.gain) / 3.)
            .fold(f64::INFINITY, f64::min);
        let sector = (0..6)
            .map(|j| self.folds.iter().map(|f| f.without(Some(j))).sum::<f64>() / 4.)
            .fold(f64::INFINITY, f64::min);
        self.worst_omission = period.min(sector);
        self.score = 0.5 * (self.mean + self.worst_omission);
    }
}

pub fn select(grid: &Grid, train: &[Window]) -> (Vec<Candidate>, usize) {
    assert!(train.iter().all(|w| w.issue < ISSUE));
    let mut candidates = vec![Candidate::default()];
    for steps in STEPS {
        for strength in SCALES {
            candidates.push(Candidate {
                steps,
                strength,
                ..Candidate::default()
            });
        }
    }
    for (i, w) in train
        .iter()
        .enumerate()
        .filter(|(_, w)| w.issue >= VALIDATE)
    {
        let past: Vec<_> = train[..i].iter().collect();
        let mut fit = Fit::default();
        let base = selection(&w.prior);
        candidates[0].folds.push(compare(grid, w, &base, &w.prior));
        for step in 0..*STEPS.last().unwrap() {
            fit.update(&past, w.issue, step, true);
            for c in candidates.iter_mut().filter(|c| c.steps == step + 1) {
                c.folds
                    .push(compare(grid, w, &base, &fit.predict(w, c.strength)));
            }
        }
    }
    let mut best = 0;
    for i in 0..candidates.len() {
        candidates[i].finish();
        if candidates[i].score > candidates[best].score {
            best = i;
        }
    }
    (candidates, best)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Recompute the objective with a different root finder and log-space
    // sigmoids. This checks all five moving thresholds and the sign of the
    // normalization term, including empty observed cells.
    fn utility(logits: &[f64], counts: &[f64]) -> f64 {
        let z = logits.iter().map(|v| v.exp()).sum::<f64>().ln();
        let mut score = logits
            .iter()
            .zip(counts)
            .map(|(v, c)| c * (v - z))
            .sum::<f64>();
        for area in AREAS {
            let k = (logits.len() as f64 * area).ceil();
            let (mut lo, mut hi) = (-50., 50.);
            let sigmoid = |x: f64, cut: f64| 1. / (1. + (4. * (cut - x)).exp());
            for _ in 0..70 {
                let mid = (lo + hi) / 2.;
                if logits.iter().map(|&x| sigmoid(x, mid)).sum::<f64>() > k {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            score += 2.
                * logits
                    .iter()
                    .zip(counts)
                    .map(|(&x, c)| c * sigmoid(x, lo))
                    .sum::<f64>()
                / AREAS.len() as f64;
        }
        score
    }

    #[test]
    fn multiscale_gradient_matches_independent_differences() {
        let mut x: Vec<_> = (1..=100).map(|v| (v as f64).ln()).collect();
        let p: Vec<_> = x.iter().map(|v| v.exp() / 5050.).collect();
        let mut y = vec![0.; p.len()];
        y[8] = 2.25;
        y[94] = 5.5;
        y[98] = 1.;
        let g = gradient(&p, &y, &AREAS);
        assert!(g.iter().sum::<f64>().abs() < 1e-10);
        for i in [0, 8, 89, 94, 95, 98, 99] {
            let orig = x[i];
            let eps = 1e-5;
            x[i] = orig + eps;
            let plus = utility(&x, &y);
            x[i] = orig - eps;
            let minus = utility(&x, &y);
            x[i] = orig;
            assert!((g[i] - (plus - minus) / (2. * eps)).abs() < 1e-6);
        }
    }

    #[test]
    fn exact_area_ties_and_sequence_discount() {
        let mut p = vec![0.01; 100];
        p[98] += 1e-11;
        let selected = selection(&p);
        for (j, a) in AREAS.iter().enumerate() {
            let k = (a * 100.).ceil() as usize;
            let cut = (AREAS.len() - j) as u8;
            assert!(selected[..k].iter().all(|&r| r >= cut));
            assert!(selected[k..].iter().all(|&r| r < cut));
        }
        let w = Window {
            issue: 2016,
            prior: p.clone(),
            x: vec![[0.; 16]; 100],
            counts: vec![6; 100],
            isolated: vec![2; 100],
        };
        assert_eq!(w.weight(0, true), 3.);
        assert_eq!(w.weight(0, false), 6.);
        assert_eq!(Fit([1.; 16]).predict(&w, 0.), p);
    }

    #[test]
    #[should_panic]
    fn incomplete_pair_is_forbidden() {
        let w = Window {
            issue: 2016,
            prior: vec![1.],
            x: vec![[0.; 16]],
            counts: vec![1],
            isolated: vec![1],
        };
        Fit::default().update(&[&w], 2017, 0, true);
    }

    #[test]
    fn regional_concentration_costs_utility() {
        let mut c = Candidate::default();
        for _ in 0..4 {
            let mut f = Fold::default();
            for (i, p) in f.sectors.iter_mut().enumerate() {
                let v = if i == 2 { 6. } else { 0. };
                *p = Part {
                    events: 1,
                    mass: 1.,
                    weighted: v,
                    raw: v,
                };
            }
            f.gain = f.without(None);
            c.folds.push(f);
        }
        c.finish();
        assert_eq!(c.mean, 1.);
        assert_eq!(c.worst_omission, 0.);
        assert_eq!(c.score, 0.5);
    }
}
