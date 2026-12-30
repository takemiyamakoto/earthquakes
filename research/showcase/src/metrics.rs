//! Scores include exposure everywhere. The first/repeat decomposition
//! splits the event term only. Empty cells cannot be attributed to repeats.
use curved_patches::rng::Rng;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
pub const EDGES: [f64; 11] = [0., 1e-6, 1e-5, 1e-4, 1e-3, 0.01, 0.05, 0.10, 0.25, 0.50, 1.];
pub fn probability(mu: f64, cluster: f64) -> f64 {
    -(-mu * cluster).exp_m1()
}
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Bin {
    pub cells: u64,
    pub expected: f64,
    pub occupied: u64,
}
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
pub struct Counts {
    pub cells: u64,
    pub events: u64,
    pub expected: f64,
    pub event_log: f64,
    pub first_log: f64,
    pub repeats: u64,
    pub repeat_log: f64,
}
impl Counts {
    pub fn score(&self) -> f64 {
        self.event_log - self.expected
    }
    pub fn add(&mut self, n: u16, mu: f64) {
        self.cells += 1;
        self.expected += mu;
        if n > 0 {
            self.events += u64::from(n);
            self.repeats += u64::from(n - 1);
            let log = mu.ln();
            self.event_log += f64::from(n) * log;
            self.first_log += log;
            self.repeat_log += f64::from(n - 1) * log;
        }
    }
    pub fn merge(&mut self, c: &Self) {
        self.cells += c.cells;
        self.expected += c.expected;
        self.events += c.events;
        self.event_log += c.event_log;
        self.first_log += c.first_log;
        self.repeats += c.repeats;
        self.repeat_log += c.repeat_log;
    }
}
#[derive(Clone, Copy, Default)]
pub struct Performance {
    pub n: Counts,
    pub brier: f64,
    pub plain: f64,
    pub hit: u64,
    pub occupied_hit: u64,
    pub bins: [Bin; 10],
    pub poisson: [Bin; 10],
}
impl Performance {
    fn put(bins: &mut [Bin; 10], p: f64, y: u16) {
        let i = EDGES[1..10].partition_point(|&a| a <= p);
        let b = &mut bins[i];
        b.cells += 1;
        b.expected += p;
        b.occupied += u64::from(y > 0);
    }
    pub fn add(&mut self, n: u16, mu: f64, q: f64) {
        self.n.add(n, mu);
        let p = probability(mu, q);
        let raw = probability(mu, 1.);
        let truth = f64::from(n > 0);
        self.brier += (p - truth).powi(2);
        self.plain += (raw - truth).powi(2);
        Self::put(&mut self.bins, p, n);
        Self::put(&mut self.poisson, raw, n);
    }
    pub fn merge(&mut self, c: &Self) {
        self.n.merge(&c.n);
        self.brier += c.brier;
        self.plain += c.plain;
        self.hit += c.hit;
        self.occupied_hit += c.occupied_hit;
        for (a, b) in self
            .bins
            .iter_mut()
            .zip(c.bins)
            .chain(self.poisson.iter_mut().zip(c.poisson))
        {
            a.cells += b.cells;
            a.occupied += b.occupied;
            a.expected += b.expected;
        }
    }
    pub fn calibration(&self) -> f64 {
        self.bins
            .iter()
            .map(|b| (b.expected - b.occupied as f64).abs())
            .sum::<f64>()
            / (self.n.events - self.n.repeats) as f64
    }
    pub fn report(&self) -> Value {
        let n = &self.n;
        json!({"counts":n,"score":n.score(),"brier":self.brier/n.cells as f64,
            "brierPoisson":self.plain/n.cells as f64,"calibration":self.calibration(),
            "bands":self.bins,"poissonBands":self.poisson,"hit":self.hit,
            "hitRate":self.hit as f64/n.events as f64,"miss":n.events-self.hit,
            "occupiedHit":self.occupied_hit,"occupiedMiss":n.events-n.repeats-self.occupied_hit})
    }
}
#[derive(Default, Clone, Copy, Serialize)]
pub struct Pair {
    pub events: u64,
    pub gain: f64,
    pub first: f64,
    pub repeat: f64,
    pub penalty: f64,
}
impl Pair {
    pub fn add(&mut self, n: u16, e: f64, extra: f64) {
        self.events += u64::from(n);
        self.gain += e * n as f64 - extra;
        self.penalty += extra;
        if n > 0 {
            self.first += e;
            self.repeat += e * (n - 1) as f64;
        }
    }
    pub fn merge(&mut self, c: &Self) {
        self.events += c.events;
        self.gain += c.gain;
        self.penalty += c.penalty;
        self.first += c.first;
        self.repeat += c.repeat;
    }
}
pub fn range(blocks: &[[f64; 2]]) -> [f64; 2] {
    let mut rng = Rng::new(3);
    let mut draws = Vec::with_capacity(2000);
    for _ in 0..2000 {
        let mut sum = [0.; 2];
        for _ in 0..blocks.len() {
            let b = blocks[rng.below(blocks.len())];
            sum[0] += b[0];
            sum[1] += b[1];
        }
        if sum[1] > 0. {
            draws.push(sum[0] / sum[1]);
        }
    }
    assert!(draws.len() >= 1900);
    draws.sort_by(f64::total_cmp);
    let k = draws.len() / 40;
    [draws[k], draws[draws.len() - 1 - k]]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn score_and_empty_penalty() {
        let mut a = Performance::default();
        let mut b = a;
        let mut d = Pair::default();
        for (y, m, e) in [(0, 0.3, 0.1_f64), (2, 2.1, -0.4), (0, 0.01, 0.3)] {
            a.add(y, m, 0.8);
            b.add(y, m * e.exp(), 0.8);
            d.add(y, e, m * e.exp_m1());
        }
        assert!((b.n.score() - a.n.score() - d.gain).abs() < 1e-12);
        assert!((d.gain - d.first - d.repeat + d.penalty).abs() < 1e-12);
        assert_eq!(a.bins.iter().map(|v| v.cells).sum::<u64>(), 3);
        assert_eq!(a.bins.iter().map(|v| v.occupied).sum::<u64>(), 1);
        assert!(probability(3., 0.8) < probability(3., 1.));
        assert!(probability(1e-16, 1.) > 0.);
        assert_eq!(range(&[[2., 1.], [0., 0.], [2., 1.], [2., 1.]]), [2., 2.]);
    }
}
