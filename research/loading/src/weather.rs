//! Daily surface fields. Interpolate pressure at terrain height, never a
//! reduction to sea level. The complete previous days are reanalysis estimates.
use crate::{dates, stats::mean, verified, Error, Stress};
use serde_json::{json, Value};
use std::path::Path;

const WIDTH: usize = 144;
const HEIGHT: usize = 73;
const CELLS: usize = WIDTH * HEIGHT;
const STEP: f64 = 2.5;

pub struct Weather {
    land: Vec<u8>,
    pressure: Vec<u8>,
    temperature: Vec<u8>,
}

pub struct Location(pub [(usize, f64); 4]);

fn value(data: &[u8], i: usize) -> f64 {
    let start = i * 4;
    f32::from_le_bytes(data[start..start + 4].try_into().unwrap()).into()
}

impl Location {
    pub fn new(lat: f64, lon: f64) -> Self {
        let x = lon.rem_euclid(360.) / STEP;
        let y = (90. - lat) / STEP;
        let (west, north) = (x.floor() as usize % WIDTH, y.floor() as usize);
        let (east, south) = ((west + 1) % WIDTH, (north + 1).min(HEIGHT - 1));
        let (dx, dy) = (x.fract(), y.fract());
        Self([
            (north * WIDTH + west, (1. - dy) * (1. - dx)),
            (north * WIDTH + east, (1. - dy) * dx),
            (south * WIDTH + west, dy * (1. - dx)),
            (south * WIDTH + east, dy * dx),
        ])
    }

    fn at(&self, data: &[u8], day: usize) -> f64 {
        self.0
            .iter()
            .map(|(cell, weight)| value(data, day * CELLS + cell) * weight)
            .sum()
    }

    /// Change ending on the last completed day, for each cyclic shift in
    /// this UTC month. Each candidate uses only its own two preceding days.
    fn changes(&self, data: &[u8], day: i64, start: i64, end: i64) -> Vec<f64> {
        let offset = start - dates::civil(1999, 1, 1);
        let days = end - start;
        (0..days)
            .map(|shift| {
                let i = (offset + (day - start + shift) % days) as usize;
                self.at(data, i - 1) - self.at(data, i - 2)
            })
            .collect()
    }
}

pub struct Changes {
    pub kpa: Vec<f64>,
    pub kelvin: Vec<f64>,
}

impl Changes {
    /// Residual after removing the co-variation over *all* possible days,
    /// without giving the actual event day a special role.
    pub fn adjusted(&self) -> Vec<f64> {
        let (p0, t0) = (mean(&self.kpa), mean(&self.kelvin));
        let variance = self.kpa.iter().map(|p| (p - p0).powi(2)).sum::<f64>();
        let covariance = self
            .kpa
            .iter()
            .zip(&self.kelvin)
            .map(|(p, t)| (p - p0) * (t - t0))
            .sum::<f64>();
        let slope = if variance > 0. {
            covariance / variance
        } else {
            0.
        };
        self.kpa
            .iter()
            .zip(&self.kelvin)
            .map(|(p, t)| t - t0 - slope * (p - p0))
            .collect()
    }
}

/// Vertical traction proxy only. A rise in pressure is compression (negative
/// tensile stress). No conversion of temperature to pressure or fault stress.
pub fn air_load(delta_kpa: f64) -> Stress {
    Stress {
        rr: -delta_kpa,
        ..Stress::default()
    }
}

impl Weather {
    pub fn land(&self, i: usize) -> f64 {
        value(&self.land, i)
    }

    pub fn fraction(&self, lat: f64, lon: f64) -> f64 {
        Location::new(lat, lon).at(&self.land, 0)
    }

    pub fn previous_kpa(&self, i: usize, day: i64) -> f64 {
        let d = (day - 1 - dates::civil(1999, 1, 1)) as usize;
        value(&self.pressure, d * CELLS + i) / 1000.
    }

    /// Independent of earthquake selection. Weight each land grid point by
    /// the area of its spherical cell, including the two polar caps.
    pub fn on_warming_days(&self) -> Value {
        let first = dates::civil(2000, 1, 1) - dates::civil(1999, 1, 1);
        self.warming_from(first as usize)
    }

    fn warming_from(&self, first: usize) -> Value {
        let mut count = 0;
        let (mut rising, mut falling, mut same) = (0., 0., 0.);
        for cell in 0..CELLS {
            if value(&self.land, cell) == 0. {
                continue;
            }
            let lat = 90. - STEP * (cell / WIDTH) as f64;
            let sine = |x: f64| x.clamp(-90., 90.).to_radians().sin();
            let area = sine(lat + STEP / 2.) - sine(lat - STEP / 2.);
            for i in (first * CELLS + cell..self.temperature.len() / 4).step_by(CELLS) {
                if value(&self.temperature, i) > value(&self.temperature, i - CELLS) {
                    count += 1;
                    let p = value(&self.pressure, i) - value(&self.pressure, i - CELLS);
                    if p > 0. {
                        rising += area;
                    } else if p < 0. {
                        falling += area;
                    } else {
                        same += area;
                    }
                }
            }
        }
        let total = rising + falling + same;
        assert!(total > 0.);
        json!({
            "warming_land_grid_days": count,
            "area_weighted_pressure_rise": rising / total,
            "area_weighted_pressure_fall": falling / total,
            "area_weighted_unchanged": same / total
        })
    }

    pub fn read(dir: &Path) -> Result<Self, Error> {
        let manifest: Value = serde_json::from_str(include_str!("../weather.json"))?;
        let load = |file: &str| verified(&dir.join(file), &manifest["outputs"][file]);
        Ok(Self {
            land: load("land.bin")?,
            pressure: load("pressure.bin")?,
            temperature: load("temperature.bin")?,
        })
    }

    pub fn changes(&self, lat: f64, lon: f64, day: i64, start: i64, end: i64) -> Option<Changes> {
        let place = Location::new(lat, lon);
        if place.at(&self.land, 0) < 0.75 {
            return None;
        }
        let mut kpa = place.changes(&self.pressure, day, start, end);
        for p in &mut kpa {
            *p /= 1000.;
        }
        Some(Changes {
            kpa,
            kelvin: place.changes(&self.temperature, day, start, end),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn east_wrap_poles_and_bilinear_interpolation() {
        let mut grid = vec![0.; CELLS];
        grid[0] = 4_f32;
        grid[WIDTH - 1] = 8.;
        grid[CELLS - WIDTH] = 7.;
        let data: Vec<_> = grid.into_iter().flat_map(f32::to_le_bytes).collect();
        let at = |lat, lon| Location::new(lat, lon).at(&data, 0);
        assert_eq!(at(88.75, -1.25), 3.);
        assert_eq!(at(90., 358.75), 6.);
        assert_eq!(at(-90., 360.), 7.);
        assert_eq!(at(23., 180.), at(23., -180.));
    }

    #[test]
    fn previous_days_only_and_pressure_sign() {
        let data: Vec<_> = [97000_f32, 98000., 97500., 120000.]
            .into_iter()
            .flat_map(|p| std::iter::repeat_n(p, CELLS))
            .flat_map(f32::to_le_bytes)
            .collect();
        let day = dates::civil(1999, 1, 3);
        let w = Weather {
            land: 1_f32.to_le_bytes().repeat(CELLS),
            pressure: data.clone(),
            temperature: data,
        };
        let c = w.changes(0., 0., day, day, day + 2).unwrap();
        assert_eq!(c.kpa, [1., -0.5]);
        assert_eq!(air_load(c.kpa[0]).rr, -1.);
        let next = w.changes(0., 0., day + 1, day, day + 2).unwrap();
        assert_eq!(next.kpa, [-0.5, 1.]);
    }

    #[test]
    fn warming_uses_land_area_and_keeps_pressure_ties() {
        let mut land = vec![0_f32; CELLS];
        let mut p = vec![0_f32; CELLS * 2];
        let mut t = p.clone();
        // Two equatorial cells and one half their area at 60 N.
        let equator = 36 * WIDTH;
        let north = 12 * WIDTH;
        for cell in [equator, equator + 1, north, north + 1] {
            land[cell] = 1.;
            t[CELLS + cell] = 1.;
        }
        t[CELLS + north + 1] = -1.;
        t[CELLS + north + 2] = 1.; // Sea
        p[CELLS + equator] = 1.;
        p[CELLS + equator + 1] = -1.;
        let bytes = |v: Vec<f32>| v.into_iter().flat_map(f32::to_le_bytes).collect();
        let w = Weather {
            land: bytes(land),
            pressure: bytes(p),
            temperature: bytes(t),
        };
        let r = w.warming_from(1);
        assert_eq!(r["warming_land_grid_days"], 3);
        assert!((r["area_weighted_unchanged"].as_f64().unwrap() - 0.2).abs() < 1e-12);
    }

    #[test]
    fn temperature_residual_removes_local_pressure_association() {
        let mut c = Changes {
            kpa: vec![1., 2., 3.],
            kelvin: vec![-1., 5., 11.],
        };
        assert_eq!(c.adjusted(), [0.; 3]);
        c.kpa.fill(1.);
        assert_eq!(c.adjusted(), [-6., 0., 6.]);
    }
}
