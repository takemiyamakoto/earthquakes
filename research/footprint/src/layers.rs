//! Training features. Each channel is updated only up to the issue date.
use crate::data::{root, Result};
use crate::geo::{geodetic, unit};
use crate::grid::{deposit, Grid};
use curved_patches::{dot, parallel, Mixture, Patch};
use serde::Deserialize;

pub const COLUMNS: [&str; 11] = [
    "M4.8+ since 1973, 45 km",
    "M4.8+ since 1973, 150 km",
    "M4.0–4.79 since 1973, 60 km",
    "M4.8+ previous two years, 60 km",
    "M5.5+ since 1973, 90 km",
    "1900–1972, 150 km",
    "NOAA through 1899, 250 km",
    "projected 3D density",
    "share deeper than 70 km",
    "dip",
    "curvature",
];
pub const BASE: usize = 7;

#[derive(Deserialize)]
pub struct Epicenter {
    time: String,
    pub latitude: f64,
    pub longitude: f64,
    pub depth: Option<f64>,
    pub mag: f64,
}
impl Epicenter {
    pub fn year(&self) -> i64 {
        self.time[..4].parse().expect("verified ComCat year")
    }
}

pub fn locations() -> Result<Vec<Epicenter>> {
    let mut reader = csv::Reader::from_path(root().join(".cache/footprint/history.csv"))?;
    let mut rows = vec![];
    for row in reader.deserialize::<Epicenter>() {
        let e = row?;
        if e.year() >= 2024 || e.mag < 4.0 {
            return Err("invalid training record".into());
        }
        // Use the pre-1900 NOAA archive alone in the overlapping early years.
        if e.year() >= 1900 {
            rows.push(e);
        }
    }
    if !rows.windows(2).all(|p| p[0].time <= p[1].time) {
        return Err("unordered epicenters".into());
    }
    Ok(rows)
}

pub struct History {
    pub channels: [Vec<f64>; BASE],
    pub ancient: usize,
}
impl History {
    pub fn new(grid: &Grid) -> Result<Self> {
        let mut channels = std::array::from_fn(|_| vec![0.; grid.len()]);
        let mut ancient = 0;
        let mut reader = csv::Reader::from_path(root().join("data/footprint-ancient.csv"))?;
        for row in reader.deserialize::<(i32, f64, f64, u64)>() {
            let (year, lat, lon, _) = row?;
            if year >= 1900 {
                return Err("overlapping historical sources".into());
            }
            deposit(grid, &mut channels[6], lat, lon, 250., 1.);
            ancient += 1;
        }
        Ok(Self { channels, ancient })
    }
    pub fn advance(&mut self, grid: &Grid, new: &[Epicenter], issue: i64) {
        self.channels[3].fill(0.);
        for e in new {
            let year = e.year();
            assert!(year < issue);
            let mut add = |k: usize, width| {
                deposit(
                    grid,
                    &mut self.channels[k],
                    e.latitude,
                    e.longitude,
                    width,
                    1.,
                )
            };
            if year < 1973 {
                add(5, 150.);
            } else if e.mag < 4.8 {
                add(2, 60.);
            } else {
                add(0, 45.);
                add(1, 150.);
                if year >= issue - 2 {
                    add(3, 60.);
                }
                if e.mag >= 5.5 {
                    add(4, 90.);
                }
            }
        }
    }
}

// Low-discrepancy quadrature over a patch's two Gaussian coordinates and
// normal residual, in the same frame as the cutaway. A sample contributes
// only its fitted mass, never an observed or simulated target earthquake.
pub fn reverse(mut i: usize, base: usize) -> f64 {
    let mut place = 1.;
    let mut value = 0.;
    while i > 0 {
        place /= base as f64;
        value += place * (i % base) as f64;
        i /= base;
    }
    value
}
pub fn project(grid: &Grid, p: &Patch, n: usize) -> Vec<(usize, [f64; 4])> {
    let mass = p.weight / n as f64;
    let mut points = vec![];
    for i in 1..=n {
        let r = (-2. * reverse(i, 2).ln()).sqrt();
        let (s, c) = (std::f64::consts::TAU * reverse(i, 3)).sin_cos();
        let (u, v) = (p.spread[0] * r * c, p.spread[1] * r * s);
        let w = p.height(u, v)
            + p.sigma
                * (-2. * reverse(i, 5).ln()).sqrt()
                * (std::f64::consts::TAU * reverse(i, 7)).cos();
        let [lat, lon, z] = geodetic(p.world([u, v, w]));
        if !(0. ..=700.).contains(&z) {
            continue;
        }
        let dip = dot(unit(lat, lon), p.normal(u, v)).abs().min(1.).acos();
        let bend = (100. * p.curvatures(u, v)[0].abs()).ln_1p();
        points.push((
            grid.index(lat, lon),
            [
                mass,
                if z > 70. { mass } else { 0. },
                mass * dip,
                mass * bend,
            ],
        ));
    }
    points
}
pub fn geometry(grid: &Grid, fit: &Mixture) -> Vec<[f64; 4]> {
    let mut raw = vec![[0.; 4]; grid.len()];
    for points in parallel::map(&fit.patches, |p| {
        project(grid, p, 2048 + (524288. * p.weight).round() as usize)
    }) {
        for (i, values) in points {
            for j in 0..4 {
                raw[i][j] += values[j];
            }
        }
    }
    // Blur the discrete projection slightly to reduce sampling and cell-edge artifacts.
    let mut out = vec![[0.; 4]; grid.len()];
    for (i, &[lat, lon]) in grid.latlon.iter().enumerate() {
        if raw[i][0] == 0. {
            continue;
        }
        let mut kernel = vec![];
        let mut total = 0.;
        grid.near(lat, lon, 175., |k, d| {
            let w = (-0.5 * (d / 45.).powi(2)).exp();
            kernel.push((k, w));
            total += w;
        });
        for (k, w) in kernel {
            for j in 0..4 {
                out[k][j] += raw[i][j] * w / total;
            }
        }
    }
    out
}

pub struct Map {
    pub x: Vec<Vec<f64>>,
    pub prior: Vec<f64>,
}
pub fn map(history: &History, shape: &[[f64; 4]]) -> Map {
    let n = shape.len() as f64;
    let sums = history
        .channels
        .each_ref()
        .map(|c| c.iter().sum::<f64>().max(1.));
    let mut x = vec![];
    let mut prior = vec![];
    for (i, g) in shape.iter().enumerate() {
        let q = |j: usize| history.channels[j][i] / sums[j];
        prior.push(0.80 * q(0) + 0.18 * q(1) + 0.02 / n);
        let mut v: Vec<f64> = (0..BASE).map(|k| (n * q(k)).ln_1p()).collect();
        v.push((n * g[0]).ln_1p());
        // Shrink poorly supported ratios by one mean cell of background.
        for &value in &g[1..] {
            v.push(value / (g[0] + 1. / n));
        }
        x.push(v);
    }
    Map { x, prior }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn curved_projection_preserves_mass_and_depth_across_the_dateline() {
        let grid = Grid::new(72);
        let patch = Patch {
            origin: crate::geo::ecef(0., 180., 200.),
            axes: crate::geo::enu(0., 180.),
            spread: [120., 40.],
            weight: 0.16,
            n: 150.,
            sigma: 5.,
            coef: [0., 0., 0., 0.0002, 0., 0.],
        };
        let fit = Mixture {
            patches: vec![patch],
            ..Default::default()
        };
        let cells = geometry(&grid, &fit);
        for k in [0, 1] {
            assert!((cells.iter().map(|v| v[k]).sum::<f64>() - 0.16).abs() < 1e-9);
        }
        for lon in [179., -179.] {
            let v = cells[grid.index(0., lon)];
            assert!(v[0] > 0.001 && v[2] > 0. && v[3] > 0.);
        }
    }
}
