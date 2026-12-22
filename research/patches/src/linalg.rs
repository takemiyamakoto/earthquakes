//! Small fixed-size linear algebra.

pub type V3 = [f64; 3];
pub type M3 = [V3; 3];

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn scale(a: V3, k: f64) -> V3 {
    a.map(|x| x * k)
}
pub fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}
pub fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

/// Eigenvalues in descending order and matching unit eigenvectors as rows,
/// by cyclic Jacobi rotations. The input must be symmetric.
pub fn eigen(mut a: M3) -> (V3, M3) {
    let mut v = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
    for _ in 0..60 {
        let off = a[0][1].abs() + a[0][2].abs() + a[1][2].abs();
        if off <= 1e-14 * (a[0][0].abs() + a[1][1].abs() + a[2][2].abs()) {
            break;
        }
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            if a[p][q] == 0. {
                continue;
            }
            let theta = (a[q][q] - a[p][p]) / (2. * a[p][q]);
            let t = theta.signum() / (theta.abs() + (theta * theta + 1.).sqrt());
            let t = if theta == 0. { 1. } else { t };
            let c = 1. / (t * t + 1.).sqrt();
            let s = t * c;
            for k in 0..3 {
                let (x, y) = (a[k][p], a[k][q]);
                a[k][p] = c * x - s * y;
                a[k][q] = s * x + c * y;
            }
            for k in 0..3 {
                let (x, y) = (a[p][k], a[q][k]);
                a[p][k] = c * x - s * y;
                a[q][k] = s * x + c * y;
            }
            for row in &mut v {
                let (x, y) = (row[p], row[q]);
                row[p] = c * x - s * y;
                row[q] = s * x + c * y;
            }
        }
    }
    let mut order = [0, 1, 2];
    order.sort_by(|&i, &j| a[j][j].total_cmp(&a[i][i]));
    (
        order.map(|i| a[i][i]),
        order.map(|i| [v[0][i], v[1][i], v[2][i]]),
    )
}

/// Weighted mean and covariance. Returns None without positive weight.
pub fn moments(points: &[V3], weights: &[f64]) -> Option<(f64, V3, M3)> {
    let total: f64 = weights.iter().sum();
    if total <= 0. {
        return None;
    }
    let mut mean = [0.; 3];
    for (p, w) in points.iter().zip(weights) {
        for k in 0..3 {
            mean[k] += w * p[k];
        }
    }
    let mean = scale(mean, 1. / total);
    let mut cov = [[0.; 3]; 3];
    for (p, w) in points.iter().zip(weights) {
        let d = sub(*p, mean);
        for i in 0..3 {
            for j in 0..=i {
                cov[i][j] += w * d[i] * d[j];
            }
        }
    }
    for i in 0..3 {
        for j in 0..=i {
            cov[i][j] /= total;
            cov[j][i] = cov[i][j];
        }
    }
    Some((total, mean, cov))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eigenvectors_diagonalize_a_rotated_covariance() {
        let a = [[4., 1., -0.5], [1., 3., 0.2], [-0.5, 0.2, 1.]];
        let (l, v) = eigen(a);
        assert!(l[0] >= l[1] && l[1] >= l[2]);
        for i in 0..3 {
            let av = [dot(a[0], v[i]), dot(a[1], v[i]), dot(a[2], v[i])];
            for k in 0..3 {
                assert!((av[k] - l[i] * v[i][k]).abs() < 1e-10);
            }
            for j in 0..3 {
                assert!((dot(v[i], v[j]) - f64::from(u8::from(i == j))).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn moments_ignore_zero_weight_points() {
        let p = [[0., 0., 0.], [2., 0., 0.], [900., 9., 9.]];
        let (n, mean, cov) = moments(&p, &[1., 1., 0.]).unwrap();
        assert_eq!((n, mean), (2., [1., 0., 0.]));
        assert_eq!(cov[0][0], 1.);
        assert!(moments(&p, &[0.; 3]).is_none());
    }
}
