//! One conditional location forecast per productive sequence start.
//! Source and target indices refer to the caller's unmodified target slice.
//! Local variant of conditional/src/sequences.rs for multiple training cutoffs.
use crate::{
    data::year,
    geo::{arc, enu, offset, unit, R},
    grid::Grid,
    Event,
};
use curved_patches::{dot, V3};
use std::f64::consts::TAU;

pub const N: usize = 100;
const RADIUS: f64 = 100.;
const DAYS: f64 = 30.;
pub const NAMES: [&str; 8] = [
    "log distance from start",
    "log distance times centered start magnitude",
    "magnitude-dependent radial decay",
    "M4+ activity at 25 km",
    "M4+ activity at 10 vs 25 km",
    "M4.8+ vs all M4+ at 25 km",
    "last six years vs all M4+ at 25 km",
    "annual persistence vs all M4+ at 25 km",
];

pub struct Case {
    pub cell: usize,
    pub sector: usize,
    pub year: i64,
    pub source: usize,
    pub target: usize,
    pub label: usize,
    pub features: Vec<[f32; 8]>,
    // Start and tile displacement in the fitted cell's tangent frame.
    pub origin: [f32; 2],
    pub offsets: Vec<[f32; 2]>,
}

// The area inside distance r on a sphere is proportional to sin²(r/2R).
// Ring i starts at tile 4i². Midpoints are halfway in area and azimuth.
pub(crate) fn offsets() -> Vec<[f32; 2]> {
    let mut out = Vec::with_capacity(N);
    let cap = (RADIUS / (2. * R)).sin();
    for i in 0..5 {
        let k = 4 + 8 * i;
        let fraction = (4 * i * i + k / 2) as f64 / N as f64;
        let r = 2. * R * (cap * fraction.sqrt()).asin();
        for j in 0..k {
            let (e, n) = (TAU * (j as f64 + 0.5) / k as f64).sin_cos();
            out.push([(r * e) as f32, (r * n) as f32]);
        }
    }
    out
}

fn label(start: &Event, end: V3) -> usize {
    let [e, n, up] = enu(start.lat, start.lon);
    let radius = arc(up, end);
    assert!(radius <= RADIUS + 1e-8);
    // Coincident reports have no observed direction.
    if radius < 1e-8 {
        return 0;
    }
    let fraction = (radius / (2. * R)).sin() / (RADIUS / (2. * R)).sin();
    let ring = ((5. * fraction).floor() as usize).min(4);
    let k = 4 + 8 * ring;
    let angle = dot(e, end).atan2(dot(n, end)).rem_euclid(TAU);
    4 * ring * ring + ((angle * k as f64 / TAU).floor() as usize).min(k - 1)
}

fn pairs(targets: &[Event], issue: i64) -> (Vec<(usize, usize)>, usize) {
    pairs_above(targets, issue, 4.8)
}

// All earlier events above the cutoff count, including non-starts and
// warmup events. A successor belongs to only one start, the latest eligible
// unmatched one. At equal start times prefer the lower input index.
pub(crate) fn pairs_above(
    targets: &[Event],
    issue: i64,
    minimum: f64,
) -> (Vec<(usize, usize)>, usize) {
    assert!(targets.windows(2).all(|w| w[0].time <= w[1].time));
    let begin = year(issue);
    let end = year(issue + 2);
    let mut start = targets.partition_point(|e| e.time < begin - DAYS);
    let stop = targets.partition_point(|e| e.time < end);
    let point: Vec<_> = targets[..stop].iter().map(|e| unit(e.lat, e.lon)).collect();
    let mut waiting = vec![false; stop];
    // Reject distant pairs cheaply. Keep arc for the actual boundary.
    let min_dot = ((RADIUS + 1e-5) / R).cos();
    let mut eligible = 0;
    let mut out = vec![];
    for i in targets[..stop].partition_point(|e| e.time < begin)..stop {
        let e = &targets[i];
        if e.mag < minimum {
            continue;
        }
        while targets[start].time < e.time - DAYS {
            start += 1;
        }
        let mut isolated = true;
        let mut previous = None;
        for j in start..i {
            let other = &targets[j];
            if other.time >= e.time
                || other.mag < minimum
                || dot(point[i], point[j]) < min_dot
                || arc(point[i], point[j]) > RADIUS + 1e-8
            {
                continue;
            }
            isolated = false;
            if waiting[j] && previous.is_none_or(|p: usize| targets[p].time < other.time) {
                previous = Some(j);
            }
        }
        if let Some(j) = previous {
            waiting[j] = false;
            out.push((j, i));
        }
        if isolated && e.time + DAYS < end {
            eligible += 1;
            waiting[i] = true;
        }
    }
    out.sort_unstable();
    (out, eligible)
}

struct Record {
    point: V3,
    year: usize,
    large: bool,
}

// Index pre-issue observations once. Every tile lies within 100 km of its
// start. Kernels extend another 100 km. Include two additional grid widths
// when searching cell centers, then filter by the actual great-circle arc.
fn index(grid: &Grid, history: &[Event], issue: i64) -> Vec<Vec<Record>> {
    let mut bins: Vec<Vec<Record>> = (0..grid.len()).map(|_| vec![]).collect();
    for e in history.iter().take_while(|e| e.year < issue) {
        if e.year >= 1973 && e.mag >= 4. {
            assert!(e.time < year(issue));
            bins[grid.index(e.lat, e.lon)].push(Record {
                point: unit(e.lat, e.lon),
                year: (e.year - 1973) as usize,
                large: e.mag >= 4.8,
            });
        }
    }
    bins
}

fn features(
    grid: &Grid,
    bins: &[Vec<Record>],
    issue: i64,
    source: &Event,
    tiles: &[[f32; 2]],
) -> Vec<[f32; 8]> {
    let mut nearby = vec![];
    let up = unit(source.lat, source.lon);
    let limit = (2. * RADIUS / R).cos();
    grid.near(source.lat, source.lon, 2. * (RADIUS + grid.km()), |i, _| {
        nearby.extend(bins[i].iter().filter(|r| dot(up, r.point) >= limit));
    });
    let limit = (RADIUS / R).cos();
    let span = (issue - 1973) as usize;
    let mut years = vec![0.; span];
    let scale = 12. * 10_f64.powf(0.5 * (source.mag - 5.2));
    let mut features = Vec::with_capacity(N);
    let mut mean = [0.; 8];
    for &[east, north] in tiles {
        let (e, n) = (east as f64, north as f64);
        let [lat, lon] = offset(source.lat, source.lon, e, n);
        let center = unit(lat, lon);
        years.fill(0.);
        let (mut all, mut sharp, mut large, mut recent) = (0., 0., 0., 0.);
        for r in &nearby {
            if dot(center, r.point) < limit {
                continue;
            }
            let d = arc(center, r.point);
            let w = (-0.5 * (d / 25.).powi(2)).exp();
            all += w;
            sharp += (-0.5 * (d / 10.).powi(2)).exp();
            years[r.year] += w;
            if r.large {
                large += w;
            }
            if r.year + 6 >= span {
                recent += w;
            }
        }
        let active = years.iter().map(|&m| m.min(1.)).sum::<f64>();
        let distance = e.hypot(n);
        let log_r = (distance / 40.).ln();
        let a = all.ln_1p();
        let row = [
            log_r,
            log_r * (source.mag - 5.5),
            -(distance / scale).powi(2).ln_1p(),
            a,
            (6.25 * sharp).ln_1p() - a,
            large.ln_1p() - a,
            (recent * span as f64 / 6.).ln_1p() - a,
            active.ln_1p() - a,
        ];
        for (v, x) in mean.iter_mut().zip(row) {
            *v += x / N as f64;
        }
        features.push(row);
    }
    // Conditional probabilities depend on contrasts within this cap.
    features
        .into_iter()
        .map(|row| std::array::from_fn(|i| (row[i] - mean[i]).clamp(-3., 3.) as f32))
        .collect()
}

fn recenter(center: [f64; 2], start: &Event, tiles: &[[f32; 2]]) -> ([f32; 2], Vec<[f32; 2]>) {
    let [east, north, up] = enu(center[0], center[1]);
    let project = |lat, lon| {
        let p = unit(lat, lon);
        let (x, y) = (dot(p, east), dot(p, north));
        let norm = arc(up, p) / x.hypot(y).max(1e-15);
        [x * norm, y * norm]
    };
    let origin = project(start.lat, start.lon);
    let steps = tiles
        .iter()
        .map(|&[e, n]| {
            let [lat, lon] = offset(start.lat, start.lon, e as f64, n as f64);
            let p = project(lat, lon);
            std::array::from_fn(|j| (p[j] - origin[j]) as f32)
        })
        .collect();
    (origin.map(|v| v as f32), steps)
}

pub fn cases(grid: &Grid, history: &[Event], targets: &[Event], issue: i64) -> (Vec<Case>, usize) {
    let (pairs, eligible) = pairs(targets, issue);
    (from_pairs(grid, history, targets, issue, pairs), eligible)
}

pub(crate) fn from_pairs(
    grid: &Grid,
    history: &[Event],
    targets: &[Event],
    issue: i64,
    pairs: Vec<(usize, usize)>,
) -> Vec<Case> {
    let bins = index(grid, history, issue);
    let tiles = offsets();
    pairs
        .into_iter()
        .map(|(source, target)| {
            let e = &targets[source];
            let cell = grid.index(e.lat, e.lon);
            let sector = ((grid.latlon[cell][1] + 180.).rem_euclid(360.) / 60.) as usize;
            let features = features(grid, &bins, issue, e, &tiles);
            let next = &targets[target];
            let (origin, offsets) = recenter(grid.latlon[cell], e, &tiles);
            Case {
                cell,
                sector,
                year: e.year,
                source,
                target,
                label: label(e, unit(next.lat, next.lon)),
                features,
                origin,
                offsets,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(day: f64, east: f64) -> Event {
        let (lat, lon) = (10., 179.98);
        let [lat, lon] = offset(lat, lon, east, 0.);
        Event {
            year: if day < 0. {
                2003
            } else if day < 366. {
                2004
            } else {
                2005
            },
            time: year(2004) + day,
            lat,
            lon,
            mag: 5.1,
            depth: None,
            independent: false,
        }
    }

    #[test]
    fn equal_area_centers_round_trip_across_the_dateline_and_near_a_pole() {
        let tiles = offsets();
        assert_eq!(tiles.len(), N);
        for lat in [10., 89.9, -89.9] {
            let mut source = event(1., 0.);
            source.lat = lat;
            for (i, &[e, n]) in tiles.iter().enumerate() {
                let [a, b] = offset(source.lat, source.lon, e as f64, n as f64);
                assert_eq!(label(&source, unit(a, b)), i);
            }
            assert_eq!(label(&source, unit(source.lat, source.lon)), 0);
        }
    }

    #[test]
    fn warmup_strict_times_and_complete_followup() {
        let rows = [
            event(-29., 0.),
            event(1., 0.),
            event(32., 0.),
            event(32., 0.),
            event(62., 100.),
            event(701., 0.),
            event(705., 0.),
        ];
        // 2004 and 2005 span 731 days. Day 701 lacks a full inclusive tail.
        assert_eq!(pairs(&rows, 2004), (vec![(2, 4)], 2));
    }

    #[test]
    fn shared_successor_goes_to_latest_available_start_only() {
        let rows = [
            event(1., -70.),
            event(2., 70.),
            event(3., 0.),
            event(4., 0.),
            event(5., 0.),
        ];
        assert_eq!(pairs(&rows, 2004), (vec![(0, 3), (1, 2)], 2));
    }

    #[test]
    fn forecast_inputs_ignore_successor_and_post_issue_observations() {
        let grid = Grid::new(240);
        let a = [event(1., 0.), event(2., 10.)];
        let mut b = [event(1., 0.), event(2., -70.)];
        b[1].mag = 8.;
        b[0].depth = Some(80.);
        let old = event(-100., 70.);
        let (x, count) = cases(&grid, std::slice::from_ref(&old), &a, 2004);
        let (y, _) = cases(&grid, &[old, event(1., -5.)], &b, 2004);
        assert_eq!(count, 1);
        assert_ne!(x[0].label, y[0].label);
        assert_eq!(x[0].features, y[0].features);
        assert_eq!(x[0].offsets, y[0].offsets);
        assert!(x[0].features.iter().any(|u| u[3] > 0.));
        assert!(x[0]
            .features
            .iter()
            .flatten()
            .all(|u| u.is_finite() && u.abs() <= 3.));
    }
}
