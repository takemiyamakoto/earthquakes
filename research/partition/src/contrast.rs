//! Learn to distinguish the assigned geometry at actual destinations from
//! other possible depth arrangements at those same geographic coordinates.
//! Subtract the difference at a prior draw from the same choice set.
use crate::{
    hierarchy::{Choice, X},
    ISSUE, SECOND,
};
use curved_patches::{regress, rng::Rng};
use serde::{Deserialize, Serialize};

pub const SEEDS: std::ops::Range<u64> = 710001..710005;
const DRAWS: usize = 256;
type B = [f64; 16];
#[derive(Default)]
pub struct Pairs([Vec<(usize, usize, X)>; 2]);

fn sample(prob: &[f64], u: f64) -> usize {
    let mut rem = u * prob.iter().sum::<f64>();
    for (i, p) in prob.iter().enumerate() {
        rem -= p;
        if rem < 0. {
            return i;
        }
    }
    prob.iter().rposition(|&p| p > 0.).unwrap()
}
fn diff(x: &[X], i: usize, j: usize) -> X {
    std::array::from_fn(|k| x[i][k] - x[j][k])
}
impl Pairs {
    // Store only the matched differences, not four full feature tensors.
    pub fn new(issue: i64, c: &Choice, refs: &[Vec<X>]) -> Self {
        assert!(issue < ISSUE);
        assert_eq!(refs.len(), SEEDS.count());
        let mut rng = Rng::new(920011 + issue as u64);
        let rows = std::array::from_fn(|h| {
            let mut weights = c.mass.clone();
            for (v, &s) in weights.iter_mut().zip(&c.sectors) {
                if s % 2 != h {
                    *v = 0.;
                }
            }
            let total = weights.iter().sum::<f64>();
            assert!(total > 0.);
            let mut out = Vec::with_capacity(DRAWS);
            let mut i = 0;
            let mut edge = weights[0];
            for r in 0..DRAWS {
                let t = total * (r as f64 + rng.unit()) / (DRAWS as f64);
                while t >= edge && i + 1 < weights.len() {
                    i += 1;
                    edge += weights[i];
                }
                let start = i / c.size * c.size;
                let j = if c.size == 100 {
                    start + sample(&c.prior[start..start + c.size], rng.unit())
                } else {
                    // Draw from the same geographic half for map comparisons.
                    let mut j;
                    loop {
                        j = sample(&c.prior, rng.unit());
                        if c.sectors[j] % 2 == h {
                            break;
                        }
                    }
                    j
                };
                out.push((i, j, diff(&refs[r % refs.len()], i, j)));
            }
            out
        });
        Self(rows)
    }
}

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Contrast {
    sum: [B; 2],
    pub folds: usize,
}
impl Contrast {
    pub fn advance(&mut self, issue: i64, pairs: &Pairs, x: &[X]) {
        assert!(issue < ISSUE && issue == SECOND + 2 * self.folds as i64);
        for (h, draws) in pairs.0.iter().enumerate() {
            assert_eq!(draws.len(), DRAWS);
            let mut rows = Vec::<B>::with_capacity(2 * DRAWS);
            let mut y = vec![];
            let mut square = [0.; 16];
            for &(i, j, alt) in draws {
                let d = diff(x, i, j);
                let z = std::array::from_fn(|k| {
                    let v = f64::from(d[k] - alt[k]);
                    square[k] += v * v;
                    v
                });
                rows.extend([z, z.map(|v| -v)]);
                y.extend([100., -100.]);
            }
            let scale = square.map(|v| (v / DRAWS as f64).sqrt().max(0.02));
            for r in &mut rows {
                for k in 0..16 {
                    r[k] = (r[k] / scale[k]).clamp(-6., 6.);
                }
            }
            let n = rows.len();
            let (w, _) = regress::fit(&rows, &y, &vec![1.; n], [0.5 * n as f64; 16], n)
                .expect("paired Makoto contrast");
            for k in 0..16 {
                self.sum[h][k] += w[k] / (scale[k] * 100.);
            }
        }
        self.folds += 1;
    }
    pub fn transform(&self, issue: i64, c: &Choice, x: &mut [X]) {
        assert_eq!(issue, SECOND + 2 * self.folds as i64);
        let n = self.folds.max(1) as f64;
        let beta: [B; 2] = std::array::from_fn(|h| {
            std::array::from_fn(|k| {
                if issue == ISSUE {
                    (self.sum[0][k] + self.sum[1][k]) / (2. * n)
                } else {
                    self.sum[1 - h][k] / n
                }
            })
        });
        for (row, &sector) in x.iter_mut().zip(&c.sectors) {
            let b = beta[sector % 2];
            let mut g = [0f32; 4];
            for k in 0..16 {
                g[k / 4] += (b[k] * f64::from(row[k])) as f32;
            }
            let v = g.iter().sum::<f32>().clamp(-1., 1.);
            *row = std::array::from_fn(|i| match i {
                0 => v,
                1 => v.max(0.),
                2 => v.min(0.),
                3 => v.abs(),
                4..=7 => g[i - 4].clamp(-1., 1.),
                8..=11 => g[i - 8].clamp(-1., 1.) * v,
                _ => g[i - 12].clamp(-1., 1.).abs(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn c() -> Choice {
        Choice {
            prior: vec![0.5; 4],
            mass: vec![1., 0., 1., 0.],
            y: vec![1., 0., 1., 0.],
            group: vec![0, 0, 1, 1],
            size: 4,
            groups: 2,
            sectors: vec![0, 0, 1, 1],
        }
    }
    #[test]
    fn paired_alternatives_cancel_and_training_is_forward_only() {
        let c = c();
        let mut v = vec![[0.; 16]; 4];
        v[0][0] = 1.;
        v[2][0] = 1.;
        let mut old = Contrast::default();
        let mut x = v.clone();
        old.transform(SECOND, &c, &mut x);
        assert_eq!(x, vec![[0.; 16]; 4]);
        old.advance(SECOND, &Pairs::new(SECOND, &c, &vec![v.clone(); 4]), &v);
        assert_eq!(old.sum, [[0.; 16]; 2]);
        let mut real = Contrast::default();
        real.advance(
            SECOND,
            &Pairs::new(SECOND, &c, &vec![vec![[0.; 16]; 4]; 4]),
            &v,
        );
        real.transform(SECOND + 2, &c, &mut v);
        assert!(v[0][0] > v[1][0] && v[2][0] > v[3][0]);
    }
}
