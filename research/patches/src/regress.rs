//! Weighted regression through makoto-learn's affine search.
//!
//! The pinned learner takes unweighted integer rows and refits on at most
//! 4096 of them. Systematic resampling turns weights into row counts with
//! an error below one row per observation, and needs no change to Makoto.

use makoto_learn::{search, Architecture, Bounds, Config, Model, Objective, Sample};

/// Most rows to draw for one fit. Ridge rows fill the rest of Makoto's 4096.
pub const MAX_ROWS: usize = 4000;
const UNIT: f64 = 1000.;
const LIMIT: f64 = 2.0e6;

/// Fit y = b + w·x. Features should be of order one and y of order one to
/// a thousand. `ridge[i]` counts pseudo-observations, each with unit
/// displacement along feature i, that vote for a zero coefficient. `rows`
/// sets the size of the resample passed to Makoto.
pub fn fit<const D: usize>(
    x: &[[f64; D]],
    y: &[f64],
    weights: &[f64],
    ridge: [f64; D],
    rows: usize,
) -> Result<([f64; D], f64), String> {
    let total: f64 = weights.iter().sum();
    if total <= 0. || x.is_empty() {
        return Err("regression needs positive weight".into());
    }
    let quantize = |v: f64| (v * UNIT).round().clamp(-LIMIT, LIMIT) as i64;
    let budget = rows.clamp(16, MAX_ROWS);
    let mut rows = Vec::with_capacity(budget + 2 * D);
    let step = total / budget as f64;
    let (mut edge, mut target) = (0., step / 2.);
    for ((x, &y), w) in x.iter().zip(y).zip(weights) {
        edge += w;
        while target < edge && rows.len() < budget {
            rows.push(Sample {
                x: x.map(quantize).to_vec(),
                y: quantize(y),
            });
            target += step;
        }
    }
    if rows.is_empty() {
        return Err("resampling left no rows".into());
    }
    // Paired rows around the mean are uncorrelated with y, so they add only
    // to the diagonal of the normal equations.
    let n = rows.len() as i64;
    let middle: Vec<i64> = (0..D)
        .map(|i| rows.iter().map(|r| r.x[i]).sum::<i64>() / n)
        .collect();
    let level = rows.iter().map(|r| r.y).sum::<i64>() / n;
    for i in 0..D {
        let count = ridge[i] / step;
        let offset = (UNIT * (count / 2.).sqrt()).round() as i64;
        if offset > 0 {
            for sign in [-1, 1] {
                let mut x = middle.clone();
                x[i] += sign * offset;
                rows.push(Sample { x, y: level });
            }
        }
    }
    let bounds: Vec<Bounds> = (0..D)
        .map(|i| Bounds {
            min: rows.iter().map(|r| r.x[i]).min().unwrap(),
            max: rows.iter().map(|r| r.x[i]).max().unwrap(),
        })
        .collect();
    let output = Bounds {
        min: -(LIMIT as i64),
        max: LIMIT as i64,
    };
    let found = search(
        &rows,
        &bounds,
        output,
        Config {
            architecture: Architecture::Affine,
            objective: Objective::Accuracy,
            max_error: u32::MAX,
        },
    )?;
    let Some(Model::Affine { linear, divisor }) = found.ranked.into_iter().next().map(|c| c.model)
    else {
        return Err(format!("no affine candidate: {:?}", found.trials));
    };
    let w: [f64; D] = std::array::from_fn(|i| linear.weights[i] as f64 / divisor as f64);
    // Makoto's intercept balances the two worst errors. Use the weighted
    // mean residual over every row, which maximizes a Gaussian likelihood.
    let b = x
        .iter()
        .zip(y)
        .zip(weights)
        .map(|((x, y), k)| k * (y - x.iter().zip(w).map(|(a, b)| a * b).sum::<f64>()))
        .sum::<f64>()
        / total;
    Ok((w, b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn weights_select_which_plane_is_fitted() {
        let mut rng = Rng::new(3);
        let (mut x, mut y, mut a, mut b) = (vec![], vec![], vec![], vec![]);
        for i in 0..2000 {
            let p = [2. * rng.unit() - 1., 2. * rng.unit() - 1.];
            let first = i % 2 == 0;
            x.push(p);
            y.push(if first {
                5. + 3. * p[0] - p[1]
            } else {
                -40. * p[0]
            });
            a.push(if first { 1. } else { 0. });
            b.push(if first { 0. } else { 0.3 });
        }
        let (w, c) = fit(&x, &y, &a, [0.; 2], 1500).unwrap();
        assert!((w[0] - 3.).abs() < 0.01 && (w[1] + 1.).abs() < 0.01 && (c - 5.).abs() < 0.01);
        let (w, c) = fit(&x, &y, &b, [0.; 2], 1500).unwrap();
        assert!((w[0] + 40.).abs() < 0.01 && w[1].abs() < 0.01 && c.abs() < 0.01);
        assert!(fit(&x, &y, &vec![0.; 2000], [0.; 2], 1500).is_err());
    }

    #[test]
    fn ridge_matches_the_closed_form_shrinkage() {
        // One centered feature with mean square 1, so slope = n / (n + ridge).
        let x: Vec<_> = (0..100)
            .map(|i| [if i % 2 == 0 { 1. } else { -1. }])
            .collect();
        let y: Vec<_> = x.iter().map(|x| 10. * x[0]).collect();
        let (w, _) = fit(&x, &y, &[1.; 100], [100.], 1500).unwrap();
        assert!((w[0] - 5.).abs() < 0.05, "{w:?}");
    }
}
