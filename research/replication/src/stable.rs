//! Solve sufficient statistics on paired rows, so Makoto's intercept cancels.
//! The same normal equations have many equivalent integer encodings. Average
//! the rescaled Makoto solutions. A continuous solution is an audit only.
use curved_patches::regress;
use serde::{Deserialize, Serialize};
use std::cell::Cell;

const SCALES: [(f64, f64); 3] = [(64., 997.), (113., 1301.), (181., 1499.)];

#[derive(Clone, Copy, Default, Debug, Serialize, Deserialize)]
pub struct Audit {
    pub fits: usize,
    pub coefficients: usize,
    pub squared_error: [f64; 4],
    pub peak_error: [f64; 4],
}
thread_local! {static AUDIT: Cell<Audit> = Cell::new(Audit::default());}

pub fn take() -> Audit {
    AUDIT.with(Cell::take)
}

// xx is supplied in the upper triangle. Divide each variable by its
// regularized column norm to keep all columns on a similar integer scale.
pub fn ridge<const D: usize>(mut xx: [[f64; D]; D], xy: [f64; D], penalty: [f64; D]) -> [f64; D] {
    if xy.iter().all(|&x| x == 0.) {
        return [0.; D];
    }
    let scale: [f64; D] = std::array::from_fn(|i| {
        assert!(penalty[i] > 0.);
        (xx[i][i] + penalty[i]).sqrt()
    });
    // R'R = standardized information, R'y = standardized score.
    let mut y = [0.; D];
    for i in 0..D {
        xx[i][i] += penalty[i];
        for j in i..D {
            let mut v = xx[i][j] / (scale[i] * scale[j]);
            for r in &xx[..i] {
                v -= r[i] * r[j];
            }
            xx[i][j] = if i == j {
                assert!(v > 0.);
                v.sqrt()
            } else {
                v / xx[i][i]
            };
        }
        let mut v = xy[i] / scale[i];
        for j in 0..i {
            v -= xx[j][i] * y[j];
        }
        y[i] = v / xx[i][i];
        xx[i][..i].fill(0.);
    }
    let mut continuous = y;
    for i in (0..D).rev() {
        let mut v = continuous[i];
        for j in i + 1..D {
            v -= xx[i][j] * continuous[j];
        }
        continuous[i] = v / xx[i][i];
    }
    let peak = y.iter().map(|x| x.abs()).fold(0., f64::max);
    assert!(peak.is_finite() && peak > 0.);
    let mut result = [0.; D];
    let mut audit = AUDIT.with(Cell::get);
    let mut check = |k: usize, j: usize, estimate: f64| {
        let error = (estimate - continuous[j] / scale[j]).abs();
        assert!(error.is_finite());
        audit.squared_error[k] += error * error;
        audit.peak_error[k] = audit.peak_error[k].max(error);
    };
    // Repeat the entire design if needed to reach the adapter's 16-row minimum.
    let repeats = 8usize.div_ceil(D);
    let n = 2 * D * repeats;
    let weights = vec![1.; n];
    let mut rows = Vec::with_capacity(n);
    let mut responses = Vec::with_capacity(n);
    for (k, (sx, level)) in SCALES.into_iter().enumerate() {
        let sy = level / peak;
        rows.clear();
        responses.clear();
        for _ in 0..repeats {
            for j in 0..D {
                let row = xx[j].map(|v| sx * v);
                rows.extend([row, row.map(|x| -x)]);
                responses.extend([sy * y[j], -sy * y[j]]);
            }
        }
        let (w, _) =
            regress::fit(&rows, &responses, &weights, [0.; D], n).expect("Makoto affine fit");
        for j in 0..D {
            let v = w[j] * sx / (sy * scale[j]);
            check(k, j, v);
            result[j] += v / 3.;
        }
    }
    for (j, &v) in result.iter().enumerate() {
        check(3, j, v);
    }
    audit.fits += 1;
    audit.coefficients += D;
    AUDIT.with(|a| a.set(audit));
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stabilized_fit_matches_correlated_ridge_and_rescaling() {
        take();
        let x = [[3., 1.], [0., 4.]];
        let y = [6., -2.];
        let b = ridge(x, y, [1., 1.]);
        // inverse of [[4,1],[1,5]] has determinant denominator 19
        assert!((b[0] - 32. / 19.).abs() < 1e-4 && (b[1] + 14. / 19.).abs() < 1e-4);
        let c = ridge([[300., 10.], [0., 4.]], [60., -2.], [100., 1.]);
        assert!((c[0] * 10. - b[0]).abs() < 1e-7 && (c[1] - b[1]).abs() < 1e-7);
        let a = take();
        assert_eq!((a.fits, a.coefficients), (2, 4));
        assert_eq!(take().fits, 0);
    }
    #[test]
    fn empty_signal_and_small_ridge() {
        assert_eq!(ridge([[0.]], [0.], [0.01]), [0.]);
        assert!((ridge([[0.02]], [-0.003], [0.01])[0] + 0.1).abs() < 1e-5);
    }
}
