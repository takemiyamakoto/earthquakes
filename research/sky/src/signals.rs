//! Six families of signals for a place and an issue. See docs/sky.md.
//!
//! A forecast issued at time T covers `[T, T + days)`. `Signals::batch` gives a
//! family's features for many places and issues, under the real sky or one of six
//! placebos.
//!
//! * **Positions** (`tides`, `orbit`, `planets`) are computed anywhere in that
//!   window, because they are known years ahead.
//! * **Measurements** (`sun`, `wind`, `rotation`) are read up to the day that
//!   `readable` names and no later.
//!
//! Nothing here reads an earthquake.
//!
//! A feature is NaN where its record is missing, and never otherwise. Only
//! measured families can give NaN. A value for one day needs that day. A mean,
//! a highest value or an age needs at least half of its days. Nothing is filled
//! in, so the caller has to decide what to do about NaN.
use crate::ephem::{half_turn, of_date, sun_offset, Instant, Planet, AU};
use crate::series::{Result, Series};
use crate::tide::{self, Site, Swing, Track};
use curved_patches::{norm, parallel, V3};
use std::sync::OnceLock;

/// One number in a family's vector.
#[derive(Clone, Copy, Debug)]
pub struct Feature {
    pub name: &'static str,
    pub unit: &'static str,
    pub about: &'static str,
}

const fn feature(name: &'static str, unit: &'static str, about: &'static str) -> Feature {
    Feature { name, unit, about }
}

/// Daily radio flux is cut off here before anything else. Its usual range is 60
/// to 300, and a flare during the measurement can triple it for one day.
pub const FLUX_LIMIT: f64 = 400.;
/// A strong geomagnetic storm.
const STORM: f64 = 7.;

/// "Last day" is the last one that may be read, two days before the issue.
const SUN: [Feature; 12] = [
    feature("sunspots_27", "sunspot number", "mean of the last 27 days"),
    feature(
        "sunspots_365",
        "sunspot number",
        "mean of the last 365 days",
    ),
    feature(
        "sunspots_rise",
        "sunspot number",
        "mean of the last 365 days less that of the 365 before",
    ),
    feature(
        "f107_day",
        "solar flux units",
        "last day, each day cut off at 400",
    ),
    feature(
        "f107_27",
        "solar flux units",
        "mean of the last 27 days, each day cut off at 400",
    ),
    feature("ap_day", "ap", "last day"),
    feature("ap_27", "ap", "mean of the last 27 days"),
    feature("ap_365", "ap", "mean of the last 365 days"),
    feature("kp_max_3", "Kp", "highest of the last 3 days"),
    feature("dst_day", "nT", "last day, negative in a storm"),
    feature("dst_27", "nT", "mean of the last 27 days"),
    feature(
        "storm_age",
        "days",
        "days since Kp last reached 7, at most 365",
    ),
];

/// From 1992 to 1994 a third of the days have no value, and a third of the others
/// rest on fewer than 12 hours. Such a day still counts as a day here. Later gaps
/// are rare but not random: speed and density are missing in the storm of
/// 2003-10-29.
const WIND: [Feature; 12] = [
    feature("speed_day", "km/s", "speed, last day"),
    feature("speed_3", "km/s", "speed, mean of the last 3 days"),
    feature("speed_27", "km/s", "speed, mean of the last 27 days"),
    feature("density_day", "1/cm^3", "protons, last day"),
    feature("density_3", "1/cm^3", "protons, mean of the last 3 days"),
    feature("density_27", "1/cm^3", "protons, mean of the last 27 days"),
    feature("pressure_day", "nPa", "flow pressure, last day"),
    feature(
        "pressure_3",
        "nPa",
        "flow pressure, mean of the last 3 days",
    ),
    feature(
        "pressure_27",
        "nPa",
        "flow pressure, mean of the last 27 days",
    ),
    feature("field_day", "nT", "magnetic field, last day"),
    feature("field_3", "nT", "magnetic field, mean of the last 3 days"),
    feature("field_27", "nT", "magnetic field, mean of the last 27 days"),
];

/// The mean pole is the mean of the last six years, in which both of the wobble's
/// periods, 12 months and 433 days, come close to whole turns. It trails the
/// slow drift of the true mean pole by three years, or 0.01 to 0.03 arcseconds,
/// against a wobble of 0.04 to 0.27.
const ROTATION: [Feature; 6] = [
    // The Moon's and Sun's tides on the shape of the Earth change the length of
    // the day by 0.3 to 0.4 ms every 14 and 28 days. Neither the record nor this
    // feature removes that, so it is partly an astronomical signal.
    feature(
        "lod_day",
        "ms",
        "length of day, last day less the mean of the last 365",
    ),
    feature(
        "lod_slow",
        "ms",
        "mean length of day in the last 365 days less that of the 5 years before",
    ),
    feature("lod_slow_rise", "ms", "change of lod_slow in 365 days"),
    feature(
        "pole_tide",
        "m^2/s^2",
        "potential of the wobble here, positive outward",
    ),
    feature(
        "pole_tide_rise",
        "m^2/s^2",
        "change of that potential in 30 days, for a mean pole that stays put",
    ),
    feature(
        "wobble",
        "arcsec",
        "distance of the pole from the mean pole",
    ),
];

/// Strains are given less their usual value for the latitude and window length,
/// a mean over one 18.6-year turn of the Moon's orbit. The raw strain is mostly a
/// map of latitude, which the forecast's background already has, and it would
/// hide the changes in time that this study is about.
///
/// In a window of 30 days `spring` and `spring_past` stay within a few hundredths
/// of zero and only tell where in the window the spring tides fall.
///
/// The Moon's height above the equator is left out. Its largest value in a month
/// follows the 18.6-year tilt of the orbit and little else, from 18 to 29 degrees,
/// so it could stand in for the calendar. It still acts through the strain.
const TIDES: [Feature; 7] = [
    feature(
        "range_excess",
        "1e-9",
        "highest less lowest areal strain in the window, against the usual",
    ),
    feature(
        "range_before_excess",
        "1e-9",
        "the same for the 24 hours before the window",
    ),
    feature(
        "shear_excess",
        "1e-9",
        "highest horizontal shear strain in the window, against the usual",
    ),
    feature(
        "mean_excess",
        "1e-9",
        "mean areal strain in the window, against the usual",
    ),
    feature(
        "moon_near",
        "1000 km",
        "smallest distance to the Moon in the window",
    ),
    feature(
        "spring",
        "",
        "mean cosine of twice the elongation: 1 at new and full moon, -1 between",
    ),
    feature(
        "spring_past",
        "",
        "mean sine of twice the elongation: positive in the week after new or full moon",
    ),
];

/// All at the middle of the window.
const ORBIT: [Feature; 5] = [
    feature("sun_distance", "AU", "distance from the Sun"),
    feature("year_sin", "", "sine of the Sun's longitude"),
    feature("year_cos", "", "cosine of the Sun's longitude"),
    feature("sun_height", "degrees", "declination of the Sun"),
    feature(
        "season",
        "",
        "sine of that declination times sine of latitude: positive in local summer",
    ),
];

/// All at the middle of the window.
const PLANETS: [Feature; 5] = [
    feature(
        "planet_tide",
        "1e-6 m^2/s^2",
        "sum over planets of G m a^2 / d^3, 3.5 million for the Moon",
    ),
    feature("venus_distance", "AU", "from the Earth"),
    feature("jupiter_distance", "AU", "from the Earth"),
    feature(
        "alignment",
        "",
        "mean cosine of twice the angles between Venus, Earth and Jupiter: 1 in line",
    ),
    feature(
        "sun_offset",
        "solar radii",
        "the Sun from the centre of mass of the Solar System",
    ),
];
const SUN_RADIUS_AU: f64 = 695_700. / AU;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Sun,
    Wind,
    Rotation,
    Tides,
    Orbit,
    Planets,
}

impl Family {
    pub const ALL: [Self; 6] = [
        Self::Sun,
        Self::Wind,
        Self::Rotation,
        Self::Tides,
        Self::Orbit,
        Self::Planets,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Sun => "sun",
            Self::Wind => "wind",
            Self::Rotation => "rotation",
            Self::Tides => "tides",
            Self::Orbit => "orbit",
            Self::Planets => "planets",
        }
    }
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.name() == name)
    }
    /// The features in the order of the vector. The same for every window length.
    pub fn features(self) -> &'static [Feature] {
        match self {
            Self::Sun => &SUN,
            Self::Wind => &WIND,
            Self::Rotation => &ROTATION,
            Self::Tides => &TIDES,
            Self::Orbit => &ORBIT,
            Self::Planets => &PLANETS,
        }
    }
    /// Read from a record of the past, rather than computed ahead.
    pub fn measured(self) -> bool {
        matches!(self, Self::Sun | Self::Wind | Self::Rotation)
    }
    /// The days that this family's false records wrap around, if it is measured.
    pub fn record(self) -> [i64; 2] {
        if self == Self::Wind {
            WIND_RECORD
        } else {
            RECORD
        }
    }
}

/// How fast time runs under the false skies of the computed families.
pub const SPEEDS: [f64; 6] = [0.70, 0.78, 0.86, 1.14, 1.22, 1.30];
/// Years by which the false records of the measured families are moved.
pub const MOVES: [i64; 6] = [5, 8, 11, 16, 22, 27];
/// When a sky at the wrong speed agrees with the real one: 1992-01-01T00:00 UTC.
pub const ORIGIN: i64 = 8035;
/// First and last day of the record that false records wrap around, 1992-01-01
/// and 2026-12-21.
pub const RECORD: [i64; 2] = [ORIGIN, 20_808];
/// The same for the solar wind, 1995-01-01 and 2026-11-21. Before, two hours in
/// three have no value. After, no day has a value in every column.
pub const WIND_RECORD: [i64; 2] = [9131, 20_778];

/// The real sky, or one of the six placebos, 0 to 5.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sky {
    Real,
    Placebo(usize),
}

impl Sky {
    pub const ALL: [Self; 7] = [
        Self::Real,
        Self::Placebo(0),
        Self::Placebo(1),
        Self::Placebo(2),
        Self::Placebo(3),
        Self::Placebo(4),
        Self::Placebo(5),
    ];
    /// Such as `real`, `speed 0.70` or `moved 5 y`.
    pub fn label(self, family: Family) -> String {
        match self {
            Self::Real => "real".into(),
            Self::Placebo(p) if family.measured() => format!("moved {} y", MOVES[p]),
            Self::Placebo(p) => format!("speed {:.2}", SPEEDS[p]),
        }
    }
}

/// What a sky does to time for one family.
#[derive(Clone, Copy, Debug)]
enum Bend {
    None,
    Speed(f64),
    Years(i64),
}

fn bend(family: Family, sky: Sky) -> Bend {
    match sky {
        Sky::Real => Bend::None,
        Sky::Placebo(p) if family.measured() => Bend::Years(MOVES[p]),
        Sky::Placebo(p) => Bend::Speed(SPEEDS[p]),
    }
}

/// **The last day whose measurements may enter a forecast issued at `issue`.**
///
/// It is the UTC day that ended one day before the issue. For an issue at the
/// midnight that begins day D, day D - 1 has just ended, so this is D - 2. An
/// issue later in day D reads no more than one at its first midnight.
pub fn readable(issue: f64) -> i64 {
    issue.floor() as i64 - 2
}

/// The day whose record stands in for `day` when the record is moved by some
/// years. `day` moves ahead by `years` times 365.25 days, rounded to a whole day,
/// and the days start over after the `last` one. That pairs the days from `first`
/// to `last` one to one. A day outside them lands inside as well, where another
/// day already does: for the wind these are the days before 1995, which come
/// before every window that trains or is scored.
///
/// Means still look back from the false day over the days before it as they were,
/// so the first weeks after a record starts over reach behind its first day.
pub fn false_day(day: i64, years: i64, [first, last]: [i64; 2]) -> i64 {
    let ahead = (years as f64 * 365.25).round() as i64;
    first + (day - first + ahead).rem_euclid(last - first + 1)
}

/// The start of the window under a sky that runs at another speed. Inside the
/// window time runs at its true rate, so that the Earth still turns once a day.
pub fn false_start(issue: f64, speed: f64) -> f64 {
    let origin = ORIGIN as f64;
    origin + speed * (issue - origin)
}

/// A place in degrees, positive north and east, and the time of a forecast in
/// days since 1970-01-01T00:00 UTC.
#[derive(Clone, Copy, Debug)]
pub struct Query {
    pub lat: f64,
    pub lon: f64,
    pub issue: f64,
}

/// One row for each query, in the order asked.
#[derive(Clone, Debug)]
pub struct Table {
    pub width: usize,
    /// Row after row.
    pub values: Vec<f64>,
}

impl Table {
    pub fn row(&self, i: usize) -> &[f64] {
        &self.values[i * self.width..(i + 1) * self.width]
    }
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &[f64]> {
        self.values.chunks_exact(self.width)
    }
}

/// The window lengths in use, in days.
pub const WINDOWS: [f64; 3] = [1., 7., 30.];
/// Places computed together at one issue.
const TOGETHER: usize = 4096;

/// Everything needed to answer queries. Share one between threads.
pub struct Signals {
    record: Series,
    usual: [OnceLock<Usual>; 3],
}

/// What a family needs to know about an issue, whatever the place.
enum Moment {
    /// The same everywhere.
    Same(Vec<f64>),
    Rotation {
        lod: [f64; 3],
        pole: [f64; 2],
        moved: [f64; 2],
    },
    Tides {
        window: Track,
        before: Track,
    },
    Orbit(Instant),
}

impl Signals {
    /// With the measured record from disk. See `Series::load`.
    pub fn load() -> Result<Self> {
        Ok(Self::new(Series::load()?))
    }
    pub fn new(record: Series) -> Self {
        Self {
            record,
            usual: Default::default(),
        }
    }
    pub fn record(&self) -> &Series {
        &self.record
    }

    /// One family's features at one place and issue. `days` is 1, 7 or 30. Use
    /// `batch` for more than a few.
    pub fn vector(&self, family: Family, sky: Sky, days: f64, at: Query) -> Vec<f64> {
        self.batch(family, sky, days, &[at]).values
    }

    /// One family's features for many places and issues. `days` is 1, 7 or 30,
    /// and anything else panics. Runs in parallel, on `ATLAS_THREADS` threads if
    /// that is set. Queries that share an issue share its ephemeris.
    pub fn batch(&self, family: Family, sky: Sky, days: f64, queries: &[Query]) -> Table {
        self.bent(family, bend(family, sky), days, queries)
    }

    fn bent(&self, family: Family, bend: Bend, days: f64, queries: &[Query]) -> Table {
        let width = family.features().len();
        let usual = (family == Family::Tides).then(|| [self.usual(days), self.usual(1.)]);
        assert!(WINDOWS.contains(&days), "a window is 1, 7 or 30 days");
        let mut order: Vec<usize> = (0..queries.len()).collect();
        order.sort_by(|&a, &b| queries[a].issue.total_cmp(&queries[b].issue));
        let jobs: Vec<&[usize]> = order
            .chunk_by(|&a, &b| queries[a].issue == queries[b].issue)
            .flat_map(|same| same.chunks(TOGETHER))
            .collect();
        let parts = parallel::map(&jobs, |ids| {
            let moment = self.moment(family, bend, days, queries[ids[0]].issue);
            let mut out = Vec::with_capacity(ids.len() * width);
            let mut room = vec![];
            for &i in *ids {
                moment.push(&queries[i], usual, &mut room, &mut out);
            }
            debug_assert_eq!(out.len(), ids.len() * width);
            out
        });
        let mut values = vec![0.; queries.len() * width];
        for (ids, part) in jobs.iter().zip(&parts) {
            for (&i, row) in ids.iter().zip(part.chunks_exact(width)) {
                values[i * width..(i + 1) * width].copy_from_slice(row);
            }
        }
        Table { width, values }
    }

    fn moment(&self, family: Family, bend: Bend, days: f64, issue: f64) -> Moment {
        let last = match bend {
            Bend::Years(n) => false_day(readable(issue), n, family.record()),
            _ => readable(issue),
        };
        let start = match bend {
            Bend::Speed(k) => false_start(issue, k),
            _ => issue,
        };
        let middle = start + days / 2.;
        match family {
            Family::Sun => Moment::Same(sun(&self.record, last)),
            Family::Wind => Moment::Same(wind(&self.record, last)),
            Family::Rotation => rotation(&self.record, last),
            Family::Tides => Moment::Tides {
                window: Track::new(start, days),
                before: Track::new(start - 1., 1.),
            },
            Family::Orbit => Moment::Orbit(Instant::at(middle)),
            Family::Planets => Moment::Same(planets(middle)),
        }
    }

    fn usual(&self, days: f64) -> &Usual {
        let i = WINDOWS.iter().position(|w| *w == days);
        self.usual[i.expect("a window is 1, 7 or 30 days")].get_or_init(|| Usual::new(days))
    }

    /// The usual tide at a latitude for a window length, which the strains in the
    /// `tides` family have already lost. Add it back, times 1e9, for raw strains.
    pub fn usual_tide(&self, lat: f64, days: f64) -> Swing {
        self.usual(days).at(lat)
    }
}

impl Moment {
    fn push(&self, q: &Query, usual: Option<[&Usual; 2]>, room: &mut Vec<f64>, out: &mut Vec<f64>) {
        match self {
            Self::Same(v) => out.extend(v),
            Self::Rotation { lod, pole, moved } => {
                let site = Site::new(q.lat, q.lon);
                out.extend(lod);
                out.push(tide::pole_tide(&site, pole[0], pole[1]));
                out.push(tide::pole_tide(&site, moved[0], moved[1]));
                out.push(pole[0].hypot(pole[1]));
            }
            Self::Tides { window, before } => {
                let site = Site::new(q.lat, q.lon);
                let [whole, day] = usual.expect("tides come with their usual size");
                let (whole, day) = (whole.at(q.lat), day.at(q.lat));
                let now = window.swing(&site, room);
                let then = before.swing(&site, room);
                out.extend([
                    (now.range - whole.range) * 1e9,
                    (then.range - day.range) * 1e9,
                    (now.shear - whole.shear) * 1e9,
                    (now.mean - whole.mean) * 1e9,
                    window.moon_km / 1e3,
                    window.phase[0],
                    window.phase[1],
                ]);
            }
            Self::Orbit(i) => {
                let (s, c) = i.sun.lon.to_radians().sin_cos();
                let season = i.sun.unit[2] * q.lat.to_radians().sin();
                out.extend([i.sun.km / AU, s, c, i.sun.dec, season]);
            }
        }
    }
}

fn sun(r: &Series, last: i64) -> Vec<f64> {
    let (spots, flux) = (r.column("sunspots"), r.column("f107").capped(FLUX_LIMIT));
    let (ap, kp, dst) = (r.column("ap"), r.column("kp_max"), r.column("dst"));
    let year = spots.mean(last, 365).half();
    vec![
        spots.mean(last, 27).half(),
        year,
        year - spots.mean(last - 365, 365).half(),
        flux.on(last),
        flux.mean(last, 27).half(),
        ap.on(last),
        ap.mean(last, 27).half(),
        ap.mean(last, 365).half(),
        kp.max(last, 3).half(),
        dst.on(last),
        dst.mean(last, 27).half(),
        kp.since(last, STORM, 365),
    ]
}

fn wind(r: &Series, last: i64) -> Vec<f64> {
    ["wind_speed", "proton_density", "pressure", "imf"]
        .into_iter()
        .flat_map(|name| {
            let c = r.column(name);
            [c.on(last), c.mean(last, 3).half(), c.mean(last, 27).half()]
        })
        .collect()
}

/// Days in the mean pole: six years.
const MEAN_POLE: usize = 2192;

fn rotation(r: &Series, last: i64) -> Moment {
    let lod = r.column("lod");
    let slow = |last: i64| lod.mean(last, 365).half() - lod.mean(last - 365, 1826).half();
    let pole = [r.column("pole_x"), r.column("pole_y")];
    Moment::Rotation {
        lod: [
            lod.on(last) - lod.mean(last, 365).half(),
            slow(last),
            slow(last) - slow(last - 365),
        ],
        pole: pole.map(|p| p.on(last) - p.mean(last, MEAN_POLE).half()),
        moved: pole.map(|p| p.on(last) - p.on(last - 30)),
    }
}

fn planets(t: f64) -> Vec<f64> {
    let distance = |p: Planet| norm(p.geocentric(t));
    let angle = |v: V3| of_date(v, t)[0];
    let [v, e, j] =
        [Planet::Venus, Planet::Earth, Planet::Jupiter].map(|p| angle(p.heliocentric(t)));
    let line = |a: f64, b: f64| (2. * half_turn(a - b)).to_radians().cos();
    vec![
        tide::planets(t) * 1e6,
        distance(Planet::Venus),
        distance(Planet::Jupiter),
        (line(v, e) + line(e, j) + line(j, v)) / 3.,
        norm(sun_offset(t)) / SUN_RADIUS_AU,
    ]
}

/// The mean tide at every whole degree of latitude for one window length. A tide
/// of degree 2 has the same mean north and south and at every longitude.
struct Usual(Vec<Swing>);

impl Usual {
    /// Days in one turn of the Moon's nodes.
    const CYCLE: f64 = 6798.38;
    /// Windows spread evenly over it. Their spacing of 6.8 days shares no short
    /// rhythm with the day, the month or the year.
    const COUNT: usize = 1000;

    fn new(days: f64) -> Self {
        let sites: Vec<Site> = (0..=90).map(|lat| Site::new(f64::from(lat), 0.)).collect();
        let starts: Vec<f64> = (0..Self::COUNT)
            .map(|k| ORIGIN as f64 + Self::CYCLE * k as f64 / Self::COUNT as f64)
            .collect();
        let all = parallel::map(&starts, |&start| {
            let track = Track::new(start, days);
            let mut room = vec![];
            sites
                .iter()
                .map(|s| track.swing(s, &mut room))
                .collect::<Vec<_>>()
        });
        let mut sum = vec![Swing::default(); sites.len()];
        let share = 1. / Self::COUNT as f64;
        for one in &all {
            for (s, v) in sum.iter_mut().zip(one) {
                s.range += v.range * share;
                s.shear += v.shear * share;
                s.mean += v.mean * share;
            }
        }
        Self(sum)
    }

    fn at(&self, lat: f64) -> Swing {
        let x = lat.abs().min(90.);
        let i = (x as usize).min(89);
        let (f, a, b) = (x - i as f64, self.0[i], self.0[i + 1]);
        let mix = |a: f64, b: f64| a + f * (b - a);
        Swing {
            range: mix(a.range, b.range),
            shear: mix(a.shear, b.shear),
            mean: mix(a.mean, b.mean),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dates::{day, parse};
    use crate::series::COLUMNS;
    use curved_patches::rng::Rng;

    fn when(s: &str) -> f64 {
        parse(s).unwrap()
    }
    fn at(lat: f64, lon: f64, s: &str) -> Query {
        Query {
            lat,
            lon,
            issue: when(s),
        }
    }
    /// A complete record without meaning, from 1980 to the end of 2026. Every
    /// column reaches 7, a strong storm, on one day in 36.
    fn noise(seed: u64) -> Vec<(&'static str, Vec<f64>)> {
        let mut rng = Rng::new(seed);
        let n = (day("2027-01-01").unwrap() - day("1980-01-01").unwrap()) as usize;
        COLUMNS
            .map(|c| (c, (0..n).map(|_| 7.2 * rng.unit()).collect()))
            .into()
    }
    fn made(columns: Vec<(&'static str, Vec<f64>)>) -> Signals {
        Signals::new(Series::made(day("1980-01-01").unwrap(), columns))
    }
    /// Equal to the last bit, with NaN equal to NaN.
    fn bits(v: &[f64]) -> Vec<u64> {
        v.iter().map(|x| x.to_bits()).collect()
    }
    fn measured() -> impl Iterator<Item = Family> {
        Family::ALL.into_iter().filter(|f| f.measured())
    }

    #[test]
    fn names_and_lengths_are_fixed() {
        assert_eq!(ORIGIN, day("1992-01-01").unwrap());
        assert_eq!(RECORD[1], day("2026-12-21").unwrap());
        assert_eq!(
            WIND_RECORD.map(Some),
            [day("1995-01-01"), day("2026-11-21")]
        );
        assert!(Family::Tides
            .features()
            .iter()
            .all(|f| f.name != "moon_height"));
        let s = made(noise(1));
        let q = at(38., 142., "2011-03-11");
        for f in Family::ALL {
            assert_eq!(Family::named(f.name()), Some(f));
            assert!(f.features().len() <= 12);
            let mut names: Vec<_> = f.features().iter().map(|x| x.name).collect();
            names.sort();
            names.dedup();
            assert_eq!(names.len(), f.features().len());
            for sky in Sky::ALL {
                for days in WINDOWS {
                    assert_eq!(s.vector(f, sky, days, q).len(), f.features().len());
                }
            }
        }
        assert_eq!(Family::named("moon"), None);
        assert_eq!(Sky::Placebo(0).label(Family::Tides), "speed 0.70");
        assert_eq!(Sky::Placebo(5).label(Family::Sun), "moved 27 y");
    }

    #[test]
    fn the_last_readable_day_ended_a_day_before_the_issue() {
        for issue in ["2011-03-11", "2000-03-01", "2025-01-01"] {
            let issue = when(issue);
            let day = readable(issue);
            assert_eq!(day, issue as i64 - 2);
            // That day ends where the next begins.
            assert_eq!((day + 1) as f64, issue - 1.);
            for part in [0.001, 0.5, 0.999] {
                assert_eq!(readable(issue + part), day);
                assert!((readable(issue + part) + 1) as f64 <= issue + part - 1.);
            }
            // Rounding error must err toward the past.
            assert_eq!(readable(issue - 1e-9), day - 1);
        }
        assert_eq!(readable(-0.5), -3);
    }

    /// The most important property of the study. Whatever the record says after
    /// the last readable day, no measured feature may change.
    #[test]
    fn measured_signals_never_read_the_future() {
        let issue = when("2011-03-11");
        let start = day("1980-01-01").unwrap();
        for sky in Sky::ALL {
            for f in measured() {
                let last = match bend(f, sky) {
                    Bend::Years(n) => false_day(readable(issue), n, f.record()),
                    _ => readable(issue),
                };
                // Change every row from a given day on, in every column.
                let spoiled = |from: i64| {
                    let mut c = noise(1);
                    for (_, v) in &mut c {
                        for x in &mut v[(from - start) as usize..] {
                            *x = 1e6 - *x;
                        }
                    }
                    made(c)
                };
                let q = [Query {
                    lat: 38.,
                    lon: 142.,
                    issue,
                }];
                for days in WINDOWS {
                    let want = made(noise(1)).batch(f, sky, days, &q).values;
                    assert!(want.iter().all(|v| v.is_finite()));
                    let after = spoiled(last + 1).batch(f, sky, days, &q).values;
                    assert_eq!(bits(&want), bits(&after), "{} {sky:?}", f.name());
                    // And the last readable day itself is read, by the features
                    // of a single day at least.
                    let during = spoiled(last).batch(f, sky, days, &q).values;
                    assert_ne!(bits(&want), bits(&during));
                }
            }
        }
    }

    #[test]
    fn moved_records_pair_days_one_to_one() {
        for f in measured() {
            let [first, last] = f.record();
            for years in MOVES.into_iter().chain([0, 1, 100]) {
                let mut seen = vec![false; (last - first + 1) as usize];
                for d in first..=last {
                    let f = false_day(d, years, [first, last]);
                    assert!((first..=last).contains(&f));
                    assert!(!std::mem::replace(&mut seen[(f - first) as usize], true));
                    if years == 0 {
                        assert_eq!(f, d);
                    } else if years < 31 {
                        assert_ne!(f, d);
                    }
                }
                assert!(seen.into_iter().all(|s| s));
            }
        }
        let date = |s: &str| day(s).unwrap();
        let sun = |d: i64, years: i64| false_day(d, years, Family::Sun.record());
        assert_eq!(sun(date("2000-06-15"), 5), date("2005-06-15"));
        assert_eq!(sun(date("2003-10-28"), 8), date("2011-10-28"));
        assert_eq!(sun(RECORD[1], 5), ORIGIN + 1825);
        // The last readable day of the first issue lies before the record.
        assert_eq!(sun(ORIGIN - 2, 0), RECORD[1] - 1);
        let wind = |d: i64, years: i64| false_day(d, years, Family::Wind.record());
        assert_eq!(wind(date("2000-06-15"), 5), date("2005-06-15"));
        assert_eq!(wind(date("2026-11-21"), 5), date("1995-01-01") + 1825);
        assert_eq!(wind(date("2026-11-20"), 0), date("2026-11-20"));
    }

    /// No false wind is read from the years when the record was mostly empty.
    #[test]
    fn false_winds_stay_in_the_years_with_a_record() {
        let start = day("1980-01-01").unwrap();
        let mut c = noise(1);
        for (_, v) in &mut c {
            v[..(WIND_RECORD[0] - start) as usize].fill(f64::NAN);
        }
        let s = made(c);
        let q: Vec<Query> = (day("1996-01-01").unwrap()..day("2014-01-01").unwrap())
            .map(|d| Query {
                lat: 0.,
                lon: 0.,
                issue: d as f64,
            })
            .collect();
        for sky in Sky::ALL {
            let t = s.batch(Family::Wind, sky, 1., &q);
            for (k, f) in Family::Wind.features().iter().enumerate() {
                let gone = t.rows().filter(|r| r[k].is_nan()).count();
                // Means of 27 days need 14, so 13 days wait after a new start.
                let most = match f.name.rsplit('_').next() {
                    Some("day") => 0,
                    Some("3") => 1,
                    _ => 13,
                };
                assert!(gone <= most, "{} {sky:?} {gone}", f.name);
            }
        }
    }

    #[test]
    fn a_false_sky_keeps_time_inside_its_window() {
        assert_eq!(false_start(when("1992-01-01"), 1.3), when("1992-01-01"));
        assert_eq!(false_start(when("1992-01-11"), 0.7), when("1992-01-08"));
        // The false sky at an issue is the real one at the false start.
        let s = Signals::new(Series::default());
        for f in [Family::Tides, Family::Orbit, Family::Planets] {
            for (p, speed) in SPEEDS.into_iter().enumerate() {
                let q = at(-20.5, -70.6, "2014-04-02");
                let moved = Query {
                    issue: false_start(q.issue, speed),
                    ..q
                };
                for days in WINDOWS {
                    assert_eq!(
                        s.vector(f, Sky::Placebo(p), days, q),
                        s.vector(f, Sky::Real, days, moved)
                    );
                }
            }
        }
    }

    #[test]
    fn no_bend_is_the_real_sky_and_placebos_are_not() {
        let s = made(noise(2));
        let q = [
            at(38.3, 142.4, "2011-03-11"),
            at(-36.1, -72.9, "2010-02-27"),
            at(3.3, 95.9, "2004-12-26"),
        ];
        for f in Family::ALL {
            let same = if f.measured() {
                Bend::Years(0)
            } else {
                Bend::Speed(1.)
            };
            for days in WINDOWS {
                let real = s.batch(f, Sky::Real, days, &q).values;
                assert_eq!(bits(&real), bits(&s.bent(f, same, days, &q).values));
                let mut seen = vec![real];
                for p in 0..6 {
                    let v = s.batch(f, Sky::Placebo(p), days, &q).values;
                    for old in &seen {
                        // Every feature differs somewhere among the three.
                        for k in 0..f.features().len() {
                            let n = f.features().len();
                            assert!(
                                (0..3).any(|i| v[i * n + k] != old[i * n + k]),
                                "{} {}",
                                f.name(),
                                f.features()[k].name
                            );
                        }
                    }
                    seen.push(v);
                }
            }
        }
    }

    #[test]
    fn every_place_has_finite_signals() {
        let s = made(noise(3));
        let mut q = vec![];
        for lat in (-90..=90).step_by(5) {
            for lon in [-180., -179.999, -77.7, 0., 90., 179.999, 180., 359.] {
                for t in ["1992-01-01", "2000-02-29", "2011-03-11", "2026-12-20"] {
                    q.push(at(f64::from(lat), lon, t));
                }
            }
        }
        for f in Family::ALL {
            for sky in Sky::ALL {
                for days in WINDOWS {
                    let t = s.batch(f, sky, days, &q);
                    assert_eq!(t.rows().len(), q.len());
                    assert!(t.values.iter().all(|v| v.is_finite()), "{}", f.name());
                }
            }
        }
    }

    #[test]
    fn a_batch_keeps_its_order_and_shares_issues() {
        let s = made(noise(4));
        let mut rng = Rng::new(8);
        let q: Vec<Query> = (0..300)
            .map(|k| Query {
                lat: 180. * rng.unit() - 90.,
                lon: 360. * rng.unit() - 180.,
                issue: when("2008-05-01") + ((k * 7) % 11) as f64,
            })
            .collect();
        for f in Family::ALL {
            let all = s.batch(f, Sky::Placebo(2), 7., &q);
            for (i, one) in q.iter().enumerate() {
                let alone = s.vector(f, Sky::Placebo(2), 7., *one);
                assert_eq!(all.row(i), alone);
            }
            assert!(s.batch(f, Sky::Real, 7., &[]).values.is_empty());
        }
        // More places at one issue than are computed together.
        let many: Vec<Query> = (0..2 * TOGETHER + 5)
            .map(|k| at(k as f64 * 0.01 - 40., 10., "2008-05-01"))
            .collect();
        let all = s.batch(Family::Tides, Sky::Real, 1., &many);
        for i in [0, TOGETHER - 1, TOGETHER, many.len() - 1] {
            assert_eq!(all.row(i), s.vector(Family::Tides, Sky::Real, 1., many[i]));
        }
    }

    #[test]
    #[should_panic(expected = "1, 7 or 30 days")]
    fn other_windows_are_refused() {
        made(noise(1)).vector(Family::Orbit, Sky::Real, 2., at(0., 0., "2000-01-01"));
    }

    #[test]
    fn tides_are_measured_against_the_usual_ones() {
        let s = Signals::new(Series::default());
        // Midnights over another 18.6 years than the ones the table is made
        // from, at places on both sides of the equator and around the globe.
        for days in WINDOWS {
            for (lat, lon) in [
                (0., 100.),
                (38., 142.),
                (-55., -27.),
                (-20., -70.),
                (72., 5.),
            ] {
                let q: Vec<Query> = (0..6798)
                    .step_by(5)
                    .map(|k| Query {
                        lat,
                        lon,
                        issue: when("2005-01-01") + f64::from(k),
                    })
                    .collect();
                let t = s.batch(Family::Tides, Sky::Real, days, &q);
                let mean = |k: usize| t.rows().map(|r| r[k]).sum::<f64>() / q.len() as f64;
                let usual = s.usual_tide(lat, days);
                let off = [
                    mean(0) / (usual.range * 1e9),
                    mean(1) / (s.usual_tide(lat, 1.).range * 1e9),
                    mean(2) / (usual.shear * 1e9),
                    mean(3) / (usual.range * 1e9),
                ];
                println!("{days} days at {lat} {lon}: usual {usual:?}, mean departure {off:.4?}");
                assert!(off.iter().all(|v| v.abs() < 0.01));
            }
        }
        // Adding the usual tide back gives the raw one.
        let q = at(38.3, 142.4, "2011-03-11");
        let raw = Track::new(q.issue, 7.).swing(&Site::new(q.lat, q.lon), &mut vec![]);
        let v = s.vector(Family::Tides, Sky::Real, 7., q);
        let usual = s.usual_tide(q.lat, 7.);
        assert!((v[0] * 1e-9 + usual.range - raw.range).abs() < 1e-20);
        assert!((v[2] * 1e-9 + usual.shear - raw.shear).abs() < 1e-20);
        assert!((v[3] * 1e-9 + usual.mean - raw.mean).abs() < 1e-20);
    }

    #[test]
    fn known_skies_give_expected_signals() {
        let s = Signals::new(Series::default());
        let get = |f: Family, name: &str, days: f64, q: Query| {
            let k = f.features().iter().position(|x| x.name == name).unwrap();
            s.vector(f, Sky::Real, days, q)[k]
        };
        // The full moon of 2016-11-14, the closest in 68 years.
        let q = at(0., 0., "2016-11-14");
        assert!((get(Family::Tides, "moon_near", 1., q) - 356.51).abs() < 0.01);
        assert!(get(Family::Tides, "spring", 1., q) > 0.98);
        assert!(get(Family::Tides, "range_excess", 1., q) > 0.);
        // A week later the Moon is at last quarter.
        let q = at(0., 0., "2016-11-21");
        assert!(get(Family::Tides, "spring", 1., q) < -0.97);
        assert!(get(Family::Tides, "range_excess", 1., q) < 0.);
        // Three days after full moon, and three before.
        assert!(get(Family::Tides, "spring_past", 1., at(0., 0., "2016-11-17")) > 0.7);
        assert!(get(Family::Tides, "spring_past", 1., at(0., 0., "2016-11-11")) < -0.7);
        // The Moon reached 28.7 degrees in 2006 and only 18.1 in 2015.
        let height = |s: &str| Track::new(when(s), 30.).moon_height;
        let (high, low) = (height("2006-03-10"), height("2015-10-01"));
        assert!((high - 28.7).abs() < 0.1 && (low - 18.1).abs() < 0.1);
        // June is summer in the north and winter in the south.
        let june = "2010-06-21";
        assert!(get(Family::Orbit, "season", 1., at(40., 0., june)) > 0.25);
        assert!(get(Family::Orbit, "season", 1., at(-40., 0., june)) < -0.25);
        assert!((get(Family::Orbit, "sun_height", 1., at(0., 0., june)) - 23.44).abs() < 0.01);
        assert!((get(Family::Orbit, "year_sin", 1., at(0., 0., june)) - 1.).abs() < 1e-3);
        // Venus passed between the Earth and the Sun on 2020-06-03.
        let q = at(0., 0., "2020-06-03");
        assert!((get(Family::Planets, "venus_distance", 1., q) - 0.2886).abs() < 0.001);
        // Jupiter stood opposite the Sun on 2022-09-26, with Venus behind it.
        let q = at(0., 0., "2022-09-26");
        assert!((get(Family::Planets, "jupiter_distance", 1., q) - 3.9535).abs() < 0.001);
        assert!(get(Family::Planets, "alignment", 1., q) > 0.8);
    }

    #[test]
    fn measured_signals_follow_their_definitions() {
        // Rows from 1999-01-01. Issue 2001-01-10 reads through 2001-01-08.
        let first = day("1990-01-01").unwrap();
        let last = day("2001-01-08").unwrap();
        let n = (last - first + 1) as usize + 50;
        let end = (last - first) as usize;
        let mut spots = vec![50.; n];
        spots[end - 364..].fill(80.);
        let mut flux = vec![100.; n];
        flux[end] = 924.4;
        let mut kp = vec![2.; n];
        kp[end - 40] = 7.;
        kp[end - 2] = 6.667;
        let mut dst = vec![-10.; n];
        dst[end] = f64::NAN;
        let mut speed = vec![f64::NAN; n];
        speed[end - 12..=end].fill(400.);
        let mut lod = vec![1.; n];
        lod[end - 364..].fill(0.5);
        lod[end] = 0.9;
        let mut x = vec![0.1; n];
        x[end] = 0.3;
        x[end - 30] = 0.2;
        let s = Signals::new(Series::made(
            first,
            vec![
                ("sunspots", spots),
                ("f107", flux),
                ("kp_max", kp),
                ("dst", dst),
                ("wind_speed", speed),
                ("lod", lod),
                ("pole_x", x),
                ("pole_y", vec![0.4; n]),
            ],
        ));
        let q = at(45., 0., "2001-01-10");
        let get = |f: Family, name: &str| {
            let k = f.features().iter().position(|x| x.name == name).unwrap();
            s.vector(f, Sky::Real, 1., q)[k]
        };
        let is = |f: Family, name: &str, want: f64| {
            let got = get(f, name);
            assert!((got - want).abs() < 1e-9, "{name} {got} {want}");
        };
        is(Family::Sun, "sunspots_27", 80.);
        is(Family::Sun, "sunspots_365", 80.);
        is(Family::Sun, "sunspots_rise", 30.);
        // A flare is cut off before the mean.
        is(Family::Sun, "f107_day", 400.);
        is(Family::Sun, "f107_27", 100. + 300. / 27.);
        is(Family::Sun, "kp_max_3", 6.667);
        is(Family::Sun, "storm_age", 40.);
        is(Family::Sun, "dst_27", -10.);
        // Missing on the last day, and a column that does not exist.
        assert!(get(Family::Sun, "dst_day").is_nan());
        assert!(get(Family::Sun, "ap_365").is_nan());
        // 13 of 27 days are fewer than half.
        is(Family::Wind, "speed_day", 400.);
        is(Family::Wind, "speed_3", 400.);
        assert!(get(Family::Wind, "speed_27").is_nan());
        let mean = 0.5 + 0.4 / 365.;
        is(Family::Rotation, "lod_day", 0.9 - mean);
        is(Family::Rotation, "lod_slow", mean - 1.);
        is(Family::Rotation, "lod_slow_rise", mean - 1.);
        let mid = 0.1 + 0.3 / MEAN_POLE as f64;
        is(Family::Rotation, "wobble", 0.3 - mid);
        // The pole came closer to Greenwich, so the ground at 45 N sinks.
        let site = Site::new(45., 0.);
        is(
            Family::Rotation,
            "pole_tide",
            tide::pole_tide(&site, 0.3 - mid, 0.),
        );
        is(
            Family::Rotation,
            "pole_tide_rise",
            tide::pole_tide(&site, 0.1, 0.),
        );
        assert!(get(Family::Rotation, "pole_tide_rise") < 0.);
    }

    #[test]
    fn the_end_of_the_record_gives_nan_and_no_failure() {
        let s = made(noise(6));
        for f in measured() {
            for t in ["1970-01-01", "2026-12-31", "2027-01-02", "2060-01-01"] {
                assert_eq!(
                    s.vector(f, Sky::Real, 1., at(1., 2., t)).len(),
                    f.features().len()
                );
            }
            let late = s.vector(f, Sky::Real, 1., at(1., 2., "2060-01-01"));
            assert!(late.iter().all(|v| v.is_nan()));
        }
    }

    /// How complete each measured feature is at daily issues of 1992-2026.
    #[test]
    fn the_real_record_covers_the_study() {
        if !crate::series::root()
            .join(".cache/sources/sky/sky.csv")
            .exists()
        {
            println!("skipped, no full table");
            return;
        }
        let s = Signals::load().unwrap();
        println!("read {}", s.record().source().unwrap().display());
        assert!(s.record().absent().is_empty());
        let years = [(1992, 1996), (1996, 2000), (2000, 2014), (2014, 2026)];
        for f in measured() {
            for (a, b) in years {
                let (a, b) = (crate::dates::civil(a, 1, 1), crate::dates::civil(b, 1, 1));
                let q: Vec<Query> = (a..b)
                    .map(|d| Query {
                        lat: 40.,
                        lon: 140.,
                        issue: d as f64,
                    })
                    .collect();
                let t = s.batch(f, Sky::Real, 1., &q);
                for (k, x) in f.features().iter().enumerate() {
                    let v: Vec<f64> = t.rows().map(|r| r[k]).filter(|v| v.is_finite()).collect();
                    let gone = q.len() - v.len();
                    let (low, high) = v
                        .iter()
                        .fold((f64::MAX, f64::MIN), |(l, h), x| (l.min(*x), h.max(*x)));
                    let mean = v.iter().sum::<f64>() / v.len() as f64;
                    println!(
                        "{} {:15} {}..{}: missing {gone:4} of {}, {low:.3} to {high:.3}, mean {mean:.3}",
                        f.name(),
                        x.name,
                        crate::dates::date(a).0,
                        crate::dates::date(b).0,
                        q.len()
                    );
                    if a >= crate::dates::civil(1996, 1, 1) {
                        assert!((gone as f64) < 0.03 * q.len() as f64, "{}", x.name);
                    }
                }
            }
        }
    }

    /// `cargo test --release -- --ignored --nocapture speed`
    #[test]
    #[ignore = "a measurement, not a check"]
    fn speed_of_the_tides() {
        let s = Signals::new(Series::default());
        let mut rng = Rng::new(2);
        for days in WINDOWS {
            let clock = std::time::Instant::now();
            s.usual_tide(0., days);
            s.usual_tide(0., 1.);
            let once = clock.elapsed().as_secs_f64();
            let issues = (14. * 365.25 / days) as usize;
            let q: Vec<Query> = (0..100_000)
                .map(|_| Query {
                    lat: (2. * rng.unit() - 1.).asin().to_degrees(),
                    lon: 360. * rng.unit() - 180.,
                    issue: when("2000-01-01") + days * rng.below(issues) as f64,
                })
                .collect();
            let clock = std::time::Instant::now();
            let t = s.batch(Family::Tides, Sky::Real, days, &q);
            assert_eq!(t.rows().len(), q.len());
            println!(
                "{days} days: {:.2} s for {} pairs at {issues} issues, after {once:.2} s once",
                clock.elapsed().as_secs_f64(),
                q.len()
            );
        }
    }
}
