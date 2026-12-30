//! Matched times. The first value is the observation, and shift zero (identity)
//! is always in the comparison set. A shift moves a whole block together.
use curved_patches::rng::Rng;
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const DRAWS: usize = 9999;

#[derive(Default)]
struct Block {
    n: usize,
    excess: Vec<f64>,
}

#[derive(Default)]
pub struct Comparison {
    blocks: BTreeMap<i64, Block>,
    squares: f64,
}

pub fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

impl Comparison {
    pub fn add(&mut self, group: i64, values: &[f64]) {
        assert!(values.len() >= 2 && values.iter().all(|v| v.is_finite()));
        let block = self.blocks.entry(group).or_default();
        if block.n == 0 {
            block.excess = vec![0.; values.len()];
        }
        assert_eq!(block.excess.len(), values.len());
        block.n += 1;
        let center = mean(values);
        for (x, total) in values.iter().zip(&mut block.excess) {
            let deviation = x - center;
            *total += deviation;
            self.squares += deviation.powi(2) / values.len() as f64;
        }
    }

    pub fn summary(&self, unit: &str) -> Value {
        self.summary_with(unit, |_, average| average)
    }

    /// Descriptive leverage check. These extrema are not confidence limits.
    pub fn influence(&self) -> Value {
        let n: usize = self.blocks.values().map(|b| b.n).sum();
        if self.blocks.len() < 2 {
            return json!({"events":n});
        }
        let sum: f64 = self.blocks.values().map(|b| b.excess[0]).sum();
        let mut removed: Vec<_> = self
            .blocks
            .values()
            .map(|b| (sum - b.excess[0]) / (n - b.n) as f64)
            .collect();
        removed.sort_by(f64::total_cmp);
        json!({"events":n,"mean_excess":sum / n as f64,
            "leave_one_block_out":[removed[0],removed[removed.len()-1]]})
    }

    /// Some statistics require re-estimating a nuisance parameter in
    /// each bootstrap sample. The callback sees groups with multiplicity.
    pub fn summary_with(&self, unit: &str, resampled: impl Fn(&[i64], f64) -> f64) -> Value {
        let ids: Vec<_> = self.blocks.keys().copied().collect();
        let blocks: Vec<_> = self.blocks.values().collect();
        let n: usize = blocks.iter().map(|b| b.n).sum();
        if n == 0 {
            return json!({"events": 0});
        }
        let observed = blocks.iter().map(|b| b.excess[0]).sum::<f64>();
        let mut row = json!({
            "events": n, "blocks": blocks.len(), "unit": unit,
            "mean_excess": observed / n as f64,
            "matched_rms": (self.squares / n as f64).sqrt()
        });
        if blocks.len() < 2 || self.squares == 0. {
            return row;
        }
        let mut rng = Rng::new(0x5345_4953);
        let mut ties_or_larger = 0;
        let mut bootstrap = Vec::with_capacity(DRAWS);
        let mut groups = vec![0; blocks.len()];
        for _ in 0..DRAWS {
            let (mut shifted, mut sum, mut count) = (0., 0., 0);
            for (id, b) in groups.iter_mut().zip(&blocks) {
                shifted += b.excess[rng.below(b.excess.len())];
                let i = rng.below(blocks.len());
                *id = ids[i];
                let draw = blocks[i];
                sum += draw.excess[0];
                count += draw.n;
            }
            ties_or_larger += usize::from(shifted.abs() >= observed.abs());
            bootstrap.push(resampled(&groups, sum / count as f64));
        }
        bootstrap.sort_by(f64::total_cmp);
        row["block_95"] = json!([bootstrap[DRAWS / 40], bootstrap[DRAWS * 39 / 40]]);
        row["shift_p"] = json!((ties_or_larger + 1) as f64 / (DRAWS + 1) as f64);
        row
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_prevent_a_burst_counting_as_independent_evidence() {
        let mut c = Comparison::default();
        assert_eq!(c.summary("K")["events"], 0);
        for _ in 0..200 {
            c.add(1, &[11., 9.]);
        }
        assert!(c.summary("K").get("shift_p").is_none());
        c.add(2, &[5., 3.]);
        assert_eq!(c.influence()["leave_one_block_out"], json!([1., 1.]));
        let r = c.summary("K");
        assert_eq!(r["events"], 201);
        assert_eq!(r["blocks"], 2);
        assert_eq!(r["mean_excess"], 1.);
        assert_eq!(r["matched_rms"], 1.);
        // The two blocks agree in about half of shifts, regardless of sizes.
        assert!((r["shift_p"].as_f64().unwrap() - 0.5).abs() < 0.02);
    }

    #[test]
    fn planted_signal_and_null_with_site_offsets() {
        let mut signal = Comparison::default();
        let mut null = Comparison::default();
        for i in 0..48 {
            let x = i as f64;
            signal.add(i, &[x - 1., x + 1.]);
            null.add(i, &[x - 1., x + 1.]);
            null.add(i, &[x + 7., x + 5.]);
        }
        let row = signal.summary("kPa");
        assert_eq!(row["block_95"], json!([-1., -1.]));
        assert_eq!(row["shift_p"], 0.0001);
        assert_eq!(null.summary("kPa")["shift_p"], 1.);
    }
}
