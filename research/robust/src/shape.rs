//! Matched depth controls. Only the assigned depths change before grouping.
//! Membership, tangent frames, activity and the projection are rebuilt each time.
use crate::{data::pinned, geo, grid::Grid, Event};
use curved_patches::{
    dot,
    linalg::{eigen, moments},
    patch::Limits,
    rng::Rng,
    Patch, Shape, V3,
};

#[derive(Clone, Copy)]
pub enum Mode {
    Real,
    Flat,
    Shuffle(u64),
}

#[derive(Default, serde::Serialize)]
pub struct Stats {
    pub eligible: usize,
    /// Actual changes in depth value, excluding tied values and fixed points.
    pub changed: usize,
    pub patches: usize,
    /// Number of observations in the patches contributing to the grid.
    pub retained: usize,
}

pub const NAMES: [&str; 8] = [
    "smoothed projected density",
    "projection vs eligible epicenters",
    "elongation",
    "thinness",
    "dip",
    "bend",
    "recent activity along patch, 2 vs preceding 8 years",
    "independent vs clustered M4.8+ activity along patch",
];
const CAPACITY: usize = 256;
const SAMPLES: usize = 128;

// 5° bins from (-90°, -180°). The last band includes the north pole.
fn stratum(e: &Event) -> usize {
    let y = ((e.lat + 90.) / 5.).floor().min(35.) as usize;
    let x = ((e.lon + 180.).rem_euclid(360.) / 5.).floor() as usize;
    let decade = (e.year - 1970) as usize / 10;
    (decade * 36 + y) * 72 + x
}

fn assignments(rows: &[Event], issue: i64, mode: Mode) -> Vec<(usize, f64)> {
    assert!(issue <= 2024, "geometry training ends in 2023");
    let mut values: Vec<_> = rows
        .iter()
        .enumerate()
        .take_while(|(_, e)| e.year < issue)
        .filter(|(_, e)| e.year >= 1973)
        .filter_map(|(i, e)| {
            let z = e.depth?;
            ((0. ..=700.).contains(&z) && !pinned(z)).then_some((i, z))
        })
        .collect();
    match mode {
        Mode::Real => {}
        Mode::Flat => values.iter_mut().for_each(|v| v.1 = 30.),
        Mode::Shuffle(seed) => {
            // Build the bins afresh for this issue. A permutation of the full
            // decade could otherwise bring a later depth into an earlier fit.
            let mut groups = vec![Vec::new(); 6 * 36 * 72];
            for (j, &(row, _)) in values.iter().enumerate() {
                groups[stratum(&rows[row])].push(j);
            }
            let mut rng = Rng::new(seed ^ ((issue as u64) << 32));
            for group in groups {
                for j in (1..group.len()).rev() {
                    let a = group[j];
                    let b = group[rng.below(j + 1)];
                    (values[a].1, values[b].1) = (values[b].1, values[a].1);
                }
            }
        }
    }
    values
}

struct Point {
    xyz: V3,
    row: usize,
}

// Keep the observation index with its location, even when depths or
// epicenters coincide. The row index resolves ties in the principal score.
fn fit(points: &mut [Point], visit: &mut impl FnMut(&[Point], &Patch)) {
    if points.len() < 12 {
        return;
    }
    let xyz: Vec<_> = points.iter().map(|p| p.xyz).collect();
    let weights = vec![1.; xyz.len()];
    if points.len() <= CAPACITY {
        let limits = Limits {
            sigma: 3.,
            spread: 6.,
            ridge: 10.,
            rows: points.len(),
        };
        let patch = Patch::fit(Shape::Curved, &xyz, &weights, None, limits, None).unwrap();
        if patch.spread[0] <= 600. {
            visit(points, &patch);
        }
        return;
    }
    let axis = eigen(moments(&xyz, &weights).unwrap().2).1[0];
    let mid = points.len() / 2;
    points.select_nth_unstable_by(mid, |a, b| {
        dot(a.xyz, axis)
            .total_cmp(&dot(b.xyz, axis))
            .then(a.row.cmp(&b.row))
    });
    let (left, right) = points.split_at_mut(mid);
    fit(left, visit);
    fit(right, visit);
}

// Given the fraction in the positive class across the entire eligible set,
// estimate log odds relative to that fraction with eight pseudo-events.
// A shrunk difference in class centroids gives a linear trend along the
// tangent axes. Sparse or absent classes cannot drive a large directional term.
#[derive(Default)]
struct Contrast {
    counts: [f64; 2],
    sums: [[f64; 2]; 2],
}

impl Contrast {
    fn add(&mut self, positive: bool, pos: [f64; 2]) {
        let i = usize::from(positive);
        self.counts[i] += 1.;
        for (v, x) in self.sums[i].iter_mut().zip(pos) {
            *v += x;
        }
    }

    fn coefficients(&self, global: &Self) -> V3 {
        let [a, b] = global.counts;
        if a == 0. || b == 0. {
            return [0.; 3];
        }
        let [m, n] = self.counts;
        let fraction = b / (a + b);
        let level = ((n / fraction + 8.) / (m / (1. - fraction) + 8.)).ln();
        let shift =
            |k: usize| (m * self.sums[1][k] - n * self.sums[0][k]) / (m * n + 2. * (m + n)).max(1.);
        [level, shift(0), shift(1)]
    }
}

#[derive(Default)]
struct Activity {
    recent: Contrast,
    independent: Contrast,
}

impl Activity {
    fn add(&mut self, e: &Event, issue: i64, pos: [f64; 2]) {
        let age = issue - e.year;
        assert!(age > 0);
        if age <= 10 {
            self.recent.add(age <= 2, pos);
        }
        // The causal sequence screen only classifies M4.8+ events.
        if e.mag >= 4.8 {
            self.independent.add(e.independent, pos);
        }
    }
}

// Shared antithetic Gaussian nodes on the two tangent axes and the normal.
fn nodes() -> [V3; SAMPLES] {
    fn reverse(mut n: usize, base: usize) -> f64 {
        let mut place = 1.;
        let mut value = 0.;
        while n > 0 {
            place /= base as f64;
            value += place * (n % base) as f64;
            n /= base;
        }
        value
    }
    let mut out = [[0.; 3]; SAMPLES];
    for (i, pair) in out.chunks_exact_mut(2).enumerate() {
        let r = |base| (-2. * reverse(i + 1, base).ln()).sqrt();
        let angle = |base| std::f64::consts::TAU * reverse(i + 1, base);
        let (s, c) = angle(3).sin_cos();
        pair[0] = [r(2) * c, r(2) * s, r(5) * angle(7).cos()];
        pair[1] = pair[0].map(|v| -v);
    }
    out
}

// Columns 0 and 1 are projected and empirical counts. The other columns
// accumulate projected moments. Normalize per patch over physical nodes.
fn project(
    grid: &Grid,
    patch: &Patch,
    nodes: &[V3],
    trends: [V3; 2],
    raw: &mut [[f64; 8]],
) -> bool {
    let [a, b] = patch.spread;
    let mut samples = Vec::with_capacity(nodes.len());
    for &[x, y, z] in nodes {
        let (u, v) = (a * x, b * y);
        let w = patch.height(u, v) + patch.sigma * z;
        let [lat, lon, depth] = geo::geodetic(patch.world([u, v, w]));
        if (0. ..=700.).contains(&depth) {
            samples.push((grid.index(lat, lon), x, y));
        }
    }
    if samples.is_empty() {
        return false;
    }
    let mass = patch.n / samples.len() as f64;
    let [lat, lon, _] = geo::geodetic(patch.origin);
    let dip = dot(patch.normal(0., 0.), geo::unit(lat, lon))
        .abs()
        .min(1.)
        .acos();
    let bend = patch.curvatures(0., 0.)[0].abs();
    let shape = [
        (a / b).ln() - 0.75,
        (b / patch.sigma).ln() - 1.,
        (10. * dip).ln_1p() - 1.,
        (100. * bend).ln_1p() - 0.5,
    ];
    for (cell, x, y) in samples {
        let values = &mut raw[cell];
        values[0] += mass;
        for (v, s) in values[2..6].iter_mut().zip(shape) {
            *v += mass * s.clamp(-3., 3.);
        }
        for (v, [level, dx, dy]) in values[6..].iter_mut().zip(trends) {
            *v += mass * (level + dx * x + dy * y).clamp(-3., 3.);
        }
    }
    true
}

// Use exactly the same cell-center Gaussian smoothing for the projection
// and its epicenter reference. Each occupied source cell conserves its mass.
fn smooth(grid: &Grid, raw: &[[f64; 8]]) -> Vec<[f64; 8]> {
    let mut out = vec![[0.; 8]; grid.len()];
    let mut kernel = Vec::new();
    for (&[lat, lon], row) in grid.latlon.iter().zip(raw) {
        if row[0] == 0. && row[1] == 0. {
            continue;
        }
        kernel.clear();
        let mut sum = 0.;
        grid.near(lat, lon, 180., |i, d| {
            let w = (-0.5 * (d / 45.).powi(2)).exp();
            sum += w;
            kernel.push((i, w));
        });
        for &(i, w) in &kernel {
            let f = w / sum;
            for (v, &x) in out[i].iter_mut().zip(row) {
                *v += f * x;
            }
        }
    }
    out
}

pub fn fields(grid: &Grid, rows: &[Event], issue: i64, mode: Mode) -> (Vec<[f64; 8]>, Stats) {
    let assigned = assignments(rows, issue, mode);
    let mut stats = Stats {
        eligible: assigned.len(),
        ..Stats::default()
    };
    let mut raw = vec![[0.; 8]; grid.len()];
    let mut global = Activity::default();
    let mut points = Vec::with_capacity(assigned.len());
    for (row, z) in assigned {
        let e = &rows[row];
        stats.changed += usize::from(Some(z) != e.depth);
        global.add(e, issue, [0.; 2]);
        raw[grid.index(e.lat, e.lon)][1] += 1.;
        points.push(Point {
            row,
            xyz: geo::ecef(e.lat, e.lon, z),
        });
    }
    let nodes = nodes();
    fit(&mut points, &mut |group, patch| {
        let mut activity = Activity::default();
        for point in group {
            let local = patch.local(point.xyz);
            let pos = std::array::from_fn(|k| (local[k] / patch.spread[k]).clamp(-3., 3.));
            activity.add(&rows[point.row], issue, pos);
        }
        let trends = [
            activity.recent.coefficients(&global.recent),
            activity.independent.coefficients(&global.independent),
        ];
        if project(grid, patch, &nodes, trends, &mut raw) {
            stats.patches += 1;
            stats.retained += group.len();
        }
    });
    if stats.retained == 0 {
        return (vec![[0.; 8]; grid.len()], stats);
    }
    let mut out = smooth(grid, &raw);
    // A uniform cell of background shrinks unsupported moments to zero.
    let prior = stats.retained as f64 / grid.len() as f64;
    let reference = stats.eligible as f64 / grid.len() as f64;
    for row in &mut out {
        let mass = row[0];
        let density = (mass / prior).ln_1p();
        row[0] = (density / 3.).min(3.);
        row[1] = (density - (row[1] / reference).ln_1p()).clamp(-3., 3.);
        for v in &mut row[2..] {
            *v /= mass + prior;
        }
    }
    (out, stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(year: i64, lat: f64, lon: f64, depth: f64) -> Event {
        Event {
            year,
            time: year as f64 * 365.,
            lat,
            lon,
            depth: Some(depth),
            mag: 5.,
            independent: true,
        }
    }

    #[test]
    fn only_pre_issue_nondefault_depths_enter_any_arm() {
        let mut rows = vec![event(1972, 0., 0., 12.)];
        rows.push(Event {
            depth: None,
            ..event(1973, 0., 0., 0.)
        });
        for z in [5., 10., 33., 35., 150., -1., 701., f64::NAN, 12., 30.] {
            rows.push(event(1973, 0., 0., z));
        }
        assert_eq!(assignments(&rows, 1975, Mode::Real), [(10, 12.), (11, 30.)]);
        assert_eq!(assignments(&rows, 1975, Mode::Flat), [(10, 30.), (11, 30.)]);
        for mode in [Mode::Real, Mode::Flat, Mode::Shuffle(7)] {
            let mut later = rows.clone();
            later.push(event(1975, 0., 0., 50.));
            assert_eq!(
                assignments(&rows, 1975, mode),
                assignments(&later, 1975, mode)
            );
        }
        let (field, stats) = fields(&Grid::new(12), &rows, 1975, Mode::Flat);
        assert_eq!((stats.eligible, stats.changed, stats.patches), (2, 1, 0));
        assert!(field.iter().all(|v| *v == [0.; 8]));
    }

    #[test]
    #[should_panic(expected = "geometry training ends in 2023")]
    fn refuses_an_issue_that_would_use_holdout_events() {
        assignments(&[], 2025, Mode::Shuffle(1));
    }

    #[test]
    fn shuffled_depths_preserve_each_region_and_calendar_decade() {
        let mut rows = vec![];
        for year in [1999, 2000] {
            for (lat, lon) in [(4.9, -180.), (5., 180.), (5., -175.), (90., 179.99)] {
                for _ in 0..16 {
                    rows.push(event(year, lat, lon, 20.5 + rows.len() as f64));
                }
            }
        }
        assert_eq!(stratum(&rows[16]), stratum(&event(1999, 5., -180., 13.)));
        let a = assignments(&rows, 2002, Mode::Shuffle(701));
        assert_eq!(a, assignments(&rows, 2002, Mode::Shuffle(701)));
        assert_ne!(a, assignments(&rows, 2002, Mode::Shuffle(702)));
        assert_ne!(a, assignments(&rows, 2004, Mode::Shuffle(701)));
        for (g, group) in a.chunks_exact(16).enumerate() {
            let start = g * 16;
            let mut depths = vec![];
            for (i, &(row, z)) in group.iter().enumerate() {
                assert_eq!(row, start + i);
                depths.push(z);
            }
            depths.sort_by(f64::total_cmp);
            for (i, z) in depths.iter().enumerate() {
                assert_eq!(Some(*z), rows[start + i].depth);
            }
        }
    }

    #[test]
    fn class_trends_obey_time_magnitude_and_tangent_orientation() {
        let mut a = Activity::default();
        let mut b = Activity::default();
        for age in [1, 2, 3, 10, 11] {
            let mut e = event(2014 - age, 1., 2., 12.);
            e.independent = age <= 2;
            if age == 10 {
                e.mag = 4.7;
            }
            let x = if e.independent { 1. } else { -1. };
            a.add(&e, 2014, [x, 0.]);
            b.add(&e, 2014, [-x, 0.]);
        }
        assert_eq!(a.recent.counts, [2., 2.]);
        assert_eq!(a.independent.counts, [2., 2.]);
        let [level, dx, dy] = a.recent.coefficients(&a.recent);
        assert_eq!([level, dy], [0., 0.]);
        assert!(dx > 0.);
        assert_eq!(b.recent.coefficients(&a.recent)[1], -dx);
        assert_eq!(Contrast::default().coefficients(&a.recent), [0.; 3]);
    }

    #[test]
    fn projections_fit_both_sides_of_dateline_and_conserve_mass() {
        let grid = Grid::new(120);
        let mut rows = vec![];
        for i in 0..320 {
            let mut e = event(
                1990 + i / 16,
                (i % 8) as f64 / 16.,
                if i % 3 == 0 { -179.9 } else { 179.9 },
                20.5 + (i % 32) as f64,
            );
            e.independent = i % 5 != 0;
            rows.push(e);
        }
        for mode in [Mode::Real, Mode::Flat, Mode::Shuffle(5)] {
            let (x, stats) = fields(&grid, &rows, 2010, mode);
            assert_eq!(stats.eligible, 320);
            assert_eq!(stats.retained, 320);
            assert_eq!(stats.patches, 2);
            match mode {
                Mode::Real => assert_eq!(stats.changed, 0),
                Mode::Flat => assert_eq!(stats.changed, 320),
                Mode::Shuffle(_) => assert!(stats.changed > 0),
            }
            assert!(x.iter().flatten().all(|v| v.is_finite() && v.abs() <= 3.));
            for lon in [-179.9, 179.9] {
                assert!(x[grid.index(0.2, lon)][0] > 0.);
            }
        }
        let mut raw = vec![[0.; 8]; grid.len()];
        raw[grid.index(0., 179.9)][0] = 10.;
        raw[grid.index(0., -179.9)][1] = 20.;
        let field = smooth(&grid, &raw);
        assert!((field.iter().map(|v| v[0]).sum::<f64>() - 10.).abs() < 1e-8);
        assert!((field.iter().map(|v| v[1]).sum::<f64>() - 20.).abs() < 1e-8);
    }
}
