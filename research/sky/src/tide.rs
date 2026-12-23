//! What the Moon, the Sun, the planets and the wobble of the pole do to the
//! solid Earth at a place.
//!
//! The Earth is a sphere that answers a degree-2 potential with one pair of Love
//! and Shida numbers. A place is given by its geographic latitude and longitude
//! in degrees, positive north and east. Its geographic latitude is always turned
//! into a geocentric one first, which moves it by up to 0.19 degrees.
//!
//! **Ocean tides are left out.** Their weight bends the crust too. Near coasts,
//! above subduction zones and at mid-ocean ridges that can exceed the body tide
//! computed here, and peak at another hour. Tides of degree 3 and the layers and
//! faults of the real Earth are left out as well.
use crate::ephem::{Body, Instant, Planet, AU};
use curved_patches::{dot, norm, V3};

/// Mean radius of the Earth in metres.
pub const RADIUS: f64 = 6.371e6;
/// Gravity at the surface of that sphere in m/s^2.
pub const GRAVITY: f64 = 9.82;
/// Love number of degree 2: how far the ground rises.
pub const H2: f64 = 0.6078;
/// Shida number of degree 2: how far it moves sideways.
pub const L2: f64 = 0.0847;
/// Gravitational constant times mass, in m^3/s^2.
pub const GM_MOON: f64 = 4.902_800e12;
pub const GM_SUN: f64 = 1.327_124_4e20;
/// The Earth's rotation in radians per second.
pub const SPIN: f64 = 7.292_115e-5;
/// One minus the Earth's flattening, squared (WGS84).
const FLATTEN: f64 = 0.993_305_62;

/// Areal strain for each m^2/s^2 of degree-2 potential.
pub const AREAL: f64 = (2. * H2 - 6. * L2) / (GRAVITY * RADIUS);

/// Geocentric latitude of a geographic one, in degrees.
pub fn geocentric(lat: f64) -> f64 {
    let (s, c) = lat.to_radians().sin_cos();
    (FLATTEN * s).atan2(c).to_degrees()
}

/// A place on the unit sphere with its horizontal directions, in the frame that
/// turns with the Earth.
#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub up: V3,
    /// Toward growing colatitude.
    pub south: V3,
    /// Toward growing longitude.
    pub east: V3,
}

impl Site {
    /// From geographic degrees. Any longitude works, and so do the poles, where
    /// south and east follow the meridian of the given longitude.
    pub fn new(lat: f64, lon: f64) -> Self {
        let (s, c) = geocentric(lat).to_radians().sin_cos();
        let (sl, cl) = lon.to_radians().sin_cos();
        Self {
            up: [c * cl, c * sl, s],
            south: [s * cl, s * sl, -c],
            east: [-sl, cl, 0.],
        }
    }
}

/// One body's pull: its potential right below it, in m^2/s^2, and the direction
/// to it as a unit vector in the frame that turns with the Earth.
#[derive(Clone, Copy, Debug)]
pub struct Pull {
    pub size: f64,
    pub toward: V3,
}

/// The size of a body's tide, G m a^2 / d^3, in m^2/s^2.
pub fn size(gm: f64, metres: f64) -> f64 {
    gm * RADIUS * RADIUS / metres.powi(3)
}

/// The Moon's pull, then the Sun's.
pub fn pulls(i: &Instant) -> [Pull; 2] {
    let pull = |b: &Body, gm: f64| Pull {
        size: size(gm, b.km * 1e3),
        toward: i.fixed(b),
    };
    [pull(&i.moon, GM_MOON), pull(&i.sun, GM_SUN)]
}

/// The degree-2 tide-generating potential W2 in m^2/s^2. Positive where the
/// ground is drawn outward: right below the body and on the far side.
pub fn potential(site: &Site, pulls: &[Pull]) -> f64 {
    pulls
        .iter()
        .map(|p| p.size * (3. * dot(site.up, p.toward).powi(2) - 1.) / 2.)
        .sum()
}

/// Horizontal strain at the surface, positive for stretching. The first axis is
/// colatitude, toward the south, and the second is longitude, toward the east.
#[derive(Clone, Copy, Debug, Default)]
pub struct Strain {
    pub tt: f64,
    pub ll: f64,
    pub tl: f64,
}

impl Strain {
    /// Growth of an area. The same whichever way the axes point.
    pub fn areal(&self) -> f64 {
        self.tt + self.ll
    }
    /// The largest shear strain on any vertical plane, as a tensor component.
    /// The engineering shear strain is twice this.
    pub fn shear(&self) -> f64 {
        ((self.tt - self.ll) / 2.).hypot(self.tl)
    }
}

/// The strain of the body tide. With t the colatitude and l the longitude, the
/// ground moves up by h W/g, south by (l2/g) dW/dt and east by
/// (l2/g) dW/dl / sin t, and
///
/// * tt = (l2 W_tt + h2 W) / (g a)
/// * ll = (l2 (W_ll / sin^2 t + W_t cot t) + h2 W) / (g a)
/// * tl = l2 (W_tl - W_l cot t) / (g a sin t)
///
/// For W = A (3 (n . s)^2 - 1) / 2 those derivatives are 3 A ((e . s)^2 -
/// (n . s)^2) along a direction e, and 3 A (e . s)(f . s) across two, so nothing
/// is divided by sin t and the poles need no special care.
pub fn strain(site: &Site, pulls: &[Pull]) -> Strain {
    let mut out = Strain::default();
    for p in pulls {
        let up = dot(site.up, p.toward);
        let (south, east) = (dot(site.south, p.toward), dot(site.east, p.toward));
        let k = p.size / (GRAVITY * RADIUS);
        let rise = H2 * (3. * up * up - 1.) / 2.;
        out.tt += k * (3. * L2 * (south * south - up * up) + rise);
        out.ll += k * (3. * L2 * (east * east - up * up) + rise);
        out.tl += k * 3. * L2 * south * east;
    }
    out
}

/// Time between samples, in days: half an hour. The parabola in `peak` recovers
/// what falls between samples.
pub const STEP: f64 = 1. / 48.;

/// The tide over the whole Earth from one time to another. Making one reads the
/// ephemeris at every step. Reading it at a place takes a few additions a step.
pub struct Track {
    /// The tidal tensor, sum of A (3 s s' - 1) / 2, as xx, yy, zz, xy, xz, yz, so
    /// that W is its square form in the direction of a place.
    tensors: Vec<[f64; 6]>,
    /// Smallest distance to the Moon in km.
    pub moon_km: f64,
    /// Largest declination of the Moon, north or south, in degrees.
    pub moon_height: f64,
    /// Means of the cosine and sine of twice the elongation. The cosine is 1 at
    /// spring tides, at new and full moon, and -1 at neap tides. The sine is
    /// positive for the week after a spring tide.
    pub phase: [f64; 2],
}

/// The body tide at a place during a track, as pure strain.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Swing {
    /// Highest areal strain less the lowest.
    pub range: f64,
    /// Highest value of the largest shear strain.
    pub shear: f64,
    /// Mean areal strain.
    pub mean: f64,
}

/// Weights that turn a tensor into its form in two directions.
pub fn weights(a: V3, b: V3) -> [f64; 6] {
    [
        a[0] * b[0],
        a[1] * b[1],
        a[2] * b[2],
        a[0] * b[1] + a[1] * b[0],
        a[0] * b[2] + a[2] * b[0],
        a[1] * b[2] + a[2] * b[1],
    ]
}

pub fn form(t: &[f64; 6], w: &[f64; 6]) -> f64 {
    t[0] * w[0] + t[1] * w[1] + t[2] * w[2] + t[3] * w[3] + t[4] * w[4] + t[5] * w[5]
}

/// The tidal tensor of the Moon and the Sun, sum of A (3 s s' - 1) / 2. Its form
/// in the direction of a place, twice, is W there, and `AREAL` times that is the
/// areal strain.
pub fn tensor(i: &Instant) -> [f64; 6] {
    let mut t = [0.; 6];
    for p in pulls(i) {
        let w = weights(p.toward, p.toward);
        for j in 0..3 {
            t[j] += p.size * (3. * w[j] - 1.) / 2.;
            // Already doubled in the weights of a place.
            t[j + 3] += p.size * 3. * w[j + 3] / 4.;
        }
    }
    t
}

/// The highest value of a smooth curve sampled evenly. A parabola through every
/// local peak and its neighbors stands in for the curve between them, because
/// the highest sample need not sit on the highest peak. At either end it runs
/// through the three outer samples and only counts inside.
fn peak(v: &[f64]) -> f64 {
    let ends = v[0].max(v[v.len() - 1]);
    let top = |w: &[f64]| {
        let bend = w[0] - 2. * w[1] + w[2];
        // The top lies (w0 - w2) / (2 bend) samples after the middle one.
        if bend < 0. && (w[0] - w[2]).abs() <= -2. * bend {
            w[1] - (w[0] - w[2]).powi(2) / (8. * bend)
        } else {
            f64::NEG_INFINITY
        }
    };
    if v.len() < 3 {
        return ends;
    }
    let mut best = ends.max(top(&v[..3])).max(top(&v[v.len() - 3..]));
    for w in v.windows(3) {
        if w[1] >= w[0] && w[1] >= w[2] {
            best = best.max(w[1]).max(top(w));
        }
    }
    best
}

/// Mean of a curve sampled evenly, by the trapezoid rule.
fn mean(v: impl ExactSizeIterator<Item = f64>) -> f64 {
    let n = v.len();
    let last = n - 1;
    let sum: f64 = v
        .enumerate()
        .map(|(i, x)| if i == 0 || i == last { x / 2. } else { x })
        .sum();
    sum / last.max(1) as f64
}

impl Track {
    /// From `start`, in days since 1970, for `days`. The end counts too, which
    /// changes nothing because the tide is continuous.
    pub fn new(start: f64, days: f64) -> Self {
        Self::sampled(start, days, STEP)
    }

    fn sampled(start: f64, days: f64, step: f64) -> Self {
        let n = ((days / step).round() as usize).max(1);
        let mut tensors = Vec::with_capacity(n + 1);
        let mut turns = Vec::with_capacity(n + 1);
        let (mut moon_km, mut moon_height) = (f64::INFINITY, 0f64);
        for k in 0..=n {
            let i = Instant::at(start + days * k as f64 / n as f64);
            tensors.push(tensor(&i));
            moon_km = moon_km.min(i.moon.km);
            moon_height = moon_height.max(i.moon.dec.abs());
            turns.push((2. * i.elongation()).to_radians().sin_cos());
        }
        Self {
            tensors,
            moon_km,
            moon_height,
            phase: [
                mean(turns.iter().map(|t| t.1)),
                mean(turns.iter().map(|t| t.0)),
            ],
        }
    }

    /// The tide at a place. `room` is scratch space, kept between calls so that
    /// nothing is allocated for each place.
    pub fn swing(&self, site: &Site, room: &mut Vec<f64>) -> Swing {
        let up = weights(site.up, site.up);
        room.clear();
        room.extend(self.tensors.iter().map(|t| form(t, &up)));
        let mean = mean(room.iter().copied());
        let high = peak(room);
        for v in room.iter_mut() {
            *v = -*v;
        }
        let low = -peak(room);
        // Half of tt - ll, and tl. The parts that hold W cancel.
        let (s, e) = (
            weights(site.south, site.south),
            weights(site.east, site.east),
        );
        let mut across = [0.; 6];
        for k in 0..6 {
            across[k] = s[k] - e[k];
        }
        let slant = weights(site.south, site.east);
        for (v, t) in room.iter_mut().zip(&self.tensors) {
            let (a, b) = (form(t, &across), 2. * form(t, &slant));
            *v = a * a + b * b;
        }
        Swing {
            range: AREAL * (high - low),
            shear: L2 / (GRAVITY * RADIUS) * peak(room).max(0.).sqrt(),
            mean: AREAL * mean,
        }
    }
}

/// The sizes of the tides of all planets, added up, in m^2/s^2. It compares with
/// about 3.5 for the Moon and 1.6 for the Sun.
pub fn planets(t: f64) -> f64 {
    Planet::ALL
        .iter()
        .filter(|p| **p != Planet::Earth)
        .map(|p| size(GM_SUN * p.mass(), norm(p.geocentric(t)) * AU * 1e3))
        .sum()
}

/// How much the wobble of the pole changes the potential of the Earth's spin at a
/// place, in m^2/s^2. Positive draws the ground outward.
///
/// `x` and `y` are the pole's position less the mean pole, in arcseconds, as the
/// IERS gives them: x along the meridian of Greenwich and y along 90 degrees
/// **west**. So m1 = x and m2 = -y in radians, and with t the colatitude
///
/// dW = -(spin^2 a^2 / 2) sin 2t (m1 cos lon + m2 sin lon).
///
/// Where the pole comes nearer, in the northern hemisphere, the ground is closer
/// to the axis and is thrown outward less, so dW is negative.
pub fn pole_tide(site: &Site, x: f64, y: f64) -> f64 {
    let radians = (1f64 / 3600.).to_radians();
    let (m1, m2) = (x * radians, -y * radians);
    // sin 2t cos lon = 2 z x, and sin 2t sin lon = 2 z y, on the unit sphere.
    -(SPIN * RADIUS).powi(2) * site.up[2] * (m1 * site.up[0] + m2 * site.up[1])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dates::parse;
    use crate::ephem::{crossing, half_turn, lowest};
    use curved_patches::rng::Rng;

    fn when(s: &str) -> f64 {
        parse(s).unwrap()
    }
    fn close(name: &str, got: f64, want: f64, within: f64) {
        println!("{name}: got {got:.6e}, want {want:.6e}, allowed {within:.1e}");
        assert!(
            (got - want).abs() <= within,
            "{name}: {got:e} is not {want:e}"
        );
    }
    /// A geographic latitude whose geocentric one is given.
    fn geographic(lat: f64) -> f64 {
        let (s, c) = lat.to_radians().sin_cos();
        s.atan2(FLATTEN * c).to_degrees()
    }
    fn mean_pulls() -> [Pull; 2] {
        [
            Pull {
                size: size(GM_MOON, 3.844e8),
                toward: [1., 0., 0.],
            },
            Pull {
                size: size(GM_SUN, AU * 1e3),
                toward: [1., 0., 0.],
            },
        ]
    }

    #[test]
    fn latitude_becomes_geocentric() {
        close("45 degrees", geocentric(45.), 44.80757, 1e-5);
        close("back", geocentric(geographic(-37.)), -37., 1e-12);
        for lat in [-90., 0., 90.] {
            assert!((geocentric(lat) - lat).abs() < 1e-12);
        }
    }

    #[test]
    fn size_and_sign_of_the_potential() {
        let [moon, sun] = mean_pulls();
        let below = Site::new(0., 0.);
        close(
            "Moon, metres",
            potential(&below, &[moon]) / GRAVITY,
            0.36,
            0.005,
        );
        close(
            "Sun, metres",
            potential(&below, &[sun]) / GRAVITY,
            0.16,
            0.005,
        );
        // The far side bulges as much, and halfway between falls half as much.
        let w = potential(&below, &[moon]);
        assert!((potential(&Site::new(0., 180.), &[moon]) - w).abs() < 1e-12);
        for s in [Site::new(0., 90.), Site::new(0., -90.), Site::new(90., 13.)] {
            assert!((potential(&s, &[moon]) + w / 2.).abs() < 1e-12);
        }
        // Zero 54.7 degrees away.
        let edge = (1f64 / 3.).sqrt().acos().to_degrees();
        assert!(potential(&Site::new(0., edge), &[moon]).abs() < 1e-12);
    }

    #[test]
    fn the_moon_passes_overhead_where_the_almanac_says() {
        // The point below the Moon has the latitude of its declination and the
        // longitude of its right ascension less sidereal time.
        for n in 0..50 {
            let i = Instant::at(when("2005-01-01") + 97.31 * n as f64);
            for (b, p) in [&i.moon, &i.sun].into_iter().zip(pulls(&i)) {
                let s = Site::new(geographic(b.dec), half_turn(b.ra - i.sidereal));
                assert!((dot(s.up, p.toward) - 1.).abs() < 1e-12);
            }
        }
        // The Sun stands over Greenwich near noon, at latitude 0, at an equinox.
        // The equation of time was -7.4 minutes, so it was 1.86 degrees east.
        let i = Instant::at(when("2020-03-20T12:00"));
        let p = pulls(&i)[1].toward;
        close(
            "Sun's longitude at noon",
            p[1].atan2(p[0]).to_degrees(),
            1.86,
            0.05,
        );
        close("its latitude", p[2].asin().to_degrees(), 0.13, 0.02);
    }

    #[test]
    fn strain_matches_derivatives_of_the_potential() {
        let i = Instant::at(when("2004-12-26T00:59"));
        let pulls = pulls(&i);
        // W as a function of geocentric colatitude and longitude, in radians.
        let w = |t: f64, l: f64| {
            let lat = geographic(90. - t.to_degrees());
            potential(&Site::new(lat, l.to_degrees()), &pulls)
        };
        let mut rng = Rng::new(3);
        let mut worst = 0f64;
        for _ in 0..200 {
            let (t, l) = (0.1 + 2.9 * rng.unit(), 6.3 * rng.unit());
            let d = 1e-3;
            let (wt, wl) = (
                (w(t + d, l) - w(t - d, l)) / (2. * d),
                (w(t, l + d) - w(t, l - d)) / (2. * d),
            );
            let mid = w(t, l);
            let wtt = (w(t + d, l) - 2. * mid + w(t - d, l)) / (d * d);
            let wll = (w(t, l + d) - 2. * mid + w(t, l - d)) / (d * d);
            let wtl = (w(t + d, l + d) - w(t + d, l - d) - w(t - d, l + d) + w(t - d, l - d))
                / (4. * d * d);
            let (s, c) = t.sin_cos();
            let ga = GRAVITY * RADIUS;
            let want = [
                (L2 * wtt + H2 * mid) / ga,
                (L2 * (wll / (s * s) + wt * c / s) + H2 * mid) / ga,
                L2 * (wtl - wl * c / s) / (ga * s),
            ];
            let lat = geographic(90. - t.to_degrees());
            let got = strain(&Site::new(lat, l.to_degrees()), &pulls);
            for (a, b) in [got.tt, got.ll, got.tl].into_iter().zip(want) {
                worst = worst.max((a - b).abs());
            }
        }
        println!("largest difference {worst:e} of strains near 1e-8");
        assert!(worst < 1e-13);
    }

    #[test]
    fn areal_strain_follows_the_potential() {
        let mut rng = Rng::new(9);
        for _ in 0..500 {
            let i = Instant::at(when("1992-01-01") + 12_000. * rng.unit());
            let p = pulls(&i);
            let s = Site::new(180. * rng.unit() - 90., 360. * rng.unit() - 180.);
            let e = strain(&s, &p);
            assert!((e.areal() - AREAL * potential(&s, &p)).abs() < 1e-22);
            // One body alone shears by 3 l2 A sin^2(angle) / (2 g a).
            let one = strain(&s, &p[..1]);
            let sine = 1. - dot(s.up, p[0].toward).powi(2);
            let want = 1.5 * L2 * p[0].size * sine / (GRAVITY * RADIUS);
            assert!((one.shear() - want).abs() < 1e-22);
        }
    }

    /// Strains at a place every ten minutes, one time at a time.
    fn slowly(lat: f64, lon: f64, start: f64, days: f64) -> Vec<Strain> {
        let s = Site::new(lat, lon);
        (0..=(days * 144.).round() as usize)
            .map(|k| strain(&s, &pulls(&Instant::at(start + k as f64 / 144.))))
            .collect()
    }

    #[test]
    fn a_track_agrees_with_the_plain_calculation() {
        let mut room = vec![];
        for (lat, lon, start, days) in [
            (38.3, 142.4, "2011-03-11", 1.),
            (-36.1, -72.9, "2010-02-27", 7.),
            (0., 0., "2016-11-14", 1.),
            (90., 0., "2016-11-14", 7.),
            (-64., 170., "2001-06-01", 30.),
        ] {
            let start = when(start);
            let all = slowly(lat, lon, start, days);
            let areal: Vec<f64> = all.iter().map(Strain::areal).collect();
            let high = areal.iter().copied().fold(f64::MIN, f64::max);
            let low = areal.iter().copied().fold(f64::MAX, f64::min);
            let shear = all.iter().map(Strain::shear).fold(0., f64::max);
            let got = Track::new(start, days).swing(&Site::new(lat, lon), &mut room);
            let off = [
                got.range / (high - low) - 1.,
                got.shear / shear - 1.,
                (got.mean - mean(areal.iter().copied())) / (high - low),
            ];
            println!("{lat} {lon}, {days} days: {got:?}, off by {off:?}");
            // Ten-minute samples miss a semidiurnal peak by up to 0.1%.
            assert!(off.iter().all(|v| v.abs() < 1.5e-3));
        }
    }

    #[test]
    fn peaks_are_found_between_samples() {
        // A semidiurnal tide sampled every half hour, from any phase.
        let turn = std::f64::consts::TAU * 0.5 / 12.42;
        for k in 0..500 {
            let v: Vec<f64> = (0..49)
                .map(|i| (turn * (i as f64 - 0.1 * k as f64)).cos())
                .collect();
            assert!((peak(&v) - 1.).abs() < 2e-4, "{k} {}", peak(&v));
        }
        assert_eq!(peak(&[1., 2., 4.]), 4.);
        assert_eq!(peak(&[5., 2., 1.]), 5.);
        assert_eq!(peak(&[3., 3., 3.]), 3.);
        assert_eq!(peak(&[2., 1.]), 2.);
    }

    #[test]
    fn half_an_hour_is_fine_enough() {
        // Ranges at a random place and time, against steps of half the size
        // and of one minute.
        let mut rng = Rng::new(21);
        let mut room = vec![];
        let mut worst = [0f64; 4];
        for n in 0..300 {
            let start = when("1992-01-01") + (12_000. * rng.unit()).floor();
            let days = [1., 7.][n % 2];
            let tracks = [STEP, STEP / 2., 1. / 1440.].map(|s| Track::sampled(start, days, s));
            for _ in 0..10 {
                let lat = (2. * rng.unit() - 1.).asin().to_degrees();
                let site = Site::new(lat, 360. * rng.unit() - 180.);
                let [a, b, c] = tracks.each_ref().map(|t| t.swing(&site, &mut room));
                worst[0] = worst[0].max((a.range / b.range - 1.).abs());
                worst[1] = worst[1].max((a.range / c.range - 1.).abs());
                worst[2] = worst[2].max((a.shear / c.shear - 1.).abs());
                worst[3] = worst[3].max(((a.mean - c.mean) / c.range).abs());
            }
        }
        println!("range against 15 minutes, range, shear and mean against 1: {worst:?}");
        assert!(worst[0] < 1e-3 && worst[1] < 1e-3 && worst[2] < 2e-3 && worst[3] < 1e-3);
    }

    #[test]
    fn a_day_of_tide_is_a_few_hundredths_of_a_microstrain() {
        let mut room = vec![];
        let (mut least, mut most) = (f64::MAX, 0f64);
        for n in 0..365 {
            let t = Track::new(when("2015-01-01") + n as f64, 1.);
            for lat in [-45., -35., 35., 45.] {
                let r = t.swing(&Site::new(lat, 140.), &mut room).range;
                (least, most) = (least.min(r), most.max(r));
            }
        }
        println!("daily range at 35-45 degrees: {least:.2e} to {most:.2e}");
        assert!(least > 5e-9 && most < 1e-7);
    }

    #[test]
    fn the_equator_feels_two_tides_a_day() {
        // Energy near one and two cycles a day over 29 days, by projection.
        let share = |lat: f64| {
            let s = Site::new(lat, 30.);
            let v: Vec<f64> = (0..29 * 48)
                .map(|k| {
                    let t = when("2009-05-01") + k as f64 / 48.;
                    potential(&s, &pulls(&Instant::at(t)))
                })
                .collect();
            let m = v.iter().sum::<f64>() / v.len() as f64;
            let band = |lo: usize, hi: usize| -> f64 {
                (lo..=hi)
                    .map(|j| {
                        let (mut a, mut b) = (0., 0.);
                        for (k, x) in v.iter().enumerate() {
                            let q = std::f64::consts::TAU * (j * k) as f64 / v.len() as f64;
                            a += (x - m) * q.cos();
                            b += (x - m) * q.sin();
                        }
                        a * a + b * b
                    })
                    .sum()
            };
            // 0.8 to 1.2 and 1.8 to 2.2 cycles a day.
            let (one, two) = (band(23, 35), band(52, 64));
            two / (one + two)
        };
        let (equator, middle, high) = (share(0.), share(45.), share(75.));
        println!("semidiurnal share at 0, 45 and 75 degrees: {equator:.4} {middle:.4} {high:.4}");
        assert!(equator > 0.99);
        assert!((0.2..0.8).contains(&middle));
        assert!(high < 0.2);
    }

    #[test]
    fn spring_tides_and_perigee_are_stronger() {
        let mut room = vec![];
        let equator = Site::new(0., 0.);
        let mut range = |t: f64| Track::new(t.floor(), 1.).swing(&equator, &mut room).range;
        // March 2015: new moon on the 20th, last quarter on the 13th.
        let (spring, neap) = (range(when("2015-03-20")), range(when("2015-03-13")));
        println!(
            "spring {spring:.3e}, neap {neap:.3e}, ratio {:.2}",
            spring / neap
        );
        // Moon and Sun add to 3.5 + 1.6 and differ by 3.5 - 1.6 at mean distance.
        assert!((2.0..4.0).contains(&(spring / neap)));
        // The Moon alone: 356,509 km on 2016-11-14, 406,662 km on 2016-10-31.
        let km = |t: f64| Instant::at(t).moon.km;
        let near = lowest(km, when("2016-11-12"), when("2016-11-17"));
        let far = lowest(|t| -km(t), when("2016-10-28"), when("2016-11-03"));
        let moon = |t: f64| pulls(&Instant::at(t))[0].size;
        close(
            "perigee over apogee",
            moon(near) / moon(far),
            (406_662f64 / 356_509.).powi(3),
            0.0005,
        );
    }

    #[test]
    fn a_solar_eclipse_lines_up_both_pulls() {
        let i = Instant::at(when("2017-08-21T18:26"));
        let [moon, sun] = pulls(&i);
        let apart = dot(moon.toward, sun.toward).acos().to_degrees();
        close("degrees apart", apart, 0.43, 0.01);
    }

    /// The Moon covers the Sun as seen from the place of greatest eclipse, which
    /// only works if its position, the turn of the Earth, and the signs of
    /// latitude and longitude are all right.
    #[test]
    fn eclipses_are_seen_where_they_were() {
        // Time, place and the Sun's height above the horizon, from NASA's tables.
        for (s, lat, lon, height) in [
            ("1999-08-11T11:03:04", 45.1, 24.3, 59.),
            ("2009-07-22T02:35:19", 24.2, 144.1, 86.),
            ("2010-07-11T19:33:31", -19.7, -121.9, 47.),
            ("2017-08-21T18:25:32", 37.0, -87.7, 64.),
            ("2019-07-02T19:22:57", -17.4, -109.0, 50.),
            ("2024-04-08T18:17:16", 25.3, -104.1, 70.),
        ] {
            let i = Instant::at(when(s));
            let [m, sun] = pulls(&i).map(|p| p.toward);
            let up = Site::new(lat, lon).up;
            // The ground at sea level on the ellipsoid.
            let radius = 6378.14 - 21.39 * up[2] * up[2];
            let seen = [0, 1, 2].map(|k| i.moon.km * m[k] - radius * up[k]);
            let apart = (dot(seen, sun) / norm(seen)).min(1.).acos().to_degrees();
            let above = dot(up, sun).asin().to_degrees();
            println!("{s}: Moon {apart:.4} degrees from the Sun, {above:.1} high");
            // Its shadow is some 200 km wide, or 0.03 degrees as the Moon sees it.
            assert!(apart < 0.012);
            assert!((above - height).abs() < 0.6);
        }
    }

    #[test]
    fn edges_of_the_map_are_ordinary() {
        let mut room = vec![];
        let t = Track::new(when("2011-03-10"), 1.);
        let mut at = |lat: f64, lon: f64| t.swing(&Site::new(lat, lon), &mut room);
        let (a, b) = (at(12., 179.999), at(12., -179.999));
        assert!((a.range / b.range - 1.).abs() < 1e-3);
        assert!((a.shear / b.shear - 1.).abs() < 1e-3);
        assert!((a.mean - b.mean).abs() < 1e-3 * a.range);
        let same = |a: Swing, b: Swing| {
            (a.range - b.range).abs() < 1e-20
                && (a.shear - b.shear).abs() < 1e-20
                && (a.mean - b.mean).abs() < 1e-20
        };
        assert!(same(at(12., 200.), at(12., -160.)));
        assert!(same(at(-50., -725.), at(-50., -5.)));
        // Every longitude names the same pole.
        for lat in [-90., 90.] {
            let p = at(lat, 0.);
            assert!(p.range.is_finite() && p.range > 0. && p.shear.is_finite());
            assert!((p.shear - at(lat, 77.).shear).abs() < 1e-20);
            assert!(same(p, at(lat, 0.)));
        }
    }

    #[test]
    fn planets_barely_pull() {
        let moon = size(GM_MOON, 3.844e8);
        let (mut least, mut most) = (f64::MAX, 0f64);
        for n in 0..3000 {
            let v = planets(when("1992-01-01") + 4.3 * n as f64) / moon;
            (least, most) = (least.min(v), most.max(v));
        }
        println!("planets over the Moon: {least:.2e} to {most:.2e}");
        assert!(least > 1e-6 && most < 1e-4);
        // Venus at its nearest makes most of it, though Jupiter was near too.
        let near = when("2020-06-03");
        let venus = size(
            GM_SUN * Planet::Venus.mass(),
            norm(Planet::Venus.geocentric(near)) * AU * 1e3,
        );
        assert!(venus / planets(near) > 0.8);
        let i = crossing(|t| planets(t) - 5e-5, when("2020-04-01"), near);
        assert!(i > when("2020-04-01") && i < near);
    }

    #[test]
    fn pole_tide_signs_follow_the_iers() {
        let arcsecond = (1f64 / 3600.).to_radians();
        let full = (SPIN * RADIUS).powi(2) / 2. * arcsecond;
        let at =
            |lat: f64, lon: f64, x: f64, y: f64| pole_tide(&Site::new(geographic(lat), lon), x, y);
        // The pole leans toward Greenwich, and a place there gets nearer to it.
        close("x at 45N 0E", at(45., 0., 1., 0.), -full, 1e-9);
        close("x at 45N 180E", at(45., 180., 1., 0.), full, 1e-9);
        close("x at 45S 0E", at(-45., 0., 1., 0.), full, 1e-9);
        // y points to 90 W.
        close("y at 45N 90W", at(45., -90., 0., 1.), -full, 1e-9);
        close("y at 45N 90E", at(45., 90., 0., 1.), full, 1e-9);
        for lat in [-90., 0., 90.] {
            assert!(at(lat, 20., 0.3, 0.4).abs() < 1e-12);
        }
        // The same from first principles: the potential of the spin,
        // (spin^2 r^2 - (spin . r)^2) / 2, about an axis that has moved.
        let mut rng = Rng::new(4);
        for _ in 0..100 {
            let (x, y) = (rng.unit() - 0.5, rng.unit() - 0.5);
            let s = Site::new(180. * rng.unit() - 90., 360. * rng.unit() - 180.);
            let axis = [x * arcsecond, -y * arcsecond, 1.];
            let long = norm(axis);
            let spun = |z: f64| (SPIN * RADIUS).powi(2) * (1. - z * z) / 2.;
            let want = spun(dot(s.up, axis) / long) - spun(s.up[2]);
            assert!((pole_tide(&s, x, y) - want).abs() < 1e-5 * full);
        }
    }
}
