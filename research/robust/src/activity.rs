//! History-only covariates. The shared first stage reproduces the sixteen
//! activity inputs of the earlier footprint experiment. The second stage
//! always sees the sequence inputs and gets either the eight extra history
//! inputs below or eight inputs from the shape fit.
use crate::{data::year, grid::Grid, Event};

pub const BASE: [&str; 16] = [
    "M4.8+ sharp vs history",
    "M4–4.79 sharp vs history",
    "M4+ sharp vs history",
    "M4.8+ exact vs sharp",
    "M4+ exact vs sharp",
    "persistent M4.8+ vs history",
    "persistent M4+ vs history",
    "M5.5+ vs history",
    "recent two vs all M4+",
    "recent eight vs all M4+",
    "recent six vs all M4.8+",
    "activity in last year",
    "large event share",
    "peak year fraction",
    "log history density",
    "history density squared",
];

pub const SEQUENCE: [&str; 6] = [
    "isolated vs all M4.8+",
    "clustered vs all M4.8+",
    "last six years vs all isolated M4.8+",
    "last two years vs all clustered M4.8+",
    "last 90 days vs all clustered M4.8+",
    "active years with isolated vs any M4.8+",
];

pub const EXTRA: [&str; 8] = [
    "M4.8+ at 13 vs 26 km",
    "M4–4.79 at 13 vs 26 km",
    "M4.8+ at 80 vs 26 km",
    "M4–4.79 at 80 vs 26 km",
    "M6+ vs M4.8+ at 80 km",
    "isolated M5.5+ vs M4.8+ at 80 km",
    "last eight years vs all M4.8+ in cell",
    "annual persistence vs all M4+ at 26 km",
];

#[derive(Debug, Clone, PartialEq)]
pub struct Fields {
    pub base: [f64; 16],
    pub sequence: [f64; 6],
    pub extra: [f64; 8],
}

#[derive(Default, Clone)]
struct Exact {
    last: [i64; 3],
    count: [f64; 6],
    annual: f64,
    peak: f64,
}

impl Exact {
    fn add(&mut self, e: &Event, age: i64, totals: &mut [f64; 6]) {
        let large = e.mag >= 4.8;
        let first = self.last[1] != e.year;
        let used = [
            large,
            true,
            large && self.last[0] != e.year,
            first,
            large && e.independent && self.last[2] != e.year,
            large && age <= 8,
        ];
        for (j, yes) in used.into_iter().enumerate() {
            if yes {
                self.count[j] += 1.;
                totals[j] += 1.;
            }
        }
        if large {
            self.last[0] = e.year;
            if e.independent {
                self.last[2] = e.year;
            }
        }
        self.last[1] = e.year;
        self.annual = if first { 1. } else { self.annual + 1. };
        self.peak = self.peak.max(self.annual);
    }
}

#[derive(Default, Clone)]
struct Density {
    sharp: [f64; 12],
    fine: [f64; 2],
    broad: [f64; 4],
    year: i64,
    annual: f64,
    persistence: f64,
}

impl Density {
    // Cap each year's smoothed count at one per cell. Repeated events in
    // a single year contribute less than returns in many separate years.
    fn finish_year(&mut self) {
        self.persistence += self.annual.min(1.);
        self.annual = 0.;
    }
}

fn clipped<const N: usize>(x: [f64; N]) -> [f64; N] {
    x.map(|v| {
        assert!(v.is_finite());
        v.clamp(-3., 3.)
    })
}

pub fn fields(grid: &Grid, rows: &[Event], issue: i64, prior: &[f64]) -> Vec<Fields> {
    let n = grid.len();
    assert_eq!(prior.len(), n);
    let mut exact = vec![Exact::default(); n];
    let mut kernel = vec![Density::default(); n];
    let mut raw_totals = [0.; 6];
    let mut totals = [0.; 12];
    let mut broad_totals = [0.; 4];
    let mut sites = Vec::with_capacity(64);
    let recent = year(issue) - 90.;
    for e in rows
        .iter()
        .take_while(|e| e.year < issue)
        .filter(|e| e.year >= 1973 && e.mag >= 4.)
    {
        let age = issue - e.year;
        let large = e.mag >= 4.8;
        let isolated = large && e.independent;
        let clustered = large && !e.independent;
        let i = grid.index(e.lat, e.lon);
        exact[i].add(e, age, &mut raw_totals);
        let sharp = [
            large,
            !large,
            e.mag >= 5.5,
            age <= 2,
            age <= 8,
            large && age <= 6,
            age == 1,
            isolated,
            clustered,
            isolated && age <= 6,
            clustered && age <= 2,
            clustered && e.time >= recent,
        ];
        let broad = [large, !large, e.mag >= 6., isolated && e.mag >= 5.5];
        for (j, &yes) in sharp.iter().enumerate() {
            if yes {
                totals[j] += 1.;
            }
        }
        for (j, &yes) in broad.iter().enumerate() {
            if yes {
                broad_totals[j] += 1.;
            }
        }

        // Integrate one unit of mass per location at each scale. Use the
        // same 135 km support for the 26 km field as in footprint/network.
        sites.clear();
        let (mut narrow_sum, mut fine_sum, mut broad_sum) = (0., 0., 0.);
        grid.near(e.lat, e.lon, 320., |cell, d| {
            let w = if d <= 135. {
                (-0.5 * (d / 26.).powi(2)).exp()
            } else {
                0.
            };
            let f = w.powi(4);
            let b = (-0.5 * (d / 80.).powi(2)).exp();
            sites.push((cell, w, f, b));
            narrow_sum += w;
            fine_sum += f;
            broad_sum += b;
        });
        assert!(fine_sum > 0. && narrow_sum > 0. && broad_sum > 0.);
        for &(cell, w, f, b) in &sites {
            let a = &mut kernel[cell];
            if w > 0. {
                let p = w / narrow_sum;
                for (j, &yes) in sharp.iter().enumerate() {
                    if yes {
                        a.sharp[j] += p;
                    }
                }
                a.fine[usize::from(!large)] += f / fine_sum;
                if a.year != e.year {
                    a.finish_year();
                    a.year = e.year;
                }
                a.annual += p;
            }
            for (j, &yes) in broad.iter().enumerate() {
                if yes {
                    a.broad[j] += b / broad_sum;
                }
            }
        }
    }
    let mut active = 0.;
    for cell in &mut kernel {
        cell.finish_year();
        active += cell.persistence;
    }
    // The uniform-cell offset regularizes sparse fields and keeps empty
    // cells in the training grid. Counts always refer to the same channel.
    let scaled = |m: f64, count: f64| (m * n as f64 / count.max(1.)).ln_1p();
    (0..n)
        .map(|i| {
            let a = &kernel[i];
            let b = &exact[i];
            let sharp = |j: usize| scaled(a.sharp[j], totals[j]);
            let raw = |j: usize| scaled(b.count[j], raw_totals[j]);
            let broad = |j: usize| scaled(a.broad[j], broad_totals[j]);
            let hist = (prior[i] * n as f64).ln_1p();
            let density = (0.5 * hist - 1.).clamp(-3., 3.);
            let count = b.count[1];
            let all = scaled(a.sharp[0] + a.sharp[1], raw_totals[1]);
            Fields {
                base: clipped([
                    sharp(0) - hist,
                    sharp(1) - hist,
                    all - hist,
                    raw(0) - sharp(0),
                    raw(1) - all,
                    raw(2) - hist,
                    raw(3) - hist,
                    sharp(2) - hist,
                    sharp(3) - all,
                    sharp(4) - all,
                    sharp(5) - sharp(0),
                    sharp(6) - all,
                    (b.count[0] - 0.2 * count) * 4. / (8. + count),
                    (b.peak - count * 0.2) * 3. / (count + 8.),
                    density,
                    density * density,
                ]),
                sequence: clipped([
                    sharp(7) - sharp(0),
                    sharp(8) - sharp(0),
                    sharp(9) - sharp(7),
                    sharp(10) - sharp(8),
                    sharp(11) - sharp(8),
                    raw(4) - raw(2),
                ]),
                extra: clipped([
                    scaled(a.fine[0], totals[0]) - sharp(0),
                    scaled(a.fine[1], totals[1]) - sharp(1),
                    broad(0) - sharp(0),
                    broad(1) - sharp(1),
                    broad(2) - broad(0),
                    broad(3) - broad(0),
                    raw(5) - raw(0),
                    scaled(a.persistence, active) - all,
                ]),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(y: i64, lon: f64, independent: bool) -> Event {
        Event {
            year: y,
            time: year(y + 1) - 20.,
            lat: 0.,
            lon,
            mag: 5.6,
            depth: Some(30.),
            independent,
        }
    }

    #[test]
    fn ignores_depth_ancient_and_contemporaneous_reports() {
        let grid = Grid::new(240);
        let prior = vec![1. / grid.len() as f64; grid.len()];
        let x = fields(&grid, &[event(2011, 1., true)], 2012, &prior);
        let mut rows = [
            event(1972, 0., true),
            event(2011, 1., true),
            event(2012, 1., false),
        ];
        rows[1].depth = None;
        let y = fields(&grid, &rows, 2012, &prior);
        assert_eq!(x, y);
    }

    #[test]
    fn isolated_and_repeated_events_have_opposite_contrasts_across_the_seam() {
        let grid = Grid::new(240);
        let prior = vec![1. / grid.len() as f64; grid.len()];
        let rows = [event(2010, 179.99, true), event(2011, 0., false)];
        let x = fields(&grid, &rows, 2012, &prior);
        for lon in [-179.99, 179.99] {
            let cell = &x[grid.index(0., lon)];
            assert!(cell.sequence[0] > 0. && cell.sequence[1] < 0.);
        }
        let cell = &x[grid.index(0., 0.)];
        assert!(cell.sequence[0] < 0. && cell.sequence[1] > 0.);
        assert_eq!(cell.sequence[4], 0.);
    }

    #[test]
    fn active_years_and_peak_counts_use_all_magnitudes() {
        let mut cell = Exact::default();
        let mut totals = [0.; 6];
        let mut small = event(2008, 120., false);
        small.mag = 4.1;
        cell.add(&small, 10, &mut totals);
        cell.add(&event(2008, 120., true), 10, &mut totals);
        cell.add(&event(2008, 120., false), 10, &mut totals);
        cell.add(&event(2017, 120., true), 1, &mut totals);
        assert_eq!(cell.count, [3., 4., 2., 2., 2., 1.]);
        assert_eq!(cell.peak, 3.);
    }
}
