//! One row per large earthquake: what was known when it struck, and how many
//! aftershocks followed. Inputs read only earlier events.
use std::collections::HashMap;
use std::path::Path;

pub const DAY: f64 = 7.;
const P: f64 = 1.1;
const C: f64 = 0.01;
const FLOOR: f64 = 4.8;
/// Quiet times are capped at the shortest history any parent has.
const REACH: f64 = 17. * 365.25;

#[derive(Clone, Copy, Debug)]
pub struct Quake {
    pub t: f64,
    pub lat: f64,
    pub lon: f64,
    pub z: f64,
    pub m: f64,
}

/// Inputs in order, each with the group it is tested with.
pub const INPUTS: [(&str, &str); 19] = [
    ("size", "size"),
    ("own depth", "depth"),
    ("typical depth", "depth"),
    ("on a slab", "slab"),
    ("depth below slab top", "slab"),
    ("slab dip", "slab"),
    ("crust thickness", "crust"),
    ("background rate", "activity"),
    ("past 30 days", "activity"),
    ("days since last", "activity"),
    ("earlier parents' record", "record"),
    ("local share of M5.3+", "mix"),
    ("years since an equal", "renewal"),
    ("thrust", "style"),
    ("strike-slip", "style"),
    ("fault along slab", "interface"),
    ("non-double-couple", "shape"),
    ("slow centroid", "slowness"),
    ("mb minus Mw", "richness"),
];
pub const FIRST: usize = 13;

#[derive(Clone, Debug)]
pub struct Row {
    pub q: Quake,
    pub year: i32,
    /// Counts of M4.8+ and M5.0+, with their backgrounds.
    pub count: [f64; 2],
    pub ground: [f64; 2],
    /// Omori integral over the counted time, 1 for a full window after M6.
    pub share: f64,
    pub x: Vec<f64>,
    pub mechanism: bool,
}

pub fn days(iso: &str) -> f64 {
    let n = |a: usize, b: usize| iso[a..b].parse::<f64>().unwrap();
    let (y, m, d) = (n(0, 4) as i64, n(5, 7) as i64, n(8, 10) as i64);
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let date = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    let s: f64 = iso[17..].trim_end_matches('Z').parse().unwrap();
    date as f64 + (n(11, 13) * 3600. + n(14, 16) * 60. + s) / 86_400.
}

pub fn year(t: f64) -> i32 {
    let mut y = 1970 + (t / 365.2425) as i32;
    while days(&format!("{y:04}-01-01T00:00:00Z")) > t {
        y -= 1;
    }
    while days(&format!("{:04}-01-01T00:00:00Z", y + 1)) <= t {
        y += 1;
    }
    y
}

pub fn read(root: &Path) -> Vec<Quake> {
    let mut out = vec![];
    for name in [
        ".cache/soon/old.csv",
        "data/history.csv",
        "data/catalog.csv",
        "data/confirm-2026.csv",
    ] {
        let mut r = csv::Reader::from_path(root.join(name)).unwrap();
        for row in r.records().map(Result::unwrap) {
            let f = |i: usize| row[i].parse::<f64>().unwrap_or(10.);
            out.push(Quake {
                t: days(&row[1]),
                lat: f(2),
                lon: f(3),
                z: f(4).max(0.),
                m: f(5),
            });
        }
    }
    out.retain(|q| q.m >= FLOOR - 1e-9);
    out.sort_by(|a, b| a.t.total_cmp(&b.t));
    assert!(out.last().unwrap().t < days("2027-01-01T00:00:00Z"));
    out
}

pub fn far(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (p, q) = (a.0.to_radians(), b.0.to_radians());
    let (u, v) = (((q - p) / 2.).sin(), ((b.1 - a.1).to_radians() / 2.).sin());
    2. * 6371. * (u * u + p.cos() * q.cos() * v * v).sqrt().min(1.).asin()
}

fn length(m: f64) -> f64 {
    10f64.powf(0.59 * m - 2.44)
}
fn inside(center: &Quake, size: f64, q: &Quake) -> bool {
    let l = length(size);
    (center.lat - q.lat).abs() * 111. <= 31. + l
        && (center.z - q.z).abs() <= l.max(60.)
        && far((center.lat, center.lon), (q.lat, q.lon)) <= 30. + l
}

/// Hours after which M4.8 counts are taken as complete, in days.
pub fn wait(m: f64) -> f64 {
    let hours = if m <= 7. {
        1.
    } else if m <= 7.5 {
        1. + 22. * (m - 7.)
    } else {
        (12. + 24. * (m - 7.5)).min(24.)
    };
    hours / 24.
}
fn omori(from: f64, to: f64) -> f64 {
    let g = |t: f64| (t + C).powf(1. - P) / (1. - P);
    (g(to) - g(from)).max(0.)
}
fn fixed(z: f64) -> bool {
    [0., 5., 10., 15., 33., 35.].contains(&z)
}
fn median(mut v: Vec<f64>) -> Option<f64> {
    v.sort_by(f64::total_cmp);
    (!v.is_empty()).then(|| v[v.len() / 2])
}

/// Depth of a slab top and its upward normal.
type Top = (f64, [f64; 3]);
/// Slab2 tops on the 0.2 degree nodes.
pub struct Slabs(HashMap<(i32, i32), Vec<Top>>);
impl Slabs {
    pub fn read(root: &Path) -> Self {
        let mut grid: HashMap<(String, i32, i32), f64> = HashMap::new();
        let mut r = csv::Reader::from_path(root.join("data/reference/slab2.csv")).unwrap();
        for row in r.records().map(Result::unwrap) {
            let f = |i: usize| row[i].parse::<f64>().unwrap();
            let key = |v: f64| (v * 5.).round() as i32;
            grid.insert((row[0].into(), key(f(1)), key(f(2))), f(3));
        }
        let mut out: HashMap<(i32, i32), Vec<Top>> = HashMap::new();
        let mut keys: Vec<_> = grid.keys().cloned().collect();
        keys.sort();
        for (s, a, o) in keys {
            let z = grid[&(s.clone(), a, o)];
            let at = |i: i32, j: i32| grid.get(&(s.clone(), a + i, o + j)).copied();
            let slope = |lo: Option<f64>, hi: Option<f64>, km: f64| match (lo, hi) {
                (Some(l), Some(h)) => (h - l) / (2. * km),
                (Some(l), None) => (z - l) / km,
                (None, Some(h)) => (h - z) / km,
                _ => 0.,
            };
            let ns = 0.2 * 111.2;
            let ew = ns * (f64::from(a) / 5.).to_radians().cos().max(0.05);
            let (e, n) = (
                slope(at(0, -1), at(0, 1), ew),
                slope(at(-1, 0), at(1, 0), ns),
            );
            let norm = (1. + e * e + n * n).sqrt();
            out.entry((a, o))
                .or_default()
                .push((z, [e / norm, n / norm, 1. / norm]));
        }
        Self(out)
    }
    /// The slab whose top is nearest in depth at this place.
    fn find(&self, lat: f64, lon: f64, z: f64) -> Option<Top> {
        let key = ((lat * 5.).round() as i32, (lon * 5.).round() as i32);
        let key = (key.0, if key.1 >= 900 { key.1 - 1800 } else { key.1 });
        self.0
            .get(&key)?
            .iter()
            .copied()
            .min_by(|a, b| (a.0 - z).abs().total_cmp(&(b.0 - z).abs()))
    }
}

pub struct Mechanism {
    t: f64,
    lat: f64,
    lon: f64,
    mw: f64,
    mb: f64,
    shift: f64,
    moment: f64,
    eigen: [(f64, f64); 3],
    planes: [(f64, f64); 2],
}

pub fn mechanisms(root: &Path) -> Vec<Mechanism> {
    let text = std::fs::read(root.join(".cache/sources/gcmt/jan76_dec20.ndk")).unwrap();
    let text = String::from_utf8_lossy(&text);
    let lines: Vec<&str> = text.lines().collect();
    let mut out = vec![];
    for g in lines.chunks_exact(5) {
        let get =
            |s: &str, a: usize, b: usize| s.get(a..b).and_then(|v| v.trim().parse::<f64>().ok());
        let date = g[0][5..15].replace('/', "-");
        // A few origin times carry 60.0 seconds.
        let clock = g[0][16..26].trim().replace(' ', "0");
        let t = days(&format!("{date}T{clock}Z"));
        let words: Vec<f64> = g[4][3..]
            .split_whitespace()
            .filter_map(|w| w.parse().ok())
            .collect();
        let power = get(g[3], 0, 2).unwrap();
        let moment = words[9] * 10f64.powf(power);
        out.push(Mechanism {
            t,
            lat: get(g[0], 26, 33).unwrap(),
            lon: get(g[0], 33, 41).unwrap(),
            mb: get(g[0], 47, 51).unwrap_or(0.),
            mw: (moment.log10() - 16.1) / 1.5,
            shift: get(g[2], 9, 18).unwrap(),
            moment,
            eigen: [0, 3, 6].map(|i| (words[i], words[i + 1])),
            planes: [(words[10], words[11]), (words[13], words[14])],
        });
    }
    out.sort_by(|a, b| a.t.total_cmp(&b.t));
    out
}

fn crust(root: &Path) -> HashMap<(i32, i32), f64> {
    let out = std::process::Command::new("unzip")
        .arg("-p")
        .arg(root.join(".cache/sources/crust1/depthtomoho.xyz.zip"))
        .output()
        .unwrap();
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(|l| {
            let v: Vec<f64> = l.split_whitespace().map(|w| w.parse().unwrap()).collect();
            ((v[1].floor() as i32, v[0].floor() as i32), -v[2])
        })
        .collect()
}

/// Expected direct aftershocks of a typical parent, for the record only.
/// Rough constants from general knowledge, never tuned here.
fn typical(m: f64) -> f64 {
    0.8 * 10f64.powf(0.9 * (m - 6.))
}

pub struct World {
    pub quakes: Vec<Quake>,
    pub slabs: Slabs,
    pub moho: HashMap<(i32, i32), f64>,
    pub mechanisms: Vec<Mechanism>,
}
impl World {
    pub fn read(root: &Path) -> Self {
        Self {
            quakes: read(root),
            slabs: Slabs::read(root),
            moho: crust(root),
            mechanisms: mechanisms(root),
        }
    }

    pub fn rows(&self) -> Vec<Row> {
        let from = days("1990-01-01T00:00:00Z");
        let end = days("2026-12-21T00:00:00Z") - DAY;
        let ids: Vec<usize> = (0..self.quakes.len())
            .filter(|&i| {
                let q = &self.quakes[i];
                q.m >= 6. - 1e-9 && q.t >= from && q.t < end && self.leads(i)
            })
            .collect();
        let mut rows = curved_patches::parallel::map(&ids, |&i| self.row(i));
        // Earlier parents' record, completed windows only.
        for i in 0..rows.len() {
            let (mut seen, mut due) = (1f64, 1f64);
            for j in 0..i {
                let (a, b) = (&rows[j], &rows[i].q);
                if a.q.t + DAY < b.t
                    && (a.q.z - b.z).abs() < 100.
                    && far((a.q.lat, a.q.lon), (b.lat, b.lon)) < 300.
                {
                    seen += (a.count[0] - a.ground[0]).max(0.);
                    due += typical(a.q.m) * a.share;
                }
            }
            rows[i].x[10] = (seen / due).ln();
        }
        rows
    }

    /// No equal or larger shock in whose zone this one falls, in the year before.
    fn leads(&self, i: usize) -> bool {
        let q = &self.quakes[i];
        !self.quakes[..i]
            .iter()
            .rev()
            .take_while(|o| q.t - o.t <= 365.)
            .any(|o| o.m >= q.m && inside(o, o.m, q))
    }

    fn row(&self, i: usize) -> Row {
        let q = self.quakes[i];
        let near = |r: f64, dz: f64| {
            self.quakes[..i].iter().filter(move |o| {
                (o.lat - q.lat).abs() * 111. <= r + 1.
                    && (o.z - q.z).abs() <= dz
                    && far((o.lat, o.lon), (q.lat, q.lon)) <= r
            })
        };
        let start = days("1973-01-01T00:00:00Z");
        let zone: Vec<&Quake> = self.quakes[..i]
            .iter()
            .filter(|o| inside(&q, q.m, o))
            .collect();
        let ground = [4.8, 5.].map(|floor| {
            let until = q.t - 365.;
            let mut spans: Vec<i64> = zone
                .iter()
                .filter(|o| o.t < until && o.m >= floor - 1e-9)
                .map(|o| ((o.t - start) / 30.) as i64)
                .collect();
            spans.dedup();
            (spans.len() as f64 + 0.5) / ((until - start) / 30.) / 30.
        });
        let first = wait(q.m);
        let (mut count, mut last) = ([0.; 2], DAY);
        for o in &self.quakes[i + 1..] {
            let age = o.t - q.t;
            if age > DAY {
                break;
            }
            if !inside(&q, q.m, o) {
                continue;
            }
            if age > first {
                count[0] += 1.;
                count[1] += f64::from(u8::from(o.m >= 5. - 1e-9));
            }
            if o.m >= q.m {
                last = age;
                break;
            }
        }
        let share = omori(first, last.max(first)) / omori(wait(6.), DAY);
        let span = (last - first).max(0.);
        let typical = median(
            near(100., 1000.)
                .filter(|o| !fixed(o.z))
                .map(|o| o.z)
                .collect(),
        )
        .unwrap_or(q.z);
        let z = if fixed(q.z) { typical } else { q.z };
        let slab = self.slabs.find(q.lat, q.lon, z);
        let on = f64::from(u8::from(slab.is_some()));
        let recent = zone.iter().filter(|o| q.t - o.t <= 30.).count() as f64;
        let quiet = zone.last().map_or(REACH, |o| (q.t - o.t).min(REACH));
        let equal = zone
            .iter()
            .rev()
            .find(|o| o.m >= q.m)
            .map_or(REACH, |o| (q.t - o.t).min(REACH));
        let (mut some, mut large) = (0., 0.);
        for o in near(200., 100.) {
            some += 1.;
            large += f64::from(u8::from(o.m >= 5.3 - 1e-9));
        }
        let expected = some * 10f64.powf(-0.5);
        let moho = self.moho[&(
            (q.lat.floor() as i32).clamp(-90, 89),
            ((q.lon + 180.).rem_euclid(360.) - 180.).floor() as i32,
        )];
        let mut x = vec![
            q.m - 6.,
            (1. + z / 10.).ln(),
            (1. + typical / 10.).ln(),
            on,
            slab.map_or(0., |s| ((z - s.0) / 20.).clamp(-4., 4.)),
            slab.map_or(0., |s| (1. - s.1[2] * s.1[2]).sqrt()),
            moho / 10.,
            ground[0].ln(),
            (1. + recent).ln(),
            quiet.max(0.01).ln(),
            0.,
            ((large + 3.) / (expected + 3.)).ln(),
            (equal / 365.25).max(0.01).ln(),
        ];
        let found = self
            .mechanisms
            .iter()
            .filter(|c| {
                (c.t - q.t).abs() < 90. / 86_400.
                    && far((c.lat, c.lon), (q.lat, q.lon)) < 200.
                    && (c.mw - q.m).abs() < 1.
            })
            .min_by(|a, b| (a.t - q.t).abs().total_cmp(&(b.t - q.t).abs()));
        if let Some(c) = found {
            // Eigenvalues are listed as T, N, P axes with their plunges.
            let lift = |k: usize| c.eigen[k].1.to_radians().sin().powi(2);
            let along = slab.map_or(0., |s| {
                c.planes
                    .iter()
                    .map(|&(strike, dip)| {
                        let (f, d) = (strike.to_radians(), dip.to_radians());
                        let n = [d.sin() * f.cos(), -d.sin() * f.sin(), d.cos()];
                        n.iter().zip(s.1).map(|(a, b)| a * b).sum::<f64>()
                    })
                    .fold(0f64, f64::max)
            });
            let top = c.eigen[0].0.abs().max(c.eigen[2].0.abs());
            let half = 1.05e-8 * c.moment.cbrt();
            x.extend([
                lift(0),
                lift(1),
                along,
                (c.eigen[1].0 / top).abs(),
                (c.shift.max(0.3) / half).ln(),
                if c.mb > 0. { c.mb - c.mw } else { -0.2 },
            ]);
        }
        Row {
            q,
            year: year(q.t),
            count,
            ground: ground.map(|g| g * span),
            share,
            mechanism: found.is_some(),
            x,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates() {
        assert_eq!(days("1970-01-02T12:00:00Z"), 1.5);
        assert_eq!(days("2000-03-01T00:00:00.000Z"), 11017.);
        assert_eq!(year(days("2023-12-31T23:59:59Z")), 2023);
        assert_eq!(year(days("2024-01-01T00:00:00Z")), 2024);
    }
    #[test]
    fn distances_cross_the_antimeridian() {
        assert!((far((0., 179.5), (0., -179.5)) - 111.19).abs() < 0.1);
    }
    #[test]
    fn waits_grow_with_size() {
        assert_eq!(wait(6.), 1. / 24.);
        assert!((wait(7.5) - 0.5).abs() < 1e-12);
        assert!((wait(9.) - 1.).abs() < 1e-12);
    }
    /// Later earthquakes may change counts but never an input.
    #[test]
    fn inputs_read_only_the_past() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        if !root.join(".cache/soon/old.csv").exists() {
            return;
        }
        let world = World::read(&root);
        let cut = days("2004-12-26T01:00:00Z");
        let rows = world.rows();
        let world = World {
            quakes: world.quakes.iter().copied().filter(|q| q.t < cut).collect(),
            ..world
        };
        let past = world.rows();
        assert!(past.len() > 1000);
        for (a, b) in rows.iter().zip(&past) {
            assert_eq!(a.q.t, b.q.t);
            assert_eq!(a.x, b.x);
            if a.q.t < cut - DAY {
                assert_eq!(a.count, b.count);
            }
        }
    }
}
