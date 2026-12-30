//! Adjust the common static background only on evidence from earlier windows.
//! All three shared stages always use the same fraction.
use crate::{
    data::civil,
    grid::Grid,
    inputs::{region, Space, REGIONS},
    Event, ISSUE, VALIDATE,
};
use serde::{Deserialize, Serialize};
const STEPS: [f64; 5] = [0., 0.01, 0.025, 0.05, 0.1];

#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mix {
    gain: [[f64; 3]; 5],
    hit_change: [[i64; 3]; 5],
    windows: usize,
}
fn hits(q: &[f64], y: &[f64]) -> i64 {
    let mut indices: Vec<_> = (0..q.len()).collect();
    let n = q.len().div_ceil(20);
    indices.select_nth_unstable_by(n - 1, |&a, &b| q[b].total_cmp(&q[a]).then(a.cmp(&b)));
    indices[..n].iter().map(|&i| y[i] as i64).sum()
}
impl Mix {
    pub fn fraction(&self) -> f64 {
        let mut best = 0;
        for j in 1..STEPS.len() {
            if self.gain[j].iter().all(|&v| v >= 0.)
                && self.hit_change[j].iter().all(|&v| v >= 0)
                && self.gain[j][2] > self.gain[best][2]
            {
                best = j;
            }
        }
        STEPS[best]
    }
    pub fn apply(&mut self, issue: i64, g: &mut Space, source: &[f64]) {
        assert_eq!(source.len(), g.c.size);
        assert!((source.iter().sum::<f64>() - 1.).abs() < 1e-8);
        let weight = self.fraction();
        if (VALIDATE..ISSUE).contains(&issue) {
            self.windows += 1;
            for (k, base) in g.shared.iter().enumerate() {
                let before = hits(base, &g.c.y);
                for (j, &v) in STEPS.iter().enumerate().skip(1) {
                    let q: Vec<_> = base
                        .iter()
                        .zip(source)
                        .map(|(a, b)| a + v * (b - a))
                        .collect();
                    self.gain[j][k] +=
                        g.c.y
                            .iter()
                            .enumerate()
                            .filter(|(_, n)| **n > 0.)
                            .map(|(i, n)| n * (q[i] / base[i]).ln())
                            .sum::<f64>();
                    self.hit_change[j][k] += hits(&q, &g.c.y) - before;
                }
            }
        }
        if weight > 0. {
            for base in &mut g.shared {
                for (a, b) in base.iter_mut().zip(source) {
                    *a += weight * (b - *a);
                }
            }
            g.c.prior.clone_from(&g.shared[2]);
        }
    }
}

// Each occupied 5 degree square-month receives the same mass in the
// balanced component. Retain half of the original event weights as well.
pub fn training_weights(grid: &Grid, events: &[Event], issue: i64) -> Vec<f64> {
    assert!(issue < ISSUE);
    let times: Vec<_> = (0..24)
        .map(|i| civil(issue + i / 12, 1 + i % 12, 1) as f64)
        .collect();
    let mut count = vec![0usize; 24 * REGIONS];
    let mut ids = vec![];
    for e in events
        .iter()
        .filter(|r| r.year >= issue && r.year < issue + 2)
    {
        let cell = grid.index(e.lat, e.lon);
        let block = region(grid, cell) + REGIONS * (times.partition_point(|&t| t <= e.time) - 1);
        count[block] += 1;
        ids.push((cell, block));
    }
    let scale = ids.len() as f64 / count.iter().filter(|&&n| n > 0).count().max(1) as f64;
    let mut out = vec![0.; grid.len()];
    for (i, b) in ids {
        out[i] += 0.5 * (1. + scale / count[b] as f64);
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cluster_mass_is_partially_pooled_and_months_are_distinct() {
        let g = Grid::new(240);
        let e = Event {
            lat: 0.,
            lon: 0.,
            year: 2018,
            mag: 5.,
            time: civil(2018, 1, 2) as f64,
            depth: None,
            independent: false,
        };
        let mut rows = vec![e.clone(); 3];
        rows.push(Event {
            time: civil(2018, 2, 2) as f64,
            lon: 1.,
            ..e
        });
        let w = training_weights(&g, &rows, 2018);
        assert!((w[g.index(0., 0.)] - 2.5).abs() < 1e-9);
        assert_eq!(w[g.index(0., 1.)], 1.5);
    }
    #[test]
    fn source_mix_can_stay_zero() {
        let mut m = Mix::default();
        m.gain[2] = [1.; 3];
        m.hit_change[2][0] = -1;
        assert_eq!(m.fraction(), 0.);
        m.hit_change[2][0] = 0;
        assert_eq!(m.fraction(), 0.025);
    }
}
