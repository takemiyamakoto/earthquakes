//! Every cell and moment as one point in sixteen dimensions.
//!
//! Eleven dimensions describe earthquake history: recent activity, long-term
//! rates, typical depth and clustering. Five more describe shape: the trend of
//! past epicenters and the fitted sheets. Nothing at or after the issue time
//! is read.
use crate::data::Quake;
use crate::features::{crossings, distance, measured, smooth, spacing, REACH};
use crate::geo::{arc, attitude, enu, geodetic, unit};
use crate::grid::Grid;
use crate::reference::{cutoff, Etas, MEMORY};
use crate::world::{self, sheetlike};
use curved_patches::{dot, parallel, Mixture};

pub const D: usize = 16;
pub const NAMES: [&str; D] = [
    "triggered share",
    "background",
    "history",
    "broad history",
    "depth",
    "clustering",
    "past month",
    "past year",
    "quiet time",
    "largest recent",
    "reach",
    "trend",
    "sheets",
    "curvature",
    "crossing",
    "strike",
];
/// Dimensions for direction and sheets, tested as a group.
pub const SHAPE: std::ops::Range<usize> = 11..16;
/// Dimensions read from fixed maps, in the order the browser stores them.
pub const FIXED: [usize; 8] = [1, 2, 3, 4, 5, 12, 13, 14];
const COARSE: usize = 90;

/// Earthquakes of M5 and above, with the cell each one struck.
pub struct Catalog {
    pub events: Vec<Quake>,
    pub cells: Vec<usize>,
}

impl Catalog {
    pub fn new(grid: &Grid, events: Vec<Quake>) -> Self {
        Self {
            cells: events.iter().map(|e| grid.index(e.lat, e.lon)).collect(),
            events,
        }
    }
}

/// What one earthquake sends to one cell: the share of its offspring, and the
/// distance to the cell's center.
struct Trace {
    event: u32,
    part: f32,
    r: f32,
}

/// Every earthquake that can matter to a cell, in time order. The website
/// builds the same footprints, so both see the same numbers.
pub struct Footprints(Vec<Vec<Trace>>);

impl Footprints {
    /// Cover issues from `start` up to `end`.
    pub fn new(book: &Catalog, grid: &Grid, q: &Etas, start: f64, end: f64) -> Self {
        let time = |t: f64| book.events.partition_point(|e| e.time < t);
        let ids: Vec<usize> = (time(start - MEMORY)..time(end)).collect();
        let found = parallel::map(&ids, |&i| footprint(grid, q, &book.events[i]));
        let mut lists: Vec<Vec<Trace>> = (0..grid.len()).map(|_| vec![]).collect();
        for (&i, cells) in ids.iter().zip(found) {
            for (cell, part, r) in cells {
                lists[cell].push(Trace {
                    event: i as u32,
                    part: part as f32,
                    r: r as f32,
                });
            }
        }
        Self(lists)
    }
}

/// Average the distance kernel over each cell, finely where it changes fast.
fn footprint(grid: &Grid, q: &Etas, e: &Quake) -> Vec<(usize, f64, f64)> {
    let (size, reach, km) = (q.size(e.mag), cutoff(e.mag), grid.km());
    let [east, north, _] = enu(e.lat, e.lon);
    let (mut out, mut total) = (vec![], 0.);
    grid.near(e.lat, e.lon, reach.max(200.) + km, |i, r| {
        let mut v = 0.;
        if r < reach + km {
            let p = unit(grid.latlon[i][0], grid.latlon[i][1]);
            let (a, b) = (dot(p, east), dot(p, north));
            let scale = r / a.hypot(b).max(1e-12);
            let (x, y) = (a * scale, b * scale);
            let k = if r < 1.5 * km {
                6
            } else if r < 3. * km {
                2
            } else {
                1
            };
            let shift = |a: i32| ((f64::from(a) + 0.5) / f64::from(k) - 0.5) * km;
            for a in 0..k {
                for b in 0..k {
                    let r2 = (x + shift(a)).powi(2) + (y + shift(b)).powi(2);
                    if r2 < reach * reach {
                        v += q.spread(r2, size) / f64::from(k * k);
                    }
                }
            }
        }
        total += v;
        out.push((i, v, r));
    });
    let inside = q.inside(e.mag);
    for c in &mut out {
        c.1 = if total > 0. { c.1 / total * inside } else { 0. };
    }
    out
}

/// Maps fixed at the start of a window.
pub struct Maps {
    /// Background probability per cell. Sums to one.
    pub share: Vec<f64>,
    /// One value per cell for each entry of `FIXED`.
    pub fixed: [Vec<f64>; 8],
    /// Doubled-angle direction of past epicenters and of sheet strike.
    pub trend: Vec<[f64; 2]>,
    pub strike: Vec<[f64; 2]>,
}

/// Principal direction of epicenters around each cell. Length runs from zero
/// for a round cloud to one for a line.
fn trend(grid: &Grid, past: &[Quake]) -> Vec<[f64; 2]> {
    let coarse = Grid::new(COARSE);
    let mut bins = vec![vec![]; coarse.len()];
    for e in past {
        bins[coarse.index(e.lat, e.lon)].push(e.unit);
    }
    let ids: Vec<usize> = (0..grid.len()).collect();
    parallel::map(&ids, |&i| {
        let [lat, lon] = grid.latlon[i];
        let ([east, north, up], mut s) = (enu(lat, lon), [0.; 6]);
        coarse.near(lat, lon, 200. + 1.1 * coarse.km(), |c, _| {
            for &p in &bins[c] {
                let r = arc(p, up);
                if r < 200. {
                    let w = (-0.5 * (r / 80.).powi(2)).exp();
                    let (x, y) = (6371. * dot(p, east), 6371. * dot(p, north));
                    for (a, b) in s.iter_mut().zip([1., x, y, x * x, y * y, x * y]) {
                        *a += w * b;
                    }
                }
            }
        });
        if s[0] < 1. {
            return [0.; 2];
        }
        let [x, y] = [s[1] / s[0], s[2] / s[0]];
        let (xx, yy, xy) = (
            s[3] / s[0] - x * x,
            s[4] / s[0] - y * y,
            s[5] / s[0] - x * y,
        );
        // Angles run clockwise from north, like every azimuth here.
        let size = (xx + yy).max(1.);
        let trust = s[0] / (s[0] + 5.);
        [trust * (yy - xx) / size, trust * 2. * xy / size]
    })
}

/// Number of sheets under each cell, their sharpest bend, and their strike as
/// a doubled angle whose length grows with dip.
fn sheets(grid: &Grid, m: &Mixture) -> (Vec<f64>, Vec<f64>, Vec<[f64; 2]>) {
    let mut sum = vec![[0.; 4]; grid.len()];
    for p in m.patches.iter().filter(|p| sheetlike(p)) {
        let mut seen = std::collections::BTreeMap::new();
        let steps = [0, 1].map(|k| ((5. * p.spread[k] / grid.km()).ceil() as i32).clamp(3, 60));
        for i in -steps[0]..=steps[0] {
            for j in -steps[1]..=steps[1] {
                let (s, t) = (
                    REACH * f64::from(i) / f64::from(steps[0]),
                    REACH * f64::from(j) / f64::from(steps[1]),
                );
                if s.hypot(t) > REACH {
                    continue;
                }
                let (u, v) = (s * p.spread[0], t * p.spread[1]);
                let [lat, lon, z] = geodetic(p.surface(u, v));
                if (0. ..=700.).contains(&z) {
                    let [dip, azimuth] = attitude(p.normal(u, v), lat, lon);
                    let bend = p.curvatures(u, v)[0].abs();
                    let old = seen.entry(grid.index(lat, lon)).or_insert([0.; 3]);
                    *old = [dip, azimuth + 90., bend.max(old[2])];
                }
            }
        }
        for (cell, [dip, along, bend]) in seen {
            let (w, a) = (dip.to_radians().sin(), (2. * along).to_radians());
            sum[cell][0] += w * a.cos();
            sum[cell][1] += w * a.sin();
            sum[cell][2] += 1.;
            sum[cell][3] = f64::max(sum[cell][3], bend);
        }
    }
    (
        sum.iter().map(|s| s[2].ln_1p()).collect(),
        sum.iter().map(|s| (1000. * s[3]).ln_1p()).collect(),
        sum.iter()
            .map(|s| [s[0] / s[2].max(1.), s[1] / s[2].max(1.)])
            .collect(),
    )
}

/// Proximity to a crossing, as in the published studies.
fn crossing(grid: &Grid, m: &Mixture) -> Vec<f64> {
    let points: Vec<[f64; 2]> = crossings(m)
        .iter()
        .flat_map(|s| s.path.iter().flatten().map(|p| [p[0], p[1]]))
        .collect();
    let d = distance(grid, &points, 400.);
    d.iter()
        .map(|d| if *d < 400. { (-d / 50.).exp() } else { 0. })
        .collect()
}

/// Kernel sums of event counts and of a value, pooled by cell first.
fn pool(grid: &Grid, past: &[Quake], km: f64, value: impl Fn(usize) -> f64) -> [Vec<f64>; 2] {
    let mut cells: std::collections::BTreeMap<usize, [f64; 2]> = Default::default();
    for (i, e) in past.iter().enumerate() {
        let c = cells.entry(grid.index(e.lat, e.lon)).or_default();
        c[0] += 1.;
        c[1] += value(i);
    }
    let mut out = [vec![0.; grid.len()], vec![0.; grid.len()]];
    let mut near = vec![];
    for (cell, c) in cells {
        let [lat, lon] = grid.latlon[cell];
        near.clear();
        grid.near(lat, lon, 3.5 * km + grid.km(), |i, d| {
            near.push((i, (-0.5 * (d / km).powi(2)).exp()));
        });
        let total: f64 = near.iter().map(|n| n.1).sum();
        for &(i, w) in &near {
            out[0][i] += c[0] * w / total;
            out[1][i] += c[1] * w / total;
        }
    }
    out
}

/// `past` holds every event before the window and `lone` marks background.
pub fn maps(grid: &Grid, past: &[Quake], lone: &[bool]) -> Maps {
    let share = crate::sequences::share(grid, past, lone);
    let (count, cells) = (past.len() as f64, grid.len() as f64);
    let log =
        |f: &[f64]| -> Vec<f64> { f.iter().map(|v| (v / count * cells + 1e-3).ln()).collect() };
    let widths = spacing(past, 3, 18., 120.);
    let fine = log(&smooth(grid, past, |i| widths[i], |_| 1.));
    let broad = log(&pool(grid, past, 220., |_| 0.)[0]);
    // Kernel means that fall back to the global value away from any event.
    let average = |km: f64, prior: f64, value: &dyn Fn(usize) -> f64| -> Vec<f64> {
        let [n, sum] = pool(grid, past, km, value);
        let mean = (0..past.len()).map(value).sum::<f64>() / count;
        sum.iter()
            .zip(n)
            .map(|(s, n)| (s + prior * mean) / (n + prior))
            .collect()
    };
    let depth = average(60., 0.1, &|i| (past[i].depth + 10.).ln());
    let group = average(100., 0.5, &|i| f64::from(u8::from(!lone[i])));
    let curved = world::pair(&measured(past)).0;
    let (support, bend, strike) = sheets(grid, &curved);
    Maps {
        fixed: [
            share.iter().map(|s| (s * cells).ln()).collect(),
            fine,
            broad,
            depth,
            group,
            support,
            bend,
            crossing(grid, &curved),
        ],
        share,
        trend: trend(grid, past),
        strike,
    }
}

/// Expected events in one cell over the `days` after an issue, and the cell's
/// position in feature space at that moment.
pub fn state(
    book: &Catalog,
    prints: &Footprints,
    grid: &Grid,
    maps: &Maps,
    q: &Etas,
    days: f64,
    (cell, issue): (usize, f64),
) -> (f64, [f64; D]) {
    let [lat, lon] = grid.latlon[cell];
    let [east, north, _] = enu(lat, lon);
    let quiet = q.mu * maps.share[cell] * days;
    let (tr, st) = (maps.trend[cell], maps.strike[cell]);
    let (mut sum, mut far, mut along, mut down) = (0., 0., 0., 0.);
    let (mut month, mut year, mut last, mut top) = (0., 0., MEMORY, 0_f64);
    let list = &prints.0[cell];
    let time = |t: &Trace| book.events[t.event as usize].time;
    let from = list.partition_point(|t| time(t) < issue - MEMORY);
    let to = list.partition_point(|t| time(t) < issue);
    for t in &list[from..to] {
        let e = &book.events[t.event as usize];
        let (r, age) = (f64::from(t.r), issue - e.time);
        let w = f64::from(t.part) * q.own(e.mag) * (q.omori(age + days) - q.omori(age));
        if w > 0. {
            sum += w;
            far += w * (r * r / q.size(e.mag)).ln_1p();
            let (x, y) = (dot(e.unit, east), dot(e.unit, north));
            let d = (x * x + y * y).max(1e-18);
            let (c, z) = ((y * y - x * x) / d, 2. * x * y / d);
            along += w * (c * tr[0] + z * tr[1]);
            down += w * (c * st[0] + z * st[1]);
        }
        if r < 200. && age < 365. {
            let k = (-0.5 * (r / 50.).powi(2)).exp();
            year += k;
            if age < 30. {
                month += k;
            }
        }
        if r < 100. {
            last = f64::min(last, age);
            if age < 1095. {
                top = top.max(e.mag - 4.5);
            }
        }
    }
    let rate = quiet + sum;
    let f = &maps.fixed;
    let at = |k: usize| f[k][cell];
    let x = [
        (sum / quiet).ln_1p(),
        at(0),
        at(1),
        at(2),
        at(3),
        at(4),
        f64::ln_1p(month),
        f64::ln_1p(year),
        last.ln_1p(),
        top,
        far / rate,
        along / rate,
        at(5),
        at(6),
        at(7),
        down / rate,
    ];
    (rate, x)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference::tests::quake;

    #[test]
    fn cells_share_out_every_expected_event_once() {
        let grid = Grid::new(180);
        let book = Catalog::new(
            &grid,
            vec![
                quake(-3600., 38., 142., 9.),
                quake(99., 10., 179.95, 7.),
                quake(99.5, -88., 0., 5.),
                quake(100., 10., 179.95, 8.),
            ],
        );
        let n = grid.len();
        let maps = Maps {
            share: vec![1. / n as f64; n],
            fixed: std::array::from_fn(|_| vec![0.; n]),
            trend: vec![[0.; 2]; n],
            strike: vec![[0.; 2]; n],
        };
        let q = Etas::new(&[1., 0.2, 1.2, -5., -4., 2.3, 0.95, 0.]);
        let prints = Footprints::new(&book, &grid, &q, 100., 130.);
        let days = 7.;
        let of = |cell| state(&book, &prints, &grid, &maps, &q, days, (cell, 100.));
        let total: f64 = (0..n).map(|c| of(c).0).sum();
        // The event at the issue time, and the one past its memory, add nothing.
        let due: f64 = book.events[1..3]
            .iter()
            .map(|e| {
                let age = 100. - e.time;
                q.own(e.mag) * q.inside(e.mag) * (q.omori(age + days) - q.omori(age))
            })
            .sum();
        assert!((total - q.mu * days - due).abs() < 1e-3, "{total}");
        let here = of(grid.index(10., 179.95)).1;
        assert!(here[0] > 1. && (here[8] - 2_f64.ln()).abs() < 1e-9 && here[9] == 2.5);
        // Across the dateline the same earthquake still counts.
        assert!(of(grid.index(10., -179.9)).1[0] > 0.1);
        let far = of(grid.index(-30., 20.)).1;
        assert_eq!((far[0], far[6], far[9]), (0., 0., 0.));
    }
}
