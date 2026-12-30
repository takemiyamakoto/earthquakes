//! Unquantized NOAA ETOPO 2022 heights. Cell centers every five arcminutes,
//! starting in the south and east of Greenwich. Positive up, in km.
use crate::{verified, Error};
use std::path::Path;

const ROWS: usize = 2160;
const COLS: usize = 4320;

pub struct Bathy {
    data: Vec<u8>,
    poles: [f64; 2],
}

fn km(data: &[u8], row: usize, col: usize) -> f64 {
    let offset = 4 * (row * COLS + col);
    f64::from(f32::from_be_bytes(
        data[offset..offset + 4].try_into().unwrap(),
    )) / 1000.
}

impl Bathy {
    pub fn read(root: &Path) -> Result<Self, Error> {
        let book: serde_json::Value =
            serde_json::from_slice(&std::fs::read(root.join("research/loading/bathy.json"))?)?;
        let data = verified(
            &root.join(".cache/loading/bathy.bin"),
            &book["outputs"]["bathy.bin"],
        )?;
        let grid = Self::new(data)?;
        // Guard the longitude origin, north/south ordering and vertical sign
        // with three sites sampled independently from the original DAP2 data.
        for (lat, lon, expected) in [
            (11.37, 142.59, -10.27830), // Challenger Deep
            (39.74, -104.99, 1.61435),  // Denver
            (-30., -120., -3.70308),    // South Pacific
        ] {
            if (grid.elevation_km(lat, lon) - expected).abs() > 1e-4 {
                return Err("incorrect bathymetry grid registration".into());
            }
        }
        Ok(grid)
    }

    fn new(data: Vec<u8>) -> Result<Self, Error> {
        if data.len() != 4 * ROWS * COLS {
            return Err("incorrect bathymetry grid length".into());
        }
        let poles = [0, ROWS - 1]
            .map(|row| (0..COLS).map(|col| km(&data, row, col)).sum::<f64>() / COLS as f64);
        Ok(Self { data, poles })
    }

    pub fn elevation_km(&self, lat: f64, lon: f64) -> f64 {
        let x = (lon * 12. - 0.5).rem_euclid(COLS as f64);
        let west = x as usize % COLS;
        let east = (west + 1) % COLS;
        let at = |row| {
            km(&self.data, row, west) * (1. - x.fract()) + km(&self.data, row, east) * x.fract()
        };
        let y = (lat.clamp(-90., 90.) + 90.) * 12. - 0.5;
        let last = (ROWS - 1) as f64;
        // Across each polar half-cell, converge to one longitude-independent
        // height at the pole. These are extrapolations from the nearest row.
        if y < 0. {
            return at(0) * (1. + 2. * y) - self.poles[0] * 2. * y;
        }
        if y >= last {
            let weight = 2. * (y - last);
            return at(ROWS - 1) * (1. - weight) + self.poles[1] * weight;
        }
        let row = y as usize;
        at(row) * (1. - y.fract()) + at(row + 1) * y.fract()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn units_centers_interpolation_and_longitude_wrap() {
        assert!(Bathy::new(vec![0; 4]).is_err());
        let mut data = vec![0; 4 * ROWS * COLS];
        let mut set = |row: usize, col: usize, value: f32| {
            let first = 4 * (row * COLS + col);
            data[first..first + 4].copy_from_slice(&value.to_be_bytes());
        };
        set(ROWS / 2 - 1, COLS - 1, -1000.);
        set(ROWS / 2 - 1, 0, -2000.);
        set(ROWS / 2, COLS - 1, -3000.);
        set(ROWS / 2, 0, 4000.);
        set(ROWS / 2 - 1, COLS / 2, -6000.);
        set(0, 0, -4320.);
        set(ROWS - 1, 0, 8640.);
        let grid = Bathy::new(data).unwrap();
        let h = 1. / 24.;
        assert!((grid.elevation_km(h, h) - 4.).abs() < 1e-10);
        assert!((grid.elevation_km(-h, -h) + 1.).abs() < 1e-10);
        for lon in [-360., 0., 360.] {
            assert!((grid.elevation_km(0., lon) + 0.5).abs() < 1e-10);
        }
        for lon in [-180., 180., 540.] {
            assert!((grid.elevation_km(0., lon) + 1.5).abs() < 1e-10);
            assert!((grid.elevation_km(-90., lon) + 0.001).abs() < 1e-10);
            assert!((grid.elevation_km(90., lon) - 0.002).abs() < 1e-10);
        }
    }
}
