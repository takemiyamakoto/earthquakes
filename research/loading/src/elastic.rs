//! Stress from distributed surface pressures. Depth and distance in km.
//! All six components are in kPa, tension positive, axes up, south, east.
use crate::weather::Location;
use crate::{ephem, verified, Error, Event, Weather};
use num_complex::Complex64 as C;
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::path::Path;

pub type Tensor = [f64; 6]; // uu ss ee us ue se
pub type Wave = [C; 6];
pub const NU: f64 = 0.25;
pub(crate) const WATER_KPA_PER_M: f64 = 1025. * 9.81 / 1000.;
const COLS: usize = 2880;

pub fn grid(root: &Path, name: &str, len: usize) -> Result<Vec<u8>, Error> {
    let manifest: serde_json::Value = serde_json::from_slice(&std::fs::read(
        root.join(format!("research/loading/{name}.json")),
    )?)?;
    let file = format!("{name}.bin");
    let data = verified(
        &root.join(".cache/loading").join(&file),
        &manifest["outputs"][&file],
    )?;
    if data.len() != len * 8 {
        return Err(format!("wrong grid size for {file}").into());
    }
    Ok(data)
}

pub fn complex(data: &[u8], index: usize) -> C {
    let v = &data[index * 8..index * 8 + 8];
    let read = |x: &[u8]| f32::from_le_bytes(x.try_into().unwrap()) as f64;
    C::new(read(&v[..4]), read(&v[4..]))
}

/// Geographic point at a tangent-plane offset, using a spherical great circle.
pub fn offset(lat: f64, lon: f64, south: f64, east: f64) -> (f64, f64) {
    let r = south.hypot(east);
    if r == 0. {
        return (lat, lon);
    }
    let (s, c) = lat.to_radians().sin_cos();
    let (u, v) = (r / 6371.).sin_cos();
    let x = c * v + s * u * south / r;
    let y = u * east / r;
    let z = s * v - c * u * south / r;
    (
        z.atan2(x.hypot(y)).to_degrees(),
        lon + y.atan2(x).to_degrees(),
    )
}

/// Radial integrals of Boussinesq's four point-load stresses (Verruijt,
/// eqs 28.1–4), with r dr included. Compression positive here only.
fn primitive(t: f64) -> [f64; 4] {
    let u = t.hypot(1.);
    let a = 1. - 2. * NU;
    let vertical = -u.powi(-3);
    let radial = -3. / u - vertical - a * u.ln_1p();
    let transverse = a * (u.ln_1p() + 1. / u);
    [vertical, radial, transverse, (t / u).powi(3)]
}

/// Each ring spans a fixed increment in asinh(r/depth). Integrate the
/// kernel radially and sample the load at sector midpoints.
pub(crate) fn sectors(
    e: &Event,
    radius: f64,
    rings: usize,
    angles: usize,
    mut visit: impl FnMut(f64, f64, Tensor),
) {
    assert!(e.depth > 0.);
    let step = (radius / e.depth).asinh() / rings as f64;
    let mut prev = primitive(0.);
    for j in 0..rings {
        let r = e.depth * ((j as f64 + 0.5) * step).sinh();
        let next = primitive(((j + 1) as f64 * step).sinh());
        let [z, h, b, q] = std::array::from_fn(|i| (prev[i] - next[i]) / angles as f64);
        prev = next;
        for k in 0..angles {
            let (east, south) = (TAU * (k as f64 + 0.5) / angles as f64).sin_cos();
            let (lat, lon) = offset(e.lat, e.lon, r * south, r * east);
            // Both the outward ray from the load and positive down reverse
            // when expressed as the bearing to the load and local up.
            visit(
                lat,
                lon,
                [
                    z,
                    b + (h - b) * south * south,
                    b + (h - b) * east * east,
                    q * south,
                    q * east,
                    (h - b) * south * east,
                ],
            );
        }
    }
}

/// Greenwich arguments and approximate nodal modulations, in the order
/// M2, S2, K1, O1. Grid coefficients already contain the negative phase lag.
pub fn phases(t: f64) -> [C; 4] {
    let a = ephem::arguments(t);
    let g = 360. * t.rem_euclid(1.);
    let tau = g - a.elongation;
    let n = a.node.to_radians();
    let (s, c) = n.sin_cos();
    let (s2, c2) = (2. * n).sin_cos();
    let wave = |amp, deg: f64| C::from_polar(amp, deg.to_radians());
    [
        wave(1. - 0.037 * c, 2. * tau - 2.1 * s),
        wave(1., 2. * g),
        wave(
            1.006 + 0.115 * c - 0.009 * c2,
            tau + a.longitude + 90. - 8.9 * s + 0.7 * s2,
        ),
        wave(
            1.009 + 0.187 * c - 0.015 * c2,
            tau - a.longitude - 90. + 10.8 * s - 1.3 * s2,
        ),
    ]
}

pub struct Ocean(Vec<u8>);

impl Ocean {
    pub fn read(root: &Path) -> Result<Self, Error> {
        Ok(Self(grid(root, "ocean", 1441 * COLS * 4)?))
    }

    /// Interpolate pressure phasors. Dry neighbors exert no water load.
    pub fn pressure(&self, lat: f64, lon: f64) -> [C; 4] {
        self.map_height(lat, lon, |_, v| v)
    }

    /// Apply any change to the wet nodes in metres, before interpolation.
    pub(crate) fn map_height(&self, lat: f64, lon: f64, change: impl Fn(usize, C) -> C) -> [C; 4] {
        let x = lon.rem_euclid(360.) * 8.;
        let y = (90. - lat) * 8.;
        let mut p = [C::default(); 4];
        for (row, wy) in [(y as usize, 1. - y.fract()), (y as usize + 1, y.fract())] {
            for (col, wx) in [(x as usize, 1. - x.fract()), (x as usize + 1, x.fract())] {
                let base = (row.min(1440) * COLS + col % COLS) * 4;
                for (k, q) in p.iter_mut().enumerate() {
                    let v = complex(&self.0, base + k);
                    if v.is_finite() {
                        *q += change(k, v) * (WATER_KPA_PER_M * wx * wy);
                    }
                }
            }
        }
        p
    }
}

#[derive(Default)]
pub struct Surface {
    tide: [Wave; 4],
    air: BTreeMap<usize, Tensor>,
}

impl Surface {
    /// Precompute the linear transfer from each atmospheric node and tide
    /// harmonic once. At sea assume an ideal inverted barometer for air.
    pub fn new(
        e: &Event,
        ocean: &Ocean,
        weather: Option<&Weather>,
        radius: f64,
        rings: usize,
        angles: usize,
    ) -> Self {
        let mut out = Self::default();
        sectors(e, radius, rings, angles, |lat, lon, kernel| {
            for (wave, p) in out.tide.iter_mut().zip(ocean.pressure(lat, lon)) {
                for (v, w) in wave.iter_mut().zip(kernel) {
                    *v += w * p;
                }
            }
            let Some(weather) = weather else {
                return;
            };
            for (cell, weight) in Location::new(lat, lon).0 {
                if weather.land(cell) == 0. {
                    continue;
                }
                for (v, w) in out.air.entry(cell).or_default().iter_mut().zip(kernel) {
                    *v += w * weight;
                }
            }
        });
        out
    }

    pub fn water(&self, t: f64) -> Tensor {
        let mut water = [0.; 6];
        for (wave, phase) in self.tide.iter().zip(phases(t)) {
            for (v, h) in water.iter_mut().zip(wave) {
                *v += (phase * h).re;
            }
        }
        water
    }

    pub fn at(&self, t: f64, weather: &Weather) -> [Tensor; 2] {
        let mut air = [0.; 6];
        for (&cell, weights) in &self.air {
            let p = weather.previous_kpa(cell, t.floor() as i64);
            for (v, w) in air.iter_mut().zip(weights) {
                *v += p * w;
            }
        }
        [self.water(t), air]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::example;

    #[test]
    fn unit_disk_agrees_with_boussinesq_and_shear_cancels() {
        let e = example(0., 0.);
        for radius in [1., 15., 500.] {
            let mut sum = [0.; 6];
            sectors(&e, radius, 32, 48, |_, _, k| {
                for (a, b) in sum.iter_mut().zip(k) {
                    *a += b;
                }
            });
            let cos = e.depth / e.depth.hypot(radius);
            let horizontal = -0.5 * (1. + 2. * NU - 2. * (1. + NU) * cos + cos.powi(3));
            assert!((sum[0] + 1. - cos.powi(3)).abs() < 1e-12);
            for v in &sum[1..3] {
                assert!((v - horizontal).abs() < 1e-12);
            }
            assert!(sum[3..].iter().all(|v| v.abs() < 1e-12));
        }
    }

    #[test]
    fn an_eastern_load_produces_negative_up_east_shear() {
        let e = example(0., 179.9);
        let mut ue = 0.;
        sectors(&e, 100., 16, 24, |_, lon, k| {
            if lon > e.lon {
                ue += k[4]
            }
        });
        assert!(ue < -0.2);
        assert!(offset(0., 179.9, 0., 50.).1 > 180.);
        let (lat, lon) = offset(89.9, 0., -50., 0.);
        assert!(lat < 89.9 && (lon.abs() - 180.).abs() < 1e-10);
    }

    #[test]
    fn water_units_and_solar_period() {
        assert!((WATER_KPA_PER_M - 10.05525).abs() < 1e-10);
        let a = phases(10957.);
        assert!((a[1] - 1.).norm() < 1e-10);
        assert!((phases(10957.25)[1] + 1.).norm() < 1e-10);
        assert!((a[0] - phases(10957.5)[0]).norm() > 0.1);
    }

    #[test]
    fn greenwich_factors_agree_with_independent_tidal_prediction() {
        // UTide 0.3.1, 45 degrees N with nodal corrections and zero lags.
        // The few small satellites absent from the approximation here
        // change these complex factors by less than 0.015.
        for (date, expected) in [
            (
                "2000-01-01T00:00Z",
                [
                    (-0.719258, 0.726324),
                    (0.998821, 0.001802),
                    (0.942494, 0.033441),
                    (-0.660249, 0.626432),
                ],
            ),
            (
                "2007-06-15T06:00Z",
                [
                    (-0.963075, -0.076855),
                    (-1.002221, 0.000804),
                    (-0.084155, -1.105093),
                    (0.157341, -1.159657),
                ],
            ),
        ] {
            let got = phases(crate::dates::parse(date).unwrap());
            for (v, (a, b)) in got.into_iter().zip(expected) {
                assert!((v - C::new(a, b)).norm() < 0.015, "{date} {v}");
            }
        }
    }
}
