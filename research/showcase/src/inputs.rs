//! Feature construction owns a prefix of the catalog. A label cannot be
//! passed to a feature constructor. Store only the changes to the offset.
use crate::{
    data::{self, year, Quake, Result},
    forcing::{Clock, Site},
    grid::Grid,
};
use std::collections::BTreeMap;
pub const F: usize = 16;
pub const TERMS: [&str; F] = [
    "Log Soon daily count",
    "Log Soon / Next",
    "Age of last report",
    "Largest recent magnitude",
    "Seven-day activity",
    "Activity in first 24 hours",
    "Distance to closest epicenter",
    "Local concentration",
    "Nearby history",
    "Size of new reports",
    "Small-report deficit",
    "Large-event masking",
    "Equilibrium interference",
    "Ocean load",
    "Ocean mean square",
    "Delayed load",
];
pub const MASK_DETECTION: u16 = 3 << 10;
pub const MASK_TIDE: u16 = 15 << 12;
pub const MASK_OCEAN: u16 = 14 << 12;
pub const MASK_LAG: u16 = 1 << 15;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct X {
    pub v: [f32; F],
    pub shifted: [f32; 4],
    pub support: f32,
}
#[derive(Clone, Copy)]
pub struct Row {
    pub x: X,
    pub mu: f64,
    pub y: u16,
    pub day: u16,
    pub cell: u32,
}
#[derive(Clone, Copy, Debug)]
struct Point {
    t: f64,
    mag: f64,
    r: f64,
}
pub struct Record {
    past: Vec<Vec<Point>>,
    revised: Vec<Vec<Point>>,
    labels: Vec<(f64, usize)>,
}
#[derive(Clone, Copy, Default)]
struct Activity {
    n: f64,
    day: f64,
    age: f64,
    peak: f64,
    nearest: f64,
    inner: f64,
    small: f64,
    big: f64,
    deficit: f64,
    hide: f64,
    sum_mag: f64,
}
pub struct Issue {
    pub when: f64,
    pub days: f64,
    pub active: Vec<bool>,
    pub recent: Vec<usize>,
    clock: Clock,
    placebo: Clock,
    summaries: BTreeMap<usize, Activity>,
}
impl Record {
    fn make(grid: &Grid, all: &[Quake]) -> Self {
        let mut out = Self {
            past: vec![vec![]; grid.len()],
            revised: vec![vec![]; grid.len()],
            labels: vec![],
        };
        assert!(all.windows(2).all(|p| p[0].time <= p[1].time));
        for e in all {
            assert!(e.time < crate::study::last());
            if e.mag < 4. {
                continue;
            }
            if e.mag >= 5. {
                out.labels.push((e.time, grid.index(e.lat, e.lon)))
            }
            // Perturb provisional epicenters 10 km N/S. Choose the sign
            // deterministically from origin time, independently of future rows.
            let north = if (e.time * 86400.).round() as i64 % 2 == 0 {
                1.
            } else {
                -1.
            };
            let sign = if (e.time * 864000.).round() as i64 % 2 == 0 {
                1.
            } else {
                -1.
            };
            for rev in [false, true] {
                let lat = if rev {
                    (e.lat + north * (10. / 6371_f64).to_degrees()).clamp(-90., 90.)
                } else {
                    e.lat
                };
                let mag = e.mag + if rev { 0.2 * sign } else { 0. };
                if mag < 4. {
                    continue;
                }
                let lists = if rev { &mut out.revised } else { &mut out.past };
                grid.near(lat, e.lon, 100., |i, r| {
                    lists[i].push(Point { t: e.time, mag, r })
                });
            }
        }
        out
    }
    pub fn new(grid: &Grid) -> Result<Self> {
        let mut events = data::full()?;
        events.extend(data::read("data/confirm-2026.csv")?);
        events.extend(data::read(crate::trial::SMALL)?);
        events.sort_by(|a, b| a.time.total_cmp(&b.time));
        Ok(Self::make(grid, &events))
    }
    pub fn outcomes(&self, issue: &Issue) -> Vec<u16> {
        let mut y = vec![0; self.past.len()];
        let a = self.labels.partition_point(|p| p.0 < issue.when);
        let b = self
            .labels
            .partition_point(|p| p.0 < issue.when + issue.days);
        for &(_, c) in &self.labels[a..b] {
            y[c] += 1;
        }
        y
    }
    pub fn issue(&self, t: f64, h: f64, delay: bool) -> Issue {
        assert!(t >= year(2000) && [1., 7., 30.].contains(&h) && t + h <= crate::study::last());
        let mut issue = Issue {
            when: t,
            days: h,
            active: vec![false; self.past.len()],
            recent: vec![],
            clock: Clock::new(t, h),
            placebo: Clock::new(t + 5.25, h),
            summaries: BTreeMap::new(),
        };
        for (i, past) in self.past.iter().enumerate() {
            let mut a = Activity {
                nearest: 100.,
                age: 7.,
                ..Activity::default()
            };
            let mut add = |e: &Point| {
                let age = t - e.t;
                if age <= 0. || (delay && age <= if e.mag >= 5. { 1. / 24. } else { 1. }) {
                    return;
                }
                if age <= 30. && e.mag >= 5. {
                    issue.active[i] = true;
                }
                if age <= 7. {
                    a.n += 1.;
                    a.day += f64::from(age <= 1.);
                    a.age = a.age.min(age);
                    a.peak = a.peak.max(e.mag);
                    a.nearest = a.nearest.min(e.r);
                    a.sum_mag += e.mag - 4.;
                    a.inner += f64::from(e.r <= 40.);
                    if e.mag >= 6. {
                        a.hide = a.hide.max(0.5 * e.mag - 1.05 - 1.19 * age.log10() - 4.);
                    }
                }
            };
            let l = past.partition_point(|e| e.t < t - 30.);
            let r = past.partition_point(|e| e.t < t - if delay { 2. } else { 0. });
            for e in &past[l..r] {
                add(e)
            }
            if delay {
                let v = &self.revised[i];
                let from = v.partition_point(|e| e.t < t - 2.);
                let to = v.partition_point(|e| e.t < t);
                for e in &v[from..to] {
                    add(e)
                }
            }
            if a.n == 0. {
                continue;
            }
            let l = past.partition_point(|e| e.t < t - 1095.);
            let r = past.partition_point(|e| e.t < t - 7.);
            for e in &past[l..r] {
                if e.mag < 4.75 {
                    a.small += 1.
                } else {
                    a.big += 1.
                }
            }
            a.deficit = ((a.small + 8.) / (a.big + 4.) / 2.).ln();
            issue.recent.push(i);
            issue.summaries.insert(i, a);
        }
        issue
    }
}
impl Issue {
    pub fn features(&self, site: Site, i: usize, soon: f64, next: f64) -> X {
        let a = self.summaries[&i];
        let hist = a.small + a.big;
        let [beat, load, power, lag] = self.clock.at(site);
        let v = [
            (soon / self.days).ln(),
            (soon / next).ln(),
            (a.age * 24.).ln_1p(),
            a.peak,
            a.n.ln_1p(),
            ((a.day + 0.25) / (a.n + 1.75)).ln(),
            a.nearest / 100.,
            (a.inner + 0.5) / (a.n + 1.),
            hist.ln_1p(),
            a.sum_mag / a.n,
            a.deficit,
            a.hide,
            beat,
            load,
            power,
            lag,
        ];
        X {
            v: v.map(|v| v as f32),
            shifted: self.placebo.at(site).map(|v| v as f32),
            support: ((hist + a.n) / (hist + a.n + 8.)).sqrt() as f32,
        }
    }
}
pub fn deep(grid: &Grid) -> Result<Vec<bool>> {
    let mut deep = vec![false; grid.len()];
    let mut reader = csv::Reader::from_path(data::root().join("data/reference/slab2.csv"))?;
    for r in reader.deserialize::<(String, f64, f64, f64)>() {
        let (_, lat, lon, depth) = r?;
        if depth >= 70. {
            deep[grid.index(lat, lon)] = true;
        }
    }
    Ok(deep)
}
#[cfg(test)]
mod tests {
    use super::*;
    fn quake(t: f64, m: f64) -> Quake {
        let p = crate::geo::unit(0., 179.99);
        Quake {
            id: String::new(),
            lat: 0.,
            lon: 179.99,
            depth: 12.,
            mag: m,
            time: t,
            at: p,
            unit: p,
        }
    }
    #[test]
    fn future_and_same_instant_do_not_change_inputs() {
        let g = Grid::new(320);
        let t = year(2010);
        let mut all = vec![quake(t - 4., 4.7), quake(t - 0.5, 4.1)];
        let old = Record::make(&g, &all);
        all.extend([quake(t, 7.), quake(t + 0.5, 5.4), quake(t + 1., 6.)]);
        let many = Record::make(&g, &all);
        let c = g.index(0., -179.99);
        for delay in [false, true] {
            let a = old.issue(t, 1., delay);
            let b = many.issue(t, 1., delay);
            assert_eq!(a.active, b.active);
            assert_eq!(a.recent, b.recent);
            assert!(a.recent.contains(&c));
            assert_eq!(a.summaries[&c].n, if delay { 1. } else { 2. });
            for &i in &a.recent {
                let x = |u: &Issue| u.features(Site::default(), i, 0.004, 0.005);
                assert_eq!(x(&a), x(&b));
            }
            assert_eq!(many.outcomes(&b).iter().sum::<u16>(), 2);
        }
    }
    #[test]
    fn receivers_available() {
        let v = crate::forcing::receivers().unwrap();
        assert!(v.len() > 10000);
    }
}
