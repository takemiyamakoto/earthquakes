//! Learn log-rate tilts from completed pairs. Fit each pair independently
//! so one prolific sequence cannot determine a global coefficient.
use super::*;
use inputs::Window;

type Coefficients = [Row; BLOCKS];
pub(super) const EFFECTS: [&str; 4] = [
    "logIntensity",
    "logRank",
    "geometryIntensity",
    "geometryRank",
];

#[derive(Clone, Copy, Default, Serialize)]
pub(super) struct Fit {
    issue: i64,
    intensity: Coefficients,
    rank: Coefficients,
}

fn dot(w: &Window, b: &Coefficients, i: usize, keep: usize) -> f64 {
    w.x.iter()
        .zip(b)
        .take(keep)
        .map(|(x, row)| x[i].iter().zip(row).map(|(v, a)| v * a).sum::<f64>())
        .sum()
}
fn cutoff(p: &[f64]) -> f64 {
    let mut q = p.to_vec();
    *q.select_nth_unstable_by(selected(p.len()) - 1, |a, b| b.total_cmp(a))
        .1
}

fn project(w: &Window, ranking: bool, keep: usize) -> Coefficients {
    assert!(w.issue + 2 <= ISSUE && (1..=BLOCKS).contains(&keep));
    // Never rank the reconciled map. It pools conflicting probabilities
    // at the cutoff, so rounding alone could dominate a small tilt.
    let prior = if ranking { &w.network } else { &w.stats };
    let cut = cutoff(prior);
    let observed =
        w.y.iter()
            .map(|&y| if ranking { y.min(3) } else { y })
            .collect::<Vec<_>>();
    let total = observed.iter().sum::<usize>() as f64;
    assert!(total > 0.);
    let mut b = [[0.; D]; BLOCKS];
    for turn in 0..2 * BLOCKS {
        let j = turn % BLOCKS;
        if j >= keep {
            continue;
        }
        let p = normalize(
            prior
                .iter()
                .enumerate()
                .map(|(i, &v)| v * dot(w, &b, i, keep).clamp(-1., 1.).exp())
                .collect(),
        );
        let mut response = Vec::with_capacity(p.len());
        let mut weights = Vec::with_capacity(p.len());
        for (i, &q) in p.iter().enumerate() {
            let e = q * total;
            let y = observed[i] as f64;
            let weight = 0.5 * (y + e);
            let focus = if ranking {
                (-0.5 * ((prior[i] / cut).ln() / 0.55).powi(2)).exp()
            } else {
                1.
            };
            weights.push(weight * focus);
            response.push(100. * (y - e) / weight);
        }
        let ridge = weights.iter().sum::<f64>() * 0.12;
        let (u, _) = regress::fit(&w.x[j], &response, &weights, [ridge; D], 4000)
            .expect("Makoto residual fit");
        for (v, s) in b[j].iter_mut().zip(u) {
            *v += 0.45 * s / 100.;
        }
    }
    b
}
pub(super) fn train(train: &[Window], geometry: bool) -> Vec<Fit> {
    let keep = if geometry { BLOCKS } else { 1 };
    parallel::map(train, |w| Fit {
        issue: w.issue,
        intensity: project(w, false, keep),
        rank: project(w, true, keep),
    })
}

// The replicate spread is a regularizer, not an uncertainty interval.
// Shrink towards the original map by one standard error of the pair mean.
fn shrink(sum: f64, sq: f64, n: f64) -> f64 {
    assert!(n > 1.);
    let mu = sum / n;
    let se = ((sq / n - mu * mu).max(0.) / (n - 1.)).sqrt();
    (mu.signum() * (mu.abs() - se).max(0.)).clamp(-0.55, 0.55)
}
pub(super) struct Change {
    pub intensity: Vec<f64>,
    pub rank: Vec<f64>,
}
pub(super) fn predict(fits: &[Fit], w: &Window, muted: bool) -> Change {
    assert!(fits.iter().all(|f| f.issue + 2 <= w.issue));
    let keep = if muted { 1 } else { BLOCKS };
    let n = fits.len() as f64;
    let mut intensity = Vec::with_capacity(w.y.len());
    let mut rank = Vec::with_capacity(w.y.len());
    for i in 0..w.y.len() {
        let mut t = [0.; 4];
        for fit in fits {
            let v = dot(w, &fit.intensity, i, keep);
            let b = dot(w, &fit.rank, i, keep);
            t[0] += v;
            t[1] += v * v;
            t[2] += b;
            t[3] += b * b;
        }
        intensity.push(shrink(t[0], t[1], n));
        rank.push(shrink(t[2], t[3], n));
    }
    Change { intensity, rank }
}
#[derive(Clone, Copy, Serialize)]
pub(super) struct Scale {
    pub intensity: f64,
    pub rank: f64,
}
fn shift(v: f64, a: f64) -> f64 {
    (v * a) as f32 as f64
}
fn apply(base: &[f64], delta: &[f64], scale: f64) -> Vec<f64> {
    if scale == 0. {
        return base.to_vec();
    }
    normalize(
        base.iter()
            .zip(delta)
            .map(|(&p, &d)| p * shift(d, scale).exp())
            .collect(),
    )
}
impl Change {
    pub fn map(&self, w: &Window, a: Scale) -> Vec<f64> {
        learn::reconcile(
            &apply(&w.stats, &self.intensity, a.intensity),
            &apply(&w.network, &self.rank, a.rank),
        )
    }
    pub fn export(&self, muted: &Self, a: Scale) -> Vec<u8> {
        let mut out = vec![];
        for effect in [false, true] {
            for (t, m, k) in [
                (&self.intensity, &muted.intensity, a.intensity),
                (&self.rank, &muted.rank, a.rank),
            ] {
                for (&v, &u) in t.iter().zip(m) {
                    let f = shift(v, k) - if effect { shift(u, k) } else { 0. };
                    out.extend_from_slice(&(f as f32).to_le_bytes());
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
    fn a_single_outlying_period_has_no_weight_on_its_own() {
        assert!(shrink(6., 36., 6.).abs() < 1e-12);
        assert!(shrink(-6., 36., 6.).abs() < 1e-12);
        assert!((shrink(0.6, 0.06, 6.) - 0.1).abs() < 1e-8);
        assert_eq!(shrink(9., 27., 3.), 0.55);
    }
    #[test]
    fn no_change_preserves_the_original_anchor() {
        let p = [0.8, 0.2];
        assert_eq!(apply(&p, &[-1., 1.], 0.), p);
        let u = apply(&p, &[0., 0.5], 1.);
        assert!(u[1] > p[1] && (u.iter().sum::<f64>() - 1.).abs() < 1e-10);
    }
}
