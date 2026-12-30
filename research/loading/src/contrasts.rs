//! Within-factor differences in mean ocean stress, with common year draws.
//! Fit the additive model from per-year cross-products on every resample.
use curved_patches::rng::Rng;
use serde_json::{json, Value};
use std::collections::BTreeMap;

const DRAWS: usize = 99_999;
const FAMILY: usize = 38;
const P: usize = 12;
// Columns 0, 1, 2 are the intercept, later era and site RMS. The first
// band of each factor is the reference, indicated by column 0 below.
const FACTORS: [(&str, &[usize]); 3] = [
    ("depth", &[0, 3, 4]),
    ("coast", &[0, 5, 6, 7, 8]),
    ("fault", &[0, 9, 10, 11]),
];

#[derive(Default)]
struct Block {
    // X'X with X'y in the last column. y is in Pa.
    a: [[f64; P + 1]; P],
}

impl Block {
    fn merge(&mut self, other: &Self) {
        for (out, row) in self.a.iter_mut().zip(&other.a) {
            for (sum, v) in out.iter_mut().zip(row) {
                *sum += v;
            }
        }
    }

    fn mean(&self, columns: &[usize], index: usize) -> Option<f64> {
        let c = columns[index];
        let (mut n, mut sum) = (self.a[c][0], self.a[c][P]);
        if index == 0 {
            // Recover the reference band's totals from the grand totals.
            for &j in &columns[1..] {
                n -= self.a[j][0];
                sum -= self.a[j][P];
            }
        }
        (n > 0.).then(|| sum / n)
    }

    fn fit(&self) -> Option<[f64; P]> {
        // A full-rank Gram matrix is positive definite. Reject a missing
        // level, a single era or other singular design rather than regularize.
        let mut a = self.a;
        let threshold = a[0][0] * 1e-12;
        for i in 0..P {
            let row = a[i];
            if row[i] <= threshold {
                return None;
            }
            for lower in &mut a[i + 1..] {
                let ratio = lower[i] / row[i];
                for (v, w) in lower[i + 1..].iter_mut().zip(&row[i + 1..]) {
                    *v -= ratio * w;
                }
            }
        }
        let mut b = [0.; P];
        for i in (0..P).rev() {
            let mut y = a[i][P];
            for (x, beta) in a[i][i + 1..P].iter().zip(&b[i + 1..]) {
                y -= x * beta;
            }
            b[i] = y / a[i][i];
        }
        Some(b)
    }
}

#[derive(Default)]
struct Pair {
    raw: Vec<f64>,
    adjusted: Vec<f64>,
}

fn interval(estimate: Option<f64>, mut values: Vec<f64>) -> Value {
    values.sort_unstable_by(f64::total_cmp);
    let n = values.len();
    let range = |family: usize| {
        let tail = n / (40 * family);
        (estimate.is_some() && tail > 0).then(|| [values[tail], values[n - 1 - tail]])
    };
    json!({"estimate": estimate, "successful_draws": n,
        "block_95": range(1), "family_95": range(FAMILY)})
}

#[derive(Default)]
pub struct Contrasts(BTreeMap<i64, Block>);

impl Contrasts {
    pub fn add(&mut self, year: i64, bands: [usize; 3], rms_pa: f64, excess_pa: f64) {
        let mut x = [0.; P + 1];
        x[0] = 1.;
        x[1] = if year >= 2014 { 1. } else { 0. };
        x[2] = rms_pa / 1000.; // kPa for numerical conditioning only
        for ((_, columns), band) in FACTORS.iter().zip(bands) {
            x[columns[band]] = 1.;
        }
        x[P] = excess_pa;
        let block = self.0.entry(year).or_default();
        for (row, weight) in block.a.iter_mut().zip(x) {
            for (v, w) in row.iter_mut().zip(x) {
                *v += weight * w;
            }
        }
    }

    pub fn report(&self) -> Value {
        self.resample(DRAWS)
    }

    fn resample(&self, requested: usize) -> Value {
        let years: Vec<_> = self.0.values().collect();
        let draws = if years.len() > 1 { requested } else { 0 };
        let mut rng = Rng::new(0x4f43_4541_4e53);
        let mut samples: [Pair; FAMILY / 2] = std::array::from_fn(|_| Pair::default());
        let mut pairs = vec![];
        let mut successes = 0;
        // Final iteration uses every year once for the original estimates.
        for draw in 0..=draws {
            let original = draw == draws;
            let mut block = Block::default();
            for year in &years {
                block.merge(if original {
                    year
                } else {
                    years[rng.below(years.len())]
                });
            }
            let beta = block.fit().map(|mut b| {
                b[0] = 0.; // common intercept cancels in every difference
                b
            });
            successes += usize::from(!original && beta.is_some());
            let mut iter = samples.iter_mut();
            for (factor, columns) in FACTORS {
                for first in 0..columns.len() {
                    for second in first + 1..columns.len() {
                        let pair = iter.next().unwrap();
                        let raw = block
                            .mean(columns, first)
                            .zip(block.mean(columns, second))
                            .map(|(a, b)| a - b);
                        let adjusted = beta.map(|b| b[columns[first]] - b[columns[second]]);
                        if original {
                            let sample = std::mem::take(pair);
                            pairs.push(json!({"factor":factor,"first":first,"second":second,
                                "raw":interval(raw, sample.raw),
                                "adjusted":interval(adjusted, sample.adjusted)}));
                        } else {
                            pair.raw.extend(raw);
                            pair.adjusted.extend(adjusted);
                        }
                    }
                }
            }
        }
        json!({"unit":"Pa","indices":"zero-based, first minus second",
            "events":years.iter().map(|b| b.a[0][0] as usize).sum::<usize>(),
            "blocks":years.len(),"draws":draws,"ols_successes":successes,
            "family_size":FAMILY,"pairs":pairs})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjustment_recovers_all_planted_differences() {
        let mut c = Contrasts::default();
        for year in [1980, 1981, 2014, 2015] {
            for d in 0..3 {
                for coast in 0..5 {
                    for f in 0..4 {
                        let rms = (500 * d + year as usize % 2 * 200) as f64;
                        let y = 30.
                            + (5 * d + 3 * coast + 8 * f) as f64
                            + 0.1 * rms
                            + if year >= 2014 { 7. } else { 0. };
                        c.add(year, [d, coast, f], rms, y);
                    }
                }
            }
        }
        let out = c.resample(128);
        assert_eq!(out["events"], 240);
        let good = out["ols_successes"].as_u64().unwrap();
        assert!(good > 0 && good < 128);
        let rows = out["pairs"].as_array().unwrap();
        assert_eq!(rows.len(), 19);
        for row in rows {
            let delta = row["first"].as_f64().unwrap() - row["second"].as_f64().unwrap();
            let (raw, adjusted) = match row["factor"].as_str().unwrap() {
                "depth" => (55., 5.),
                "coast" => (3., 3.),
                "fault" => (8., 8.),
                _ => unreachable!(),
            };
            for (name, slope) in [("raw", raw), ("adjusted", adjusted)] {
                let value = &row[name];
                assert!((value["estimate"].as_f64().unwrap() - slope * delta).abs() < 1e-8);
                assert!((value["block_95"][1].as_f64().unwrap() - slope * delta).abs() < 1e-8);
            }
        }
    }

    #[test]
    fn missing_bands_and_singular_designs_are_explicit() {
        let mut c = Contrasts::default();
        c.add(1980, [1, 0, 1], 0., 2.);
        let one = c.report();
        assert_eq!(one["draws"], 0);
        assert!(one["pairs"][0]["raw"]["estimate"].is_null());
        c.add(1981, [0, 1, 0], 0., 7.);
        let out = c.resample(500);
        assert_eq!(out["ols_successes"], 0);
        let p = &out["pairs"][0];
        assert_eq!(p["raw"]["estimate"], 5.);
        assert!(p["adjusted"]["estimate"].is_null());
        assert!(p["raw"]["family_95"].is_null());
        assert_eq!(p["raw"]["block_95"], json!([5., 5.]));
    }

    #[test]
    fn bonferroni_uses_both_tails_and_both_families() {
        let row = interval(Some(1.), (0..DRAWS).rev().map(|x| x as f64).collect());
        assert_eq!(row["block_95"], json!([2499., 97499.]));
        assert_eq!(row["family_95"], json!([65., 99933.]));
    }
}
