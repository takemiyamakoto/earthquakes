//! Where the Sun, the Moon and the planets stand.
//!
//! Times are days since 1970-01-01T00:00 UTC. Angles are in degrees.
//!
//! * The Sun follows chapter 25 of Meeus, *Astronomical Algorithms* (2nd ed.),
//!   with the pulls of the Moon and the planets from his *Astronomical Formulae
//!   for Calculators*, chapter 18. Good to about 0.003 degrees and 0.00001 AU.
//! * The Moon follows chapter 47, all 120 periodic terms of tables 47.A and
//!   47.B. Good to about 0.003 degrees and a few tens of km.
//! * The planets follow the Keplerian elements that Standish fitted to JPL's
//!   ephemeris for 1800-2050. Good to 0.01 degrees, but 0.1 for Jupiter and 0.2
//!   for Saturn.
use curved_patches::{norm, scale, sub, V3};

/// Kilometres in an astronomical unit.
pub const AU: f64 = 149597870.7;

/// Terrestrial Time less Universal Time in seconds, at the start of the year.
/// Observed until 2025. The last value extends the present near standstill.
const DELTA_T: [(f64, f64); 27] = [
    (1900., -2.7),
    (1905., 3.9),
    (1910., 10.5),
    (1915., 17.2),
    (1920., 21.2),
    (1925., 23.6),
    (1930., 24.0),
    (1935., 23.9),
    (1940., 24.3),
    (1945., 26.8),
    (1950., 29.2),
    (1955., 31.1),
    (1960., 33.2),
    (1965., 35.7),
    (1970., 40.2),
    (1975., 45.5),
    (1980., 50.5),
    (1985., 54.3),
    (1990., 56.9),
    (1995., 60.8),
    (2000., 63.8),
    (2005., 64.7),
    (2010., 66.1),
    (2015., 67.6),
    (2020., 69.4),
    (2025., 69.1),
    (2030., 69.2),
];

/// Seconds to add to UTC for Terrestrial Time. Linear between five-yearly
/// values and constant outside them, which is right to about a second over
/// 1930-2030. UTC and UT1 differ by less than a second and are not told apart.
/// The Moon moves 0.5 arcseconds in a second, so nothing here needs better.
pub fn delta_t(t: f64) -> f64 {
    let y = 1970. + t / 365.2425;
    let i = DELTA_T
        .partition_point(|p| p.0 <= y)
        .clamp(1, DELTA_T.len() - 1);
    let ((a, u), (b, v)) = (DELTA_T[i - 1], DELTA_T[i]);
    u + (v - u) * ((y - a) / (b - a)).clamp(0., 1.)
}

/// Julian centuries of Terrestrial Time since 2000-01-01T12:00.
fn centuries(t: f64) -> f64 {
    (t + delta_t(t) / 86_400. - 10957.5) / 36_525.
}

/// An angle in [0, 360).
pub fn turn(x: f64) -> f64 {
    let y = x.rem_euclid(360.);
    // A tiny negative angle can round up to 360 itself.
    if y < 360. {
        y
    } else {
        0.
    }
}
/// An angle in [-180, 180).
pub fn half_turn(x: f64) -> f64 {
    turn(x + 180.) - 180.
}
fn sin(degrees: f64) -> f64 {
    degrees.to_radians().sin()
}
fn cos(degrees: f64) -> f64 {
    degrees.to_radians().cos()
}

/// The Moon's mean arguments, in [0, 360).
#[derive(Clone, Copy, Debug)]
pub struct Arguments {
    /// Mean longitude of the Moon.
    pub longitude: f64,
    /// Mean elongation of the Moon from the Sun, D.
    pub elongation: f64,
    /// Mean anomaly of the Sun, M.
    pub sun_anomaly: f64,
    /// Mean anomaly of the Moon, M'. Zero at perigee.
    pub anomaly: f64,
    /// Argument of latitude, F. Zero at the ascending node.
    pub latitude: f64,
    /// Longitude of the ascending node. One turn back takes 18.6 years.
    pub node: f64,
}

pub fn arguments(t: f64) -> Arguments {
    let c = centuries(t);
    let poly = |k: [f64; 5]| turn(k[0] + c * (k[1] + c * (k[2] + c * (k[3] + c * k[4]))));
    Arguments {
        longitude: poly([
            218.3164477,
            481267.88123421,
            -0.0015786,
            1. / 538_841.,
            -1. / 65_194_000.,
        ]),
        elongation: poly([
            297.8501921,
            445267.1114034,
            -0.0018819,
            1. / 545_868.,
            -1. / 113_065_000.,
        ]),
        sun_anomaly: poly([357.5291092, 35999.0502909, -0.0001536, 1. / 24_490_000., 0.]),
        anomaly: poly([
            134.9633964,
            477198.8675055,
            0.0087414,
            1. / 69_699.,
            -1. / 14_712_000.,
        ]),
        latitude: poly([
            93.2720950,
            483202.0175233,
            -0.0036539,
            -1. / 3_526_000.,
            1. / 863_310_000.,
        ]),
        node: poly([
            125.0445479,
            -1934.1362891,
            0.0020754,
            1. / 467_441.,
            -1. / 60_616_000.,
        ]),
    }
}

/// Multiples of D, M, M' and F, then the sine term of longitude in millionths
/// of a degree and the cosine term of distance in metres (Meeus, table 47.A).
const MOON_LONGITUDE: [(i8, i8, i8, i8, i32, i32); 60] = [
    (0, 0, 1, 0, 6_288_774, -20_905_355),
    (2, 0, -1, 0, 1_274_027, -3_699_111),
    (2, 0, 0, 0, 658_314, -2_955_968),
    (0, 0, 2, 0, 213_618, -569_925),
    (0, 1, 0, 0, -185_116, 48_888),
    (0, 0, 0, 2, -114_332, -3_149),
    (2, 0, -2, 0, 58_793, 246_158),
    (2, -1, -1, 0, 57_066, -152_138),
    (2, 0, 1, 0, 53_322, -170_733),
    (2, -1, 0, 0, 45_758, -204_586),
    (0, 1, -1, 0, -40_923, -129_620),
    (1, 0, 0, 0, -34_720, 108_743),
    (0, 1, 1, 0, -30_383, 104_755),
    (2, 0, 0, -2, 15_327, 10_321),
    (0, 0, 1, 2, -12_528, 0),
    (0, 0, 1, -2, 10_980, 79_661),
    (4, 0, -1, 0, 10_675, -34_782),
    (0, 0, 3, 0, 10_034, -23_210),
    (4, 0, -2, 0, 8_548, -21_636),
    (2, 1, -1, 0, -7_888, 24_208),
    (2, 1, 0, 0, -6_766, 30_824),
    (1, 0, -1, 0, -5_163, -8_379),
    (1, 1, 0, 0, 4_987, -16_675),
    (2, -1, 1, 0, 4_036, -12_831),
    (2, 0, 2, 0, 3_994, -10_445),
    (4, 0, 0, 0, 3_861, -11_650),
    (2, 0, -3, 0, 3_665, 14_403),
    (0, 1, -2, 0, -2_689, -7_003),
    (2, 0, -1, 2, -2_602, 0),
    (2, -1, -2, 0, 2_390, 10_056),
    (1, 0, 1, 0, -2_348, 6_322),
    (2, -2, 0, 0, 2_236, -9_884),
    (0, 1, 2, 0, -2_120, 5_751),
    (0, 2, 0, 0, -2_069, 0),
    (2, -2, -1, 0, 2_048, -4_950),
    (2, 0, 1, -2, -1_773, 4_130),
    (2, 0, 0, 2, -1_595, 0),
    (4, -1, -1, 0, 1_215, -3_958),
    (0, 0, 2, 2, -1_110, 0),
    (3, 0, -1, 0, -892, 3_258),
    (2, 1, 1, 0, -810, 2_616),
    (4, -1, -2, 0, 759, -1_897),
    (0, 2, -1, 0, -713, -2_117),
    (2, 2, -1, 0, -700, 2_354),
    (2, 1, -2, 0, 691, 0),
    (2, -1, 0, -2, 596, 0),
    (4, 0, 1, 0, 549, -1_423),
    (0, 0, 4, 0, 537, -1_117),
    (4, -1, 0, 0, 520, -1_571),
    (1, 0, -2, 0, -487, -1_739),
    (2, 1, 0, -2, -399, 0),
    (0, 0, 2, -2, -381, -4_421),
    (1, 1, 1, 0, 351, 0),
    (3, 0, -2, 0, -340, 0),
    (4, 0, -3, 0, 330, 0),
    (2, -1, 2, 0, 327, 0),
    (0, 2, 1, 0, -323, 1_165),
    (1, 1, -1, 0, 299, 0),
    (2, 0, 3, 0, 294, 0),
    (2, 0, -1, -2, 0, 8_752),
];

/// Multiples of D, M, M' and F, then the sine term of latitude in millionths
/// of a degree (Meeus, table 47.B).
const MOON_LATITUDE: [(i8, i8, i8, i8, i32); 60] = [
    (0, 0, 0, 1, 5_128_122),
    (0, 0, 1, 1, 280_602),
    (0, 0, 1, -1, 277_693),
    (2, 0, 0, -1, 173_237),
    (2, 0, -1, 1, 55_413),
    (2, 0, -1, -1, 46_271),
    (2, 0, 0, 1, 32_573),
    (0, 0, 2, 1, 17_198),
    (2, 0, 1, -1, 9_266),
    (0, 0, 2, -1, 8_822),
    (2, -1, 0, -1, 8_216),
    (2, 0, -2, -1, 4_324),
    (2, 0, 1, 1, 4_200),
    (2, 1, 0, -1, -3_359),
    (2, -1, -1, 1, 2_463),
    (2, -1, 0, 1, 2_211),
    (2, -1, -1, -1, 2_065),
    (0, 1, -1, -1, -1_870),
    (4, 0, -1, -1, 1_828),
    (0, 1, 0, 1, -1_794),
    (0, 0, 0, 3, -1_749),
    (0, 1, -1, 1, -1_565),
    (1, 0, 0, 1, -1_491),
    (0, 1, 1, 1, -1_475),
    (0, 1, 1, -1, -1_410),
    (0, 1, 0, -1, -1_344),
    (1, 0, 0, -1, -1_335),
    (0, 0, 3, 1, 1_107),
    (4, 0, 0, -1, 1_021),
    (4, 0, -1, 1, 833),
    (0, 0, 1, -3, 777),
    (4, 0, -2, 1, 671),
    (2, 0, 0, -3, 607),
    (2, 0, 2, -1, 596),
    (2, -1, 1, -1, 491),
    (2, 0, -2, 1, -451),
    (0, 0, 3, -1, 439),
    (2, 0, 2, 1, 422),
    (2, 0, -3, -1, 421),
    (2, 1, -1, 1, -366),
    (2, 1, 0, 1, -351),
    (4, 0, 0, 1, 331),
    (2, -1, 1, 1, 315),
    (2, -2, 0, -1, 302),
    (0, 0, 1, 3, -283),
    (2, 1, 1, -1, -229),
    (1, 1, 0, -1, 223),
    (1, 1, 0, 1, 223),
    (0, 1, -2, -1, -220),
    (2, 1, -1, -1, -220),
    (1, 0, 1, 1, -185),
    (2, -1, -2, -1, 181),
    (0, 1, 2, 1, -177),
    (4, 0, -2, -1, 176),
    (4, -1, -1, -1, 166),
    (1, 0, 1, -1, -164),
    (4, 0, 1, -1, 132),
    (1, 0, -1, -1, -119),
    (4, -1, 0, -1, 115),
    (2, -2, 0, 1, 107),
];

/// The three sums of chapter 47: longitude and latitude in millionths of a
/// degree, distance in metres. They exclude the mean longitude and distance.
fn moon_sums(a: &Arguments, c: f64) -> [f64; 3] {
    let (d, m) = (a.elongation.to_radians(), a.sun_anomaly.to_radians());
    let (p, f) = (a.anomaly.to_radians(), a.latitude.to_radians());
    // The Earth's orbit grows rounder, which weakens terms in M.
    let e = 1. - c * (0.002516 + c * 0.0000074);
    let fade = [1., e, e * e];
    let [mut l, mut b, mut r] = [0.; 3];
    for &(i, j, k, n, x, y) in &MOON_LONGITUDE {
        let angle = f64::from(i) * d + f64::from(j) * m + f64::from(k) * p + f64::from(n) * f;
        let (s, u) = angle.sin_cos();
        let w = fade[j.unsigned_abs() as usize];
        l += w * f64::from(x) * s;
        r += w * f64::from(y) * u;
    }
    for &(i, j, k, n, x) in &MOON_LATITUDE {
        let angle = f64::from(i) * d + f64::from(j) * m + f64::from(k) * p + f64::from(n) * f;
        b += fade[j.unsigned_abs() as usize] * f64::from(x) * angle.sin();
    }
    // Venus, Jupiter and the Earth's flattening.
    let a1 = 119.75 + 131.849 * c;
    let a2 = 53.09 + 479264.290 * c;
    let a3 = 313.45 + 481266.484 * c;
    let (moon, f) = (a.longitude, a.latitude);
    l += 3958. * sin(a1) + 1962. * sin(moon - f) + 318. * sin(a2);
    b += -2235. * sin(moon) + 382. * sin(a3) + 175. * (sin(a1 - f) + sin(a1 + f));
    b += 127. * sin(moon - a.anomaly) - 115. * sin(moon + a.anomaly);
    [l, b, r]
}

/// Nutation in longitude and in obliquity, in degrees. The four largest terms
/// (Meeus, chapter 22), good to half an arcsecond.
fn nutation(a: &Arguments) -> [f64; 2] {
    let sun = a.longitude - a.elongation;
    let (node, moon) = (a.node, a.longitude);
    let long =
        -17.20 * sin(node) - 1.32 * sin(2. * sun) - 0.23 * sin(2. * moon) + 0.21 * sin(2. * node);
    let tilt =
        9.20 * cos(node) + 0.57 * cos(2. * sun) + 0.10 * cos(2. * moon) - 0.09 * cos(2. * node);
    [long / 3600., tilt / 3600.]
}

/// The Sun's true longitude on its yearly ellipse, for the equinox of date, and
/// its distance in AU. This is the short method of chapter 25.
fn ellipse(c: f64) -> [f64; 2] {
    let mean = 280.46646 + c * (36000.76983 + c * 0.0003032);
    let m = 357.52911 + c * (35999.05029 - c * 0.0001537);
    let e = 0.016708634 - c * (0.000042037 + c * 0.0000001267);
    let center = (1.914602 - c * (0.004817 + c * 0.000014)) * sin(m)
        + (0.019993 - c * 0.000101) * sin(2. * m)
        + 0.000289 * sin(3. * m);
    let r = 1.000001018 * (1. - e * e) / (1. + e * cos(m + center));
    [mean + center, r]
}

/// What the Moon, Venus, Jupiter and Mars add to that ellipse, in degrees and
/// AU. The Moon's part is the Earth's own swing about their common centre,
/// which can move the day of perihelion by more than a day.
fn pulls(c: f64) -> [f64; 2] {
    let c = c + 1.; // These terms count centuries from 1900.
    let (v1, v2) = (153.23 + 22518.7541 * c, 216.57 + 45037.5082 * c);
    let (j, moon) = (
        312.69 + 32964.3577 * c,
        350.74 + c * (445267.1142 - 0.00144 * c),
    );
    let (slow, h) = (231.19 + 20.20 * c, 353.40 + 65928.7155 * c);
    [
        0.00134 * cos(v1)
            + 0.00154 * cos(v2)
            + 0.00200 * cos(j)
            + 0.00179 * sin(moon)
            + 0.00178 * sin(slow),
        0.00000543 * sin(v1)
            + 0.00001575 * sin(v2)
            + 0.00001627 * sin(j)
            + 0.00003076 * cos(moon)
            + 0.00000927 * sin(h),
    ]
}

/// A position seen from the centre of the Earth, referred to the true equator
/// and equinox of date.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    /// Apparent ecliptic longitude, in [0, 360).
    pub lon: f64,
    /// Ecliptic latitude.
    pub lat: f64,
    /// Distance.
    pub km: f64,
    /// Right ascension in degrees, in [0, 360).
    pub ra: f64,
    /// Declination.
    pub dec: f64,
    /// Unit vector in the equatorial frame of date.
    pub unit: V3,
}

impl Body {
    fn new(lon: f64, lat: f64, km: f64, tilt: f64) -> Self {
        let ((sl, cl), (sb, cb)) = (lon.to_radians().sin_cos(), lat.to_radians().sin_cos());
        let (se, ce) = tilt.to_radians().sin_cos();
        let unit = [cb * cl, ce * cb * sl - se * sb, se * cb * sl + ce * sb];
        Self {
            lon: turn(lon),
            lat,
            km,
            ra: turn(unit[1].atan2(unit[0]).to_degrees()),
            dec: unit[2].atan2(unit[0].hypot(unit[1])).to_degrees(),
            unit,
        }
    }
}

/// The Sun and the Moon at one time, and which way the Earth faces.
#[derive(Clone, Copy, Debug)]
pub struct Instant {
    /// Ignores the Sun's ecliptic latitude, which stays below 1.2 arcseconds.
    pub sun: Body,
    pub moon: Body,
    /// Greenwich apparent sidereal time in degrees.
    pub sidereal: f64,
    /// True obliquity of the ecliptic.
    pub obliquity: f64,
}

impl Instant {
    pub fn at(t: f64) -> Self {
        let c = centuries(t);
        let a = arguments(t);
        let [shift, nod] = nutation(&a);
        let obliquity = 23.4392911 - c * (0.0130042 + c * (1.64e-7 - c * 5.04e-7)) + nod;
        let ([lon, r], [dl, dr]) = (ellipse(c), pulls(c));
        let r = r + dr;
        // Light takes eight minutes, which moves the Sun back 20.5 arcseconds.
        let sun = lon + dl - 0.005691 / r + shift;
        let [l, b, d] = moon_sums(&a, c);
        Self {
            sun: Body::new(sun, 0., r * AU, obliquity),
            moon: Body::new(
                a.longitude + l * 1e-6 + shift,
                b * 1e-6,
                385000.56 + d * 1e-3,
                obliquity,
            ),
            sidereal: turn(mean_sidereal(t) + shift * cos(obliquity)),
            obliquity,
        }
    }
    /// How far the Moon has moved ahead of the Sun in longitude, in [0, 360).
    /// 0 at new moon, 90 at first quarter, 180 at full moon.
    pub fn elongation(&self) -> f64 {
        turn(self.moon.lon - self.sun.lon)
    }
    /// Unit vector to a body in the frame that turns with the Earth: x through
    /// Greenwich on the equator, y through 90 E, z through the north pole.
    pub fn fixed(&self, body: &Body) -> V3 {
        let (s, c) = self.sidereal.to_radians().sin_cos();
        let [x, y, z] = body.unit;
        [c * x + s * y, c * y - s * x, z]
    }
}

/// Greenwich mean sidereal time in degrees, in [0, 360) (Meeus, 12.4). Reads
/// UTC as UT1, wrong by at most 0.004 degrees.
pub fn mean_sidereal(t: f64) -> f64 {
    let days = t - 10957.5;
    let c = days / 36_525.;
    turn(280.46061837 + 360.98564736629 * days + c * c * (0.000387933 - c / 38_710_000.))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Planet {
    Mercury,
    Venus,
    Earth,
    Mars,
    Jupiter,
    Saturn,
    Uranus,
    Neptune,
}

/// Elements at J2000 and their change in a century, for the ecliptic and
/// equinox of J2000 (Standish, "Approximate positions of the planets", table 1).
struct Orbit {
    /// Semi-major axis in AU.
    size: [f64; 2],
    eccentricity: [f64; 2],
    inclination: [f64; 2],
    longitude: [f64; 2],
    perihelion: [f64; 2],
    node: [f64; 2],
    /// Mass of the Sun over the mass of the planet and its moons.
    lightness: f64,
}

const ORBITS: [Orbit; 8] = [
    Orbit {
        size: [0.38709927, 0.00000037],
        eccentricity: [0.20563593, 0.00001906],
        inclination: [7.00497902, -0.00594749],
        longitude: [252.25032350, 149472.67411175],
        perihelion: [77.45779628, 0.16047689],
        node: [48.33076593, -0.12534081],
        lightness: 6_023_600.,
    },
    Orbit {
        size: [0.72333566, 0.00000390],
        eccentricity: [0.00677672, -0.00004107],
        inclination: [3.39467605, -0.00078890],
        longitude: [181.97909950, 58517.81538729],
        perihelion: [131.60246718, 0.00268329],
        node: [76.67984255, -0.27769418],
        lightness: 408523.71,
    },
    // The common centre of the Earth and the Moon.
    Orbit {
        size: [1.00000261, 0.00000562],
        eccentricity: [0.01671123, -0.00004392],
        inclination: [-0.00001531, -0.01294668],
        longitude: [100.46457166, 35999.37244981],
        perihelion: [102.93768193, 0.32327364],
        node: [0., 0.],
        lightness: 328900.56,
    },
    Orbit {
        size: [1.52371034, 0.00001847],
        eccentricity: [0.09339410, 0.00007882],
        inclination: [1.84969142, -0.00813131],
        longitude: [-4.55343205, 19140.30268499],
        perihelion: [-23.94362959, 0.44441088],
        node: [49.55953891, -0.29257343],
        lightness: 3_098_708.,
    },
    Orbit {
        size: [5.20288700, -0.00011607],
        eccentricity: [0.04838624, -0.00013253],
        inclination: [1.30439695, -0.00183714],
        longitude: [34.39644051, 3034.74612775],
        perihelion: [14.72847983, 0.21252668],
        node: [100.47390909, 0.20469106],
        lightness: 1047.3486,
    },
    Orbit {
        size: [9.53667594, -0.00125060],
        eccentricity: [0.05386179, -0.00050991],
        inclination: [2.48599187, 0.00193609],
        longitude: [49.95424423, 1222.49362201],
        perihelion: [92.59887831, -0.41897216],
        node: [113.66242448, -0.28867794],
        lightness: 3497.898,
    },
    Orbit {
        size: [19.18916464, -0.00196176],
        eccentricity: [0.04725744, -0.00004397],
        inclination: [0.77263783, -0.00242939],
        longitude: [313.23810451, 428.48202785],
        perihelion: [170.95427630, 0.40805281],
        node: [74.01692503, 0.04240589],
        lightness: 22902.98,
    },
    Orbit {
        size: [30.06992276, 0.00026291],
        eccentricity: [0.00859048, 0.00005105],
        inclination: [1.77004347, 0.00035372],
        longitude: [-55.12002969, 218.45945325],
        perihelion: [44.96476227, -0.32241464],
        node: [131.78422574, -0.00508664],
        lightness: 19412.24,
    },
];

impl Planet {
    pub const ALL: [Self; 8] = [
        Self::Mercury,
        Self::Venus,
        Self::Earth,
        Self::Mars,
        Self::Jupiter,
        Self::Saturn,
        Self::Uranus,
        Self::Neptune,
    ];
    fn orbit(self) -> &'static Orbit {
        &ORBITS[self as usize]
    }
    /// Its mass, moons included, over the Sun's.
    pub fn mass(self) -> f64 {
        1. / self.orbit().lightness
    }
    /// Position from the Sun in AU, in the ecliptic frame of J2000. `Earth` is
    /// the common centre of the Earth and the Moon, at most 5,000 km from the
    /// centre of the Earth.
    pub fn heliocentric(self, t: f64) -> V3 {
        let c = centuries(t);
        let o = self.orbit();
        let at = |k: [f64; 2]| k[0] + k[1] * c;
        let (a, e) = (at(o.size), at(o.eccentricity));
        let (peri, node) = (at(o.perihelion), at(o.node));
        let m = half_turn(at(o.longitude) - peri).to_radians();
        // Kepler's equation by Newton's method.
        let mut x = m + e * m.sin();
        for _ in 0..20 {
            let step = (x - e * x.sin() - m) / (1. - e * x.cos());
            x -= step;
            if step.abs() < 1e-14 {
                break;
            }
        }
        let (u, v) = (a * (x.cos() - e), a * (1. - e * e).sqrt() * x.sin());
        let (sw, cw) = (peri - node).to_radians().sin_cos();
        let (sn, cn) = node.to_radians().sin_cos();
        let (si, ci) = at(o.inclination).to_radians().sin_cos();
        // Along the line of nodes, then across it in the plane of the orbit.
        let (p, q) = (cw * u - sw * v, sw * u + cw * v);
        [cn * p - sn * q * ci, sn * p + cn * q * ci, q * si]
    }
    /// Position from the Earth in AU, in the ecliptic frame of J2000. Where it
    /// is, not where it is seen: light from Jupiter takes over half an hour.
    pub fn geocentric(self, t: f64) -> V3 {
        sub(self.heliocentric(t), Self::Earth.heliocentric(t))
    }
}

/// Ecliptic longitude and latitude, and length, of a vector in the frame of
/// J2000. The longitude is carried to the equinox of date, so it can be compared
/// with the Sun's and the Moon's.
pub fn of_date(v: V3, t: f64) -> [f64; 3] {
    let c = centuries(t);
    let drift = c * (1.3969713 + 0.0003086 * c);
    [
        turn(v[1].atan2(v[0]).to_degrees() + drift),
        v[2].atan2(v[0].hypot(v[1])).to_degrees(),
        norm(v),
    ]
}

/// The Sun's position from the centre of mass of the Solar System in AU, in the
/// ecliptic frame of J2000. The Sun's radius is 0.00465 AU.
pub fn sun_offset(t: f64) -> V3 {
    let mut sum = [0.; 3];
    let mut mass = 1.;
    for p in Planet::ALL {
        let v = p.heliocentric(t);
        for k in 0..3 {
            sum[k] += p.mass() * v[k];
        }
        mass += p.mass();
    }
    scale(sum, -1. / mass)
}

/// Where `f` crosses zero between two times that bracket it, by bisection.
/// `f` must change sign once.
pub fn crossing(f: impl Fn(f64) -> f64, mut a: f64, mut b: f64) -> f64 {
    let up = f(b) > 0.;
    for _ in 0..60 {
        let mid = (a + b) / 2.;
        if (f(mid) > 0.) == up {
            b = mid;
        } else {
            a = mid;
        }
    }
    (a + b) / 2.
}

/// The time of the smallest `f` in a range where it falls and then rises.
pub fn lowest(f: impl Fn(f64) -> f64, mut a: f64, mut b: f64) -> f64 {
    for _ in 0..100 {
        let (u, v) = (a + (b - a) / 3., b - (b - a) / 3.);
        if f(u) < f(v) {
            b = v;
        } else {
            a = u;
        }
    }
    (a + b) / 2.
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dates::parse;
    use curved_patches::rng::Rng;

    fn when(s: &str) -> f64 {
        parse(s).unwrap()
    }
    /// UTC of a time given in Terrestrial Time.
    fn dynamical(s: &str) -> f64 {
        let t = when(s);
        t - delta_t(t) / 86_400.
    }
    fn near(name: &str, got: f64, want: f64, within: f64) {
        println!(
            "{name}: got {got:.6}, want {want:.6}, off {:.6}, allowed {within}",
            got - want
        );
        assert!(
            (got - want).abs() <= within,
            "{name}: {got} is not {want} within {within}"
        );
    }
    fn gap(name: &str, got: f64, want: f64, within: f64) {
        near(name, want + half_turn(got - want), want, within);
    }

    #[test]
    fn delta_t_is_right_to_a_second_or_two() {
        // The Astronomical Almanac, at years between the table's own.
        for (y, s) in [
            ("1932-01-01", 23.87),
            ("1948-01-01", 28.13),
            ("1957-01-01", 31.68),
            ("1972-01-01", 42.23),
            ("1983-01-01", 52.96),
            ("1992-01-01", 58.31),
            ("2003-01-01", 64.47),
            ("2017-01-01", 68.59),
            ("2024-01-01", 69.18),
        ] {
            near(y, delta_t(when(y)), s, 1.);
        }
        assert_eq!(delta_t(when("2040-01-01")), 69.2);
        assert_eq!(delta_t(when("1880-01-01")), -2.7);
    }

    #[test]
    fn moon_matches_meeus_example_47a() {
        let t = dynamical("1992-04-12");
        near("T", centuries(t), -0.077221081451, 1e-11);
        let a = arguments(t);
        near("mean longitude", a.longitude, 134.290182, 2e-6);
        near("D", a.elongation, 113.842304, 2e-6);
        near("M", a.sun_anomaly, 97.643514, 2e-6);
        near("M'", a.anomaly, 5.150833, 2e-6);
        near("F", a.latitude, 219.889721, 2e-6);
        // The published sums are whole numbers. All 120 terms enter them, so a
        // wrong sign or digit in a table shows here.
        let [l, b, r] = moon_sums(&a, centuries(t));
        near("sum of longitude", l, -1_127_527., 1.);
        near("sum of latitude", b, -3_229_126., 1.);
        near("sum of distance", r, -16_590_875., 1.);
        let i = Instant::at(t);
        near(
            "geometric longitude",
            a.longitude + l * 1e-6,
            133.162655,
            2e-6,
        );
        near("apparent longitude", i.moon.lon, 133.167265, 2e-4);
        near("latitude", i.moon.lat, -3.229126, 2e-6);
        near("distance", i.moon.km, 368409.7, 0.1);
        near("right ascension", i.moon.ra, 134.688470, 2e-4);
        near("declination", i.moon.dec, 13.768368, 2e-4);
        near("obliquity", i.obliquity, 23.440636, 2e-4);
    }

    #[test]
    fn sun_matches_meeus_examples_25a_and_25b() {
        let t = dynamical("1992-10-13");
        let c = centuries(t);
        near("T", c, -0.072183436, 1e-9);
        // 25.a, the short method: the ellipse alone.
        let [lon, r] = ellipse(c);
        near("true longitude", turn(lon), 199.90987, 2e-5);
        near("short distance", r, 0.99766, 5e-6);
        let node = 125.04 - 1934.136 * c;
        let short = turn(lon - 0.00569 - 0.00478 * sin(node));
        near("short apparent longitude", short, 199.90895, 2e-5);
        // 25.b, the long method, which the planets' pulls should approach.
        let i = Instant::at(t);
        near("apparent longitude", i.sun.lon, 199.9060606, 0.001);
        // Terms left out of the distance reach 0.000005 AU each.
        near("distance", i.sun.km / AU, 0.99760775, 1.5e-5);
        near("right ascension", i.sun.ra, 198.378121, 0.001);
        near("declination", i.sun.dec, -7.783817, 0.001);
    }

    #[test]
    fn sidereal_time_matches_meeus_examples_12a_and_12b() {
        let hms = |h: f64, m: f64, s: f64| 15. * (h + m / 60. + s / 3600.);
        let t = when("1987-04-10");
        let second = 15. / 3600.;
        let want = hms(13., 10., 46.3668);
        near("mean at 0h", mean_sidereal(t), want, 0.0002 * second);
        let want = hms(13., 10., 46.1351);
        near("apparent", Instant::at(t).sidereal, want, 0.03 * second);
        let want = hms(8., 34., 57.0896);
        let t = when("1987-04-10T19:21");
        near("mean at 19h21", mean_sidereal(t), want, 0.0002 * second);
    }

    /// Two short methods from the Astronomical Almanac, written independently of
    /// the series above. They are good to 0.3 degrees for the Moon and 0.01 for
    /// the Sun.
    #[test]
    fn random_times_agree_with_the_almanac_short_methods() {
        let mut rng = Rng::new(5);
        let mut worst = [0f64; 5];
        for _ in 0..4000 {
            let t = when("1930-01-01") + rng.unit() * 110. * 365.25;
            let i = Instant::at(t);
            let c = centuries(t);
            let l = 218.32 + 481267.881 * c + 6.29 * sin(135.0 + 477198.87 * c)
                - 1.27 * sin(259.3 - 413335.36 * c)
                + 0.66 * sin(235.7 + 890534.22 * c)
                + 0.21 * sin(269.9 + 954397.74 * c)
                - 0.19 * sin(357.5 + 35999.05 * c)
                - 0.11 * sin(186.5 + 966404.03 * c);
            let b = 5.13 * sin(93.3 + 483202.02 * c) + 0.28 * sin(228.2 + 960400.89 * c)
                - 0.28 * sin(318.3 + 6003.15 * c)
                - 0.17 * sin(217.6 - 407332.21 * c);
            let p = 0.9508
                + 0.0518 * cos(135.0 + 477198.87 * c)
                + 0.0095 * cos(259.3 - 413335.36 * c)
                + 0.0078 * cos(235.7 + 890534.22 * c)
                + 0.0028 * cos(269.9 + 954397.74 * c);
            let n = c * 36_525.;
            let g = 357.528 + 0.9856003 * n;
            let sun = 280.460 + 0.9856474 * n + 1.915 * sin(g) + 0.020 * sin(2. * g);
            let r = 1.00014 - 0.01671 * cos(g) - 0.00014 * cos(2. * g);
            let off = [
                half_turn(l - i.moon.lon).abs(),
                (b - i.moon.lat).abs(),
                (6378.14 / sin(p) / i.moon.km - 1.).abs(),
                half_turn(sun - i.sun.lon).abs(),
                (r - i.sun.km / AU).abs(),
            ];
            for k in 0..5 {
                worst[k] = worst[k].max(off[k]);
            }
        }
        println!("Moon lon, lat, relative distance, Sun lon, AU: {worst:?}");
        // The almanac states 0.3 and 0.2 degrees, 0.003 degrees of parallax
        // (0.3%), and 0.01 degrees, for most of the time. Allow for the tail.
        for (k, limit) in [0.45, 0.3, 0.006, 0.02, 0.0002].into_iter().enumerate() {
            assert!(worst[k] < limit, "{k}: {}", worst[k]);
        }
    }

    #[test]
    fn eclipses_happen_on_time() {
        // Greatest eclipse is where the Moon passes nearest the axis of the
        // shadow. Conjunction in longitude is minutes away: 18:30 UT in 2017.
        let sun = Instant::at(when("2017-08-21T18:26"));
        gap("2017 elongation", sun.elongation(), 0., 0.1);
        let new = crossing(
            |t| half_turn(Instant::at(t).elongation()),
            when("2017-08-21"),
            when("2017-08-22"),
        );
        near(
            "2017 new moon, minutes",
            (new - when("2017-08-21T18:30")) * 1440.,
            0.,
            1.5,
        );
        // Published gamma is how far the axis of the shadow passed from the
        // centre of the Earth, or of the shadow from the Moon, in Earth radii.
        // The Moon crosses the ecliptic at 5.7 degrees against the moving Sun.
        let latitude = |gamma: f64, km: f64| (gamma * 6378.14 / km).to_degrees() * cos(5.7);
        near(
            "2017 latitude",
            sun.moon.lat,
            latitude(0.4367, sun.moon.km),
            0.004,
        );
        let i = Instant::at(when("2018-07-27T20:22"));
        gap("2018 elongation", i.elongation(), 180., 0.05);
        near(
            "2018 latitude",
            i.moon.lat,
            latitude(0.1168, i.moon.km),
            0.004,
        );
        // More new moons, from published tables.
        for s in [
            "1999-08-11T11:09",
            "2015-03-20T09:36",
            "2024-04-08T18:21",
            "2020-12-14T16:17",
        ] {
            let e = half_turn(Instant::at(when(s)).elongation());
            // The Moon gains 0.51 degrees an hour. Allow two minutes.
            near(s, e, 0., 0.017);
        }
        for s in ["2000-01-21T04:41", "2015-09-28T02:50", "2022-11-08T11:02"] {
            gap(s, Instant::at(when(s)).elongation(), 180., 0.017);
        }
    }

    #[test]
    fn seasons_and_perihelion_happen_on_time() {
        // Published to the minute. The Sun moves 0.0007 degrees in a minute, so
        // 0.004 is six minutes.
        for (s, lon) in [
            ("2000-03-20T07:35", 0.),
            ("2000-06-21T01:48", 90.),
            ("2000-09-22T17:28", 180.),
            ("2000-12-21T13:37", 270.),
            ("2010-03-20T17:32", 0.),
            ("2010-12-21T23:38", 270.),
            ("2020-03-20T03:50", 0.),
            ("2020-06-20T21:44", 90.),
            ("2020-09-22T13:31", 180.),
            ("2020-12-21T10:02", 270.),
            ("2024-03-20T03:06", 0.),
            ("2024-06-20T20:51", 90.),
        ] {
            gap(s, Instant::at(when(s)).sun.lon, lon, 0.004);
        }
        let au = |t: f64| Instant::at(t).sun.km / AU;
        let near_point = lowest(au, when("2020-01-01"), when("2020-01-10"));
        near("perihelion distance", au(near_point), 0.98324, 1e-5);
        near(
            "perihelion, hours",
            (near_point - when("2020-01-05T07:48")) * 24.,
            0.,
            6.,
        );
        let far = lowest(|t| -au(t), when("2020-06-28"), when("2020-07-10"));
        near("aphelion distance", au(far), 1.01669, 1e-5);
        near(
            "aphelion, hours",
            (far - when("2020-07-04T11:35")) * 24.,
            0.,
            6.,
        );
    }

    #[test]
    fn close_perigees_match_published_ones() {
        for (s, km) in [
            ("2016-11-14T11:23", 356_509.),
            ("2011-03-19T19:09", 356_575.),
            ("2012-05-06T03:33", 356_953.),
            ("2018-01-01T21:54", 356_565.),
        ] {
            let t = when(s);
            let best = lowest(|t| Instant::at(t).moon.km, t - 3., t + 3.);
            near(s, Instant::at(best).moon.km, km, 30.);
            near("  hours", (best - t) * 24., 0., 0.5);
        }
        // Full 2 hours 29 minutes after perigee.
        let full = crossing(
            |t| half_turn(Instant::at(t).elongation() - 180.),
            when("2016-11-14"),
            when("2016-11-15"),
        );
        near(
            "2016 full moon, minutes",
            (full - when("2016-11-14T13:52")) * 1440.,
            0.,
            1.5,
        );
    }

    #[test]
    fn planets_line_up_when_they_should() {
        use Planet::*;
        let seen = |p: Planet, t: f64| of_date(p.geocentric(t), t);
        let from_sun = |p: Planet, t: f64| half_turn(seen(p, t)[0] - Instant::at(t).sun.lon);
        // Jupiter's elements are good to 0.11 degrees and it falls back from
        // the Sun by 1.1 degrees a day at opposition.
        let around = |s: &str| (when(s) - 5., when(s) + 5.);
        let (a, b) = around("2022-09-26");
        let t = crossing(|t| half_turn(from_sun(Jupiter, t) - 180.), a, b);
        near(
            "Jupiter's opposition, days",
            t - when("2022-09-26T19:33"),
            0.,
            0.2,
        );
        let t = lowest(|t| seen(Jupiter, t)[2], a, b);
        near("Jupiter's distance", seen(Jupiter, t)[2], 3.9526, 0.005);
        let (a, b) = around("2020-06-03");
        let t = crossing(|t| from_sun(Venus, t), a, b);
        near(
            "Venus between, days",
            t - when("2020-06-03T17:44"),
            0.,
            0.05,
        );
        let t = lowest(|t| seen(Venus, t)[2], a, b);
        near("Venus's distance", seen(Venus, t)[2], 0.2887, 0.0005);
        let t = when("2020-12-21T18:20");
        let (j, s) = (seen(Jupiter, t), seen(Saturn, t));
        gap("great conjunction, longitude", j[0], s[0], 0.3);
        near("great conjunction, latitude", j[1] - s[1], -0.1, 0.05);
        // 55,758,006 km, the closest in 60,000 years.
        let (a, b) = around("2003-08-27");
        let t = lowest(|t| seen(Mars, t)[2], a, b);
        near("Mars, days", t - when("2003-08-27T09:51"), 0., 0.1);
        near("Mars's distance", seen(Mars, t)[2], 0.372719, 0.0003);
        // Transits: in line with the Sun and within its disk of 0.26 degrees.
        for (p, s) in [
            (Venus, "2004-06-08T08:20"),
            (Venus, "2012-06-06T01:30"),
            (Mercury, "2019-11-11T15:20"),
        ] {
            gap(s, from_sun(p, when(s)), 0., 0.05);
            assert!(seen(p, when(s))[1].abs() < 0.28);
        }
    }

    #[test]
    fn the_two_sources_for_the_earth_agree() {
        // One comes from Standish's elements and the other from Meeus.
        let mut worst = [0f64; 2];
        for n in 0..4000 {
            let t = when("1930-01-01") + 10.0371 * n as f64;
            let v = of_date(scale(Planet::Earth.heliocentric(t), -1.), t);
            let i = Instant::at(t);
            worst[0] = worst[0].max(half_turn(v[0] - i.sun.lon).abs());
            worst[1] = worst[1].max((v[2] - i.sun.km / AU).abs());
        }
        println!("worst degrees and AU apart: {worst:?}");
        // Aberration is 0.0057, nutation 0.0048, and the Moon moves the Earth
        // by 0.0018 degrees or 0.00003 AU about their common centre.
        assert!(worst[0] < 0.02 && worst[1] < 0.0001);
    }

    #[test]
    fn the_sun_circles_the_centre_of_mass() {
        // In solar radii. Close to the centre in 1951 and 1990, and about two
        // radii away in 1983 (Jose 1965 and later authors).
        let radii = |s: &str| norm(sun_offset(when(s))) / 0.00465047;
        let (close, far) = (radii("1990-05-01"), radii("1983-03-01"));
        println!("1990: {close:.3}, 1983: {far:.3}");
        assert!(close < 0.4 && radii("1951-06-01") < 0.6);
        assert!((1.8..2.3).contains(&far));
        // Jupiter alone would hold the Sun 1.07 radii away.
        let j = 5.2029 * Planet::Jupiter.mass() / 0.00465047;
        near("Jupiter's share", j, 1.07, 0.01);
    }

    #[test]
    fn nothing_jumps_over_the_years_in_use() {
        // False skies reach from 1980 to 2038.
        let mut old = Instant::at(when("1978-01-01"));
        for n in 1..=(62 * 24 * 365) / 6 {
            let i = Instant::at(when("1978-01-01") + n as f64 / 4.);
            let step = half_turn(i.moon.lon - old.moon.lon);
            assert!((2.8..4.0).contains(&step), "{n} {step}");
            assert!((356_300. ..406_800.).contains(&i.moon.km));
            assert!((i.moon.km - old.moon.km).abs() < 4500.);
            let step = half_turn(i.sun.lon - old.sun.lon);
            assert!((0.235..0.258).contains(&step));
            old = i;
        }
    }
}
