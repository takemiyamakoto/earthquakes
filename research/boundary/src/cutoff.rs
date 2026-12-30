//! A ranking expert for the geometry increment. Compare candidates on
//! opposite sides of the *shared* 5% cutoff. Assignment-specific geometry
//! cannot affect the band, the pairings or the training responses.
use crate::{
    hierarchy::{Choice, X},
    ISSUE, SECOND,
};
use curved_patches::regress;
use serde::{Deserialize, Serialize};

type B = [f64; 16];

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Cutoff {
    sum: [B; 2],
    pub folds: usize,
    pub pairs: [usize; 2],
}

// Use one compact fit spanning the seven existing, centered representations.
// The last coordinate uses the contrast evaluated before its own update.
fn features(x: &[Vec<X>], i: usize) -> X {
    [
        x[0][i][0], x[0][i][1], x[0][i][2], x[1][i][0], x[1][i][1], x[1][i][2], x[2][i][0],
        x[2][i][1], x[2][i][2], x[3][i][0], x[3][i][1], x[4][i][0], x[4][i][1], x[5][i][0],
        x[5][i][3], x[6][i][0],
    ]
}

// One assembled world ranking or one ranking per cap. Match export
// precision on maps. Keep deterministic cell order for exact ties.
fn bands(c: &Choice) -> Vec<usize> {
    let k = c.size.div_ceil(20);
    let width = c.size.div_ceil(50).min(k).min(c.size - k);
    let mut out = Vec::with_capacity(2 * width * (c.prior.len() / c.size));
    let mut idx = Vec::with_capacity(c.size);
    for start in (0..c.prior.len()).step_by(c.size) {
        idx.clear();
        idx.extend(start..start + c.size);
        let cmp = |&a: &usize, &b: &usize| {
            if c.size == 100 {
                c.prior[b].total_cmp(&c.prior[a])
            } else {
                (c.prior[b] as f32).total_cmp(&(c.prior[a] as f32))
            }
            .then(a.cmp(&b))
        };
        if k + width < c.size {
            idx.select_nth_unstable_by(k + width, cmp);
        }
        let top = &mut idx[..k + width];
        top.select_nth_unstable_by(k - width, cmp);
        let middle = &mut top[k - width..];
        middle.sort_unstable_by(cmp);
        out.extend_from_slice(middle);
    }
    out
}

struct Pair {
    x: B,
    response: f64,
    weight: f64,
}

fn pair(c: &Choice, x: &[Vec<X>], i: usize, j: usize) -> Option<Pair> {
    let total = c.mass[i] + c.mass[j];
    if total == 0. {
        return None; // Both empty. One empty candidate remains informative.
    }
    let p = c.prior[i] / (c.prior[i] + c.prior[j]);
    let fisher = p * (1. - p);
    // A logistic working residual around the issued odds, with bounded
    // exposure per contest and less weight for mismatched probabilities.
    let response = (c.mass[i] / total - p) / fisher.max(0.125);
    let a = features(x, i);
    let b = features(x, j);
    Some(Pair {
        x: std::array::from_fn(|k| f64::from(a[k] - b[k])),
        response: response.clamp(-3., 3.),
        weight: 4. * fisher * total.min(2.),
    })
}

fn fit(pairs: &[Pair]) -> B {
    if pairs.is_empty() {
        return [0.; 16];
    }
    let mut square = [0.; 16];
    let mut weight = 0.;
    for p in pairs {
        weight += p.weight;
        for (v, x) in square.iter_mut().zip(p.x) {
            *v += p.weight * x * x;
        }
    }
    let scales = square.map(|s| (s / weight).sqrt().max(0.025));
    // Mirror each row so Makoto's intercept cancels. Square-root weights
    // preserve both signs. Bound the training budget at 2,000 pairs.
    let n = pairs.len().min(regress::MAX_ROWS / 2);
    let mut rows = Vec::with_capacity(n * 2);
    let mut y = Vec::with_capacity(n * 2);
    for j in 0..n {
        let p = &pairs[(2 * j + 1) * pairs.len() / (2 * n)];
        let w = p.weight.sqrt();
        let d: B = std::array::from_fn(|k| w * (p.x[k] / scales[k]).clamp(-6., 6.));
        let z = w * 100. * p.response;
        rows.extend([d, d.map(|v| -v)]);
        y.extend([z, -z]);
    }
    let (b, _) = regress::fit(&rows, &y, &vec![1.; 2 * n], [n.max(32) as f64; 16], 2 * n)
        .expect("Makoto boundary pairs");
    std::array::from_fn(|k| b[k] / (100. * scales[k]))
}

impl Cutoff {
    fn predict(&self, issue: i64, c: &Choice, x: &[Vec<X>], order: &[usize]) -> Vec<X> {
        assert_eq!(issue, SECOND + 2 * self.folds as i64);
        assert!(issue <= ISSUE);
        assert_eq!(x.len(), 7);
        let mut out = vec![[0.; 16]; c.prior.len()];
        if self.folds == 0 || order.is_empty() {
            return out;
        }
        let n = self.folds as f64;
        let beta: [B; 2] = std::array::from_fn(|h| {
            std::array::from_fn(|k| {
                if issue == ISSUE {
                    (self.sum[0][k] + self.sum[1][k]) / (2. * n)
                } else {
                    self.sum[1 - h][k] / n
                }
            })
        });
        let width = order.len() / (2 * (c.prior.len() / c.size));
        for band in order.chunks_exact(2 * width) {
            for (rank, &i) in band.iter().enumerate() {
                let b = &beta[c.sectors[i] % 2];
                let mut g = [0f32; 4];
                for (k, v) in features(x, i).iter().enumerate() {
                    g[k / 4] += (f64::from(*v) * b[k]) as f32;
                }
                let t = (rank as f32 + 0.5) / width as f32 - 1.;
                let taper = 1. - t.abs();
                let v = g.iter().sum::<f32>().clamp(-1., 1.);
                out[i] = std::array::from_fn(|k| {
                    taper
                        * match k {
                            0 => v,
                            1 => t * v,
                            2 => v.max(0.),
                            3 => v.min(0.),
                            4..=7 => g[k - 4].clamp(-1., 1.),
                            8..=11 => g[k - 8].clamp(-1., 1.) * v,
                            _ => g[k - 12].clamp(-1., 1.).abs(),
                        }
                });
            }
        }
        out
    }

    pub fn transform(&self, issue: i64, c: &Choice, x: &[Vec<X>]) -> Vec<X> {
        self.predict(issue, c, x, &bands(c))
    }

    pub fn advance(&mut self, issue: i64, c: &Choice, x: &[Vec<X>]) -> Vec<X> {
        assert!(issue < ISSUE && c.size > 1 && !c.prior.is_empty());
        let order = bands(c);
        let out = self.predict(issue, c, x, &order);
        let width = order.len() / (2 * (c.prior.len() / c.size));
        let mut pairs: [Vec<Pair>; 2] = Default::default();
        // Match rank-distance quantiles on each side within geographic
        // half. Include a neighboring partner to reduce pairing noise.
        // In a 100-tile cap this gives all four pairs from ranks 4–7.
        for band in order.chunks_exact(2 * width) {
            for (h, pool) in pairs.iter_mut().enumerate() {
                let keep = |i: &usize| c.sectors[*i] % 2 == h;
                let a: Vec<_> = band[..width].iter().rev().copied().filter(keep).collect();
                let b: Vec<_> = band[width..].iter().copied().filter(keep).collect();
                if a.is_empty() || b.is_empty() {
                    continue;
                }
                let n = a.len().max(b.len());
                for r in 0..n {
                    let i = (2 * r + 1) * a.len() / (2 * n);
                    let j = (2 * r + 1) * b.len() / (2 * n);
                    pool.extend(pair(c, x, a[i], b[j]));
                    if b.len() > 1 {
                        pool.extend(pair(
                            c,
                            x,
                            a[i],
                            b[if j + 1 < b.len() { j + 1 } else { j - 1 }],
                        ));
                    }
                }
            }
        }
        for (h, pool) in pairs.iter().enumerate() {
            self.pairs[h] += pool.len();
            for (s, b) in self.sum[h].iter_mut().zip(fit(pool)) {
                *s += b;
            }
        }
        self.folds += 1;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn caps() -> (Choice, Vec<Vec<X>>) {
        let mut c = Choice {
            prior: vec![0.01; 200],
            mass: vec![0.; 200],
            y: vec![0.; 200],
            group: vec![0; 200],
            groups: 1,
            size: 100,
            sectors: (0..200).map(|i| i / 100).collect(),
        };
        let mut x = vec![vec![[0.; 16]; 200]; 7];
        for i in [4, 104] {
            x[0][i][0] = 1.;
        }
        c.y[4] = 1.;
        c.y[105] = 1.;
        c.mass.clone_from(&c.y);
        (c, x)
    }

    #[test]
    fn prequential_pairs_cross_the_cutoff_and_keep_the_two_caps_separate() {
        let (mut c, x) = caps();
        assert_eq!(bands(&c), [3, 4, 5, 6, 103, 104, 105, 106]);
        let mut fit = Cutoff::default();
        let before = fit.advance(SECOND, &c, &x);
        assert!(before.iter().flatten().all(|&v| v == 0.));
        assert_eq!(fit.pairs, [2, 2]);
        let next = fit.transform(SECOND + 2, &c, &x);
        // The other half saw a positive outcome on the opposite side.
        assert!(next[4][0] < 0. && next[104][0] > 0.);
        c.y.clear();
        c.mass.clear();
        assert_eq!(fit.transform(SECOND + 2, &c, &x), next);
        let copy: Cutoff = serde_json::from_str(&serde_json::to_string(&fit).unwrap()).unwrap();
        assert_eq!(copy.transform(SECOND + 2, &c, &x), next);
    }
    #[test]
    fn map_quota_is_global_and_exposure_is_bounded() {
        let (mut c, x) = caps();
        c.size = 200;
        c.prior[13] += 1e-13; // equal to the other cells in serialized maps
        assert_eq!(bands(&c), [6, 7, 8, 9, 10, 11, 12, 13]);
        let mut fit = Cutoff::default();
        c.mass.fill(0.);
        c.mass[10] = 46.;
        assert_eq!(pair(&c, &x, 9, 10).unwrap().weight, 2.);
        fit.advance(SECOND, &c, &x);
        assert!(fit.pairs[0] > 0);
        assert_eq!(fit.pairs[1], 0);
    }
    #[test]
    fn no_same_half_pair_cannot_train_and_an_empty_issue_can_score() {
        let (mut c, x) = caps();
        c.size = 200;
        c.sectors[10..].fill(1);
        let mut fit = Cutoff::default();
        fit.advance(SECOND, &c, &x);
        assert_eq!(fit.pairs, [0, 0]);
        c.prior.clear();
        assert!(fit.transform(SECOND + 2, &c, &x).is_empty());
    }
    #[test]
    #[should_panic]
    fn scoring_issue_cannot_update() {
        let (c, x) = caps();
        Cutoff::default().advance(ISSUE, &c, &x);
    }
}
