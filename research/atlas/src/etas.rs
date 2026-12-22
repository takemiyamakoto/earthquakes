//! Epidemic-type aftershock sequences with optional geometric terms.
//!
//! rate(t, x) = mu * u(x) * tilt(x) + sum over past events i of
//!   K_i * g(t - t_i) * f(distance; m_i),  K_i = K exp(a (m_i - M0) + eta . s_i)
//!
//! `u` integrates to one over the globe and comes from history before each
//! window. g is a normalized Omori law and f a normalized power law whose
//! scale grows with magnitude. All events before time t may trigger.
use crate::data::Quake;
use crate::geo::arc;
use curved_patches::parallel;

pub const M0: f64 = 5.;
pub const BASE: usize = 8;
/// Background tilts for support, curvature and crossing, then triggering
/// tilts for curvature and crossing at the parent event.
pub const TILTS: usize = 5;

struct Pair {
    parent: u32,
    dt: f32,
    r2: f32,
}

pub struct Problem {
    start: f64,
    end: f64,
    targets: Vec<(usize, usize, usize)>,
    pairs: Vec<Pair>,
    parents: Vec<(f64, f64, f64)>,
    parent_cell: Vec<usize>,
    /// Background probability per cell and sheet covariates per cell.
    pub share: Vec<f64>,
    pub sheets: [Vec<f64>; 3],
    area: f64,
}

fn cutoff(m: f64) -> f64 {
    100. + 4. * 10_f64.powf(0.5 * m - 1.8)
}

impl Problem {
    pub fn new(
        events: &[Quake],
        cells: &[usize],
        start: f64,
        end: f64,
        share: Vec<f64>,
        sheets: [Vec<f64>; 3],
        area: f64,
    ) -> Self {
        let first = events.partition_point(|e| e.time < start);
        let last = events.partition_point(|e| e.time < end);
        let ids: Vec<usize> = (first..last).collect();
        let found = parallel::map(&ids, |&j| {
            let e = &events[j];
            let mut v = vec![];
            for i in (0..j).rev() {
                let p = &events[i];
                let dt = e.time - p.time;
                if dt > 3650. {
                    break;
                }
                // A quick latitude screen before the trigonometry.
                let cut = cutoff(p.mag);
                if (e.lat - p.lat).abs() * 111.2 > cut {
                    continue;
                }
                let r = arc(e.unit, p.unit);
                if r < cut && dt > 0. {
                    v.push(Pair {
                        parent: i as u32,
                        dt: dt as f32,
                        r2: (r * r) as f32,
                    });
                }
            }
            v
        });
        let (mut pairs, mut targets) = (vec![], vec![]);
        for (j, v) in ids.into_iter().zip(found) {
            targets.push((cells[j], pairs.len(), pairs.len() + v.len()));
            pairs.extend(v);
        }
        Self {
            start,
            end,
            targets,
            pairs,
            parents: events[..last]
                .iter()
                .map(|e| (e.time, e.mag, cutoff(e.mag)))
                .collect(),
            parent_cell: cells[..last].to_vec(),
            share,
            sheets,
            area,
        }
    }
    pub fn len(&self) -> usize {
        self.targets.len()
    }
    pub fn pairs(&self) -> usize {
        self.pairs.len()
    }

    /// Log rate at each target, and the expected number of targets.
    pub fn rates(&self, x: &[f64]) -> (Vec<f64>, f64) {
        let (mu, k, a) = (x[0].exp(), x[1].exp(), x[2]);
        let (c, p1) = (x[3].exp(), x[4].exp());
        let (d2, gamma, q1) = ((2. * x[5]).exp(), x[6], x[7].exp());
        let tilt = &x[BASE..];
        let lift: Option<Vec<f64>> = (tilt[..3] != [0.; 3]).then(|| {
            let raw: Vec<f64> = (0..self.share.len())
                .map(|i| {
                    self.share[i]
                        * (0..3)
                            .map(|s| tilt[s] * self.sheets[s][i])
                            .sum::<f64>()
                            .exp()
                })
                .collect();
            let total: f64 = raw.iter().sum();
            raw.into_iter().map(|v| v / total).collect()
        });
        let share = lift.as_ref().unwrap_or(&self.share);
        // Productivity and spatial scale of each parent.
        let first = self.parents.partition_point(|p| p.0 < self.start - 3650.);
        let made: Vec<(f64, f64, f64)> = self
            .parents
            .iter()
            .zip(&self.parent_cell)
            .enumerate()
            .map(|(i, (&(t, m, cut), &cell))| {
                if i < first {
                    return (0., 1., 0.);
                }
                let extra = tilt[3] * self.sheets[1][cell] + tilt[4] * self.sheets[2][cell];
                let size = d2 * (gamma * (m - M0)).exp();
                let own = k * (a * (m - M0) + extra).exp();
                // Direct offspring expected inside this window and cutoff.
                let omori = |s: f64| {
                    if s <= 0. {
                        0.
                    } else {
                        1. - (1. + s / c).powf(-p1)
                    }
                };
                let time = omori(self.end - t) - omori(self.start - t);
                let place = 1. - (1. + cut * cut / size).powf(-q1);
                (own, size, own * time * place)
            })
            .collect();
        let expected = mu * (self.end - self.start) + made.iter().map(|m| m.2).sum::<f64>();
        let front = p1 / c * q1 / std::f64::consts::PI;
        let chunks: Vec<usize> = (0..self.targets.len()).step_by(128).collect();
        let logs = parallel::map(&chunks, |&s| {
            self.targets[s..(s + 128).min(self.targets.len())]
                .iter()
                .map(|&(cell, a, b)| {
                    let mut rate = mu * share[cell] / self.area;
                    for q in &self.pairs[a..b] {
                        let (own, size, _) = made[q.parent as usize];
                        if own == 0. {
                            continue;
                        }
                        let time = -(p1 + 1.) * (f64::from(q.dt) / c).ln_1p();
                        let place = -(q1 + 1.) * (f64::from(q.r2) / size).ln_1p();
                        rate += front * own / size * (time + place).exp();
                    }
                    rate.max(1e-300).ln()
                })
                .collect::<Vec<_>>()
        });
        (logs.concat(), expected)
    }

    fn cost(&self, x: &[f64]) -> f64 {
        let (logs, expected) = self.rates(x);
        let prior: f64 = x[BASE..].iter().map(|v| 0.5 * v * v).sum::<f64>()
            // Weak priors keep the kernel exponents in a physical range.
            + 0.5 * ((x[4] + 1.6) / 0.7).powi(2) + 0.5 * ((x[7] + 0.5) / 0.5).powi(2) + 0.5 * ((x[3] + 4.) / 1.5).powi(2);
        let value = expected - logs.iter().sum::<f64>() + prior;
        if value.is_finite() {
            value
        } else {
            1e30
        }
    }

    /// Quasi-Newton search over the parameters listed in `free`.
    pub fn fit(&self, start: &[f64], free: &[usize]) -> Vec<f64> {
        let d = free.len();
        let mut x = start.to_vec();
        let mut value = self.cost(&x);
        let mut h = vec![vec![0.; d]; d];
        let grad = |x: &[f64]| -> Vec<f64> {
            parallel::map(free, |&i| {
                let e = 1e-4;
                let (mut a, mut b) = (x.to_vec(), x.to_vec());
                a[i] += e;
                b[i] -= e;
                (self.cost(&a) - self.cost(&b)) / (2. * e)
            })
        };
        let reset = |h: &mut Vec<Vec<f64>>, g: &[f64]| {
            let n = g.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-9);
            for i in 0..d {
                for j in 0..d {
                    h[i][j] = if i == j { 0.2 / n } else { 0. };
                }
            }
        };
        let mut g = grad(&x);
        reset(&mut h, &g);
        let mut fresh = true;
        for _ in 0..80 {
            let mut step: Vec<f64> = (0..d)
                .map(|i| -(0..d).map(|j| h[i][j] * g[j]).sum::<f64>())
                .collect();
            let size = step.iter().map(|s| s.abs()).fold(0., f64::max);
            if size > 0.7 {
                step.iter_mut().for_each(|s| *s *= 0.7 / size);
            }
            let slope: f64 = step.iter().zip(&g).map(|(a, b)| a * b).sum();
            let mut k = 1.;
            let mut moved = None;
            while k > 1e-5 {
                let mut y = x.clone();
                free.iter().zip(&step).for_each(|(&i, s)| y[i] += k * s);
                let v = self.cost(&y);
                if v < value + 1e-4 * k * slope {
                    moved = Some((v, y));
                    break;
                }
                k *= 0.4;
            }
            let Some((v, y)) = moved else {
                if fresh {
                    break;
                }
                reset(&mut h, &g);
                fresh = true;
                continue;
            };
            let next = grad(&y);
            let s: Vec<f64> = free.iter().map(|&i| y[i] - x[i]).collect();
            let q: Vec<f64> = next.iter().zip(&g).map(|(a, b)| a - b).collect();
            let sq: f64 = s.iter().zip(&q).map(|(a, b)| a * b).sum();
            if sq > 1e-10 {
                let hq: Vec<f64> = (0..d)
                    .map(|i| (0..d).map(|j| h[i][j] * q[j]).sum())
                    .collect();
                let qhq: f64 = q.iter().zip(&hq).map(|(a, b)| a * b).sum();
                for i in 0..d {
                    for j in 0..d {
                        h[i][j] +=
                            (1. + qhq / sq) * s[i] * s[j] / sq - (hq[i] * s[j] + s[i] * hq[j]) / sq;
                    }
                }
                fresh = false;
            }
            let gain = value - v;
            (x, value, g) = (y, v, next);
            if gain < 0.01 {
                break;
            }
        }
        x
    }
}

/// Reasonable starting values for M5 and above.
pub fn initial(per_day: f64) -> Vec<f64> {
    let mut x = vec![
        (0.5 * per_day).ln(),
        (0.1_f64).ln(),
        1.8,
        (0.02_f64).ln(),
        (0.2_f64).ln(),
        (12_f64).ln(),
        1.1,
        (0.6_f64).ln(),
    ];
    x.extend([0.; TILTS]);
    x
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{ecef, offset, unit};
    use curved_patches::rng::Rng;

    fn quake(time: f64, lat: f64, lon: f64, mag: f64) -> Quake {
        Quake {
            id: String::new(),
            time,
            lat,
            lon,
            depth: 10.,
            mag,
            unit: unit(lat, lon),
            at: ecef(lat, lon, 10.),
        }
    }

    // Branching simulation on two equal cells, west and east of Greenwich.
    fn simulate(seed: u64) -> (Vec<Quake>, Vec<usize>) {
        let mut r = Rng::new(seed);
        let days = 3000.;
        let mut all: Vec<Quake> = vec![];
        let mag = |r: &mut Rng| 5. - (1. - r.unit()).log10().max(-3.);
        let mut t = 0.;
        loop {
            t += -(1. - r.unit()).ln() / 0.5;
            if t > days {
                break;
            }
            let east = r.unit() < 0.75;
            let m = mag(&mut r);
            // Uniform by area over the chosen hemisphere, as the model assumes.
            let lat = (2. * r.unit() - 1.).asin().to_degrees();
            all.push(quake(
                t,
                lat,
                if east { 90. } else { -90. } + 179.9 * (r.unit() - 0.5),
                m,
            ));
        }
        let mut k = 0;
        while k < all.len() {
            let p = all[k].clone();
            let mean = 0.25 * (1.2 * (p.mag - 5.)).exp();
            let mut left = -(1. - r.unit()).ln();
            while left < mean {
                let dt = 0.05 * ((1. - r.unit()).powf(-1. / 0.3) - 1.);
                let d = 10.
                    * (0.5 * (p.mag - 5.)).exp()
                    * ((1. - r.unit()).powf(-1. / 0.9) - 1.).sqrt();
                let a = std::f64::consts::TAU * r.unit();
                if p.time + dt < days && d < cutoff(p.mag) {
                    let [lat, lon] = offset(p.lat, p.lon, d * a.cos(), d * a.sin());
                    let m = mag(&mut r);
                    all.push(quake(p.time + dt, lat, lon, m));
                }
                left += -(1. - r.unit()).ln();
            }
            k += 1;
        }
        all.sort_by(|a, b| a.time.total_cmp(&b.time));
        let cells = all.iter().map(|e| usize::from(e.lon > 0.)).collect();
        (all, cells)
    }

    #[test]
    fn simulated_sequences_return_their_branching_and_background_parameters() {
        let (events, cells) = simulate(4);
        let area = 2. * std::f64::consts::PI * 6371_f64.powi(2);
        // East carries three quarters of the background but the share says half.
        let p = Problem::new(
            &events,
            &cells,
            0.,
            3000.,
            vec![0.5, 0.5],
            [vec![0., 1.], vec![0.; 2], vec![0.; 2]],
            area,
        );
        let base: Vec<usize> = (0..BASE).collect();
        let x = p.fit(&initial(0.8), &base);
        assert!((x[0].exp() - 0.5).abs() < 0.08, "background {}", x[0].exp());
        assert!((x[2] - 1.2).abs() < 0.35, "magnitude scaling {}", x[2]);
        let expected = p.rates(&x).1;
        assert!(
            (expected / events.len() as f64 - 1.).abs() < 0.02,
            "{expected}"
        );
        let tilted = p.fit(&x, &[0, 1, BASE]);
        assert!(
            (tilted[BASE] - 3_f64.ln()).abs() < 0.25,
            "tilt {}",
            tilted[BASE]
        );
        // A constant geometry covariate cannot change a normalized background.
        let (a, _) = p.rates(&x);
        let mut same = x.clone();
        same[BASE + 1] = 3.;
        assert!(p
            .rates(&same)
            .0
            .iter()
            .zip(&a)
            .all(|(p, q)| (p - q).abs() < 1e-9));
    }
}
