//! A tilt: counts times `exp(beta . z)`, where z holds signals on one scale.
//!
//! The coefficients maximize the Poisson likelihood of earlier windows against
//! the physics, with a free level and a normal prior. See docs/sky.md.

/// Spread of the normal prior on each coefficient.
const PRIOR: f64 = 0.1;
/// Values beyond these shares of the training cells are cut off.
const CLIP: [f64; 2] = [0.01, 0.99];

/// Training rows. A drawn cell carries the events the physics expects in all the
/// cells it stands for. An earthquake carries none.
#[derive(Clone, Debug, Default)]
pub struct Data {
    pub width: usize,
    /// Row after row. NaN where a signal has no value.
    pub x: Vec<f64>,
    pub hit: Vec<f64>,
    pub mass: Vec<f64>,
}

/// How one signal is brought to unit spread, learned from training rows alone.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Scale {
    /// Stands in for a missing value.
    pub fill: f64,
    pub low: f64,
    pub high: f64,
    pub mean: f64,
    /// Zero for a signal that never changes, which then says nothing.
    pub spread: f64,
}

/// Mean of the values that exist, weighed by expected events.
pub fn usual(items: impl Iterator<Item = (f64, f64)>) -> f64 {
    let (a, b) = items
        .filter(|v| v.0.is_finite())
        .fold((0., 0.), |s, (v, w)| (s.0 + v * w, s.1 + w));
    if b > 0. {
        a / b
    } else {
        0.
    }
}

impl Scale {
    /// From values and their weights. Missing values take the mean first, then
    /// both ends are cut off, then mean and spread are taken of what results.
    pub fn new(items: impl Iterator<Item = (f64, f64)> + Clone) -> Self {
        let fill = usual(items.clone());
        let mut v: Vec<(f64, f64)> = items
            .filter(|v| v.1 > 0.)
            .map(|(v, w)| (if v.is_nan() { fill } else { v }, w))
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let total: f64 = v.iter().map(|v| v.1).sum();
        // The smallest value with at least this share of the weight at or below.
        let at = |share: f64| {
            let mut sum = 0.;
            v.iter()
                .find(|v| {
                    sum += v.1;
                    sum >= share * total
                })
                .or(v.last())
                .map_or(fill, |v| v.0)
        };
        let [low, high] = CLIP.map(at);
        let of = |f: &dyn Fn(f64) -> f64| {
            v.iter().map(|v| v.1 * f(v.0.clamp(low, high))).sum::<f64>() / total.max(1e-300)
        };
        let mean = of(&|v| v);
        let spread = of(&|v| (v - mean).powi(2)).sqrt();
        Self {
            fill,
            low,
            high,
            mean,
            spread: if spread > 1e-9 * mean.abs().max(1e-9) {
                spread
            } else {
                0.
            },
        }
    }
    pub fn of(&self, v: f64) -> f64 {
        if self.spread == 0. {
            return 0.;
        }
        let v = if v.is_nan() { self.fill } else { v };
        (v.clamp(self.low, self.high) - self.mean) / self.spread
    }
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Tilt {
    pub scales: Vec<Scale>,
    /// Fitted beside the coefficients, and never used in a forecast.
    pub level: f64,
    pub beta: Vec<f64>,
    /// From the curvature of the penalized likelihood, as if every earthquake
    /// came alone. Aftershocks do not, so the truth is wider.
    pub error: Vec<f64>,
    /// Newton steps, and the gain still in reach when they stopped.
    pub steps: usize,
    pub left: f64,
}

/// Lower triangle of a symmetric positive matrix, in place.
fn cholesky(m: &mut [Vec<f64>]) {
    for i in 0..m.len() {
        for j in 0..=i {
            let s: f64 = (0..j).map(|k| m[i][k] * m[j][k]).sum();
            m[i][j] = if i == j {
                (m[i][i] - s).max(1e-300).sqrt()
            } else {
                (m[i][j] - s) / m[j][j]
            };
        }
    }
}
fn solve(l: &[Vec<f64>], b: &[f64]) -> Vec<f64> {
    let mut x = b.to_vec();
    for i in 0..x.len() {
        let s: f64 = (0..i).map(|k| l[i][k] * x[k]).sum();
        x[i] = (x[i] - s) / l[i][i];
    }
    for i in (0..x.len()).rev() {
        let s: f64 = (i + 1..x.len()).map(|k| l[k][i] * x[k]).sum();
        x[i] = (x[i] - s) / l[i][i];
    }
    x
}

impl Tilt {
    pub fn fit(d: &Data) -> Self {
        let n = d.hit.len();
        let scales: Vec<Scale> = (0..d.width)
            .map(|k| Scale::new((0..n).map(|i| (d.x[i * d.width + k], d.mass[i]))))
            .collect();
        // One column of ones for the level, then the signals.
        let p = d.width + 1;
        let mut z = Vec::with_capacity(n * p);
        for row in d.x.chunks_exact(d.width) {
            z.push(1.);
            z.extend(row.iter().zip(&scales).map(|(v, s)| s.of(*v)));
        }
        let ridge = |k: usize| if k == 0 { 0. } else { PRIOR.powi(-2) };
        let mut pull = vec![0.; p];
        for (row, hit) in z.chunks_exact(p).zip(&d.hit).filter(|v| *v.1 > 0.) {
            pull.iter_mut().zip(row).for_each(|(s, v)| *s += hit * v);
        }
        let drawn: Vec<(&[f64], f64)> = z
            .chunks_exact(p)
            .zip(&d.mass)
            .filter(|v| *v.1 > 0.)
            .map(|(r, m)| (r, *m))
            .collect();
        let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
        let value = |x: &[f64]| -> f64 {
            let due: f64 = drawn.iter().map(|(r, m)| m * dot(r, x).exp()).sum();
            let prior: f64 = (0..p).map(|k| 0.5 * ridge(k) * x[k] * x[k]).sum();
            dot(&pull, x) - due - prior
        };
        let total: f64 = drawn.iter().map(|v| v.1).sum();
        let mut x = vec![0.; p];
        x[0] = (pull[0] / total).ln();
        let mut now = value(&x);
        for steps in 1..=100 {
            let mut slope: Vec<f64> = (0..p).map(|k| pull[k] - ridge(k) * x[k]).collect();
            let mut bend = vec![vec![0.; p]; p];
            for (r, m) in &drawn {
                let m = m * dot(r, &x).exp();
                for i in 0..p {
                    let a = m * r[i];
                    slope[i] -= a;
                    for (b, v) in bend[i][..=i].iter_mut().zip(*r) {
                        *b += a * v;
                    }
                }
            }
            for (k, row) in bend.iter_mut().enumerate() {
                row[k] += ridge(k);
            }
            cholesky(&mut bend);
            let step = solve(&bend, &slope);
            let left = 0.5 * dot(&step, &slope);
            if left < 1e-9 {
                let error = |k: usize| {
                    let unit: Vec<f64> = (0..p).map(|j| f64::from(u8::from(j == k))).collect();
                    solve(&bend, &unit)[k].sqrt()
                };
                return Self {
                    level: x[0],
                    beta: x[1..].to_vec(),
                    error: (1..p).map(error).collect(),
                    scales,
                    steps,
                    left,
                };
            }
            let mut size = 1.;
            loop {
                let next: Vec<f64> = x.iter().zip(&step).map(|(x, s)| x + size * s).collect();
                let v = value(&next);
                if v > now - 1e-9 {
                    (x, now) = (next, v);
                    break;
                }
                size /= 2.;
                assert!(size > 1e-9, "a tilt found no way up");
            }
        }
        panic!("a tilt did not converge");
    }

    /// The log of the factor on one row's count, without the level.
    pub fn log(&self, row: &[f64]) -> f64 {
        row.iter()
            .zip(&self.scales)
            .zip(&self.beta)
            .map(|((v, s), b)| b * s.of(*v))
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use curved_patches::rng::Rng;

    /// Drawn cells of uneven mass, and earthquakes that follow `exp(truth . x)`
    /// times a level, for signals of unit spread.
    fn world(n: usize, level: f64, truth: &[f64], seed: u64) -> Data {
        let mut rng = Rng::new(seed);
        let mut out = Data {
            width: truth.len(),
            ..Default::default()
        };
        for _ in 0..n {
            let x: Vec<f64> = truth.iter().map(|_| 2. * rng.unit() - 1.).collect();
            let mass = 0.4 * rng.unit();
            let rate: f64 = x.iter().zip(truth).map(|(x, t)| x * t * 3_f64.sqrt()).sum();
            if rng.unit() < mass * (level + rate).exp() {
                out.x.extend(&x);
                out.hit.push(1.);
                out.mass.push(0.);
            }
            out.x.extend(&x);
            out.hit.push(0.);
            out.mass.push(mass);
        }
        out
    }

    #[test]
    fn a_planted_tilt_is_recovered_within_its_error() {
        let truth = [0.10, -0.05, 0.];
        let d = world(400_000, 0.2, &truth, 5);
        let t = Tilt::fit(&d);
        println!("{t:?}");
        assert!(t.left < 1e-9 && t.steps < 10);
        for (k, want) in truth.iter().enumerate() {
            assert!(t.error[k] < 0.01);
            // The clip and the prior each take off about one part in a hundred.
            assert!((t.beta[k] - want).abs() < 3. * t.error[k], "{k}");
        }
        assert!((t.level - 0.2).abs() < 0.02);
        // The level stays behind.
        assert!(
            t.log(&[t.scales[0].mean, t.scales[1].mean, t.scales[2].mean])
                .abs()
                < 1e-12
        );
        let z = [0.3, 0.3, 0.3];
        let by_hand: f64 = (0..3).map(|k| t.beta[k] * t.scales[k].of(z[k])).sum();
        assert!((t.log(&z) - by_hand).abs() < 1e-12);
    }

    #[test]
    fn nothing_planted_gives_about_zero() {
        for seed in 0..5 {
            let t = Tilt::fit(&world(100_000, 0., &[0., 0.], 20 + seed));
            for k in 0..2 {
                assert!(t.beta[k].abs() < 3.5 * t.error[k], "{t:?}");
            }
        }
    }

    #[test]
    fn the_prior_shrinks_a_tilt_that_few_events_support() {
        // One signal at +1 or -1, 60 events to 40, 50 due on each side.
        let mut d = Data {
            width: 1,
            ..Default::default()
        };
        for (v, hits) in [(1., 60), (-1., 40)] {
            for i in 0..hits + 100 {
                d.x.push(v);
                d.hit.push(f64::from(u8::from(i < hits)));
                d.mass.push(if i < hits { 0. } else { 0.5 });
            }
        }
        let t = Tilt::fit(&d);
        let free = 0.5 * (60_f64 / 40.).ln();
        // By hand: 20 - 100 tanh(b) = 100 b, where the level fits exactly.
        let b = t.beta[0];
        assert!((20. - 100. * b.tanh() - 100. * b).abs() < 1e-3, "{b}");
        assert!(b > 0.4 * free && b < 0.6 * free);
    }

    #[test]
    fn scales_come_from_the_mass_of_drawn_training_rows() {
        // Values 1 to 100 with even mass, one missing, and an earthquake far off.
        let v: Vec<(f64, f64)> = (1..=100)
            .map(|k| (f64::from(k), 2.))
            .chain([(f64::NAN, 2.), (1e6, 0.)])
            .collect();
        let s = Scale::new(v.iter().copied());
        assert_eq!(s.fill, 50.5);
        // One percent of 101 rows is reached at the second value.
        assert_eq!((s.low, s.high), (2., 99.));
        assert!((s.mean - 50.5).abs() < 1e-12);
        assert_eq!(s.of(f64::NAN), (50.5 - s.mean) / s.spread);
        assert_eq!(s.of(1e6), s.of(99.));
        assert_eq!(s.of(-1e6), s.of(2.));
        // Twice the mass at the top moves the mean up.
        let heavy = v
            .iter()
            .map(|&(v, w)| (v, if v > 50. { 2. * w } else { w }));
        assert!(Scale::new(heavy).mean > 55.);
        // A signal that never changes, or never exists, says nothing.
        for v in [3., f64::NAN] {
            let s = Scale::new([(v, 1.), (v, 1.)].into_iter());
            assert_eq!((s.of(3.), s.of(9.), s.of(f64::NAN)), (0., 0., 0.));
        }
    }
}
