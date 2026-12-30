//! Estimate how much each correction was worth on subsequent windows.
//! Each entry is computed using strictly earlier pair fits. The covariance
//! is the exact information matrix for an exponential tilt of Depth stats.
use super::*;
use features::Packet;
use fit::{predict, Change, Fit};
use inputs::Window;
type Vector = [f64; 4];

pub struct Proposal {
    terms: Vec<Vector>,
    boundary: Vec<f64>,
    plain: Vec<f64>,
}
impl Proposal {
    pub fn new(x: &Packet, fits: &[Fit], use_shape: bool) -> Self {
        let a = predict(fits, x, 2);
        if !use_shape {
            return Self {
                terms: a.intensity.into_iter().map(|v| [v, 0., 0., 0.]).collect(),
                boundary: a.rank.clone(),
                plain: a.rank,
            };
        }
        let direct = predict(fits, x, 3);
        let all = predict(fits, x, 4);
        let terms = (0..a.rank.len())
            .map(|i| {
                [
                    a.intensity[i],
                    direct.intensity[i] - a.intensity[i],
                    all.intensity[i] - direct.intensity[i],
                    all.rank[i] - a.rank[i],
                ]
            })
            .collect();
        let boundary = direct
            .rank
            .iter()
            .zip(all.rank)
            .map(|(u, v)| 0.5 * (u + v))
            .collect();
        Self {
            terms,
            boundary,
            plain: a.rank,
        }
    }
    pub fn apply(&self, w: &Window, beta: Vector, muted: bool) -> Change {
        let mut intensity = vec![];
        let mut rank = vec![];
        for (i, x) in self.terms.iter().enumerate() {
            let d = if muted {
                x[0] * beta[0]
            } else {
                x.iter().zip(beta).map(|(a, b)| a * b).sum::<f64>()
            }
            .clamp(-0.55, 0.55);
            let b = if muted {
                self.plain[i]
            } else {
                self.boundary[i]
            };
            intensity.push(d);
            rank.push(guard(b, (w.stats[i] / w.network[i]).ln() + d));
        }
        Change { intensity, rank }
    }
}
// A downward vote cannot take the raw ranking below both prior support and
// the independent estimate of intensity. Positive adjustments are unchanged.
fn guard(vote: f64, alternative: f64) -> f64 {
    vote.max(alternative.min(0.))
}

#[derive(Default, Serialize)]
pub struct Evidence {
    pub issue: i64,
    gradient: Vector,
    info: [Vector; 4],
    events: usize,
}
impl Evidence {
    pub fn new(w: &Window, prop: &Proposal) -> Self {
        assert!(w.issue + 2 <= ISSUE);
        let mut s = Self {
            issue: w.issue,
            events: w.y.iter().sum(),
            ..Self::default()
        };
        let mut mean = [0.; 4];
        let z = w.stats.iter().sum::<f64>();
        for (r, p) in prop.terms.iter().zip(&w.stats) {
            for j in 0..4 {
                mean[j] += p * r[j] / z;
            }
        }
        for (i, r) in prop.terms.iter().enumerate() {
            let expected = s.events as f64 * w.stats[i] / z;
            for j in 0..4 {
                let x = r[j] - mean[j];
                s.gradient[j] += (w.y[i] as f64 - expected) * x;
                for k in 0..4 {
                    s.info[j][k] += expected * x * (r[k] - mean[k]);
                }
            }
        }
        s
    }
}
pub fn calibrate(earlier: &[Evidence], at: i64) -> Vector {
    assert!(earlier.len() >= 3 && earlier.iter().all(|e| e.issue + 2 <= at));
    let n = earlier.len() as f64;
    let mut b = [0.; 4];
    let mut h = [[0.; 4]; 4];
    for j in 0..4 {
        let sum = earlier.iter().map(|s| s.gradient[j]).sum::<f64>();
        let se = (earlier
            .iter()
            .map(|s| (s.gradient[j] - sum / n).powi(2))
            .sum::<f64>()
            * n
            / (n - 1.))
            .sqrt();
        b[j] = sum.signum() * (sum.abs() - 0.5 * se).max(0.);
        for k in 0..4 {
            h[j][k] = earlier.iter().map(|s| s.info[j][k]).sum::<f64>();
        }
        h[j][j] += 3. * n;
    }
    // Box-constrained ridge Newton step at the original probabilities.
    let mut beta = [0.; 4];
    for _ in 0..64 {
        for j in 0..4 {
            let partial = b[j]
                - (0..4)
                    .filter(|k| *k != j)
                    .map(|k| beta[k] * h[j][k])
                    .sum::<f64>();
            let (lo, hi) = if j == 0 { (0., 1.5) } else { (-0.6, 0.6) };
            beta[j] = (partial / h[j][j]).clamp(lo, hi);
        }
    }
    beta
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn negative_votes_need_an_independent_shortfall() {
        assert_eq!(guard(-0.7, 0.2), 0.);
        assert_eq!(guard(-0.3, -0.1), -0.1);
        assert_eq!(guard(-0.1, -0.5), -0.1);
        assert_eq!(guard(0.1, -0.3), 0.1);
    }
    fn data() -> Vec<Evidence> {
        [2010, 2012, 2014]
            .into_iter()
            .map(|issue| Evidence {
                issue,
                gradient: [12., -1., 0., 1.],
                ..Evidence::default()
            })
            .collect()
    }
    #[test]
    fn signs_and_limits() {
        let b = calibrate(&data(), 2016);
        assert_eq!(b[0], 1.5);
        assert_eq!(b[1], -b[3]);
        assert!(b[1] < 0.);
        assert_eq!(b[2], 0.);
    }
    #[test]
    #[should_panic]
    fn unfinished_pair_must_not_calibrate() {
        calibrate(&data(), 2015);
    }
}
