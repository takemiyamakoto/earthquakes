//! Proper scores for depth given an epicenter and for full 3D location.
use crate::data::Quake;
use crate::geo::{arc, ecef, R};
use curved_patches::{dot, mixture::Mixture, parallel, rng::Rng, sub, V3};

pub const BINS: usize = 700;
/// Weight of the uniform or global fallback in every compared model.
const FLOOR: f64 = 0.01;

#[derive(Clone, Copy, Debug, Default)]
pub struct Depth {
    pub log: f64,
    pub crps: f64,
    pub error: f64,
    /// Probability of a shallower event, uniform when calibrated.
    pub rank: f64,
}

/// Score a nonnegative weight per 1 km bin, mixed with the global profile.
pub fn depth(weights: &[f64], profile: &[f64], truth: f64) -> Depth {
    let total: f64 = weights.iter().sum();
    let p = |i: usize| {
        let own = if total > 0. {
            weights[i] / total
        } else {
            profile[i]
        };
        (1. - FLOOR) * own + FLOOR * profile[i]
    };
    let bin = (truth as usize).min(BINS - 1);
    let (mut cdf, mut crps, mut median, mut rank) = (0., 0., None, 0.);
    for i in 0..BINS {
        let q = p(i);
        if i == bin {
            rank = cdf + q / 2.;
        }
        cdf += q;
        crps += if i < bin {
            cdf * cdf
        } else {
            (1. - cdf).powi(2)
        };
        if median.is_none() && cdf >= 0.5 {
            median = Some(i as f64 + 0.5);
        }
    }
    Depth {
        log: p(bin).ln(),
        crps,
        error: (median.unwrap_or(0.) - truth).abs(),
        rank,
    }
}

/// Training depths smoothed by 4 km, used as the shared fallback.
pub fn profile(train: &[Quake]) -> Vec<f64> {
    let mut bins = vec![0.; BINS];
    for e in train {
        smear(&mut bins, e.depth, 4., 1.);
    }
    let total: f64 = bins.iter().sum::<f64>() + BINS as f64 * 0.1;
    bins.iter().map(|b| (b + 0.1) / total).collect()
}

pub fn smear(bins: &mut [f64], z: f64, s: f64, w: f64) {
    let (a, b) = (
        ((z - 4. * s).max(0.)) as usize,
        ((z + 4. * s) as usize).min(BINS - 1),
    );
    let sum: f64 = (a..=b)
        .map(|i| (-0.5 * ((i as f64 + 0.5 - z) / s).powi(2)).exp())
        .sum();
    for i in a..=b {
        bins[i] += w * (-0.5 * ((i as f64 + 0.5 - z) / s).powi(2)).exp() / sum;
    }
}

/// Condition a 3D mixture on the epicenter.
pub fn column(m: &Mixture, e: &Quake) -> Vec<f64> {
    let logs: Vec<f64> = (0..BINS)
        .map(|i| {
            let z = i as f64 + 0.5;
            m.log_density(ecef(e.lat, e.lon, z), None) + 2. * ((R - z) / R).ln()
        })
        .collect();
    let top = logs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    logs.iter()
        .map(|l| if top.is_finite() { (l - top).exp() } else { 0. })
        .collect()
}

/// Depths of nearby earthquakes, weighted by distance from the epicenter.
#[derive(Clone, Copy, Debug)]
pub struct Local {
    pub neighbors: usize,
    pub blur: f64,
}
pub fn nearby(train: &[Quake], e: &Quake, k: Local) -> Vec<f64> {
    let mut d: Vec<(f64, f64)> = train
        .iter()
        .map(|t| (arc(t.unit, e.unit), t.depth))
        .collect();
    blend(&mut d, k)
}

/// The same from distances and depths already collected. Reorders the list.
pub fn blend(d: &mut [(f64, f64)], k: Local) -> Vec<f64> {
    let k_index = k.neighbors.min(d.len()) - 1;
    d.select_nth_unstable_by(k_index, |a, b| a.0.total_cmp(&b.0));
    let h = d[k_index].0.max(5.) / 1.5;
    let mut bins = vec![0.; BINS];
    for &(r, z) in d.iter() {
        if r < 4. * h {
            smear(&mut bins, z, k.blur, (-0.5 * (r / h).powi(2)).exp());
        }
    }
    bins
}

/// Adaptive isotropic kernels at each past hypocenter.
#[derive(Clone, Debug)]
pub struct Kernels {
    pub points: Vec<V3>,
    pub widths: Vec<f64>,
}
impl Kernels {
    /// Bandwidth is the distance to the kth neighbor, no less than `min`.
    pub fn new(points: Vec<V3>, k: usize, min: f64) -> Self {
        let widths = parallel::map(&points, |p| {
            let mut d: Vec<f64> = points
                .iter()
                .map(|q| {
                    let r = sub(*p, *q);
                    dot(r, r)
                })
                .collect();
            let k = k.min(d.len() - 1);
            d.select_nth_unstable_by(k, f64::total_cmp)
                .1
                .sqrt()
                .clamp(min, 300.)
        });
        Self { points, widths }
    }
    pub fn density(&self, x: V3) -> f64 {
        let sum: f64 = self
            .points
            .iter()
            .zip(&self.widths)
            .map(|(p, h)| {
                let d = sub(x, *p);
                let q = dot(d, d) / (h * h);
                if q > 60. {
                    0.
                } else {
                    (-0.5 * q).exp() / (h * h * h)
                }
            })
            .sum();
        sum / (self.points.len() as f64 * std::f64::consts::TAU.powf(1.5))
    }
}

/// Uniform density in the outer 700 km of the Earth, per cubic km.
pub fn uniform() -> f64 {
    3. / (4. * std::f64::consts::PI * (R.powi(3) - (R - 700.).powi(3)))
}
pub fn floored(density: f64) -> f64 {
    ((1. - FLOOR) * density + FLOOR * uniform()).ln()
}

/// Percentile interval of the mean, resampling whole blocks.
pub fn bootstrap(values: &[f64], blocks: &[usize], draws: usize, seed: u64) -> [f64; 2] {
    let mut sums: std::collections::BTreeMap<usize, (f64, f64)> = Default::default();
    for (v, b) in values.iter().zip(blocks) {
        let s = sums.entry(*b).or_default();
        s.0 += v;
        s.1 += 1.;
    }
    let sums: Vec<_> = sums.into_values().collect();
    let mut rng = Rng::new(seed);
    let mut means: Vec<f64> = (0..draws)
        .map(|_| {
            let (mut a, mut n) = (0., 0.);
            for _ in 0..sums.len() {
                let s = sums[rng.below(sums.len())];
                a += s.0;
                n += s.1;
            }
            a / n
        })
        .collect();
    means.sort_by(f64::total_cmp);
    [0.025, 0.975].map(|q| means[((draws - 1) as f64 * q).round() as usize])
}

pub fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crps_of_a_point_forecast_is_its_absolute_error() {
        let mut w = vec![0.; BINS];
        w[100] = 1.;
        let flat = vec![1. / BINS as f64; BINS];
        let d = depth(&w, &flat, 140.5);
        // The 1% fallback adds a little spread.
        assert!((d.crps - 40.).abs() < 1.5 && d.error == 40.);
        assert!(depth(&w, &flat, 100.2).log > -0.02);
        assert!(d.rank > 0.98);
    }
    #[test]
    fn block_resampling_is_wider_for_a_dominant_cluster() {
        let v: Vec<f64> = (0..400).map(|i| if i < 200 { 1. } else { 0. }).collect();
        let own: Vec<usize> = (0..400).collect();
        let one: Vec<usize> = (0..400).map(|i| if i < 200 { 0 } else { i }).collect();
        let width = |b: &[usize]| {
            let [l, h] = bootstrap(&v, b, 1000, 1);
            h - l
        };
        assert!(width(&one) > 3. * width(&own));
    }
}
