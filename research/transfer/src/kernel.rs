//! A joint law of lag and displacement shared by the active and static forecasts.
//! Only the known starting magnitude selects a law at prediction time. No actual
//! follow-up lag, source depth or future start location enters the issued map.
use crate::{
    data::year,
    geo::{arc, offset, unit, R},
    grid::Grid,
    inputs::RINGS,
    Event, ISSUE,
};
use serde_json::{json, Value};
use std::f64::consts::TAU;

const MAG: usize = 5;
const CUTS: [f64; MAG - 1] = [5.2, 5.6, 6., 6.5];
const DAYS: f64 = 30.;
const RADIUS: f64 = 100.;
// Distance ring x elapsed days (through 1, 7, 30 days).
type Joint = [[f64; 3]; 5];

pub struct Kernel {
    pub map: Vec<f64>,
    // Probability of a rapid arrival among displaced reports entering a cell.
    pub rapid: Vec<f32>,
    pub trace: Value,
    first: [Joint; MAG],
}

fn class(mag: f64) -> usize {
    CUTS.partition_point(|&v| v <= mag)
}

fn ring(distance: f64) -> usize {
    let fraction = (distance / (2. * R)).sin() / (RADIUS / (2. * R)).sin();
    ((5. * fraction).floor() as usize).min(4)
}

impl Kernel {
    pub fn active(&self, start_mag: f64) -> ([f64; 100], [f32; 100]) {
        let mut p = [0.; 100];
        let mut rapid = [0.; 100];
        for (r, row) in self.first[class(start_mag)].iter().enumerate() {
            let mass = row.iter().sum::<f64>();
            let range = RINGS[r]..RINGS[r + 1];
            p[range.clone()].fill(mass / range.len() as f64);
            rapid[range].fill((row[0] / mass) as f32);
        }
        (p, rapid)
    }
}

#[derive(Default)]
struct Counts {
    starts: [usize; MAG],
    first: [Joint; MAG],
    later: [Joint; MAG],
}

// Historical targets are already screened with all strictly earlier M4.8+
// observations. Start only after a complete lookback and require all 30 future
// days before issue. Give the latest unmatched start priority, resolving ties
// by catalog order. A subsequent report can contribute once, to a matched
// start, only if no unmatched start could claim it.
fn collect(history: &[Event], end: f64) -> (Counts, Vec<usize>) {
    let mut counts = Counts::default();
    let mut starts = Vec::new();
    let points: Vec<_> = history.iter().map(|e| unit(e.lat, e.lon)).collect();
    let mut matched = vec![false; history.len()];
    let mut begin = 0;
    for (i, e) in history.iter().enumerate() {
        if e.independent {
            if e.time >= year(1990) + DAYS && e.time + DAYS < end {
                counts.starts[class(e.mag)] += 1;
                starts.push(i);
            }
            continue;
        }
        while begin < starts.len() && history[starts[begin]].time < e.time - DAYS {
            begin += 1;
        }
        let mut choice = None;
        for &j in &starts[begin..] {
            let dt = e.time - history[j].time;
            if dt <= 0. {
                continue;
            }
            let d = arc(points[i], points[j]);
            if d <= RADIUS + 1e-8
                && choice.is_none_or(|(k, _, _): (usize, f64, f64)| {
                    (matched[k] && !matched[j])
                        || (matched[k] == matched[j] && history[k].time < history[j].time)
                })
            {
                choice = Some((j, dt, d));
            }
        }
        if let Some((j, dt, d)) = choice {
            let table = if matched[j] {
                &mut counts.later
            } else {
                matched[j] = true;
                &mut counts.first
            };
            let lag = [1., 7.].partition_point(|&cut| cut < dt);
            table[class(history[j].mag)][ring(d)][lag] += 1.;
        }
    }
    (counts, starts)
}

struct Law {
    // Expected number of reports of this kind per quiet start.
    productivity: [f64; MAG],
    joint: [Joint; MAG],
}

fn estimate(raw: &[Joint; MAG], starts: &[usize; MAG]) -> Law {
    let mut pool = [[0.; 3]; 5];
    let totals = raw.map(|table| table.iter().flatten().sum::<f64>());
    let total = totals.iter().sum::<f64>();
    let rate = total / starts.iter().sum::<usize>().max(1) as f64;
    for r in 0..5 {
        for t in 0..3 {
            // One diffuse pseudo-observation in the pooled law, uniform in
            // cap area. Sparse magnitude strata borrow 32 pooled observations.
            let area = (RINGS[r + 1] - RINGS[r]) as f64 / 100.;
            let sum = raw.iter().map(|v| v[r][t]).sum::<f64>();
            pool[r][t] = (sum + area / 3.) / (total + 1.);
        }
    }
    let productivity = std::array::from_fn(|m| (totals[m] + 32. * rate) / (starts[m] as f64 + 32.));
    let mut joint = *raw;
    for m in 0..MAG {
        for r in 0..5 {
            for t in 0..3 {
                joint[m][r][t] = (raw[m][r][t] + 32. * pool[r][t]) / (totals[m] + 32.);
            }
        }
    }
    Law {
        productivity,
        joint,
    }
}

fn tiles() -> Vec<(usize, f64, f64)> {
    let mut out = Vec::with_capacity(100);
    let cap = (RADIUS / (2. * R)).sin();
    for r in 0..5 {
        let width = RINGS[r + 1] - RINGS[r];
        let fraction = (RINGS[r] + width / 2) as f64 / 100.;
        let d = 2. * R * (cap * fraction.sqrt()).asin();
        for j in 0..width {
            let (east, north) = (TAU * (j as f64 + 0.5) / width as f64).sin_cos();
            out.push((r, d * east, d * north));
        }
    }
    out
}

pub fn fit(grid: &Grid, targets: &[Event], issue: i64) -> Kernel {
    assert!(issue <= ISSUE);
    let end = year(issue);
    let history = &targets[..targets.partition_point(|e| e.time < end)];
    assert!(history.iter().all(|e| e.year < issue && e.mag >= 4.8));
    assert!(history.windows(2).all(|w| w[0].time <= w[1].time));
    let (counts, starts) = collect(history, end);
    let first = estimate(&counts.first, &counts.starts);
    let later = estimate(&counts.later, &counts.starts);

    // Empirical intensity over possible quiet sources. Each contributes one
    // expected start and the learned multiplicity of first and later arrivals.
    // Pool three quarters of the source magnitude mixture across locations
    // so a single past large start cannot dominate its cell's expected output.
    let mut displaced = [[[0.; 3]; 5]; MAG];
    let mut total = 0.;
    let mut early = 0.;
    for m in 0..MAG {
        for r in 0..5 {
            for t in 0..3 {
                let mut mass = 0.;
                for k in 0..MAG {
                    let weight = 0.25 * f64::from(k == m)
                        + 0.75 * counts.starts[k] as f64 / starts.len().max(1) as f64;
                    mass += weight
                        * (first.productivity[k] * first.joint[k][r][t]
                            + later.productivity[k] * later.joint[k][r][t]);
                }
                displaced[m][r][t] = mass / (RINGS[r + 1] - RINGS[r]) as f64;
                total += counts.starts[m] as f64 * mass;
                if t == 0 {
                    early += counts.starts[m] as f64 * mass;
                }
            }
        }
    }
    let n = grid.len();
    let mut map = vec![1. / n as f64; n];
    let mut arrivals = vec![1. / n as f64; n];
    let mut rapid = vec![(early + 0.5) / (total + 1.) / n as f64; n];
    let offsets = tiles();
    for &source in &starts {
        let s = &history[source];
        let m = class(s.mag);
        map[grid.index(s.lat, s.lon)] += 1.;
        for &(r, east, north) in &offsets {
            let [lat, lon] = offset(s.lat, s.lon, east, north);
            let cell = grid.index(lat, lon);
            let row = displaced[m][r];
            let mass = row.iter().sum::<f64>();
            map[cell] += mass;
            arrivals[cell] += mass;
            rapid[cell] += row[0];
        }
    }
    let norm = map.iter().sum::<f64>();
    assert!((norm - (1. + starts.len() as f64 + total)).abs() <= 1e-8 * norm);
    for p in &mut map {
        *p /= norm;
    }
    let rapid = rapid
        .into_iter()
        .zip(arrivals)
        .map(|(a, b)| (a / b) as f32)
        .collect();
    let trace = json!({
        "historyThrough": issue - 1, "magnitudeCuts": CUTS, "lagDays": [1,7,30],
        "starts": counts.starts, "first": counts.first, "later": counts.later,
        "firstPerStart": first.productivity, "laterPerStart": later.productivity,
        "expectedArrivals": total, "expectedRapid": early
    });
    Kernel {
        map,
        rapid,
        trace,
        first: first.joint,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn event(day: f64, east: f64, mag: f64) -> Event {
        let [lat, lon] = offset(5., 179.99, east, 0.);
        Event {
            year: if day >= 0. { 2004 } else { 2003 },
            time: year(2004) + day,
            lat,
            lon,
            depth: None,
            mag,
            independent: false,
        }
    }

    #[test]
    fn assignment_prioritizes_unmatched_starts_and_counts_each_report_once() {
        let mut history = vec![
            event(-60., -70., 5.),
            event(-59., 70., 6.5),
            event(-58., 0., 5.),
            event(-57., 0., 5.),
            event(-51., 0., 5.),
            event(-30., 500., 7.),
            event(-1., 520., 5.),
        ];
        crate::screen(&mut history);
        let (c, starts) = collect(&history, year(2004));
        assert_eq!(starts, [0, 1]);
        assert_eq!(c.first[4][3][0], 1.);
        assert_eq!(c.first[0][3][1], 1.);
        assert_eq!(c.later[4][3][2], 1.);
        assert_eq!(c.later.iter().flatten().flatten().sum::<f64>(), 1.);
    }

    #[test]
    fn integrates_lag_and_is_invariant_to_post_issue_reports_and_depth() {
        let grid = Grid::new(60);
        let mut history = vec![
            event(-150., 0., 5.),
            event(-149., 10., 5.),
            event(-95., 20., 6.5),
            event(-80., 115., 5.),
            event(-79., 105., 5.),
        ];
        crate::screen(&mut history);
        let a = fit(&grid, &history, 2004);
        history[0].depth = Some(500.);
        history.push(event(0., -15., 7.5));
        let b = fit(&grid, &history, 2004);
        assert_eq!(a.map, b.map);
        assert_eq!(a.trace, b.trace);
        assert_eq!(a.rapid, b.rapid);
        assert!(a.rapid.iter().all(|v| (0.0..=1.0).contains(v)));
        assert!(a.map.iter().all(|&v| v > 0.));
        assert!((a.map.iter().sum::<f64>() - 1.).abs() < 1e-10);
        for mag in [4., 4.8, 5.3, 5.8, 6.25, 7.] {
            let (p, t) = a.active(mag);
            assert!(p.iter().all(|&v| v > 0.));
            assert!(t.iter().all(|v| (0.0..=1.0).contains(v)));
            assert!((p.iter().sum::<f64>() - 1.).abs() < 1e-10);
            assert_eq!(a.active(mag), b.active(mag));
        }
        let (s, t) = a.active(5.);
        let (l, u) = a.active(7.);
        assert!(s[0] > l[0] && l[99] > s[99]);
        assert!(t[0] > u[99]);
    }

    #[test]
    fn empty_history_has_uniform_support() {
        let grid = Grid::new(8);
        let k = fit(&grid, &[], 2004);
        assert!(k
            .map
            .iter()
            .all(|&v| (v - 1. / grid.len() as f64).abs() < 1e-12));
        let (p, _) = k.active(5.);
        assert!(p.iter().all(|v| (v - 0.01).abs() < 1e-12));
    }
}
