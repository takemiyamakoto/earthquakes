//! ETAS as a forecast issued ahead of time.
//!
//! The rate for the next `h` days uses only earthquakes before the issue:
//!
//!   rate(x) = mu u(x) + sum over past i of K_i F(r; m_i) [G(T+h-t_i) - G(T-t_i)] / h
//!
//! Aftershocks of events inside the window are missing from the sum. The fit
//! uses the same windows, so its parameters absorb their average effect.
use crate::data::Quake;
use crate::geo::{arc, offset};
use crate::grid::Grid;
use curved_patches::{parallel, rng::Rng};

pub const M0: f64 = 5.;
pub const MEMORY: f64 = 3650.;
pub const PARAMETERS: [&str; 8] = [
    "ln background per day",
    "ln productivity",
    "magnitude exponent",
    "ln c days",
    "ln (p-1)",
    "ln d km",
    "distance exponent",
    "ln (q-1)",
];
pub type Params = [f64; 8];
const START: Params = [0.8, 0.2, 1.25, -5., -4., 2.3, 0.95, 0.];

/// Farthest distance at which an event may trigger, as in the published fits.
pub fn cutoff(m: f64) -> f64 {
    100. + 4. * 10_f64.powf(0.5 * m - 1.8)
}

/// Parameters in natural units.
#[derive(Clone, Copy)]
pub struct Etas {
    pub mu: f64,
    k: f64,
    a: f64,
    c: f64,
    p1: f64,
    d2: f64,
    gamma: f64,
    q1: f64,
}

impl Etas {
    pub fn new(x: &Params) -> Self {
        Self {
            mu: x[0].exp(),
            k: x[1].exp(),
            a: x[2],
            c: x[3].exp(),
            p1: x[4].exp(),
            d2: (2. * x[5]).exp(),
            gamma: x[6],
            q1: x[7].exp(),
        }
    }
    pub fn omori(&self, s: f64) -> f64 {
        if s <= 0. {
            0.
        } else {
            -(-self.p1 * (s / self.c).ln_1p()).exp_m1()
        }
    }
    pub fn own(&self, m: f64) -> f64 {
        self.k * (self.a * (m - M0)).exp()
    }
    pub fn size(&self, m: f64) -> f64 {
        self.d2 * (self.gamma * (m - M0)).exp()
    }
    /// Density per square km at squared distance r2.
    pub fn spread(&self, r2: f64, size: f64) -> f64 {
        self.q1 / (std::f64::consts::PI * size) * (1. + r2 / size).powf(-self.q1 - 1.)
    }
    /// Share of offspring inside the cutoff.
    pub fn inside(&self, m: f64) -> f64 {
        1. - (1. + cutoff(m).powi(2) / self.size(m)).powf(-self.q1)
    }
}

/// Issue times start, start + h, ... with windows that never overlap.
#[derive(Clone, Copy, Debug)]
pub struct Span {
    pub start: f64,
    pub end: f64,
    pub days: f64,
}
impl Span {
    pub fn new(start: f64, end: f64, days: f64) -> Self {
        let n = ((end - start) / days).floor();
        Self {
            start,
            end: start + n * days,
            days,
        }
    }
    pub fn issue(&self, time: f64) -> f64 {
        self.start + ((time - self.start) / self.days).floor() * self.days
    }
    /// First issue at or after an event, when it can start to matter.
    fn seen(&self, time: f64) -> f64 {
        if time <= self.start {
            self.start
        } else {
            self.start + ((time - self.start) / self.days).ceil() * self.days
        }
    }
}

struct Pair {
    parent: u32,
    age: f32,
    r2: f32,
}

/// Offspring that event `e` contributes to every window of the span.
fn offspring(q: &Etas, e: &Quake, span: &Span) -> f64 {
    if e.time < span.start - MEMORY || e.time >= span.end {
        return 0.;
    }
    let from = span.seen(e.time);
    q.own(e.mag) * q.inside(e.mag) * (q.omori(span.end - e.time) - q.omori(from - e.time))
}

/// Maximum likelihood over issued windows, with the published weak priors.
pub fn fit(events: &[Quake], cells: &[usize], share: &[f64], area: f64, span: Span) -> Params {
    let first = events.partition_point(|e| e.time < span.start);
    let last = events.partition_point(|e| e.time < span.end);
    let ids: Vec<usize> = (first..last).collect();
    let found = parallel::map(&ids, |&j| {
        let e = &events[j];
        let issue = span.issue(e.time);
        let mut v = vec![];
        for i in (0..j).rev() {
            let p = &events[i];
            if p.time >= issue {
                continue;
            }
            if issue - p.time > MEMORY {
                break;
            }
            let cut = cutoff(p.mag);
            if (e.lat - p.lat).abs() * 111.2 > cut {
                continue;
            }
            let r = arc(e.unit, p.unit);
            if r < cut {
                v.push(Pair {
                    parent: i as u32,
                    age: (issue - p.time) as f32,
                    r2: (r * r) as f32,
                });
            }
        }
        v
    });
    let past = &events[..last];
    let cost = |x: &[f64]| -> f64 {
        let x: Params = std::array::from_fn(|i| x[i]);
        let q = Etas::new(&x);
        let made: Vec<(f64, f64)> = past.iter().map(|e| (q.own(e.mag), q.size(e.mag))).collect();
        let mut value = q.mu * (span.end - span.start)
            + past.iter().map(|e| offspring(&q, e, &span)).sum::<f64>();
        for (j, pairs) in ids.iter().zip(&found) {
            let mut rate = q.mu * share[cells[*j]] / area;
            for p in pairs {
                let (own, size) = made[p.parent as usize];
                let age = f64::from(p.age);
                let g = q.omori(age + span.days) - q.omori(age);
                rate += own * g / span.days * q.spread(f64::from(p.r2), size);
            }
            value -= rate.max(1e-300).ln();
        }
        value += 0.5 * ((x[4] + 1.6) / 0.7).powi(2)
            + 0.5 * ((x[7] + 0.5) / 0.5).powi(2)
            + 0.5 * ((x[3] + 4.) / 1.5).powi(2);
        if value.is_finite() {
            value
        } else {
            1e30
        }
    };
    minimize(cost, START)
}

/// Quasi-Newton descent with central differences.
fn minimize(cost: impl Fn(&[f64]) -> f64, start: Params) -> Params {
    const D: usize = 8;
    let grad = |x: &Params| -> Params {
        std::array::from_fn(|i| {
            let (mut a, mut b) = (*x, *x);
            a[i] += 1e-4;
            b[i] -= 1e-4;
            (cost(&a) - cost(&b)) / 2e-4
        })
    };
    let scaled = |g: &Params| {
        let n = g.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-9);
        let mut h = [[0.; D]; D];
        for i in 0..D {
            h[i][i] = 0.2 / n;
        }
        h
    };
    let (mut x, mut value) = (start, cost(&start));
    let mut g = grad(&x);
    let (mut h, mut fresh) = (scaled(&g), true);
    for _ in 0..80 {
        let mut step: Params =
            std::array::from_fn(|i| -(0..D).map(|j| h[i][j] * g[j]).sum::<f64>());
        let most = step.iter().map(|s| s.abs()).fold(0., f64::max);
        if most > 0.7 {
            step.iter_mut().for_each(|s| *s *= 0.7 / most);
        }
        let slope: f64 = step.iter().zip(&g).map(|(a, b)| a * b).sum();
        let mut k = 1.;
        let mut moved = None;
        while k > 1e-5 {
            let y: Params = std::array::from_fn(|i| x[i] + k * step[i]);
            let v = cost(&y);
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
            (h, fresh) = (scaled(&g), true);
            continue;
        };
        let next = grad(&y);
        let s: Params = std::array::from_fn(|i| y[i] - x[i]);
        let q: Params = std::array::from_fn(|i| next[i] - g[i]);
        let sq: f64 = s.iter().zip(&q).map(|(a, b)| a * b).sum();
        if sq > 1e-10 {
            let hq: Params = std::array::from_fn(|i| (0..D).map(|j| h[i][j] * q[j]).sum());
            let qhq: f64 = q.iter().zip(&hq).map(|(a, b)| a * b).sum();
            for i in 0..D {
                for j in 0..D {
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

/// A cell and an issue time.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub cell: usize,
    pub issue: f64,
}

/// Expected events over the span, and `n` simulated ones drawn from exactly
/// the forecast that `rate` describes. They show where ETAS alone would
/// place earthquakes in any space of features.
pub fn simulate(
    q: &Etas,
    grid: &Grid,
    events: &[Quake],
    share: &[f64],
    span: Span,
    n: usize,
    seed: u64,
) -> (f64, Vec<Spot>) {
    let quiet = q.mu * (span.end - span.start);
    let ids: Vec<usize> = (0..events.len())
        .filter(|&i| offspring(q, &events[i], &span) > 0.)
        .collect();
    let running = |v: &mut dyn Iterator<Item = f64>| -> Vec<f64> {
        let mut s = 0.;
        v.map(|x| {
            s += x;
            s
        })
        .collect()
    };
    let parents = running(&mut ids.iter().map(|&i| offspring(q, &events[i], &span)));
    let cells = running(&mut share.iter().copied());
    let total = quiet + parents.last().unwrap_or(&0.);
    let mut rng = Rng::new(seed);
    let pick = |sums: &[f64], u: f64| {
        sums.partition_point(|&s| s <= u * sums[sums.len() - 1])
            .min(sums.len() - 1)
    };
    let out = (0..n)
        .map(|_| {
            if rng.unit() * total < quiet || ids.is_empty() {
                let cell = pick(&cells, rng.unit());
                let issue = span.issue(span.start + rng.unit() * (span.end - span.start - 1e-6));
                return Spot { cell, issue };
            }
            let e = &events[ids[pick(&parents, rng.unit())]];
            let from = q.omori(span.seen(e.time) - e.time);
            let to = q.omori(span.end - e.time);
            let u = from + rng.unit() * (to - from);
            let age = q.c * ((-(-u).ln_1p() / q.p1).exp() - 1.);
            let r2 = q.size(e.mag) * ((1. - rng.unit() * q.inside(e.mag)).powf(-1. / q.q1) - 1.);
            let turn = std::f64::consts::TAU * rng.unit();
            let r = r2.sqrt();
            let [lat, lon] = offset(e.lat, e.lon, r * turn.cos(), r * turn.sin());
            // Rounding can put a time on the wrong side of an edge.
            let time = (e.time + age).clamp(span.seen(e.time), span.end - 1e-6);
            Spot {
                cell: grid.index(lat, lon),
                issue: span.issue(time),
            }
        })
        .collect();
    (total, out)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::geo::{ecef, unit};

    pub(crate) fn quake(time: f64, lat: f64, lon: f64, mag: f64) -> Quake {
        Quake {
            id: String::new(),
            time,
            lat,
            lon,
            depth: 20.,
            mag,
            unit: unit(lat, lon),
            at: ecef(lat, lon, 20.),
        }
    }

    #[test]
    fn windows_only_see_events_before_their_issue() {
        let span = Span::new(100., 200., 7.);
        assert_eq!(
            (span.end, span.issue(107.), span.issue(106.9)),
            (198., 107., 100.)
        );
        assert_eq!(
            (span.seen(99.), span.seen(100.5), span.seen(107.)),
            (100., 107., 107.)
        );
        // An event inside the last window can no longer add anything.
        let q = Etas::new(&START);
        assert_eq!(offspring(&q, &quake(195., 0., 0., 7.), &span), 0.);
        assert!(offspring(&q, &quake(99., 0., 0., 7.), &span) > 0.);
    }

    #[test]
    fn simulated_events_match_the_rate_they_come_from() {
        let grid = Grid::new(320);
        let share = vec![1. / grid.len() as f64; grid.len()];
        let events = vec![quake(90., 10., 179.9, 7.), quake(104.3, -40., 20., 6.)];
        let q = Etas::new(&START);
        let span = Span::new(100., 130., 1.);
        let (total, spots) = simulate(&q, &grid, &events, &share, span, 40_000, 5);
        let near = |lat: f64, lon: f64, m: f64| {
            let p = unit(lat, lon);
            let n = spots
                .iter()
                .filter(|s| {
                    arc(unit(grid.latlon[s.cell][0], grid.latlon[s.cell][1]), p) < cutoff(m)
                })
                .count();
            n as f64 / spots.len() as f64 * total
        };
        for e in &events {
            let own = offspring(&q, e, &span);
            let cap = std::f64::consts::PI * cutoff(e.mag).powi(2);
            let quiet = q.mu * 30. * cap / (4. * std::f64::consts::PI * 6371_f64.powi(2));
            let got = near(e.lat, e.lon, e.mag);
            assert!(
                (got / (own + quiet) - 1.).abs() < 0.1,
                "{got} {own} {quiet}"
            );
        }
        // The second event strikes at 104.3, so only later issues can know it.
        let there = unit(-40., 20.);
        let day = |t: f64| {
            let close = |s: &&Spot| {
                let [lat, lon] = grid.latlon[s.cell];
                s.issue == t && arc(unit(lat, lon), there) < 100.
            };
            spots.iter().filter(close).count()
        };
        assert!(spots.iter().all(|s| (100. ..130.).contains(&s.issue)));
        assert!(
            day(104.) < 5 && day(105.) > 15,
            "{} {}",
            day(104.),
            day(105.)
        );
    }
}
