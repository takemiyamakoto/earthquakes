//! WGS84 Earth-centered coordinates in kilometers, and spherical helpers.
use curved_patches::linalg::{add, cross, dot, norm, scale, V3};

const A: f64 = 6378.137;
const E2: f64 = 0.006_694_379_990_14;
pub const R: f64 = 6371.;

/// Position at `depth` km below the ellipsoid.
pub fn ecef(lat: f64, lon: f64, depth: f64) -> V3 {
    let (s, c) = lat.to_radians().sin_cos();
    let (u, v) = lon.to_radians().sin_cos();
    let n = A / (1. - E2 * s * s).sqrt();
    let h = -depth;
    [(n + h) * c * v, (n + h) * c * u, (n * (1. - E2) + h) * s]
}

/// Latitude, longitude and depth. Fixed-point iteration converges to far
/// below a meter for any point in the crust or mantle.
pub fn geodetic(p: V3) -> [f64; 3] {
    let lon = p[1].atan2(p[0]);
    let r = p[0].hypot(p[1]);
    let mut lat = p[2].atan2(r * (1. - E2));
    let mut h = 0.;
    for _ in 0..12 {
        let s = lat.sin();
        let n = A / (1. - E2 * s * s).sqrt();
        h = if lat.cos().abs() > 0.1 {
            r / lat.cos() - n
        } else {
            p[2] / s - n * (1. - E2)
        };
        lat = p[2].atan2(r * (1. - E2 * n / (n + h)));
    }
    [lat.to_degrees(), lon.to_degrees(), -h]
}

pub fn unit(lat: f64, lon: f64) -> V3 {
    let (s, c) = lat.to_radians().sin_cos();
    let (u, v) = lon.to_radians().sin_cos();
    [c * v, c * u, s]
}

/// East, north and up unit vectors.
pub fn enu(lat: f64, lon: f64) -> [V3; 3] {
    let up = unit(lat, lon);
    let l = lon.to_radians();
    let east = [-l.sin(), l.cos(), 0.];
    [east, cross(up, east), up]
}

/// Great-circle distance in km between unit vectors, stable when close.
pub fn arc(a: V3, b: V3) -> f64 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    2. * R * (norm(d) / 2.).min(1.).asin()
}

/// Destination after moving east and north by the given km on the sphere.
#[allow(dead_code)]
pub fn offset(lat: f64, lon: f64, east: f64, north: f64) -> [f64; 2] {
    let d = east.hypot(north);
    if d == 0. {
        return [lat, lon];
    }
    let [e, n, up] = enu(lat, lon);
    let dir = scale(add(scale(e, east), scale(n, north)), 1. / d);
    let p = add(scale(up, (d / R).cos()), scale(dir, (d / R).sin()));
    [
        p[2].clamp(-1., 1.).asin().to_degrees(),
        p[1].atan2(p[0]).to_degrees(),
    ]
}

/// Dip in degrees from 0 (level) to 90, and dip azimuth from north.
pub fn attitude(normal: V3, lat: f64, lon: f64) -> [f64; 2] {
    let [e, n, up] = enu(lat, lon);
    let k = if dot(normal, up) < 0. { -1. } else { 1. };
    let [x, y, z] = [e, n, up].map(|a| k * dot(a, normal));
    [
        z.clamp(-1., 1.).acos().to_degrees(),
        x.atan2(y).to_degrees().rem_euclid(360.),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ellipsoidal_coordinates_round_trip_everywhere() {
        for (lat, lon, z) in [
            (-90., 0., 5.),
            (-77.5, 167.2, 100.),
            (0., 180., 700.),
            (54., -161., 0.),
            (89.9, 12., 33.),
        ] {
            let [a, b, c] = geodetic(ecef(lat, lon, z));
            assert!(
                (a - lat).abs() < 1e-7 && (c - z).abs() < 1e-5,
                "{lat} {lon} {z}: {a} {b} {c}"
            );
            assert!(lat.abs() == 90. || (b - lon).abs() < 1e-7);
        }
    }
    #[test]
    fn distances_and_attitudes_have_the_expected_sign() {
        assert!((arc(unit(0., 179.5), unit(0., -179.5)) - R.to_radians()).abs() < 1e-6);
        let [lat, lon] = offset(10., 179.9, 50., 0.);
        assert!(lon < -179.6 && (lat - 10.).abs() < 0.01);
        // A plane descending toward the east has its upward normal tilted east.
        let [e, _, up] = enu(12., 40.);
        let [dip, azimuth] = attitude(add(scale(up, 3_f64.sqrt()), e).map(|x| x / 2.), 12., 40.);
        assert!((dip - 30.).abs() < 1e-9 && (azimuth - 90.).abs() < 1e-9);
    }
}
