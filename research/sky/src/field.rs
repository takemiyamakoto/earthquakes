//! The Earth's main magnetic field at the surface, from the International
//! Geomagnetic Reference Field.
//!
//! `scripts/sky.py` fetches the coefficients. They are given every five years
//! since 1900, in nT, for a sphere of 6371.2 km, up to degree 13.
use crate::series::{root, Result};

const FILE: &str = ".cache/sources/igrf/igrf14coeffs.txt";
const RADIUS: f64 = 6371.2;
const DEGREE: usize = 13;
/// First year of the model, and the years between its epochs.
pub const FIRST: i64 = 1900;
pub const EVERY: i64 = 5;
/// 1900 to 2025.
pub const EPOCHS: usize = 26;

/// Coefficients g and h by degree and order for one epoch.
#[derive(Clone)]
struct Epoch {
    g: [[f64; DEGREE + 1]; DEGREE + 1],
    h: [[f64; DEGREE + 1]; DEGREE + 1],
}

pub struct Field(Vec<Epoch>);

/// The field in nT, towards the north, the east and down, on the axes of the
/// sphere and not of the ellipsoid. The size is the same on both.
pub type Arrow = [f64; 3];

pub fn size(v: Arrow) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

impl Field {
    pub fn load() -> Result<Self> {
        let path = root().join(FILE);
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("{}: {e}. Run scripts/sky.py first", path.display()))?;
        Self::read(&text)
    }

    fn read(text: &str) -> Result<Self> {
        let mut rows = text.lines().filter(|l| !l.starts_with('#'));
        rows.next().ok_or("no names of models")?;
        let years: Vec<&str> = rows
            .next()
            .ok_or("no years")?
            .split_whitespace()
            .skip(3)
            .collect();
        for k in 0..EPOCHS {
            let want = (FIRST + EVERY * k as i64) as f64;
            let year: f64 = years.get(k).ok_or("too few years")?.parse()?;
            if year != want {
                return Err(format!("{year} where {want} should be").into());
            }
        }
        let none = Epoch {
            g: [[0.; DEGREE + 1]; DEGREE + 1],
            h: [[0.; DEGREE + 1]; DEGREE + 1],
        };
        let mut out = vec![none; EPOCHS];
        let mut read = 0;
        for row in rows.filter(|l| !l.trim().is_empty()) {
            let p: Vec<&str> = row.split_whitespace().collect();
            // Every epoch, and a rate of change for the years after the last.
            if p.len() != 3 + EPOCHS + 1 {
                return Err(format!("{} words in {row:?}", p.len()).into());
            }
            let (n, m): (usize, usize) = (p[1].parse()?, p[2].parse()?);
            if n == 0 || n > DEGREE || m > n {
                return Err(format!("degree {n} and order {m}").into());
            }
            for (k, e) in out.iter_mut().enumerate() {
                let v: f64 = p[3 + k].parse()?;
                match p[0] {
                    "g" => e.g[n][m] = v,
                    "h" => e.h[n][m] = v,
                    c => return Err(format!("a coefficient named {c}").into()),
                }
            }
            read += 1;
        }
        // g and h for every order, less h at order zero.
        if read != DEGREE * (DEGREE + 2) {
            return Err(format!("{read} coefficients").into());
        }
        Ok(Self(out))
    }

    /// The field at sea level, for a latitude on the WGS84 ellipsoid.
    pub fn at(&self, epoch: usize, lat: f64, lon: f64) -> Arrow {
        const A: f64 = 6_378.137;
        const B: f64 = 6_356.752_314;
        let (s, c) = lat.to_radians().sin_cos();
        let across = A * A / (A * A * c * c + B * B * s * s).sqrt();
        let (x, z) = (across * c, across * (B / A).powi(2) * s);
        self.on_sphere(epoch, x.hypot(z), z.atan2(x), lon.to_radians())
    }

    /// The gradient of the potential at a distance in km and a latitude on the
    /// sphere, in radians.
    fn on_sphere(&self, epoch: usize, r: f64, lat: f64, lon: f64) -> Arrow {
        let e = &self.0[epoch];
        // x is the cosine of the colatitude and s its sine, never quite zero.
        let (x, s) = (lat.sin(), lat.cos().max(1e-9));
        // Schmidt's functions p and their slopes d by colatitude.
        let mut p = [[0.; DEGREE + 1]; DEGREE + 1];
        let mut d = [[0.; DEGREE + 1]; DEGREE + 1];
        p[0][0] = 1.;
        for n in 1..=DEGREE {
            for m in 0..=n {
                let (a, b) = (n as f64, m as f64);
                if m == n {
                    let k = if n == 1 {
                        1.
                    } else {
                        (1. - 1. / (2. * a)).sqrt()
                    };
                    p[n][n] = k * s * p[n - 1][n - 1];
                    d[n][n] = k * (s * d[n - 1][n - 1] + x * p[n - 1][n - 1]);
                } else {
                    let root = (a * a - b * b).sqrt();
                    let (mut q, mut t) = (0., 0.);
                    if n > m + 1 {
                        let k = ((a - 1.).powi(2) - b * b).sqrt();
                        (q, t) = (k * p[n - 2][m], k * d[n - 2][m]);
                    }
                    let k = 2. * a - 1.;
                    p[n][m] = (k * x * p[n - 1][m] - q) / root;
                    d[n][m] = (k * (x * d[n - 1][m] - s * p[n - 1][m]) - t) / root;
                }
            }
        }
        let [mut north, mut east, mut down] = [0.; 3];
        for n in 1..=DEGREE {
            let far = (RADIUS / r).powi(n as i32 + 2);
            for m in 0..=n {
                let (sin, cos) = (m as f64 * lon).sin_cos();
                let (g, h) = (e.g[n][m], e.h[n][m]);
                let along = g * cos + h * sin;
                north += far * along * d[n][m];
                east += far * m as f64 * (g * sin - h * cos) * p[n][m] / s;
                down -= far * (n as f64 + 1.) * along * p[n][m];
            }
        }
        [north, east, down]
    }

    /// Longitude of the north pole of the centred dipole, and its latitude first.
    #[cfg(test)]
    pub fn pole(&self, epoch: usize) -> [f64; 2] {
        let e = &self.0[epoch];
        let (z, x, y) = (-e.g[1][0], -e.g[1][1], -e.h[1][1]);
        [z.atan2(x.hypot(y)).to_degrees(), y.atan2(x).to_degrees()]
    }
}

/// A signal of the field at one place, from the epochs before and at `epoch`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Strength,
    Change,
    Drift,
    Turn,
    TurnOfDrift,
}
impl Kind {
    pub const ALL: [Self; 5] = [
        Self::Strength,
        Self::Change,
        Self::Drift,
        Self::Turn,
        Self::TurnOfDrift,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Strength => "strength",
            Self::Change => "change",
            Self::Drift => "drift",
            Self::Turn => "turn",
            Self::TurnOfDrift => "turn_of_drift",
        }
    }
    /// In nT, nT a year, or nT a year each year. `now`, `then` and `before` are
    /// five years apart.
    pub fn of(self, now: Arrow, then: Arrow, before: Arrow) -> f64 {
        let years = EVERY as f64;
        let rate = |a: Arrow, b: Arrow| (size(a) - size(b)) / years;
        let apart = |a: Arrow, b: Arrow| [0, 1, 2].map(|k| (a[k] - b[k]) / years);
        match self {
            Self::Strength => size(now),
            Self::Change => rate(now, then),
            Self::Drift => size(apart(now, then)),
            Self::Turn => (rate(now, then) - rate(then, before)) / years,
            Self::TurnOfDrift => size(apart(apart(now, then), apart(then, before))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn epoch(year: i64) -> usize {
        ((year - FIRST) / EVERY) as usize
    }
    fn field() -> Option<Field> {
        let out = Field::load();
        if out.is_err() {
            println!("skipped, no {FILE}");
        }
        out.ok()
    }

    /// A field with one coefficient.
    fn only(n: usize, m: usize, h: bool, v: f64) -> Field {
        let mut e = Epoch {
            g: [[0.; DEGREE + 1]; DEGREE + 1],
            h: [[0.; DEGREE + 1]; DEGREE + 1],
        };
        if h {
            e.h[n][m] = v;
        } else {
            e.g[n][m] = v;
        }
        Field(vec![e])
    }
    fn near(a: Arrow, b: Arrow, by: f64) {
        for k in 0..3 {
            assert!((a[k] - b[k]).abs() < by, "{a:?} {b:?}");
        }
    }

    #[test]
    fn simple_fields_are_as_worked_out_by_hand() {
        let (lat, lon) = (0.6_f64, 1.1_f64);
        let (s, c) = lat.sin_cos();
        // The axial dipole points down in the north, twice as strong at a pole.
        let f = only(1, 0, false, -30_000.);
        near(
            f.on_sphere(0, RADIUS, lat, lon),
            [30_000. * c, 0., 60_000. * s],
            1e-6,
        );
        // Twice as far away, an eighth.
        near(
            f.on_sphere(0, 2. * RADIUS, lat, lon),
            [3_750. * c, 0., 7_500. * s],
            1e-6,
        );
        // A dipole along the equator: potential a cos(lat) sin(lon).
        let f = only(1, 1, true, 100.);
        let want = [
            100. * s * lon.sin(),
            -100. * lon.cos(),
            -200. * c * lon.sin(),
        ];
        near(f.on_sphere(0, RADIUS, lat, lon), want, 1e-9);
        // Degree 2, order 1: sqrt(3) sin(lat) cos(lat) cos(lon).
        let f = only(2, 1, false, 100.);
        let k = 3_f64.sqrt() * 100.;
        let want = [
            -k * (c * c - s * s) * lon.cos(),
            k * s * lon.sin(),
            -3. * k * s * c * lon.cos(),
        ];
        near(f.on_sphere(0, RADIUS, lat, lon), want, 1e-9);
    }

    #[test]
    fn every_term_has_neither_source_nor_curl() {
        // The field is the gradient of a potential that obeys Laplace's equation, so
        // the flux out of a small box is zero, for each degree and order.
        let (r, lat, lon, e) = (6400_f64, 0.7_f64, -2.1_f64, 1e-4_f64);
        for n in 1..=DEGREE {
            for m in 0..=n {
                let f = only(n, m, m > 0, 1000.);
                let at = |r: f64, a: f64, b: f64| f.on_sphere(0, r, a, b);
                let c = lat.cos();
                let out = -(at(r * (1. + e), lat, lon)[2] * (1. + e).powi(2)
                    - at(r * (1. - e), lat, lon)[2] * (1. - e).powi(2))
                    / (2. * e);
                let north = (at(r, lat + e, lon)[0] * (lat + e).cos()
                    - at(r, lat - e, lon)[0] * (lat - e).cos())
                    / (2. * e * c);
                let east = (at(r, lat, lon + e)[1] - at(r, lat, lon - e)[1]) / (2. * e * c);
                let big = size(at(r, lat, lon)) * (n * n) as f64 + 1.;
                assert!((out + north + east).abs() < 1e-4 * big, "{n} {m}");
                // The upward part of the curl.
                let a = (at(r, lat, lon + e)[0] - at(r, lat, lon - e)[0]) / (2. * e);
                let b = (at(r, lat + e, lon)[1] * (lat + e).cos()
                    - at(r, lat - e, lon)[1] * (lat - e).cos())
                    / (2. * e);
                assert!((a - b).abs() < 1e-4 * big, "{n} {m}");
            }
        }
    }

    #[test]
    fn the_real_field_has_its_known_poles_and_its_weak_spot() {
        let Some(f) = field() else { return };
        // The dipole of 2000 that `lag` uses.
        let [lat, lon] = f.pole(epoch(2000));
        assert!((lat - 79.543).abs() < 0.001 && (lon + 71.570).abs() < 0.001);
        // Where a compass needle stood on end in 2020, from NOAA's table of poles.
        for (lat, lon, down) in [(86.49, 162.87, 1.), (-64.08, 135.87, -1.)] {
            let [x, east, z] = f.at(epoch(2020), lat, lon);
            // A needle hangs from the ellipsoid, whose down leans by up to 0.19
            // degrees from the sphere's.
            let phi = f64::to_radians(lat);
            let lean = phi - (phi.tan() * (6356.752_f64 / 6378.137).powi(2)).atan();
            let north = x * lean.cos() + z * lean.sin();
            println!("{lat} {lon}: {north:.0} {east:.0} {z:.0} nT");
            assert!(north.hypot(east) < 30. && z * down > 50_000.);
        }
        // The weakest place on Earth lies in South America, near 22,200 nT.
        let mut weak = (f64::INFINITY, 0., 0.);
        let mut strong: f64 = 0.;
        for a in -89..90 {
            for b in -180..180 {
                let v = size(f.at(epoch(2020), f64::from(a), f64::from(b)));
                strong = strong.max(v);
                if v < weak.0 {
                    weak = (v, f64::from(a), f64::from(b));
                }
            }
        }
        println!("weakest {weak:?}, strongest {strong:.0}");
        assert!((weak.0 - 22_200.).abs() < 150.);
        assert!((weak.1 + 26.).abs() < 3. && (weak.2 + 58.).abs() < 5.);
        assert!((strong - 67_000.).abs() < 1000.);
    }

    #[test]
    fn signals_by_hand() {
        let (a, b, c) = ([0., 3., 4.], [0., 0., 10.], [0., 0., 0.]);
        let of = |k: Kind| k.of(a, b, c);
        assert_eq!(of(Kind::Strength), 5.);
        assert_eq!(of(Kind::Change), -1.);
        assert!((of(Kind::Drift) - 45_f64.sqrt() / 5.).abs() < 1e-12);
        // From two a year to minus one.
        assert!((of(Kind::Turn) + 3. / 5.).abs() < 1e-12);
        let turn = [0., 3. / 25., -16. / 25.];
        assert!((of(Kind::TurnOfDrift) - size(turn)).abs() < 1e-12);
    }

    #[test]
    fn broken_files_are_refused() {
        assert!(Field::read("").is_err());
        assert!(Field::read("# note\nc/s deg ord\ng/h n m 1901.0\n").is_err());
    }
}
