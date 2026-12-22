//! Ridge-penalized conditional location model over many alternatives.
//!
//! Given that an event happened, the probability of cell i is proportional
//! to exp(x_i · beta). Several periods with their own covariates can share
//! one coefficient vector.
use curved_patches::parallel;

pub struct Period {
    /// Row-major covariates, `width` per cell.
    pub x: Vec<f64>,
    pub width: usize,
    /// Events per cell.
    pub n: Vec<f64>,
    /// Cells taking part. Excluded cells carry no probability.
    pub active: Option<Vec<bool>>,
}

impl Period {
    fn on(&self, i: usize) -> bool {
        self.active.as_ref().is_none_or(|a| a[i])
    }
    pub fn log_probability(&self, beta: &[f64], columns: &[usize]) -> Vec<f64> {
        let mut logit: Vec<f64> = (0..self.n.len())
            .map(|i| {
                if !self.on(i) {
                    return f64::NEG_INFINITY;
                }
                let row = &self.x[i * self.width..(i + 1) * self.width];
                columns.iter().zip(beta).map(|(&c, b)| row[c] * b).sum()
            })
            .collect();
        let top = logit.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let norm = top + logit.iter().map(|l| (l - top).exp()).sum::<f64>().ln();
        for l in &mut logit {
            *l -= norm;
        }
        logit
    }
}

type Step = (f64, Vec<f64>, Vec<f64>);

fn terms(p: &Period, beta: &[f64], columns: &[usize]) -> Step {
    let d = columns.len();
    let lp = p.log_probability(beta, columns);
    let total: f64 = (0..p.n.len()).filter(|&i| p.on(i)).map(|i| p.n[i]).sum();
    let (mut value, mut mean) = (0., vec![0.; d]);
    let (mut g, mut h) = (vec![0.; d], vec![0.; d * d]);
    let mut row = vec![0.; d];
    for i in 0..p.n.len() {
        if !p.on(i) {
            continue;
        }
        for (r, &c) in row.iter_mut().zip(columns) {
            *r = p.x[i * p.width + c];
        }
        let q = lp[i].exp();
        if p.n[i] > 0. {
            value += p.n[i] * lp[i];
        }
        for a in 0..d {
            g[a] += (p.n[i] - total * q) * row[a];
            mean[a] += q * row[a];
            for b in 0..=a {
                h[a * d + b] += total * q * row[a] * row[b];
            }
        }
    }
    for a in 0..d {
        for b in 0..=a {
            h[a * d + b] -= total * mean[a] * mean[b];
        }
    }
    (value, g, h)
}

fn solve(mut h: Vec<f64>, mut g: Vec<f64>) -> Vec<f64> {
    let d = g.len();
    for i in 0..d {
        for j in 0..=i {
            for k in 0..j {
                h[i * d + j] -= h[i * d + k] * h[j * d + k];
            }
            h[i * d + j] = if i == j {
                h[i * d + i].max(1e-12).sqrt()
            } else {
                h[i * d + j] / h[j * d + j]
            };
        }
        for j in 0..i {
            g[i] -= h[i * d + j] * g[j];
        }
        g[i] /= h[i * d + i];
    }
    for i in (0..d).rev() {
        for j in i + 1..d {
            g[i] -= h[j * d + i] * g[j];
        }
        g[i] /= h[i * d + i];
    }
    g
}

/// Damped Newton ascent on the summed log likelihood minus |beta|²/2.
pub fn fit(periods: &[&Period], columns: &[usize]) -> Vec<f64> {
    let d = columns.len();
    let mut beta = vec![0.; d];
    let score = |beta: &[f64]| {
        periods
            .iter()
            .map(|p| {
                let lp = p.log_probability(beta, columns);
                (0..lp.len())
                    .filter(|&i| p.n[i] > 0. && p.on(i))
                    .map(|i| p.n[i] * lp[i])
                    .sum::<f64>()
            })
            .sum::<f64>()
            - 0.5 * beta.iter().map(|b| b * b).sum::<f64>()
    };
    let mut value = score(&beta);
    for _ in 0..40 {
        let parts = parallel::map(periods, |p| terms(p, &beta, columns));
        let mut g: Vec<f64> = beta.iter().map(|b| -b).collect();
        let mut h = vec![0.; d * d];
        for i in 0..d {
            h[i * d + i] = 1.;
        }
        for (_, a, b) in parts {
            g.iter_mut().zip(a).for_each(|(x, y)| *x += y);
            h.iter_mut().zip(b).for_each(|(x, y)| *x += y);
        }
        let step = solve(h, g);
        let mut k = 1.;
        let next = loop {
            let trial: Vec<f64> = beta.iter().zip(&step).map(|(b, s)| b + k * s).collect();
            let v = score(&trial);
            if v > value || k < 1e-6 {
                break (v, trial);
            }
            k /= 2.;
        };
        if next.0 <= value + 1e-6 {
            break;
        }
        (value, beta) = next;
    }
    beta
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn coefficients_recover_a_known_preference_and_respect_exclusions() {
        // Probability ratio e² between cells with x = 1 and x = 0.
        let p = |active| Period {
            x: vec![1., 0., 0., 5.],
            width: 1,
            n: vec![7389., 1000., 1000., 9e5],
            active,
        };
        let off = p(Some(vec![true, true, true, false]));
        let b = fit(&[&off], &[0]);
        assert!((b[0] - 2.).abs() < 0.01, "{b:?}");
        assert_eq!(off.log_probability(&b, &[0])[3], f64::NEG_INFINITY);
        let two = fit(&[&off, &off], &[0]);
        assert!((two[0] - b[0]).abs() < 0.01);
    }
}
