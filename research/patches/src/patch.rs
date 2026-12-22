//! One patch: a Gaussian footprint on a tangent plane, a quadratic graph over
//! that plane, and Gaussian scatter across it.
//!
//! In local coordinates (u, v, w) the density is
//! `N(u; 0, a²) N(v; 0, b²) N(w - f(u,v); 0, s²)`. Subtracting f(u,v) is a
//! shear with unit Jacobian, so the density integrates to one for any f.

use crate::linalg::{add, dot, eigen, moments, scale, sub, M3, V3};
use crate::regress;
use serde::{Deserialize, Serialize};

pub type Coefficients = [f64; 6];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Blob,
    Flat,
    Curved,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Patch {
    pub weight: f64,
    /// Effective number of observations.
    pub n: f64,
    pub origin: V3,
    /// Unit rows u (longest), v and the normal.
    pub axes: M3,
    /// Height f = c0 + c1 u + c2 v + c3 u² + c4 uv + c5 v².
    pub coef: Coefficients,
    /// Standard deviations along u and v.
    pub spread: [f64; 2],
    /// Standard deviation across the surface.
    pub sigma: f64,
}

/// Per-observation location covariance. `None` means exact locations.
pub type Noise<'a> = Option<&'a [M3]>;

#[derive(Clone, Copy, Debug)]
pub struct Limits {
    pub sigma: f64,
    pub spread: f64,
    /// Pseudo-observations at one standard deviation voting for no bending,
    /// or for the bending of the parent surface when one is supplied.
    pub ridge: f64,
    /// Rows resampled for each Makoto fit.
    pub rows: usize,
}

fn quadratic(m: &M3, a: V3) -> f64 {
    (0..3)
        .map(|i| (0..3).map(|j| a[i] * m[i][j] * a[j]).sum::<f64>())
        .sum()
}

impl Patch {
    pub fn local(&self, x: V3) -> V3 {
        let d = sub(x, self.origin);
        self.axes.map(|a| dot(a, d))
    }
    pub fn world(&self, [u, v, w]: V3) -> V3 {
        let [a, b, n] = self.axes;
        add(self.origin, add(scale(a, u), add(scale(b, v), scale(n, w))))
    }
    pub fn height(&self, u: f64, v: f64) -> f64 {
        let [a, b, c, d, e, f] = self.coef;
        a + u * (b + d * u + e * v) + v * (c + f * v)
    }
    pub fn slope(&self, u: f64, v: f64) -> [f64; 2] {
        let [_, b, c, d, e, f] = self.coef;
        [b + 2. * d * u + e * v, c + e * u + 2. * f * v]
    }
    pub fn surface(&self, u: f64, v: f64) -> V3 {
        self.world([u, v, self.height(u, v)])
    }
    /// Unnormalized world-frame gradient of w - f(u,v).
    pub fn gradient(&self, u: f64, v: f64) -> V3 {
        let [p, q] = self.slope(u, v);
        let [a, b, n] = self.axes;
        sub(n, add(scale(a, p), scale(b, q)))
    }
    pub fn normal(&self, u: f64, v: f64) -> V3 {
        let g = self.gradient(u, v);
        scale(g, 1. / dot(g, g).sqrt())
    }
    /// Height residual, zero on the surface.
    pub fn residual(&self, x: V3) -> f64 {
        let [u, v, w] = self.local(x);
        w - self.height(u, v)
    }
    /// First-order distance to the unbounded surface.
    pub fn distance(&self, x: V3) -> f64 {
        let [u, v, w] = self.local(x);
        let g = self.gradient(u, v);
        (w - self.height(u, v)).abs() / dot(g, g).sqrt()
    }
    /// Footprint radius in standard deviations.
    pub fn reach(&self, u: f64, v: f64) -> f64 {
        (u / self.spread[0]).hypot(v / self.spread[1])
    }
    /// Signed principal curvatures, larger absolute value first.
    pub fn curvatures(&self, u: f64, v: f64) -> [f64; 2] {
        let [p, q] = self.slope(u, v);
        let [_, _, _, d, e, f] = self.coef;
        let g = 1. + p * p + q * q;
        let mean = ((1. + q * q) * d - p * q * e + (1. + p * p) * f) / (g * g.sqrt());
        let gauss = (4. * d * f - e * e) / (g * g);
        let root = (mean * mean - gauss).max(0.).sqrt();
        if mean >= 0. {
            [mean + root, mean - root]
        } else {
            [mean - root, mean + root]
        }
    }

    pub fn log_density(&self, x: V3, noise: Option<&M3>) -> f64 {
        let [u, v, w] = self.local(x);
        let [mut a, mut b] = self.spread.map(|s| s * s);
        let mut s = self.sigma * self.sigma;
        if let Some(m) = noise {
            a += quadratic(m, self.axes[0]);
            b += quadratic(m, self.axes[1]);
            s += quadratic(m, self.gradient(u, v));
        }
        let r = w - self.height(u, v);
        const LOG_TAU: f64 = 1.837_877_066_409_345_3;
        -0.5 * (u * u / a + v * v / b + r * r / s + (a * b * s).ln()) - 1.5 * LOG_TAU
    }

    /// The parent surface as a quadratic over this patch's plane, if it is a
    /// single-valued graph there. Solves for heights on a grid, then fits.
    fn expand(&self, parent: &Patch) -> Option<Coefficients> {
        let (mut x, mut y) = (vec![], vec![]);
        for i in -2..=2 {
            for j in -2..=2 {
                let (s, t) = (0.75 * f64::from(i), 0.75 * f64::from(j));
                let (u, v) = (s * self.spread[0], t * self.spread[1]);
                let mut w = 0.;
                for _ in 0..25 {
                    let p = self.world([u, v, w]);
                    let [pu, pv, _] = parent.local(p);
                    let rate = dot(parent.gradient(pu, pv), self.axes[2]);
                    if rate.abs() < 0.35 {
                        return None;
                    }
                    w -= (parent.residual(p) / rate).clamp(-100., 100.);
                }
                if parent.residual(self.world([u, v, w])).abs() > 0.1 || w.abs() > 1500. {
                    return None;
                }
                x.push([s, t, s * s, s * t, t * t]);
                y.push(w);
            }
        }
        let (c, b) = regress::fit(&x, &y, &[1.; 25], [0.; 5], 100).ok()?;
        Some(self.unscale(c, b))
    }

    // From coefficients on u/a, v/b to coefficients on u, v.
    fn unscale(&self, c: [f64; 5], b: f64) -> Coefficients {
        let [s, t] = self.spread;
        [
            b,
            c[0] / s,
            c[1] / t,
            c[2] / (s * s),
            c[3] / (s * t),
            c[4] / (t * t),
        ]
    }

    /// Weighted maximum likelihood fit of one patch.
    pub fn fit(
        shape: Shape,
        points: &[V3],
        weights: &[f64],
        noise: Noise,
        limits: Limits,
        parent: Option<&Patch>,
    ) -> Option<Patch> {
        let (n, origin, mut cov) = moments(points, weights)?;
        let total = n;
        if let Some(noise) = noise {
            // Deconvolve the average location error before finding axes.
            for i in 0..3 {
                for j in 0..3 {
                    let m = noise.iter().zip(weights).map(|(m, w)| w * m[i][j]);
                    cov[i][j] -= m.sum::<f64>() / total;
                }
            }
        }
        let floor = |v: f64, f: f64| v.max(f * f).sqrt();
        if shape == Shape::Blob {
            let s = floor((cov[0][0] + cov[1][1] + cov[2][2]) / 3., limits.sigma);
            return Some(Patch {
                weight: 0.,
                n,
                origin,
                axes: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
                coef: [0.; 6],
                spread: [s, s],
                sigma: s,
            });
        }
        let (values, mut axes) = eigen(cov);
        // Resolve the sign so repeated fits return the same frame.
        for a in &mut axes {
            let lead = (0..3).max_by(|&i, &j| a[i].abs().total_cmp(&a[j].abs()))?;
            if a[lead] < 0. {
                *a = scale(*a, -1.);
            }
        }
        let mut patch = Patch {
            weight: 0.,
            n,
            origin,
            axes,
            coef: [0.; 6],
            spread: [
                floor(values[0], limits.spread),
                floor(values[1], limits.spread),
            ],
            sigma: floor(values[2], limits.sigma),
        };
        if shape == Shape::Flat || n < 12. {
            return Some(patch);
        }
        let prior = parent.and_then(|p| patch.expand(p)).unwrap_or([0.; 6]);
        let ridge = if prior == [0.; 6] {
            limits.ridge
        } else {
            3. * limits.ridge
        };
        let guide = Patch {
            coef: prior,
            ..patch.clone()
        };
        let [a, b] = patch.spread;
        let (mut x, mut y, mut w) = (vec![], vec![], vec![]);
        for (i, (p, &k)) in points.iter().zip(weights).enumerate() {
            if k <= 1e-6 {
                continue;
            }
            let [u, v, h] = patch.local(*p);
            let (s, t) = (u / a, v / b);
            x.push([s, t, s * s, s * t, t * t]);
            y.push(h - guide.height(u, v));
            // Observations with large cross-surface error carry less weight.
            let error = noise.map_or(0., |m| quadratic(&m[i], patch.axes[2]));
            w.push(k * patch.sigma.powi(2) / (patch.sigma.powi(2) + error));
        }
        let Ok((c, b)) = regress::fit(&x, &y, &w, [0.5, 0.5, ridge, ridge, ridge], limits.rows)
        else {
            return Some(patch);
        };
        let extra = patch.unscale(c, b);
        let flat = patch.clone();
        for i in 0..6 {
            patch.coef[i] = prior[i] + extra[i];
        }
        let mut across = 0.;
        for (i, (p, k)) in points.iter().zip(weights).enumerate() {
            let [u, v, _] = patch.local(*p);
            let error = noise.map_or(0., |m| quadratic(&m[i], patch.gradient(u, v)));
            across += k * (patch.residual(*p).powi(2) - error);
        }
        patch.sigma = floor(across / total, limits.sigma);
        // Keep bending only if it tightens the sheet.
        Some(if patch.sigma <= flat.sigma {
            patch
        } else {
            flat
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linalg::{cross, norm};
    use crate::rng::Rng;

    pub const LIMITS: Limits = Limits {
        sigma: 0.5,
        spread: 1.,
        ridge: 4.,
        rows: 1500,
    };

    fn rotated(p: V3) -> V3 {
        // An arbitrary rigid motion.
        let a = scale([1., 2., 2.], 1. / 3.);
        let b = scale([2., 1., -2.], 1. / 3.);
        let c = cross(a, b);
        add(
            [4000., -900., 2500.],
            add(scale(a, p[0]), add(scale(b, p[1]), scale(c, p[2]))),
        )
    }

    fn bowl(n: usize, noise: f64) -> Vec<V3> {
        let mut rng = Rng::new(9);
        (0..n)
            .map(|_| {
                let (u, v) = (60. * rng.normal(), 30. * rng.normal());
                rotated([u, v, 0.002 * u * u - 0.003 * v * v + noise * rng.normal()])
            })
            .collect()
    }

    #[test]
    fn density_integrates_to_one_for_a_strongly_bent_patch() {
        let p = Patch {
            weight: 1.,
            n: 1.,
            origin: [0.; 3],
            axes: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]],
            coef: [0.3, 0.2, -0.4, 0.5, 0.7, -0.6],
            spread: [1.2, 0.8],
            sigma: 0.5,
        };
        // Integrate along w analytically narrow columns by summation.
        let (h, mut sum) = (0.1, 0.);
        for i in -60..=60 {
            for j in -45..=45 {
                let (u, v) = (h * f64::from(i), h * f64::from(j));
                let base = p.height(u, v);
                for k in -30..=30 {
                    sum += p.log_density([u, v, base + h * f64::from(k)], None).exp();
                }
            }
        }
        assert!((sum * h * h * h - 1.).abs() < 1e-3, "{}", sum * h * h * h);
    }

    #[test]
    fn curved_fit_recovers_a_saddle_in_any_orientation() {
        let points = bowl(4000, 1.);
        let w = vec![1.; points.len()];
        let flat = Patch::fit(Shape::Flat, &points, &w, None, LIMITS, None).unwrap();
        let p = Patch::fit(Shape::Curved, &points, &w, None, LIMITS, None).unwrap();
        assert!(
            p.sigma < 1.2 && flat.sigma > 5.,
            "{} {}",
            p.sigma,
            flat.sigma
        );
        let origin = rotated([0., 0., 0.]);
        let [u, v, _] = p.local(origin);
        let mut k = p.curvatures(u, v);
        k.sort_by(f64::total_cmp);
        // Orientation of the normal is arbitrary, so compare magnitudes.
        let mut size = k.map(f64::abs);
        size.sort_by(f64::total_cmp);
        assert!(
            (size[0] - 0.004).abs() < 4e-4 && (size[1] - 0.006).abs() < 5e-4,
            "{k:?}"
        );
        assert!(k[0] < 0. && k[1] > 0.);
        assert!(p.distance(origin) < 0.5);
        assert!((norm(p.normal(u, v)) - 1.).abs() < 1e-12);
    }

    #[test]
    fn known_location_error_is_removed_from_the_sheet_thickness() {
        let mut rng = Rng::new(2);
        let clean = bowl(6000, 1.);
        let spread = 12.;
        let noisy: Vec<V3> = clean
            .iter()
            .map(|p| p.map(|x| x + spread * rng.normal()))
            .collect();
        let m = [[144., 0., 0.], [0., 144., 0.], [0., 0., 144.]];
        let w = vec![1.; noisy.len()];
        let errors = vec![m; noisy.len()];
        let raw = Patch::fit(Shape::Curved, &noisy, &w, None, LIMITS, None).unwrap();
        let fit = Patch::fit(Shape::Curved, &noisy, &w, Some(&errors), LIMITS, None).unwrap();
        assert!(raw.sigma > 11.5, "{}", raw.sigma);
        assert!(fit.sigma < 5., "{}", fit.sigma);
    }

    #[test]
    fn a_parent_surface_guides_a_sparse_child() {
        let points = bowl(3000, 1.);
        let w = vec![1.; points.len()];
        let parent = Patch::fit(Shape::Curved, &points, &w, None, LIMITS, None).unwrap();
        let few: Vec<V3> = bowl(3000, 9.).into_iter().step_by(200).collect();
        let k = vec![1.; few.len()];
        let strong = Limits {
            ridge: 50.,
            ..LIMITS
        };
        let alone = Patch::fit(Shape::Curved, &few, &k, None, strong, None).unwrap();
        let guided = Patch::fit(Shape::Curved, &few, &k, None, strong, Some(&parent)).unwrap();
        let error = |p: &Patch| {
            let d = points.iter().filter(|q| {
                let [u, v, _] = p.local(**q);
                p.reach(u, v) < 1.5
            });
            let e: Vec<f64> = d.map(|q| p.distance(*q)).collect();
            e.iter().sum::<f64>() / e.len() as f64
        };
        assert!(
            error(&guided) < error(&alone),
            "{} {}",
            error(&guided),
            error(&alone)
        );
    }
}
