//! Lifts to many dimensions without learning the features: random waves of
//! the known features, and principal components of the raw past.
use crate::history::PLAIN;
use crate::net::Data;
use curved_patches::rng::Rng;

/// Random waves approximate a smooth Gaussian kernel of the given width as
/// their number grows.
pub struct Waves {
    turn: Vec<Vec<f64>>,
    shift: Vec<f64>,
}
impl Waves {
    pub fn new(inputs: usize, count: usize, width: f64, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        Self {
            turn: (0..count)
                .map(|_| (0..inputs).map(|_| rng.normal() / width).collect())
                .collect(),
            shift: (0..count)
                .map(|_| std::f64::consts::TAU * rng.unit())
                .collect(),
        }
    }
    pub fn of(&self, x: &[f64]) -> Vec<f32> {
        let scale = (2. / self.shift.len() as f64).sqrt();
        self.turn
            .iter()
            .zip(&self.shift)
            .map(|(w, s)| {
                let a: f64 = w.iter().zip(x).map(|(w, x)| w * x).sum();
                (scale * (a + s).cos()) as f32
            })
            .collect()
    }
}

/// A linear log ratio on given columns, fitted with a ridge penalty.
pub struct Linear {
    x: Vec<f64>,
}
/// Rows of columns with their hits and masses.
#[derive(Default, Clone)]
pub struct Matrix {
    pub d: usize,
    pub z: Vec<f32>,
    pub hit: Vec<f32>,
    pub mass: Vec<f32>,
}
impl Matrix {
    pub fn join(parts: &[&Matrix]) -> Self {
        let all = |f: fn(&Matrix) -> &Vec<f32>| parts.iter().flat_map(|p| f(p)).copied().collect();
        Self {
            d: parts[0].d,
            z: all(|p| &p.z),
            hit: all(|p| &p.hit),
            mass: all(|p| &p.mass),
        }
    }
}

impl Linear {
    pub fn logs(&self, t: &Matrix) -> Vec<f64> {
        eta(t, &self.x)
            .into_iter()
            .map(|e| e.clamp(-3., 3.))
            .collect()
    }
}
fn eta(t: &Matrix, x: &[f64]) -> Vec<f64> {
    let w: Vec<f32> = x[1..].iter().map(|v| *v as f32).collect();
    t.z.chunks(t.d)
        .map(|z| x[0] + f64::from(z.iter().zip(&w).fold(0_f32, |s, (a, b)| s + a * b)))
        .collect()
}
/// Loss and slope. Column 0 of the weights is a free constant.
fn loss(t: &Matrix, ridge: f64, x: &[f64]) -> (f64, Vec<f64>) {
    let (mut value, mut g) = (0., vec![0_f32; t.d]);
    let mut first = 0.;
    for (i, e) in eta(t, x).into_iter().enumerate() {
        let r = f64::from(t.mass[i]) * e.min(20.).exp();
        value += r - f64::from(t.hit[i]) * e;
        let s = r - f64::from(t.hit[i]);
        first += s;
        let z = &t.z[i * t.d..(i + 1) * t.d];
        g.iter_mut().zip(z).for_each(|(g, z)| *g += s as f32 * z);
    }
    let mut out = vec![first];
    out.extend(
        g.iter()
            .zip(&x[1..])
            .map(|(g, x)| f64::from(*g) + ridge * x),
    );
    value += 0.5 * ridge * x[1..].iter().map(|v| v * v).sum::<f64>();
    (value, out)
}

/// Limited-memory quasi-Newton descent.
pub fn linear(t: &Matrix, ridge: f64, from: Option<&Linear>) -> Linear {
    let mut x = from.map_or_else(|| vec![0.; t.d + 1], |l| l.x.clone());
    let (mut value, mut g) = loss(t, ridge, &x);
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
    let mut seen: Vec<(Vec<f64>, Vec<f64>, f64)> = vec![];
    for _ in 0..150 {
        let mut q = g.clone();
        let mut taken = vec![];
        for (s, y, r) in seen.iter().rev() {
            let a = r * dot(s, &q);
            q.iter_mut().zip(y).for_each(|(q, y)| *q -= a * y);
            taken.push(a);
        }
        let scale = seen
            .last()
            .map_or(1. / dot(&g, &g).sqrt().max(1e-9), |(_, y, r)| {
                1. / (r * dot(y, y))
            });
        q.iter_mut().for_each(|q| *q *= scale);
        for ((s, y, r), a) in seen.iter().zip(taken.iter().rev()) {
            let b = r * dot(y, &q);
            q.iter_mut().zip(s).for_each(|(q, s)| *q += (a - b) * s);
        }
        let slope = -dot(&q, &g);
        let (mut k, mut moved) = (1., None);
        while k > 1e-6 {
            let y: Vec<f64> = x.iter().zip(&q).map(|(x, q)| x - k * q).collect();
            let (v, w) = loss(t, ridge, &y);
            if v <= value + 1e-4 * k * slope {
                moved = Some((y, v, w));
                break;
            }
            k *= 0.3;
        }
        let Some((y, v, w)) = moved else { break };
        let s: Vec<f64> = y.iter().zip(&x).map(|(a, b)| a - b).collect();
        let u: Vec<f64> = w.iter().zip(&g).map(|(a, b)| a - b).collect();
        let su = dot(&s, &u);
        if su > 1e-12 {
            seen.push((s, u, 1. / su));
            if seen.len() > 12 {
                seen.remove(0);
            }
        }
        let gain = value - v;
        (x, value, g) = (y, v, w);
        if gain < 0.02 {
            break;
        }
    }
    Linear { x }
}

/// The last part decides the penalty, then joins the fit.
pub fn tuned(parts: &[&Matrix], ridges: &[f64]) -> Linear {
    let (check, early) = parts.split_last().expect("two or more windows");
    let first = Matrix::join(early);
    let (mut best, mut last) = ((f64::NEG_INFINITY, ridges[0]), None);
    for &r in ridges {
        let l = linear(&first, r, last.as_ref());
        let v: f64 = l
            .logs(check)
            .iter()
            .enumerate()
            .map(|(i, e)| f64::from(check.hit[i]) * e - f64::from(check.mass[i]) * e.exp())
            .sum();
        if v > best.0 {
            best = (v, r);
        }
        last = Some(l);
    }
    linear(&Matrix::join(parts), best.1, last.as_ref())
}

/// Leading directions of ln(1 + count) over distance, age and size.
pub struct Components {
    mean: Vec<f64>,
    axes: Vec<Vec<f64>>,
}
fn flat(t: &Data, i: usize) -> Vec<f64> {
    let mut v = vec![0.; PLAIN];
    for &(b, n) in &t.bins[t.from[i] as usize..t.from[i + 1] as usize] {
        v[b as usize / 2] += f64::from(n);
    }
    v.iter_mut().for_each(|v| *v = v.ln_1p());
    v
}
impl Components {
    pub fn new(train: &[&Data], k: usize, seed: u64) -> Self {
        let n: usize = train.iter().map(|t| t.len()).sum();
        let step = 1 + n / 20_000;
        let rows: Vec<Vec<f64>> = train
            .iter()
            .flat_map(|t| (0..t.len()).step_by(step).map(|i| flat(t, i)))
            .collect();
        let mut mean = vec![0.; PLAIN];
        for r in &rows {
            mean.iter_mut()
                .zip(r)
                .for_each(|(m, v)| *m += v / rows.len() as f64);
        }
        let mut rng = Rng::new(seed);
        let mut axes: Vec<Vec<f64>> = (0..k)
            .map(|_| (0..PLAIN).map(|_| rng.normal()).collect())
            .collect();
        // Repeated multiplication by the covariance, kept orthonormal.
        for _ in 0..25 {
            let mut next = vec![vec![0.; PLAIN]; k];
            for r in &rows {
                let c: Vec<f64> = r.iter().zip(&mean).map(|(v, m)| v - m).collect();
                for (a, o) in axes.iter().zip(&mut next) {
                    let s: f64 = a.iter().zip(&c).map(|(a, c)| a * c).sum();
                    o.iter_mut().zip(&c).for_each(|(o, c)| *o += s * c);
                }
            }
            for i in 0..k {
                for j in 0..i {
                    let s: f64 = next[i].iter().zip(&next[j]).map(|(a, b)| a * b).sum();
                    let other = next[j].clone();
                    next[i].iter_mut().zip(other).for_each(|(a, b)| *a -= s * b);
                }
                let n = next[i].iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-12);
                next[i].iter_mut().for_each(|v| *v /= n);
            }
            axes = next;
        }
        Self { mean, axes }
    }
    pub fn of(&self, t: &Data, i: usize) -> Vec<f64> {
        let v = flat(t, i);
        self.axes
            .iter()
            .map(|a| {
                a.iter()
                    .zip(v.iter().zip(&self.mean))
                    .map(|(a, (v, m))| a * (v - m))
                    .sum()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lift_fits_a_curve_that_a_plane_misses() {
        let mut rng = Rng::new(1);
        let waves = Waves::new(2, 200, 1.5, 3);
        let mut make = |n: usize| {
            let (mut plane, mut high) = (
                Matrix {
                    d: 2,
                    ..Default::default()
                },
                Matrix {
                    d: 200,
                    ..Default::default()
                },
            );
            for _ in 0..n {
                let x = [rng.normal(), rng.normal()];
                let r = 0.4 + 1.2 * (x[0] * x[1]).max(0.);
                let hit = f32::from(u8::from(rng.unit() < 0.1 * r));
                plane.z.extend(x.map(|v| v as f32));
                high.z.extend(waves.of(&x));
                for m in [&mut plane, &mut high] {
                    m.hit.push(hit);
                    m.mass.push(0.1);
                }
            }
            [plane, high]
        };
        let sets = [make(20_000), make(20_000), make(20_000)];
        let gain = |k: usize| {
            let l = tuned(&[&sets[0][k], &sets[1][k]], &[100., 10., 1.]);
            let t = &sets[2][k];
            let v: f64 = l
                .logs(t)
                .iter()
                .enumerate()
                .map(|(i, e)| f64::from(t.hit[i]) * e - f64::from(t.mass[i]) * (e.exp() - 1.))
                .sum();
            v / f64::from(t.hit.iter().sum::<f32>())
        };
        assert!(gain(1) > gain(0) + 0.1, "{} {}", gain(1), gain(0));
    }
}
