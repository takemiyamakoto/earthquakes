//! Fit directional residuals conditional on the observed ring. Tile centers
//! are in the tangent plane at the known start, clockwise from north.
use crate::mixtures::Moments;
use crate::{
    inputs::{ring, RINGS},
    relief::Field,
    sequences, Start,
};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;
type Row = [f64; 12];

fn directions() -> &'static [[f64; 2]] {
    static DIRS: OnceLock<Vec<[f64; 2]>> = OnceLock::new();
    DIRS.get_or_init(|| {
        sequences::offsets()
            .into_iter()
            .map(|[x, y]| {
                let (e, n) = (f64::from(x), f64::from(y));
                let d = e.hypot(n);
                [e / d, n / d]
            })
            .collect()
    })
}
fn features(s: &Start, f: Field, i: usize) -> Row {
    let [e, n] = directions()[i];
    let (a, b) = (f64::from(f.east), f64::from(f.north));
    let d = 1. + a.hypot(b);
    let along = (a * e + b * n) / d;
    let across = (a * n - b * e) / d;
    let axis = across * across - along * along;
    let m = ((s.mag - 5.3) / 0.8).clamp(-1., 2.);
    let t = (ring(i) as f64 - 2.) / 2.;
    let r = f64::from(f.reliability);
    let k = f64::from(f.bend);
    let h = f64::from(f.crossing);
    [
        along,
        axis,
        along * m,
        axis * m,
        along * t,
        axis * t,
        along * r,
        axis * r,
        along * k,
        axis * k,
        along * h,
        axis * h,
    ]
}

#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Roll {
    beta: Row,
    n: usize,
}
impl Roll {
    // Use every tile in the observed ring for both the conditional score and
    // its information. A fixed discrete integration grid could prefer one
    // azimuth in the four-tile ring even under a uniform distribution.
    pub fn fit_year(&mut self, starts: &[Start], fields: &[Field], prior: &[f64]) {
        assert_eq!(prior.len(), starts.len() * 100);
        if starts.is_empty() {
            return;
        }
        let mut fit = Moments::<12>::new();
        for (s, p) in starts.iter().zip(prior.chunks_exact(100)) {
            let r = ring(s.label);
            let lo = RINGS[r];
            let hi = RINGS[r + 1];
            let total = p[lo..hi].iter().sum::<f64>();
            let mut mean = [0.; 12];
            let mut tile = [[0.; 12]; 36];
            for j in lo..hi {
                tile[j - lo] = features(s, fields[s.cell], j);
                for (v, x) in mean.iter_mut().zip(tile[j - lo]) {
                    *v += p[j] * x / total;
                }
            }
            for j in lo..hi {
                let mass = p[j] / total;
                let x = std::array::from_fn(|i| tile[j - lo][i] - mean[i]);
                fit.observe(x, f64::from(j == s.label) - mass, mass);
            }
        }
        let beta = fit.solve([20.; 12]);
        self.n += starts.len();
        for (w, b) in self.beta.iter_mut().zip(beta) {
            *w += (b - *w) * starts.len() as f64 / self.n as f64;
        }
    }
    pub fn predict(&self, starts: &[Start], fields: &[Field], prior: &[f64]) -> Vec<f64> {
        assert_eq!(prior.len(), starts.len() * 100);
        let mut output = prior.to_vec();
        if self.n == 0 {
            return output;
        }
        for (s, q) in starts.iter().zip(output.chunks_exact_mut(100)) {
            let f = fields[s.cell];
            if f.east == 0. && f.north == 0. {
                continue;
            }
            for edges in RINGS.windows(2) {
                let p = &mut q[edges[0]..edges[1]];
                let before = p.iter().sum::<f64>();
                for (i, v) in p.iter_mut().enumerate() {
                    let z = features(s, f, i + edges[0])
                        .iter()
                        .zip(self.beta)
                        .map(|(x, b)| x * b)
                        .sum::<f64>();
                    *v *= z.clamp(-0.18, 0.18).exp();
                }
                let gain = before / p.iter().sum::<f64>();
                for v in p {
                    *v *= gain;
                }
            }
        }
        output
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uniform_ring_gives_no_preferred_azimuth() {
        let mut m = Roll::default();
        let starts: Vec<_> = (0..4)
            .map(|label| Start {
                cell: 0,
                mag: 5.,
                sector: 0,
                label,
                lag: 1.,
            })
            .collect();
        m.fit_year(
            &starts,
            &[Field {
                east: 0.4,
                north: -0.2,
                ..Default::default()
            }],
            &[0.01; 400],
        );
        assert_eq!(m.beta, [0.; 12]);
    }
    #[test]
    fn sign_and_azimuth_and_ring_mass() {
        let s = Start {
            mag: 5.,
            cell: 0,
            sector: 0,
            label: 99,
            lag: 10.,
        };
        let f = Field {
            east: 1.,
            ..Default::default()
        };
        let mut beta = [0.; 12];
        beta[0] = 1.;
        let m = Roll { beta, n: 1 };
        let p = m.predict(&[s.blind()], &[f], &[0.01; 100]);
        assert!(p[0] > p[3]);
        assert_eq!(p, m.predict(&[s], &[f], &[0.01; 100]));
        for edge in RINGS.windows(2) {
            assert!(
                (p[edge[0]..edge[1]].iter().sum::<f64>() - (edge[1] - edge[0]) as f64 * 0.01).abs()
                    < 1e-12
            );
        }
    }
}
