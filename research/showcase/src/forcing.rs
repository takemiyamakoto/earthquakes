//! Forecastable equilibrium-tide proxies. Conditions are integrated over
//! the issue, never looked up at an earthquake. See METHODS.md for limits.
use crate::{
    data::{root, year, Result},
    grid::Grid,
};
use curved_patches::parallel;
use std::{f64::consts::TAU, fs};

#[derive(Clone, Copy)]
pub struct Receiver {
    available: f64,
    lat: f64,
    lon: f64,
    depth: f64,
    // Vertical component of shear plus 0.4 times the mean effective normal
    // projection on the two possible planes. Positive tension.
    projection: f64,
}
fn released(record: &str, y: i64) -> f64 {
    let earliest = year(y + 2);
    let Some(date) = record.get(66..74).and_then(|v| v.parse::<i64>().ok()) else {
        return earliest;
    };
    let yyyy = date / 10000;
    if !(1976..=2026).contains(&yyyy) {
        return earliest;
    }
    earliest.max(crate::data::civil(yyyy, date / 100 % 100, date % 100) as f64 + 1.)
}
pub fn receivers() -> Result<Vec<Receiver>> {
    let mut out = vec![];
    for name in [
        ".cache/sources/gcmt/jan76_dec20.ndk",
        ".cache/loading/later.ndk",
    ] {
        let text = fs::read_to_string(root().join(name))?;
        let lines = text.lines().collect::<Vec<_>>();
        assert!(lines.len().is_multiple_of(5));
        for e in lines.chunks_exact(5) {
            let y: i64 = e[0][5..9].parse()?;
            assert!((1976..=2025).contains(&y));
            let f = |s: &str| s.trim().parse::<f64>();
            let [lat, lon, depth] = [f(&e[2][22..29])?, f(&e[2][34..42])?, f(&e[2][48..53])?];
            if &e[2][59..63] != "FREE"
                || crate::data::pinned(depth)
                || !(1.0..=700.).contains(&depth)
            {
                continue;
            }
            let [t, p] =
                [f(&e[4][11..14])?, f(&e[4][41..44])?].map(|v| v.to_radians().sin().powi(2));
            // Even the last centroid of a calendar year waits a full year.
            let available = released(e[2], y);
            out.push(Receiver {
                available,
                lat,
                lon,
                depth,
                projection: 0.5 * (t - p) + 0.2 * (t + p),
            });
        }
    }
    Ok(out)
}
#[derive(Clone, Copy, Default)]
pub struct Site {
    // Angular factors for the semidiurnal equilibrium load.
    cos: f64,
    sin: f64,
    wet: f64,
    wet2: f64,
    dry: f64,
}
fn water(data: &[u8], lat: f64, lon: f64) -> bool {
    let row = (((90. - lat) * 12.).round() as usize).min(2159);
    let col = ((lon.rem_euclid(360.) * 12.).round() as usize) % 4320;
    let i = 2 * (row * 4320 + col);
    i16::from_be_bytes([data[i], data[i + 1]]) < 0
}
// Fraction of vertical Boussinesq loading, using the fact that the
// cumulative radial weight is 1 - [1 + (r/z)^2]^(-3/2).
fn loading(data: &[u8], lat: f64, lon: f64, z: f64) -> f64 {
    let (s, c) = lat.to_radians().sin_cos();
    let mut wet = 0.;
    for i in 0..6 {
        let q = (i as f64 + 0.5) / 6.;
        let angle = (z / 6371.) * ((1. - q).powf(-2. / 3.) - 1.).sqrt();
        let (a, b) = angle.sin_cos();
        for j in 0..12 {
            let (u, v) = (TAU * (j as f64 + 0.5) / 12.).sin_cos();
            let lat = (s * b + c * a * v).clamp(-1., 1.).asin();
            let lon = lon + (u * a).atan2(c * b - s * a * v).to_degrees();
            if water(data, lat.to_degrees(), lon) {
                wet += 1. / 72.
            }
        }
    }
    wet
}
pub fn sites(grid: &Grid, prior: &[Receiver], start: f64) -> Result<Vec<Site>> {
    let relief = fs::read(root().join(".cache/showcase/v1/ETOPO5.DAT"))?;
    assert_eq!(relief.len(), 18662400);
    let mut bins = vec![[[0.; 4]; 3]; grid.len()];
    for r in prior.iter().filter(|r| r.available <= start) {
        grid.near(r.lat, r.lon, 220., |i, d| {
            let a = &mut bins[i][usize::from(r.depth > 40.) + usize::from(r.depth > 150.)];
            let w = (-0.5 * (d / 100.).powi(2)).exp();
            a[0] += w;
            a[1] += w * r.depth;
            a[2] += w * r.projection;
            a[3] += w * r.projection.powi(2);
        });
    }
    let ids: Vec<_> = (0..grid.len()).collect();
    Ok(parallel::map(&ids, |&i| {
        let [lat, lon] = grid.latlon[i];
        let (sin, cos) = (2. * lon.to_radians()).sin_cos();
        let mut site = Site {
            cos,
            sin,
            ..Site::default()
        };
        let total = bins[i].iter().map(|v| v[0]).sum::<f64>() + 4.;
        let latitude = lat.to_radians().cos().powi(2);
        for [w, z, m, m2] in bins[i] {
            if w == 0. {
                continue;
            }
            let k = loading(&relief, lat, lon, z / w) * latitude;
            site.dry += latitude.powi(2) * m2 / total;
            site.wet -= 10.05525 * k * m / total;
            site.wet2 += 10.05525_f64.powi(2) * k * k * m2 / total;
        }
        site
    }))
}
#[derive(Clone, Copy)]
pub struct Clock {
    wave: [f64; 2],
    lag: [f64; 2],
    power: [f64; 3],
}
fn sinc(x: f64) -> f64 {
    if x.abs() < 1e-9 {
        1.
    } else {
        x.sin() / x
    }
}
impl Clock {
    pub fn new(start: f64, h: f64) -> Self {
        // Fixed TT–UTC approximation, to avoid using future Earth rotation.
        let t = start + 0.5 * h;
        let c = (t + 64. / 86400. - 10957.5) / 36525.;
        let node = (125.0445479 - 1934.1362891 * c + 0.0020754 * c * c).to_radians();
        let d = 297.8501921 + 445267.1114034 * c - 0.0018819 * c * c;
        let g = 720. * t.fract();
        let phase = [g - 2. * d - 2.1 * node.sin(), g].map(f64::to_radians);
        let a = [0.242334 * (1. - 0.037 * node.cos()), 0.112841];
        let w = [TAU * 86400. / 44714.16, TAU * 2.];
        let mut out = Self {
            wave: [0.; 2],
            lag: [0.; 2],
            power: [0.; 3],
        };
        for j in 0..2 {
            let amp = a[j] * sinc(w[j] * h / 2.);
            // Hydraulic delay scenario for L=100 m and D=1 m²/s.
            let lag = 100. * (w[j] / (2. * 86400.)).sqrt();
            for (dest, angle, scale) in [
                (&mut out.wave, phase[j], amp),
                (&mut out.lag, phase[j] - lag, amp * (-lag).exp()),
            ] {
                dest[0] += scale * angle.cos();
                dest[1] -= scale * angle.sin();
            }
            for k in 0..2 {
                let b = 0.5 * a[j] * a[k];
                out.power[0] += b * sinc((w[j] - w[k]) * h / 2.) * (phase[j] - phase[k]).cos();
                let amp = b * sinc((w[j] + w[k]) * h / 2.);
                out.power[1] += amp * (phase[j] + phase[k]).cos();
                out.power[2] -= amp * (phase[j] + phase[k]).sin();
            }
        }
        out
    }
    pub fn at(&self, site: Site) -> [f64; 4] {
        let (c, s) = (site.cos, site.sin);
        let p = self.power[0] + (c * c - s * s) * self.power[1] + 2. * c * s * self.power[2];
        let avg = |v: [f64; 2]| site.wet * (v[0] * c + v[1] * s);
        [site.dry * p, avg(self.wave), site.wet2 * p, avg(self.lag)]
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn release_floor() {
        let late = format!("{}S-20240503130200", " ".repeat(64));
        assert_eq!(released(&late, 2021), crate::data::civil(2024, 5, 4) as f64);
        assert_eq!(released(&late, 2024), year(2026));
        assert_eq!(released("missing", 2001), year(2003));
    }
    #[test]
    fn integrate() {
        let site = Site {
            cos: 1.,
            sin: 0.,
            dry: 1.,
            wet: 1.,
            wet2: 1.,
        };
        for h in [1., 7., 30.] {
            let a = Clock::new(12000., h).at(site);
            let mut b = [0.; 4];
            let n = 2000;
            for i in 0..n {
                let w = Clock::new(12000. + h * (i as f64 + 0.5) / n as f64, 0.).at(site);
                for k in 0..4 {
                    b[k] += w[k] / n as f64;
                }
            }
            for k in 0..4 {
                assert!((a[k] - b[k]).abs() < 0.0001, "{a:?} {b:?}")
            }
        }
        assert_eq!(Clock::new(15000., 1.).at(Site::default()), [0.; 4]);
    }
    #[test]
    fn load_and_wrap() {
        let mut grid = vec![0; 18662400];
        assert_eq!(loading(&grid, 1., 0., 25.), 0.);
        grid.fill(255);
        assert!((loading(&grid, 1., 180., 25.) - 1.).abs() < 1e-10);
        assert_eq!(water(&grid, 0., -180.), water(&grid, 0., 180.));
    }
}
