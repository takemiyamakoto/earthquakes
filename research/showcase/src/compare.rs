//! Compare the reconstructed predictors on the original 6 controls per hit.
//! No adjustment to the census is learned from these residuals.
use crate::{
    archive::{self, PARTS},
    census::WIDTH,
    data::Result,
    frozen::Forests,
    pack,
    trial::Spot,
};
use serde::Serialize;
use std::{collections::BTreeMap, fs};

#[derive(Default, Clone, Copy, Serialize)]
struct Residual {
    max_log: f64,
    worst_day: usize,
    worst_cell: usize,
    sum_abs_log: f64,
    above_1e_5: usize,
    hit_term: f64,
    extra_expected: f64,
    gain_per_event: f64,
}
impl Residual {
    fn add(&mut self, s: &Spot, a: f64, b: f64) {
        let log = (a / b).ln();
        assert!(log.is_finite());
        if log.abs() > self.max_log {
            self.max_log = log.abs();
            self.worst_day = s.issue as usize;
            self.worst_cell = s.cell;
        }
        self.sum_abs_log += log.abs();
        self.above_1e_5 += usize::from(log.abs() > 1e-5);
        self.hit_term += if s.event.is_some() { log } else { 0. };
        self.extra_expected += s.mass * (a - b);
    }
}
pub struct Audit {
    samples: BTreeMap<usize, Vec<(Spot, [f64; 2])>>,
    rows: usize,
    events: usize,
    trees: [Residual; 2],
    raw: [Residual; 4],
}
impl Audit {
    pub fn new(h: usize, y: usize) -> Result<Self> {
        let s = archive::spots(h).swap_remove((y - 1992) / 2);
        let n = s.len();
        let raw = archive::expected(h, y, n);
        let sets: Vec<Forests> = serde_json::from_slice(&fs::read(archive::basefile(h, y))?)?;
        assert_eq!(sets.len(), 3);
        let mut trees = [Residual::default(); 2];
        let mut made = vec![[0.; 2]; n];
        for (p, name) in PARTS.iter().enumerate() {
            let fit = archive::seen(name, h, y, n);
            let f = sets[p].factors(&fit.features, h as f64);
            assert_eq!(f.len(), n);
            for i in 0..n {
                made[i][p.min(1)] += fit.count[i] * f[i] * if p == 0 { 1. } else { 0.5 };
            }
        }
        let mut samples = BTreeMap::<usize, Vec<_>>::new();
        for ((spot, past), now) in s.into_iter().zip(raw).zip(made) {
            for j in 0..2 {
                trees[j].add(&spot, now[j], past[j]);
            }
            assert_eq!(spot.issue.fract(), 0.);
            samples
                .entry(spot.issue as usize)
                .or_default()
                .push((spot, past));
        }
        Ok(Self {
            samples,
            rows: 0,
            events: 0,
            trees,
            raw: Default::default(),
        })
    }
    pub fn issue(&mut self, t: usize, grid: &[[f32; WIDTH]], labels: &[u16]) {
        let mut counts = vec![0u16; labels.len()];
        for (spot, past) in self.samples.remove(&t).unwrap_or_default() {
            self.rows += 1;
            if spot.event.is_some() {
                self.events += 1;
                counts[spot.cell] += 1;
            }
            let r = grid[spot.cell];
            let old = [spot.live, spot.folded, past[0], past[1]];
            for (j, v) in [r[0], r[1], r[3], r[4]].into_iter().enumerate() {
                self.raw[j].add(&spot, f64::from(v), old[j]);
            }
        }
        assert!(counts == labels, "catalog disagreement on UTC day {t}");
    }
    pub fn finish(mut self, h: usize, y: usize) -> Result<()> {
        assert!(self.samples.is_empty());
        assert_eq!(self.events * 7, self.rows);
        for v in self.raw.iter_mut().chain(&mut self.trees) {
            v.gain_per_event = (v.hit_term - v.extra_expected) / self.events as f64;
        }
        let report = serde_json::json!({"events":self.events,"rows":self.rows,"days":h,"start":y,
            "onStoredFeatures":{"Next":self.trees[0],"Soon":self.trees[1]},
            "reconstructed":{"ETAS":self.raw[0],"Outlook":self.raw[1],"Next":self.raw[2],"Soon":self.raw[3]}});
        pack::write_file(&pack::result(&format!("checks/{y}-{h}.json")), &report)
    }
}
