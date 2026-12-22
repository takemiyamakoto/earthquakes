//! Expectation maximization over patches with probabilistic membership.

use crate::linalg::{dot, moments, sub, M3, V3};
use crate::parallel;
use crate::patch::{Limits, Noise, Patch, Shape};
use crate::regress;
use crate::rng::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub shape: Shape,
    pub limits: Limits,
    /// Most patches tried by `select`.
    pub max_patches: usize,
    /// Remove patches supported by fewer effective observations.
    pub min_count: f64,
    pub restarts: usize,
    pub rounds: usize,
    pub seed: u64,
}

/// Patches plus broad background components that absorb scattered points.
/// All weights sum to one, so `log_density` is a proper density.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Mixture {
    pub patches: Vec<Patch>,
    pub background: Vec<Patch>,
}

fn log_sum(values: &[f64]) -> f64 {
    let top = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    if top == f64::NEG_INFINITY {
        return top;
    }
    top + values.iter().map(|v| (v - top).exp()).sum::<f64>().ln()
}

impl Mixture {
    fn parts(&self) -> impl Iterator<Item = &Patch> {
        self.patches.iter().chain(&self.background)
    }

    pub fn log_density(&self, x: V3, noise: Option<&M3>) -> f64 {
        let terms: Vec<f64> = self
            .parts()
            .map(|p| p.weight.ln() + p.log_density(x, noise))
            .collect();
        log_sum(&terms)
    }

    /// Membership probabilities in patch order, then background order.
    pub fn memberships(&self, x: V3, noise: Option<&M3>) -> Vec<f64> {
        let terms: Vec<f64> = self
            .parts()
            .map(|p| p.weight.ln() + p.log_density(x, noise))
            .collect();
        let total = log_sum(&terms);
        terms.iter().map(|t| (t - total).exp()).collect()
    }

    pub fn mean_log_density(&self, points: &[V3], noise: Noise) -> f64 {
        let sum: f64 = points
            .iter()
            .enumerate()
            .map(|(i, p)| self.log_density(*p, noise.map(|n| &n[i])))
            .sum();
        sum / points.len().max(1) as f64
    }

    /// Run EM until the mean log density improves by less than 1e-4.
    /// Fixed parents guide the bending of each patch when supplied.
    pub fn refine(
        &mut self,
        points: &[V3],
        noise: Noise,
        config: &Config,
        parents: Option<&Mixture>,
    ) -> f64 {
        let mut last = f64::NEG_INFINITY;
        let mut best: Option<(f64, Mixture)> = None;
        for _ in 0..config.rounds {
            let (score, columns) = self.expect(points, noise);
            if best.as_ref().is_none_or(|(s, _)| score > *s) {
                best = Some((score, self.clone()));
            }
            if score - last < 1e-4 {
                break;
            }
            last = score;
            self.maximize(points, noise, config, parents, columns);
        }
        let (score, model) = best.expect("at least one round");
        *self = model;
        if config.shape != Shape::Curved || points.len() <= config.limits.rows {
            return score;
        }
        // Inner rounds use small resamples. Finish with one large fit.
        let mut fine = *config;
        fine.limits.rows = regress::MAX_ROWS;
        let mut polished = self.clone();
        let (_, columns) = self.expect(points, noise);
        polished.maximize(points, noise, &fine, parents, columns);
        let after = polished.mean_log_density(points, noise);
        if after > score {
            *self = polished;
        }
        score.max(after)
    }

    // Columns hold the sparse memberships for each component.
    fn expect(&self, points: &[V3], noise: Noise) -> (f64, Vec<Vec<(usize, f64)>>) {
        let k = self.patches.len() + self.background.len();
        let chunks: Vec<(usize, usize)> = (0..points.len())
            .step_by(512)
            .map(|a| (a, (a + 512).min(points.len())))
            .collect();
        let run = |&(a, b): &(usize, usize)| {
            let mut sum = 0.;
            let mut out: Vec<Vec<(usize, f64)>> = vec![vec![]; k];
            for i in a..b {
                let terms: Vec<f64> = self
                    .parts()
                    .map(|p| p.weight.ln() + p.log_density(points[i], noise.map(|n| &n[i])))
                    .collect();
                let total = log_sum(&terms);
                sum += total;
                for (j, t) in terms.iter().enumerate() {
                    let r = (t - total).exp();
                    if r > 1e-7 {
                        out[j].push((i, r));
                    }
                }
            }
            (sum, out)
        };
        // Small problems already run inside a parallel map over groups.
        let parts = if points.len() > 4096 {
            parallel::map(&chunks, run)
        } else {
            chunks.iter().map(run).collect()
        };
        let mut columns = vec![vec![]; k];
        let mut sum = 0.;
        for (s, part) in parts {
            sum += s;
            for (c, p) in columns.iter_mut().zip(part) {
                c.extend(p);
            }
        }
        (sum / points.len() as f64, columns)
    }

    fn maximize(
        &mut self,
        points: &[V3],
        noise: Noise,
        config: &Config,
        parents: Option<&Mixture>,
        columns: Vec<Vec<(usize, f64)>>,
    ) {
        let n = points.len() as f64;
        let k = self.patches.len();
        let fit = |column: &Vec<(usize, f64)>| {
            let count: f64 = column.iter().map(|c| c.1).sum();
            if count < config.min_count {
                return None;
            }
            let near: Vec<V3> = column.iter().map(|c| points[c.0]).collect();
            let weights: Vec<f64> = column.iter().map(|c| c.1).collect();
            let errors: Option<Vec<M3>> = noise.map(|m| column.iter().map(|c| m[c.0]).collect());
            let parent = parents.and_then(|m| {
                let (_, mean, _) = moments(&near, &weights)?;
                m.patches.iter().max_by(|a, b| {
                    let f = |p: &Patch| p.weight.ln() + p.log_density(mean, None);
                    f(a).total_cmp(&f(b))
                })
            });
            let mut p = Patch::fit(
                config.shape,
                &near,
                &weights,
                errors.as_deref(),
                config.limits,
                parent,
            )?;
            p.weight = count / n;
            Some(p)
        };
        let fitted = if points.len() > 4096 {
            parallel::map(&columns[..k], fit)
        } else {
            columns[..k].iter().map(fit).collect()
        };
        self.patches = fitted.into_iter().flatten().collect();
        for (b, column) in self.background.iter_mut().zip(&columns[k..]) {
            b.n = column.iter().map(|c| c.1).sum();
            b.weight = (b.n / n).max(0.2 / n);
        }
        let total: f64 = self.parts().map(|p| p.weight).sum();
        for p in self.patches.iter_mut().chain(&mut self.background) {
            p.weight /= total;
        }
    }
}

/// A broad Gaussian around all points, three times their spread.
pub fn backdrop(points: &[V3], limits: Limits) -> Option<Patch> {
    let wide = Limits {
        sigma: limits.sigma.max(25.),
        spread: limits.spread.max(25.),
        ..limits
    };
    let mut p = Patch::fit(
        Shape::Flat,
        points,
        &vec![1.; points.len()],
        None,
        wide,
        None,
    )?;
    p.spread = p.spread.map(|s| 3. * s);
    p.sigma *= 3.;
    p.weight = 0.05;
    Some(p)
}

fn seeds(points: &[V3], k: usize, rng: &mut Rng) -> Vec<usize> {
    let distance = |a: V3, b: V3| {
        let d = sub(a, b);
        dot(d, d)
    };
    let mut centers = vec![points[rng.below(points.len())]];
    let mut near: Vec<f64> = points.iter().map(|p| distance(*p, centers[0])).collect();
    while centers.len() < k {
        let total: f64 = near.iter().sum();
        if total <= 0. {
            break;
        }
        let mut t = rng.unit() * total;
        let pick = near
            .iter()
            .position(|d| {
                t -= d;
                t <= 0.
            })
            .unwrap_or(points.len() - 1);
        centers.push(points[pick]);
        for (d, p) in near.iter_mut().zip(points) {
            *d = d.min(distance(*p, points[pick]));
        }
    }
    // A few Lloyd iterations.
    let mut labels = vec![0; points.len()];
    for _ in 0..12 {
        for (l, p) in labels.iter_mut().zip(points) {
            *l = (0..centers.len())
                .min_by(|&a, &b| distance(*p, centers[a]).total_cmp(&distance(*p, centers[b])))
                .unwrap();
        }
        for (j, c) in centers.iter_mut().enumerate() {
            let w: Vec<f64> = labels
                .iter()
                .map(|&l| f64::from(u8::from(l == j)))
                .collect();
            if let Some((_, mean, _)) = moments(points, &w) {
                *c = mean;
            }
        }
    }
    labels
}

/// Fit a mixture with at most `k` patches. Restarts keep the best training
/// likelihood. Curved patches start from the converged flat solution, so a
/// curved fit differs from its flat counterpart only by bending.
pub fn fit(
    points: &[V3],
    noise: Noise,
    k: usize,
    config: &Config,
    parents: Option<&Mixture>,
) -> Option<Mixture> {
    if points.len() < 2 {
        return None;
    }
    let start = Config {
        shape: if config.shape == Shape::Curved {
            Shape::Flat
        } else {
            config.shape
        },
        ..*config
    };
    let background = backdrop(points, config.limits)?;
    let mut best: Option<(f64, Mixture)> = None;
    for restart in 0..if k == 1 { 1 } else { config.restarts } {
        let mut rng = Rng::new(config.seed ^ ((k as u64) << 32) ^ restart as u64);
        let labels = seeds(points, k, &mut rng);
        let count = labels.iter().max().unwrap() + 1;
        let mut columns: Vec<Vec<(usize, f64)>> = vec![vec![]; count + 1];
        for (i, &l) in labels.iter().enumerate() {
            columns[l].push((i, 0.95));
            columns[count].push((i, 0.05));
        }
        let blank = Patch {
            weight: 0.,
            ..background.clone()
        };
        let mut m = Mixture {
            patches: vec![blank; count],
            background: vec![background.clone()],
        };
        m.maximize(points, noise, &start, None, columns);
        let score = m.refine(points, noise, &start, None);
        if best.as_ref().is_none_or(|(s, _)| score > *s) {
            best = Some((score, m));
        }
    }
    let (_, mut m) = best?;
    if config.shape == Shape::Curved {
        m.refine(points, noise, config, parents);
    }
    Some(m)
}

/// Choose the number of patches on the last quarter of the supplied rows,
/// which callers order by time, then refit on everything.
pub fn select(
    points: &[V3],
    noise: Noise,
    config: &Config,
    parents: Option<&Mixture>,
) -> Option<Mixture> {
    let n = points.len();
    let split = (3 * n).div_ceil(4);
    let limit = config
        .max_patches
        .min((split as f64 / (2.5 * config.min_count)) as usize);
    let mut choice = (f64::NEG_INFINITY, 1);
    if limit > 1 && n - split >= 8 {
        for k in 1..=limit {
            let early = noise.map(|m| &m[..split]);
            let late = noise.map(|m| &m[split..]);
            let Some(m) = fit(&points[..split], early, k, config, parents) else {
                continue;
            };
            let score = m.mean_log_density(&points[split..], late);
            // Ask for a visible gain before adding a patch.
            if score > choice.0 + 0.01 {
                choice = (score, k);
            }
        }
    }
    fit(points, noise, choice.1, config, parents)
}

#[cfg(test)]
mod tests {
    use super::*;

    pub fn config(shape: Shape) -> Config {
        Config {
            shape,
            limits: Limits {
                sigma: 1.,
                spread: 3.,
                ridge: 4.,
                rows: 500,
            },
            max_patches: 5,
            min_count: 12.,
            restarts: 3,
            rounds: 80,
            seed: 7,
        }
    }

    // A dipping, bending slab cut by a vertical wall.
    fn scene(n: usize, seed: u64) -> Vec<V3> {
        let mut rng = Rng::new(seed);
        (0..n)
            .map(|i| {
                if i % 3 == 0 {
                    [
                        2. * rng.normal(),
                        60. * rng.normal(),
                        45. + 14. * rng.normal(),
                    ]
                } else {
                    let (x, y) = (70. * rng.normal(), 60. * rng.normal());
                    [x, y, 60. + 0.5 * x + 0.002 * x * x + 2. * rng.normal()]
                }
            })
            .collect()
    }

    #[test]
    fn a_vertical_wall_and_a_bending_slab_separate_without_labels() {
        let m = select(&scene(1500, 1), None, &config(Shape::Curved), None).unwrap();
        let steep = m
            .patches
            .iter()
            .find(|p| p.axes[2][0].abs() > 0.98 && p.sigma < 6.);
        assert!(steep.is_some(), "{:#?}", m.patches);
        let slab = m
            .patches
            .iter()
            .filter(|p| p.n > 100. && p.axes[2][2].abs() > 0.7)
            .collect::<Vec<_>>();
        assert!(!slab.is_empty());
        let total: f64 = m.parts().map(|p| p.weight).sum();
        assert!((total - 1.).abs() < 1e-9);
    }

    #[test]
    fn curved_patches_beat_flat_ones_on_new_draws_of_a_bent_sheet_only() {
        let test = scene(1500, 2);
        let score = |shape, points: &[V3]| {
            fit(&scene(1500, 1), None, 2, &config(shape), None)
                .unwrap()
                .mean_log_density(points, None)
        };
        let (blob, flat, curved) = (
            score(Shape::Blob, &test),
            score(Shape::Flat, &test),
            score(Shape::Curved, &test),
        );
        assert!(
            curved > flat + 0.05 && flat > blob + 0.3,
            "{blob} {flat} {curved}"
        );
        // Without bending in the source, bending earns nothing.
        let plane = |seed| {
            let mut rng = Rng::new(seed);
            (0..600)
                .map(|_| {
                    let (x, y) = (60. * rng.normal(), 40. * rng.normal());
                    [x, y, 80. + 0.4 * x + 3. * rng.normal()]
                })
                .collect::<Vec<V3>>()
        };
        let train = plane(1);
        let held = plane(5);
        let gain = [Shape::Curved, Shape::Flat].map(|s| {
            fit(&train, None, 1, &config(s), None)
                .unwrap()
                .mean_log_density(&held, None)
        });
        assert!((gain[0] - gain[1]).abs() < 0.02, "{gain:?}");
    }

    #[test]
    fn memberships_sum_to_one_and_fits_replay_exactly() {
        let points = scene(600, 3);
        let a = select(&points, None, &config(Shape::Curved), None).unwrap();
        let b = select(&points, None, &config(Shape::Curved), None).unwrap();
        assert_eq!(format!("{a:?}"), format!("{b:?}"));
        for p in points.iter().take(20) {
            assert!((a.memberships(*p, None).iter().sum::<f64>() - 1.).abs() < 1e-9);
        }
    }
}
