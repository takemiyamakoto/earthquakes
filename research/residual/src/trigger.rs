//! Prior-only source and spatial summaries. All geometry is local to a
//! candidate cell, never a future epicenter. See TRIGGERS.md for the units.
use crate::{
    data::{self, Quake, Result},
    geo::R,
    grid::Grid,
};
use std::f64::consts::TAU;

const WEEK: f64 = 7.;
const QUARTER: f64 = 365.25 / 4.;

// The cell is a rectangle in locally scaled longitude and sine latitude.
// The Jacobian is constant, including on the two sides of the date line.
struct Frame {
    lon: f64,
    sin: f64,
    cos: f64,
    east: f64,
    north: f64,
}
impl Frame {
    fn all(grid: &Grid) -> Vec<Self> {
        let mut frames = Vec::with_capacity(grid.len());
        let area = grid.km().powi(2);
        for ring in grid.latlon.chunk_by(|a, b| a[0] == b[0]) {
            let (sin, cos) = ring[0][0].to_radians().sin_cos();
            let east = 0.5 * TAU * R * cos / ring.len() as f64;
            let north = area / (4. * east);
            for &[_, lon] in ring {
                frames.push(Self {
                    lon,
                    sin,
                    cos,
                    east,
                    north,
                });
            }
        }
        frames
    }
    fn offset(&self, lat: f64, lon: f64) -> [f64; 2] {
        let delta = (lon - self.lon + 180.).rem_euclid(360.) - 180.;
        [
            R * self.cos * delta.to_radians(),
            R * (lat.to_radians().sin() - self.sin) / self.cos,
        ]
    }
    // Integral of s / [2 pi (s² + x² + y²)^(3/2)] over the rectangle.
    fn mass(&self, x: f64, y: f64, s: f64) -> f64 {
        let corner = |u: f64, v: f64| (u * v / (s * (s * s + u * u + v * v).sqrt())).atan();
        let (l, r) = (x - self.east, x + self.east);
        let (b, t) = (y - self.north, y + self.north);
        (corner(r, t) + corner(l, b) - corner(l, t) - corner(r, b)) / TAU
    }
}

#[derive(Clone, Copy)]
struct Source {
    t: f64,
    x: f32,
    y: f32,
    own: f32,
    diffuse: f32,
    power: f32,
    spread2: f32,
    inside: bool,
    large: bool,
    free: bool,
    deep: bool,
}

#[derive(Default)]
struct Track {
    ordinary: Vec<Source>,
    provisional: Vec<Source>,
    local: Vec<i32>,
    nearby: Vec<i32>,
}
fn mark(list: &mut Vec<i32>, t: f64) {
    let q = (t / QUARTER).floor() as i32;
    if list.last() != Some(&q) {
        list.push(q);
    }
}
fn quarters(v: &[i32], end: i32) -> f64 {
    (v.partition_point(|q| *q < end) - v.partition_point(|q| *q < end - 39)) as f64
}

// Exact integral of (t + 0.02)^(-1) from age to age+span, in days.
fn omori(age: f64, span: f64) -> f64 {
    (span / (age + 0.02)).ln_1p()
}

#[derive(Default)]
struct Cloud {
    n: f64,
    x: f64,
    y: f64,
    xx: f64,
    yy: f64,
    xy: f64,
}
impl Cloud {
    fn add(&mut self, x: f64, y: f64) {
        self.n += 1.;
        self.x += x;
        self.y += y;
        self.xx += x * x;
        self.yy += y * y;
        self.xy += x * y;
    }
    // The long-axis contrast times the cosine of twice the angle between
    // the long axis and the line from the cloud center to the forecast cell.
    fn alignment(&self) -> f64 {
        if self.n < 2. {
            return 0.;
        }
        let x = self.x / self.n;
        let y = self.y / self.n;
        let xx = self.xx / self.n - x * x;
        let yy = self.yy / self.n - y * y;
        let xy = self.xy / self.n - x * y;
        let projection = (xx - yy) * (x * x - y * y) + 4. * xy * x * y;
        projection / ((xx + yy + 200.) * (x * x + y * y + 100.))
    }
}

pub struct Past {
    tracks: Vec<Track>,
}
impl Past {
    pub fn new(grid: &Grid) -> Result<Self> {
        let mut all = data::full()?;
        all.extend(data::read("data/confirm-2026.csv")?);
        all.extend(data::read(".cache/soon/small.csv")?);
        all.sort_by(|a, b| a.time.total_cmp(&b.time));
        Ok(Self::from_sorted(grid, &all))
    }
    fn from_sorted(grid: &Grid, events: &[Quake]) -> Self {
        assert!(events.windows(2).all(|v| v[0].time <= v[1].time));
        let frames = Frame::all(grid);
        let mut tracks: Vec<_> = (0..grid.len()).map(|_| Track::default()).collect();
        for e in events {
            assert!(e.time < data::civil(2026, 12, 22) as f64);
            if e.mag < 4. {
                continue;
            }
            // Exactly the provisional reports in showcase/src/inputs.rs.
            let sign = |k: f64| {
                if (e.time * k).round() as i64 % 2 == 0 {
                    1.
                } else {
                    -1.
                }
            };
            for rev in [false, true] {
                let (lat, m) = if rev {
                    (
                        (e.lat + sign(86400.) * (10. / R).to_degrees()).clamp(-90., 90.),
                        e.mag + 0.2 * sign(864000.),
                    )
                } else {
                    (e.lat, e.mag)
                };
                if m < 4. {
                    continue;
                }
                let center = grid.index(lat, e.lon);
                let size = 0.5 * 10_f64.powf(0.5 * m - 1.8);
                let spread2 = 64. + size * size;
                let s = spread2.sqrt();
                let power = 10_f64.powf(0.75 * (m - 5.));
                grid.near(lat, e.lon, 100., |c, _| {
                    let f = &frames[c];
                    let [x, y] = f.offset(lat, e.lon);
                    let source = Source {
                        t: e.time,
                        x: x as f32,
                        y: y as f32,
                        own: (power * f.mass(x, y, s)) as f32,
                        diffuse: (power * f.mass(x, y, 2. * s)) as f32,
                        power: power as f32,
                        spread2: spread2 as f32,
                        inside: c == center,
                        large: m >= 5.,
                        free: !data::pinned(e.depth),
                        deep: e.depth >= 70.,
                    };
                    let a = &mut tracks[c];
                    if rev {
                        a.provisional.push(source);
                    } else {
                        a.ordinary.push(source);
                        mark(&mut a.nearby, e.time);
                        if source.inside {
                            mark(&mut a.local, e.time);
                        }
                    }
                });
            }
        }
        Self { tracks }
    }
    /// UTC days since 1970. A cell outside the recent-report gate returns
    /// zeroes. Only the last two days switch to provisional observations.
    pub fn features(&self, cell: usize, day: usize, h: usize, delayed: bool) -> [f32; 10] {
        assert!(matches!(h, 1 | 7 | 30));
        assert!(day >= data::year(2000) as usize && day + h <= data::civil(2026, 12, 22) as usize);
        let t = day as f64;
        let a = &self.tracks[cell];
        let cut = if delayed { t - 2. } else { t };
        let start = a.ordinary.partition_point(|p| p.t < t - WEEK);
        let stop = a.ordinary.partition_point(|p| p.t < cut);
        let provisional = if delayed {
            let l = a.provisional.partition_point(|p| p.t < cut);
            let r = a.provisional.partition_point(|p| p.t < t);
            &a.provisional[l..r]
        } else {
            &[]
        };
        let ready = provisional
            .iter()
            .filter(|p| t - p.t > if p.large { 1. / 24. } else { 1. });
        let recent = a.ordinary[start..stop].iter().chain(ready);
        let mut cloud = Cloud::default();
        let (mut load, mut broad, mut peak, mut young) = (0., 0., 0., 0.);
        let (mut known, mut deep, mut inside) = (0., 0., 0.);
        let mut anchor = None;
        for p in recent.clone() {
            let age = t - p.t;
            let pulse = omori(age, h as f64);
            let w = pulse * p.own as f64;
            load += w;
            broad += pulse * p.diffuse as f64;
            if w > peak {
                peak = w;
                anchor = Some(p);
            }
            if age < 0.25 {
                young += w;
            }
            if p.free {
                known += w;
                if p.deep {
                    deep += w;
                }
            }
            inside += f64::from(p.inside);
            cloud.add(p.x as f64, p.y as f64);
        }
        let Some(parent) = anchor else {
            return [0.; 10];
        };
        let age = t - parent.t;
        let span = (0.5 * age).min(1.);
        let before = omori(0., age);
        let late_fraction = omori(age - span, span) / before;
        let normal = omori(0., WEEK);
        let expected = parent.power as f64 * before / normal;
        let (mut post, mut late) = (0., 0.);
        let scale2 = 25. * 25. + parent.spread2 as f64;
        for p in recent.filter(|p| p.t > parent.t) {
            let dx = p.x as f64 - parent.x as f64;
            let dy = p.y as f64 - parent.y as f64;
            let w = (-0.5 * (dx * dx + dy * dy) / scale2).exp();
            post += w;
            if t - p.t <= span {
                late += w;
            }
        }
        let end = ((t - WEEK) / QUARTER).floor() as i32;
        let offset = h as f64 * normal;
        let per_day = load / offset + 1e-6;
        [
            per_day.ln(),
            (per_day / (broad / offset + 1e-6)).ln(),
            peak / load,
            young / load,
            deep / (known + 0.1 * load),
            ((0.5 + late) / (0.5 + post * late_fraction)).ln(),
            ((1. + post) / (1. + expected)).ln(),
            ((1. + inside) / (8. + cloud.n)).ln(),
            cloud.alignment(),
            ((1. + quarters(&a.local, end)) / (8. + quarters(&a.nearby, end))).ln(),
        ]
        .map(|v| v as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::{ecef, unit};

    fn source(t: f64, m: f64, p: [f64; 2]) -> Quake {
        let [lat, lon] = p;
        Quake {
            id: String::new(),
            time: t,
            lat,
            lon,
            depth: 80.,
            mag: m,
            unit: unit(lat, lon),
            at: ecef(lat, lon, 80.),
        }
    }

    #[test]
    fn cell_area_pulse_and_mass_units() {
        let frame = Frame {
            lon: 0.,
            sin: 0.,
            cos: 1.,
            east: 1.,
            north: 1.,
        };
        assert!((frame.mass(0., 0., 1.) - 1. / 3.).abs() < 1e-14);
        assert!(frame.mass(2., 0., 1.) < frame.mass(0., 0., 1.));
        assert!((frame.mass(-2., 3., 1.) - frame.mass(2., 3., 1.)).abs() < 1e-14);
        let g = Grid::new(320);
        let frames = Frame::all(&g);
        assert!(frames
            .iter()
            .all(|f| (4. * f.east * f.north - g.km().powi(2)).abs() < 1e-8));
        assert!((omori(0., 0.02) - 2_f64.ln()).abs() < 1e-14);
        assert!((omori(0., 1.) + omori(1., 6.) - omori(0., 7.)).abs() < 1e-14);
        assert!(omori(0.1, 1.) > omori(1., 1.));
    }

    #[test]
    fn alignment_distinguishes_the_long_axis() {
        let mut along = Cloud::default();
        let mut across = Cloud::default();
        for x in [-20., 0., 20.] {
            along.add(45. + x, 0.);
            across.add(45., x);
        }
        assert!(along.alignment() > 0.);
        assert!((along.alignment() + across.alignment()).abs() < 1e-12);
    }

    #[test]
    fn antimeridian_and_deleting_future_origins() {
        let g = Grid::new(320);
        let day = data::year(2010) as usize;
        let t = day as f64;
        let c = g.index(0.25, -179.95);
        let p = [g.latlon[c][0], 179.99];
        let mut rows = vec![
            source(t - 200., 5., g.latlon[c]),
            source(t - 7., 4.5, p),
            source(t - 0.125, 5.5, p),
        ];
        let a = Past::from_sorted(&g, &rows);
        rows.push(source(t, 7.8, g.latlon[c]));
        rows.push(source(t + 0.1, 7., p));
        rows.push(source(t + 113., 5.2, g.latlon[c]));
        let b = Past::from_sorted(&g, &rows);
        for delayed in [false, true] {
            for h in [1, 7, 30] {
                let v = a.features(c, day, h, delayed);
                assert_eq!(v, b.features(c, day, h, delayed));
                assert!(v.iter().all(|z| z.is_finite()));
                assert!(v[2] > 0.5 && v[2] < 1.);
                assert_eq!(v[2], v[3]);
                assert!(v[4] > 0.9);
                assert!(v[9] > (1_f32 / 8.).ln());
            }
        }
    }

    #[test]
    fn provisional_gate_depth_and_horizon() {
        let g = Grid::new(320);
        let day = data::year(2010) as usize;
        let t = day as f64;
        let c = g.index(6., 127.);
        let p = g.latlon[c];
        let mut row = source(t - 1., 4.5, p);
        row.depth = 100.; // Exact reporting default.
        let a = Past::from_sorted(&g, &[row]);
        let v = a.features(c, day, 1, false);
        assert!(v[1] > 0. && v[0] > a.features(c, day, 7, false)[0]);
        assert_eq!(v[2], 1.);
        assert_eq!(v[4], 0.);
        assert_eq!(a.features(c, day, 1, true), [0.; 10]);
        let b = Past::from_sorted(&g, &[source(t - 1.5, 4.5, p)]);
        let shifted = [p[0] + (10. / R).to_degrees(), p[1]];
        let manual = Past::from_sorted(&g, &[source(t - 1.5, 4.7, shifted)]);
        assert_eq!(
            b.features(c, day, 1, true),
            manual.features(c, day, 1, false)
        );
    }

    #[test]
    fn post_parent_timing_and_distinct_quarters() {
        let g = Grid::new(320);
        let day = data::year(2010) as usize;
        let t = day as f64;
        let c = g.index(6., 127.);
        let p = g.latlon[c];
        let after = |age| {
            let q = [source(t - 4., 6.5, p), source(t - age, 4., p)];
            Past::from_sorted(&g, &q).features(c, day, 1, false)
        };
        assert!(after(0.8)[5] > 0.);
        assert!(after(3.)[5] < 0.);
        let mut active = vec![];
        for q in [5., 6., 6., 7., 7., 44., 45.] {
            mark(&mut active, q * QUARTER);
        }
        assert_eq!(quarters(&active, 45), 3.);
    }
}
