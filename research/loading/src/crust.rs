//! CRUST1.0 one-degree columns. The origin for solid thickness is the
//! top of the sediments or crystalline rock, independent of sea level.
use crate::{verified, Error};
use std::path::Path;

const ROWS: usize = 180;
const COLS: usize = 360;
const LAYERS: usize = 7;
const CELL_BYTES: usize = 8 * LAYERS;

#[derive(Clone, Copy, Debug)]
pub struct Layer {
    /// Infinite only for the upper mantle half-space.
    pub thickness_km: f64,
    pub shear_gpa: f64,
    pub nu: f64,
}

fn column(bytes: &[u8]) -> Vec<Layer> {
    let mut layers = Vec::with_capacity(LAYERS);
    for (i, row) in bytes.chunks_exact(8).enumerate() {
        let [h, vp, vs, rho]: [f64; 4] = std::array::from_fn(|j| {
            f64::from(u16::from_le_bytes([row[2 * j], row[2 * j + 1]])) / 100.
        });
        let thickness_km = if i == LAYERS - 1 {
            f64::INFINITY
        } else if h == 0. {
            continue;
        } else {
            h
        };
        // Density in g/cm³ times squared speed in (km/s)² gives GPa.
        let p = vp * vp;
        let s = vs * vs;
        layers.push(Layer {
            thickness_km,
            shear_gpa: rho * s,
            nu: (p - 2. * s) / (2. * (p - s)),
        });
    }
    layers
}

/// Containing cell, using the CRUST1.0 point reader boundary convention.
/// The last row includes the South Pole. Longitude wraps at the dateline.
fn index(lat: f64, lon: f64) -> usize {
    let row = ((90. - lat) as usize).min(ROWS - 1);
    let col = (lon + 180.).rem_euclid(360.) as usize % COLS;
    row * COLS + col
}

pub struct Crust(Vec<u8>);

impl Crust {
    pub fn read(root: &Path) -> Result<Self, Error> {
        let book: serde_json::Value =
            serde_json::from_slice(&std::fs::read(root.join("research/loading/crust.json"))?)?;
        let data = verified(
            &root.join(".cache/loading/crust.bin"),
            &book["outputs"]["crust.bin"],
        )?;
        if data.len() != ROWS * COLS * CELL_BYTES {
            return Err("unexpected CRUST1.0 grid size".into());
        }
        Ok(Self(data))
    }

    /// Top down, excluding water, ice and absent layers. The last entry
    /// gives the half-space beneath the Moho.
    pub fn profile(&self, lat: f64, lon: f64) -> Vec<Layer> {
        let i = index(lat, lon) * CELL_BYTES;
        column(&self.0[i..i + CELL_BYTES])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn center_boundaries_poles_and_wrap() {
        assert_eq!(index(89.5, -179.5), 0);
        assert_eq!(index(90., 180.), 0);
        assert_eq!(index(-90., 179.99), ROWS * COLS - 1);
        assert_eq!(index(0., 0.), 90 * COLS + 180);
        assert_eq!(index(-45., 181.), index(-45., -179.));
    }

    #[test]
    fn absent_layers_skip_undefined_velocities_and_mantle_is_unbounded() {
        let mut bytes = [0; CELL_BYTES];
        // Vp = 6.00 km/s, Vs = 3.50 km/s, density = 2.72 g/cm³.
        for (i, h) in [(3, 1464_u16), (6, 0)] {
            for (j, value) in [h, 600, 350, 272].iter().enumerate() {
                let start = i * 8 + j * 2;
                bytes[start..start + 2].copy_from_slice(&value.to_le_bytes());
            }
        }
        let profile = column(&bytes);
        assert_eq!(profile.len(), 2);
        assert_eq!(profile[0].thickness_km, 14.64);
        assert!(profile[1].thickness_km.is_infinite());
        assert!((profile[0].shear_gpa - 33.32).abs() < 1e-12);
        assert!((profile[0].nu - 11.5 / 47.5).abs() < 1e-12);
    }
}
