//! Ocean depth comparison. All tracks use Pa, with the actual time first.
use crate::coupled::STEPS;
use crate::stats::{mean, Comparison, DRAWS};
use curved_patches::rng::Rng;
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub type Track = [f64; STEPS];

pub struct Samples {
    pub bathy: Track,
    pub spectral: Track,
    pub layered: Track,
    pub diffused: [Track; 3],
    pub shear: Track,
    pub normal: Track,
    pub at_15: Option<[Track; 2]>,
}

#[derive(Default)]
pub(crate) struct Change {
    difference: Comparison,
    sites: usize,
    sum_squares: [f64; 2],
    loaded: usize,
    negative: usize,
    moments: [f64; 3],
}

impl Change {
    pub(crate) fn add(&mut self, year: i64, new: &Track, old: &Track) {
        let delta: Track = std::array::from_fn(|i| new[i] - old[i]);
        self.difference.add(year, &delta);
        // Remove each site's mean separately, including constant tracks
        // whose floating-point mean can differ slightly from their value.
        let center = |v: &Track| {
            if v.iter().all(|x| *x == v[0]) {
                v[0]
            } else {
                mean(v)
            }
        };
        let (a, b) = (center(new), center(old));
        let (mut xx, mut yy, mut xy) = (0., 0., 0.);
        for i in 0..STEPS {
            let (x, y) = (new[i] - a, old[i] - b);
            xx += x * x;
            yy += y * y;
            xy += x * y;
        }
        self.sites += 1;
        self.sum_squares[0] += xx;
        self.sum_squares[1] += yy;
        // Flat tracks contribute to event means and RMS, but have no phase.
        if xx > 0. && yy > 0. {
            self.loaded += 1;
            self.negative += usize::from(xy < 0.);
            for (sum, v) in self.moments.iter_mut().zip([xx, yy, xy]) {
                *sum += v;
            }
        }
    }

    pub(crate) fn report(&self) -> Value {
        let mut out = self.difference.summary("Pa");
        let [a, b] = self
            .sum_squares
            .map(|ss| (ss / (self.sites * STEPS) as f64).sqrt());
        let [xx, yy, xy] = self.moments;
        out["rms_change_pa"] = json!(a - b);
        out["loaded_sites"] = json!(self.loaded);
        out["negative_sites"] = json!(self.negative);
        out["negative_fraction"] =
            json!((self.loaded > 0).then(|| self.negative as f64 / self.loaded as f64));
        out["pooled_correlation"] =
            json!((self.loaded > 0).then(|| (xy / (xx.sqrt() * yy.sqrt())).clamp(-1., 1.)));
        out
    }
}

#[derive(Default)]
struct Band {
    original: Comparison,
    nonpositive: usize,
    matched: usize,
    solid_sum: f64,
    below: usize,
    models: BTreeMap<&'static str, Comparison>,
    changes: BTreeMap<&'static str, Change>,
}

impl Band {
    fn paired(&mut self, year: i64, original: &Track, s: &Samples) {
        let full = &s.diffused[1];
        let fluid: Track = std::array::from_fn(|i| full[i] - s.shear[i] - s.normal[i]);
        let mut add = |key, v: &Track| self.models.entry(key).or_default().add(year, v);
        let mut change = |key, new, old| self.changes.entry(key).or_default().add(year, new, old);
        add("original", original);
        add("bathy", &s.bathy);
        add("spectral", &s.spectral);
        add("layered", &s.layered);
        add("D0.1", &s.diffused[0]);
        add("D1", full);
        add("D10", &s.diffused[2]);
        add("shear", &s.shear);
        add("normal", &s.normal);
        add("fluid", &fluid);
        change("bathy_minus_original", &s.bathy, original);
        change("spectral_minus_bathy", &s.spectral, &s.bathy);
        change("layered_minus_spectral", &s.layered, &s.spectral);
        change("layered_minus_bathy", &s.layered, &s.bathy);
        change("D1_minus_layered", full, &s.layered);
        change("D1_minus_original", full, original);
        change("D0.1_minus_D1", &s.diffused[0], full);
        change("D10_minus_D1", &s.diffused[2], full);
        if let Some([uniform, complete]) = &s.at_15 {
            add("spectral_15", uniform);
            add("D1_15", complete);
            change("spectral_minus_spectral_15", &s.spectral, uniform);
            change("D1_minus_D1_15", full, complete);
        }
    }

    fn report(&self) -> Value {
        let mut out = json!({"original":self.original.summary("Pa"),
            "matched":self.matched, "nonpositive_solid":self.nonpositive,
            "mean_solid_km":(self.matched > 0).then(|| self.solid_sum/self.matched as f64),
            "below_moho":self.below, "models":{}, "changes":{}});
        for (key, model) in &self.models {
            out["models"][*key] = model.summary("Pa");
        }
        for (key, pair) in &self.changes {
            out["changes"][*key] = pair.report();
        }
        out
    }
}

#[derive(Default)]
struct Difference {
    n: [usize; 2],
    sum: [f64; 2],
}

impl Difference {
    fn add(&mut self, index: usize, track: &Track) {
        self.n[index] += 1;
        self.sum[index] += track[0] - mean(track);
    }
    fn merge(&mut self, other: &Self) {
        for i in 0..2 {
            self.n[i] += other.n[i];
            self.sum[i] += other.sum[i];
        }
    }
    fn estimate(&self) -> Option<f64> {
        let [s, d] = self.n;
        (s > 0 && d > 0).then(|| self.sum[1] / d as f64 - self.sum[0] / s as f64)
    }
}

#[derive(Default)]
struct Period {
    bands: [Band; 3],
    years: BTreeMap<i64, [Difference; 3]>,
}

impl Period {
    fn report(&self) -> Value {
        let mut out = json!({"depth_0_40":self.bands[0].report(),
            "depth_40_70":self.bands[1].report(), "depth_70_150":self.bands[2].report()});
        let years: Vec<_> = self.years.values().collect();
        let mut rng = Rng::new(0x5345_4953);
        let mut draws: [Vec<f64>; 3] = std::array::from_fn(|_| Vec::new());
        let mut observed: [Difference; 3] = Default::default();
        for year in &years {
            for (v, block) in observed.iter_mut().zip(year.iter()) {
                v.merge(block);
            }
        }
        if years.len() >= 2 {
            for _ in 0..DRAWS {
                let mut totals: [Difference; 3] = Default::default();
                for _ in &years {
                    // Match the interleaved shift and bootstrap draws in stats.rs.
                    rng.below(STEPS);
                    let year = years[rng.below(years.len())];
                    for (v, block) in totals.iter_mut().zip(year) {
                        v.merge(block);
                    }
                }
                for (sample, total) in draws.iter_mut().zip(totals) {
                    sample.extend(total.estimate());
                }
            }
        }
        for (i, key) in ["original", "original_matched", "D1"].iter().enumerate() {
            let values = &mut draws[i];
            values.sort_unstable_by(f64::total_cmp);
            let n = values.len();
            let [shallow, deep] = observed[i].n;
            out["deep_minus_shallow"][*key] = json!({"unit":"Pa", "shallow":shallow, "deep":deep,
                "mean_excess":observed[i].estimate(), "successful_draws":n,
                "block_95":(n > 0).then(|| [values[n/40],values[n*39/40]])});
        }
        out
    }
}

#[derive(Default)]
pub struct Study {
    pooled: Period,
    repeat: Period,
}

impl Study {
    pub fn record(
        &mut self,
        year: i64,
        depth: f64,
        solid_km: f64,
        moho_km: f64,
        original: &Track,
        samples: Option<&Samples>,
    ) {
        let period = if (2000..=2013).contains(&year) {
            &mut self.repeat
        } else {
            &mut self.pooled
        };
        let index = [40., 70.].partition_point(|&d| depth > d);
        let band = &mut period.bands[index];
        band.original.add(year, original);
        band.nonpositive += usize::from(solid_km <= 0.);
        if index != 1 {
            let [all, matched, full] = period.years.entry(year).or_default();
            let group = index / 2;
            all.add(group, original);
            if let Some(s) = samples {
                matched.add(group, original);
                full.add(group, &s.diffused[1]);
            }
        }
        if let Some(s) = samples {
            assert!(solid_km > 0.);
            band.matched += 1;
            band.solid_sum += solid_km;
            band.below += usize::from(solid_km > moho_km);
            band.paired(year, original, s);
        }
    }

    pub fn report(&self) -> Value {
        json!({"pooled":self.pooled.report(), "repeat":self.repeat.report()})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(value: f64) -> Track {
        let mut v = [0.; STEPS];
        v[0] = value;
        v[1] = -value;
        v
    }

    #[test]
    fn phase_comparison_skips_flat_sites_and_weights_pooled_covariance() {
        let mut change = Change::default();
        change.add(1990, &track(1.).map(|v| v + 12.), &track(-2.));
        change.add(1991, &track(3.), &track(6.));
        change.add(1991, &[0.1; STEPS], &track(12.));
        let row = change.report();
        assert_eq!(row["events"], 3);
        assert_eq!(row["loaded_sites"], 2);
        assert_eq!(row["negative_fraction"], 0.5);
        assert!((row["pooled_correlation"].as_f64().unwrap() - 0.8).abs() < 1e-12);
        let expected = (20. / (3 * STEPS) as f64).sqrt() - (368. / (3 * STEPS) as f64).sqrt();
        assert!((row["rms_change_pa"].as_f64().unwrap() - expected).abs() < 1e-12);
    }

    #[test]
    fn periods_paired_sites_and_depth_boundaries() {
        let mut study = Study::default();
        let s = Samples {
            bathy: track(2.),
            spectral: track(2.),
            layered: track(4.),
            diffused: [track(2.), track(3.), track(4.)],
            shear: track(2.),
            normal: track(-4.),
            at_15: Some([track(1.), track(-5.)]),
        };
        study.record(2000, 70., 69., 20., &track(0.), None);
        study.record(2013, 150., 146., 26., &track(1.), Some(&s));
        for (year, base) in [(1999, 5.), (2014, -6.)] {
            study.record(year, 40., 39., 42., &track(base), None);
            study.record(year, 71., 70., 20., &track(base - 3.), None);
        }
        study.record(2013, 2., -1., 10., &track(5.), None);
        let out = study.report();
        let repeat = &out["repeat"];
        let deep = &repeat["depth_70_150"];
        assert_eq!(deep["matched"], 1);
        assert_eq!(deep["below_moho"], 1);
        assert_eq!(deep["mean_solid_km"], 146.);
        assert_eq!(deep["models"]["fluid"]["mean_excess"], 5.);
        assert_eq!(deep["changes"]["D1_minus_D1_15"]["negative_fraction"], 1.);
        assert_eq!(deep["changes"]["layered_minus_spectral"]["mean_excess"], 2.);
        assert_eq!(repeat["depth_40_70"]["original"]["events"], 1);
        assert_eq!(repeat["depth_0_40"]["nonpositive_solid"], 1);
        assert_eq!(repeat["deep_minus_shallow"]["original"]["mean_excess"], -4.);
        assert!(repeat["deep_minus_shallow"]["D1"]["mean_excess"].is_null());
        let raw = &out["pooled"]["deep_minus_shallow"]["original"];
        assert_eq!(raw["successful_draws"], DRAWS);
        assert_eq!(raw["block_95"], json!([-3., -3.]));
    }
}
