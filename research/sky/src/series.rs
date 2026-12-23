//! Daily measurements of the Sun, the solar wind, the magnetic field and the
//! Earth's rotation, made by `scripts/sky.py`.
//!
//! There are two copies. The full one is in the ignored `.cache/sources/sky/`.
//! The committed `data/sky.csv` leaves out `sunspots` and `dst`, whose providers
//! bar commercial use. `Series::load` takes the full one when it is there.
//!
//! One row is one UTC day. A day is named by its number since 1970-01-01. Every
//! lookup takes the last day it may read and never reads a later one, so a
//! caller has to say how much of the record was known. A missing value, a missing
//! column and a day outside the record all read as NaN. Nothing is filled in.
use crate::dates;
use std::ops::Range;
use std::path::{Path, PathBuf};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Columns the study may ask for.
///
/// * `sunspots`: international sunspot number
/// * `f107`: solar radio flux at 10.7 cm, adjusted to 1 AU, in solar flux units
/// * `ap`: daily mean of the ap index
/// * `kp_max`, `kp_sum`: highest and summed three-hourly Kp
/// * `dst`: daily mean of the Dst index in nT
/// * `wind_speed` in km/s, `proton_density` in 1/cm^3, `pressure` in nPa and
///   `imf`, the strength of the magnetic field in nT, all of the solar wind
/// * `lod`: length of the day beyond 86,400 s, in ms, at 0h of the date
/// * `pole_x`, `pole_y`: position of the pole in arcseconds, at 0h of the date
pub const COLUMNS: [&str; 13] = [
    "sunspots",
    "f107",
    "ap",
    "kp_max",
    "kp_sum",
    "dst",
    "wind_speed",
    "proton_density",
    "pressure",
    "imf",
    "lod",
    "pole_x",
    "pole_y",
];

const FULL: &str = ".cache/sources/sky/sky.csv";
const PUBLIC: &str = "data/sky.csv";

/// The top of the repository.
pub fn root() -> PathBuf {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    here.canonicalize().unwrap_or(here)
}

/// The whole table.
#[derive(Clone, Debug, Default)]
pub struct Series {
    first: i64,
    len: usize,
    columns: Vec<(String, Vec<f64>)>,
    source: Option<PathBuf>,
}

impl Series {
    /// Read the full table, or the public one with a warning if there is none.
    pub fn load() -> Result<Self> {
        let full = root().join(FULL);
        if full.exists() {
            return Self::read(&full);
        }
        let out = Self::read(&root().join(PUBLIC))?;
        eprintln!(
            "warning: {FULL} is missing, so {PUBLIC} was read, without {}",
            out.absent().join(" and ")
        );
        Ok(out)
    }

    /// Read one file. Columns are found by name, in any order. Dates must follow
    /// one another without a gap.
    pub fn read(path: &Path) -> Result<Self> {
        let place = path.display();
        let mut reader = csv::Reader::from_path(path).map_err(|e| format!("{place}: {e}"))?;
        let names: Vec<String> = reader
            .headers()?
            .iter()
            .map(|n| n.trim_start_matches('\u{feff}').trim().to_string())
            .collect();
        let date = names
            .iter()
            .position(|n| n == "date")
            .ok_or_else(|| format!("{place} has no date column"))?;
        let mut columns: Vec<(String, Vec<f64>)> = names.into_iter().map(|n| (n, vec![])).collect();
        for k in 1..columns.len() {
            if columns[..k].iter().any(|c| c.0 == columns[k].0) {
                return Err(format!("{place} has two columns named {}", columns[k].0).into());
            }
        }
        let (mut first, mut len) = (0, 0);
        for row in reader.records() {
            let row = row.map_err(|e| format!("{place}: {e}"))?;
            let day = dates::day(&row[date])
                .ok_or_else(|| format!("{place}: bad date {}", &row[date]))?;
            if len == 0 {
                first = day;
            } else if day != first + len as i64 {
                return Err(
                    format!("{place}: {} does not follow the day before", &row[date]).into(),
                );
            }
            len += 1;
            for (k, (name, values)) in columns.iter_mut().enumerate() {
                let cell = row[k].trim();
                values.push(if k == date || cell.is_empty() {
                    f64::NAN
                } else {
                    cell.parse::<f64>()
                        .ok()
                        .filter(|v| v.is_finite())
                        .ok_or_else(|| format!("{place} {} {name}: bad value {cell}", &row[date]))?
                });
            }
        }
        columns.remove(date);
        Ok(Self {
            first,
            len,
            columns,
            source: Some(path.to_path_buf()),
        })
    }

    /// A table made in memory. All columns begin on the same day and have the
    /// same length.
    pub fn made(first: i64, columns: Vec<(&str, Vec<f64>)>) -> Self {
        let len = columns.first().map_or(0, |c| c.1.len());
        assert!(columns.iter().all(|c| c.1.len() == len), "uneven columns");
        Self {
            first,
            len,
            columns: columns
                .into_iter()
                .map(|(n, v)| (n.to_string(), v))
                .collect(),
            source: None,
        }
    }

    /// The file this was read from.
    pub fn source(&self) -> Option<&Path> {
        self.source.as_deref()
    }
    /// The names in `COLUMNS` that the file did not have. They read as NaN.
    pub fn absent(&self) -> Vec<&'static str> {
        COLUMNS
            .into_iter()
            .filter(|n| self.columns.iter().all(|c| c.0 != *n))
            .collect()
    }
    /// First day, and the day after the last.
    pub fn days(&self) -> Range<i64> {
        self.first..self.first + self.len as i64
    }
    pub fn column(&self, name: &str) -> Column<'_> {
        Column {
            first: self.first,
            values: self
                .columns
                .iter()
                .find(|c| c.0 == name)
                .map_or(&[], |c| &c.1),
            limit: f64::INFINITY,
        }
    }
}

/// A summary of several days, and how many of them had a value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stretch {
    /// NaN if no day had a value.
    pub value: f64,
    pub present: usize,
    pub asked: usize,
}

impl Stretch {
    /// The value if at least half of the days had one, or NaN.
    pub fn half(self) -> f64 {
        if 2 * self.present >= self.asked {
            self.value
        } else {
            f64::NAN
        }
    }
}

/// One measured quantity. `last` is always the last day that may be read.
#[derive(Clone, Copy, Debug)]
pub struct Column<'a> {
    first: i64,
    values: &'a [f64],
    limit: f64,
}

impl Column<'_> {
    /// The same column with every daily value cut off at `limit`.
    pub fn capped(self, limit: f64) -> Self {
        Self { limit, ..self }
    }
    /// The value on one day.
    pub fn on(&self, last: i64) -> f64 {
        usize::try_from(last - self.first)
            .ok()
            .and_then(|i| self.values.get(i))
            // `f64::min` would turn a missing value into the limit.
            .map_or(f64::NAN, |v| if *v > self.limit { self.limit } else { *v })
    }
    fn fold(&self, last: i64, days: usize, start: f64, f: impl Fn(f64, f64) -> f64) -> Stretch {
        let (mut value, mut present) = (start, 0);
        for day in last - days as i64 + 1..=last {
            let v = self.on(day);
            if v.is_finite() {
                value = f(value, v);
                present += 1;
            }
        }
        Stretch {
            value: if present > 0 { value } else { f64::NAN },
            present,
            asked: days,
        }
    }
    /// Mean over the `days` days that end on `last`, that day included. Days
    /// without a value are skipped.
    pub fn mean(&self, last: i64, days: usize) -> Stretch {
        let sum = self.fold(last, days, 0., |a, b| a + b);
        Stretch {
            value: sum.value / sum.present as f64,
            ..sum
        }
    }
    /// Highest value over the same days.
    pub fn max(&self, last: i64, days: usize) -> Stretch {
        self.fold(last, days, f64::NEG_INFINITY, f64::max)
    }
    /// Days from the latest value of at least `level` to `last`: 0 if it was
    /// reached on `last` itself. `cap` if it was not reached in the `cap` days
    /// that end there, or NaN if fewer than half of those had a value.
    pub fn since(&self, last: i64, level: f64, cap: usize) -> f64 {
        for back in 0..cap {
            if self.on(last - back as i64) >= level {
                return back as f64;
            }
        }
        if self.max(last, cap).half().is_nan() {
            f64::NAN
        } else {
            cap as f64
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Write a file that is removed when the test ends.
    struct Temporary(PathBuf);
    impl Temporary {
        fn new(name: &str, text: &str) -> Self {
            let name = format!("sky-{}-{name}.csv", std::process::id());
            let path = std::env::temp_dir().join(name);
            std::fs::write(&path, text).unwrap();
            Self(path)
        }
    }
    impl Drop for Temporary {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
    fn d(s: &str) -> i64 {
        dates::day(s).unwrap()
    }

    #[test]
    fn a_small_table_reads_by_name() {
        // Columns out of order, one extra, some missing.
        let file = Temporary::new(
            "small",
            "date,ap,extra,sunspots,lod\n\
             2003-12-30,4,,10,1.5\n\
             2003-12-31,,x,20,-0.5\n\
             2004-01-01,8,,,0.25\n\
             2004-01-02,60,,40,\n",
        );
        assert!(Series::read(&file.0).is_err(), "x is not a number");
        let text = std::fs::read_to_string(&file.0).unwrap().replace('x', "7");
        // That also renamed a column, which is no concern of ours.
        std::fs::write(&file.0, text).unwrap();
        let s = Series::read(&file.0).unwrap();
        assert_eq!(s.source(), Some(file.0.as_path()));
        assert_eq!(s.days(), d("2003-12-30")..d("2004-01-03"));
        let ap = s.column("ap");
        let end = d("2004-01-02");
        assert_eq!(ap.on(end), 60.);
        assert!(ap.on(end - 2).is_nan() && ap.on(end + 1).is_nan());
        assert!(ap.on(end - 4).is_nan());
        let m = ap.mean(end, 3);
        assert_eq!((m.value, m.present, m.asked), (34., 2, 3));
        assert_eq!(ap.max(end - 1, 3).value, 8.);
        // Earlier than the record: two of four days are there, then one of four.
        assert_eq!(ap.mean(end - 1, 4).half(), 6.);
        assert!(ap.mean(end - 2, 4).half().is_nan());
        assert_eq!(ap.mean(end - 2, 4).value, 4.);
        // Days since the index reached a level.
        assert_eq!(ap.since(end, 50., 3), 0.);
        assert_eq!(ap.since(end, 8., 3), 0.);
        assert_eq!(ap.since(end - 1, 4., 3), 0.);
        assert_eq!(ap.since(end - 2, 4., 3), 1.);
        assert_eq!(ap.since(end - 1, 50., 3), 3.);
        assert!(ap.since(end + 100, 50., 3).is_nan());
        assert_eq!(s.column("sunspots").mean(end, 4).value, 70. / 3.);
        // A limit cuts daily values and leaves gaps alone.
        let low = ap.capped(10.);
        assert_eq!((low.on(end), low.on(end - 1)), (10., 8.));
        assert!(low.on(end - 2).is_nan());
        assert_eq!(low.mean(end, 3).value, 9.);
        // Whole columns can be missing.
        assert!(s.column("dst").on(end).is_nan());
        let none = s.column("dst").mean(end, 3);
        assert!(none.value.is_nan() && none.present == 0);
        assert_eq!(s.absent().len(), 10);
        assert!(s.absent().contains(&"dst") && !s.absent().contains(&"lod"));
    }

    #[test]
    fn broken_tables_are_refused() {
        for (name, text) in [
            ("gap", "date,ap\n2004-01-01,1\n2004-01-03,1\n"),
            ("twice", "date,ap\n2004-01-01,1\n2004-01-01,1\n"),
            ("date", "date,ap\n2004-01-32,1\n"),
            ("nodate", "day,ap\n2004-01-01,1\n"),
            ("ragged", "date,ap\n2004-01-01\n"),
            ("nan", "date,ap\n2004-01-01,NaN\n"),
            ("same", "date,ap,ap\n2004-01-01,1,2\n"),
        ] {
            let file = Temporary::new(name, text);
            assert!(Series::read(&file.0).is_err(), "{name}");
        }
        assert!(Series::read(Path::new("/nowhere/sky.csv")).is_err());
    }

    #[test]
    fn an_empty_table_knows_nothing() {
        let s = Series::default();
        assert_eq!(s.absent(), COLUMNS);
        assert!(s.column("ap").on(0).is_nan());
        assert!(s.column("ap").since(0, 1., 9).is_nan());
    }

    /// Checks the files themselves, and passes with a note where one is absent.
    #[test]
    fn famous_days_are_in_the_real_tables() {
        for (path, full) in [(FULL, true), (PUBLIC, false)] {
            let file = root().join(path);
            if !file.exists() {
                println!("skipped, no {path}");
                continue;
            }
            let s = Series::read(&file).unwrap();
            println!("read {path}, days {:?}, without {:?}", s.days(), s.absent());
            assert_eq!(s.days().start, d("1932-01-01"));
            assert!(s.days().end > d("2026-12-22"));
            let at = |name: &str, day: &str| s.column(name).on(d(day));
            for (name, day, want) in [
                ("kp_max", "2003-10-29", 9.),
                ("ap", "2003-10-29", 204.),
                ("f107", "2003-10-29", 287.7),
                ("lod", "2003-10-29", 0.0335),
                ("pole_x", "2003-10-29", 0.213727),
                ("pole_y", "2003-10-29", 0.229445),
                ("ap", "2024-05-11", 271.),
                ("kp_max", "2024-05-11", 9.),
                ("lod", "2022-06-29", -1.5901),
                ("lod", "2024-07-05", -1.6568),
                ("f107", "2011-03-07", 924.4),
            ] {
                assert_eq!(at(name, day), want, "{name} {day}");
            }
            assert!(at("wind_speed", "2003-10-29").is_nan());
            assert!(at("lod", "1973-01-02").is_nan() && at("lod", "1973-01-03") > 0.);
            let end = s.days().end - 1;
            assert!(s.column("imf").mean(end, 27).half().is_nan());
            // The day was short for most of 2022.
            assert!(s.column("lod").mean(d("2022-12-31"), 365).value < 0.);
            if full {
                assert_eq!(s.absent(), Vec::<&str>::new());
                assert_eq!(at("sunspots", "2024-05-11"), 173.);
                assert_eq!(at("dst", "2024-05-11"), -287.);
                assert_eq!(at("sunspots", "2008-12-15"), 0.);
                let quiet = s.column("sunspots").mean(d("2009-12-31"), 731);
                assert!(quiet.value < 6., "{quiet:?}");
            } else {
                assert_eq!(s.absent(), ["sunspots", "dst"]);
            }
        }
    }
}
