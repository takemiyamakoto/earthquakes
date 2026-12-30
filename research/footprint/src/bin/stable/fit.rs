//! Learn the intensity and near-cutoff corrections independently on each
//! earlier pair. Transfer terms only to the extent supported across pairs.
use super::*;
use features::Packet;
use inputs::Window;
pub(super) const EFFECTS: [&str; 4] = [
    "logIntensity",
    "logRank",
    "geometryIntensity",
    "geometryRank",
];
type Terms = [Row; 4];
#[derive(Serialize)]
pub(super) struct Fit {
    pub issue: i64,
    intensity: Terms,
    rank: Terms,
}
fn dot(x: &Row, b: &Row) -> f64 {
    x.iter().zip(b).map(|(u, v)| u * v).sum()
}
fn threshold(p: &[f64]) -> f64 {
    let mut u = p.to_vec();
    *u.select_nth_unstable_by(selected(p.len()) - 1, |a, b| b.total_cmp(a))
        .1
}
fn project(x: &Packet, ranking: bool, blocks: usize) -> Terms {
    let w = &x.w;
    assert!(w.issue + 2 <= ISSUE);
    let prior = if ranking { &w.network } else { &w.stats };
    let n = prior.len();
    let cutoff = threshold(prior);
    // Learn occupancy near the boundary, discounting within-month repeats.
    // Match the intercept on this same neighborhood. At high rates this
    // task has a different total count than the all-event log-score loss.
    let y =
        w.y.iter()
            .zip(&w.months)
            .map(|(&e, &m)| {
                if ranking {
                    m as f64 + 0.25 * (e - m) as f64
                } else {
                    e as f64
                }
            })
            .collect::<Vec<_>>();
    let focus = prior
        .iter()
        .map(|p| {
            if ranking {
                (-0.5 * ((p / cutoff).ln() / 0.72).powi(2)).exp()
            } else {
                1.
            }
        })
        .collect::<Vec<_>>();
    let total = y.iter().zip(&focus).map(|(v, f)| v * f).sum::<f64>();
    assert!(total > 0.);
    let mut pred = vec![0_f64; n];
    let mut beta = [[0.; D]; 4];
    for _ in 0..2 {
        for (j, b) in beta.iter_mut().enumerate().take(blocks) {
            let p = prior
                .iter()
                .enumerate()
                .map(|(i, p)| p * pred[i].clamp(-0.9, 0.9).exp())
                .collect::<Vec<_>>();
            let factor = total / p.iter().zip(&focus).map(|(v, f)| v * f).sum::<f64>();
            let mut weights = Vec::with_capacity(n);
            let mut response = Vec::with_capacity(n);
            for i in 0..n {
                let expected = p[i] * factor;
                let variance = 0.5 * (y[i] + expected);
                weights.push(variance * focus[i]);
                response.push(100. * (y[i] - expected) / variance);
            }
            let ridge = total * [0.12, 0.15, 0.12, 0.22][j];
            let rows = x.data(j);
            let (a, _) =
                regress::fit(rows, &response, &weights, [ridge; D], 4000).expect("Makoto fit");
            let step = a.map(|a| 0.45 * a / 100.);
            for (u, d) in b.iter_mut().zip(step) {
                *u += d;
            }
            for (v, r) in pred.iter_mut().zip(rows) {
                *v += dot(r, &step);
            }
        }
    }
    beta
}
pub(super) fn train(xs: &[Packet], geometry: bool) -> Vec<Fit> {
    let k = if geometry { 4 } else { 2 };
    parallel::map(xs, |x| Fit {
        issue: x.w.issue,
        intensity: project(x, false, k),
        rank: project(x, true, k),
    })
}
// Estimate a signal fraction independently for each coefficient. Ridge
// suppresses spurious fits within a pair, this suppresses sign reversals.
fn shrink(values: &[f64]) -> (f64, f64) {
    let n = values.len() as f64;
    assert!(n > 1.);
    let mean = values.iter().sum::<f64>() / n;
    let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n * (n - 1.));
    let stable = (mean * mean - variance).max(0.) / (mean * mean + variance + 1e-16);
    (mean, stable)
}
fn coefficients(fits: &[Fit], rank: bool) -> (Terms, Terms) {
    let mut beta = [[0.; D]; 4];
    let mut gate = beta;
    for j in 0..4 {
        for k in 0..D {
            let a = fits
                .iter()
                .map(|f| {
                    if rank {
                        f.rank[j][k]
                    } else {
                        f.intensity[j][k]
                    }
                })
                .collect::<Vec<_>>();
            let (m, s) = shrink(&a);
            gate[j][k] = s;
            beta[j][k] = m * s;
        }
    }
    (beta, gate)
}
fn stable_shift(x: &Packet, fits: &[Fit], ranking: bool, keep: usize) -> Vec<f64> {
    let (b, g) = coefficients(fits, ranking);
    let n = fits.len() as f64;
    let mut supported = vec![0.; x.w.y.len()];
    for (i, s) in supported.iter_mut().enumerate() {
        let mut mean = 0.;
        let mut sq = 0.;
        for j in 0..keep {
            mean += dot(&x.data(j)[i], &b[j]);
        }
        for f in fits {
            let a = if ranking { &f.rank } else { &f.intensity };
            let mut z = 0.;
            for j in 0..keep {
                let r = &x.data(j)[i];
                z += (0..D).map(|k| r[k] * a[j][k] * g[j][k]).sum::<f64>();
            }
            sq += (z - mean).powi(2);
        }
        let se = (sq / (n * (n - 1.))).sqrt();
        let margin = if ranking { 0.8 } else { 0.35 };
        *s = mean.signum() * (mean.abs() - margin * se).clamp(0., 0.6);
    }
    supported
}
pub(super) struct Change {
    pub intensity: Vec<f64>,
    pub rank: Vec<f64>,
}
pub(super) fn predict(fits: &[Fit], x: &Packet, keep: usize) -> Change {
    assert!(fits.iter().all(|f| f.issue + 2 <= x.w.issue));
    let intensity = stable_shift(x, fits, false, keep);
    let rank = stable_shift(x, fits, true, keep);
    Change { intensity, rank }
}
// Cast the log corrections to the same precision exported to the browser.
fn apply(p: &[f64], d: &[f64]) -> Vec<f64> {
    assert_eq!(p.len(), d.len());
    normalize(
        p.iter()
            .zip(d)
            .map(|(q, &v)| q * (v as f32 as f64).exp())
            .collect(),
    )
}
impl Change {
    pub fn map(&self, w: &Window) -> Vec<f64> {
        learn::reconcile(
            &apply(&w.stats, &self.intensity),
            &apply(&w.network, &self.rank),
        )
    }
    pub fn export(&self, muted: &Self) -> Vec<u8> {
        let mut out = vec![];
        for effect in [false, true] {
            for (t, m) in [
                (&self.intensity, &muted.intensity),
                (&self.rank, &muted.rank),
            ] {
                for (&v, &u) in t.iter().zip(m) {
                    let f = v as f32 - if effect { u as f32 } else { 0. };
                    out.extend_from_slice(&f.to_le_bytes());
                }
            }
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weak_or_single_pair_signal_falls_back() {
        for a in [[0.; 4], [0., 1., 0., 0.], [2., -1., 1., -2.]] {
            assert!(shrink(&a).1 < 1e-12);
        }
        assert!(shrink(&[-1.; 4]).1 > 0.999);
        assert_eq!(apply(&[0.2, 0.8], &[0., 0.]), [0.2, 0.8]);
    }
}
