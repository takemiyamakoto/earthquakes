//! Does a signal help after a delay? See "Specific delays" in docs/sky.md.
//!
//! A signal that is the same everywhere on one day needs only that day's sums, so
//! hundreds of delays can be compared with hundreds of false skies. The steps are
//! those of `trial`: a tilt fitted to earlier windows, the finished design's
//! forests, then the level correction. `check` compares the two.
//!
//! Two shortcuts change no result. `Flat::fits` finds the same optimum as
//! `Tilt::fit` with one sort for all windows. And a record moved by n days, read
//! d days late, is the true record at the offset n - d, so each offset is fitted
//! once and serves every false sky that needs it.
use crate::data::Result;
use crate::ephem::Instant;
use crate::field::{Arrow, Field, Kind, EPOCHS, EVERY, FIRST};
use crate::gain::Gain;
use crate::rule::DAYS;
use crate::signals::{false_start, Family, Query, Signals, Sky, FLUX_LIMIT};
use crate::tide::{pulls, strain, Site};
use crate::tilt::Scale;
use crate::trial::{signals, write, Counts, Stage, World, EARLY, LEVEL};
use curved_patches::{parallel, rng::Rng};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// False skies for measured records, for positions and for the tides.
const FALSE: [usize; 3] = [999, 499, 249];
/// Four groups at three time windows, and one chance in twenty for all of them.
const RARE: f64 = 0.05 / 12.;
/// The same once storms where they are felt had joined.
const RARER: f64 = 0.05 / 15.;
/// And once the Earth's own field had.
const RAREST: f64 = 0.05 / 18.;
/// Days that false records wrap around: 1995-01-01 or 1985-01-01 to 2026-11-21.
const LATE: i64 = 9131;
const EARLY_RECORD: i64 = 5479;
const END: i64 = 20_778;
/// A record is moved by at least this many days, either way around.
const APART: i64 = 400;
/// The first delay that a forecast may use, as in `signals::readable`.
const READABLE: i64 = 2;

/// Cells of one issue, or of one band of latitude there, and what they hold.
#[derive(Clone, Copy, Debug)]
struct Row {
    hit: f64,
    /// Expected events under the physics, and under the forests.
    physics: f64,
    forest: f64,
    /// Place in `Flat::issues`.
    day: usize,
    /// Band of latitude, north and south together. 0 if there are none.
    band: usize,
}
const BANDS: usize = 45;
/// Boxes of 2 degrees for the Earth's own field, by latitude and longitude.
const BOXES: [usize; 2] = [90, 180];

/// The last epoch of the reference field at an issue.
fn epoch(issue: f64) -> usize {
    let day = issue.floor() as i64;
    let begun = |k: &usize| crate::dates::civil(FIRST + EVERY * *k as i64, 1, 1) <= day;
    (0..EPOCHS).take_while(begun).count() - 1
}

/// What cells of one issue have in common.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Bands {
    None,
    /// 2 degrees of latitude.
    Latitude,
    /// 10 degrees of magnetic latitude.
    Magnetic,
    /// 2 degrees of latitude and of longitude.
    Boxes,
}
/// North magnetic pole of the centred dipole of 2000, from the three leading
/// coefficients of the reference field: -29619.4, -1728.2 and 5186.1 nT.
const POLE: [f64; 2] = [79.543, -71.570];

/// Degrees from the magnetic equator, positive north.
fn magnetic([lat, lon]: [f64; 2]) -> f64 {
    let (a, b) = (lat.to_radians(), POLE[0].to_radians());
    let turn = (lon - POLE[1]).to_radians().cos();
    let up = a.sin() * b.sin() + a.cos() * b.cos() * turn;
    up.clamp(-1., 1.).asin().to_degrees()
}
impl Bands {
    fn of(self, at: [f64; 2]) -> usize {
        match self {
            Self::None => 0,
            Self::Latitude => ((at[0].abs() / 2.) as usize).min(BANDS - 1),
            Self::Magnetic => ((magnetic(at).abs() / 10.) as usize).min(8),
            Self::Boxes => {
                let row = (((at[0] + 90.) / 2.) as usize).min(BOXES[0] - 1);
                let column = ((at[1] + 180.).rem_euclid(360.) / 2.) as usize;
                row * BOXES[1] + column.min(BOXES[1] - 1)
            }
        }
    }
}

/// The rows of a `World`, summed over each issue, or over each band of it.
#[derive(Clone)]
struct Flat {
    span: f64,
    issues: Vec<f64>,
    windows: Vec<Vec<Row>>,
    /// The row that each spot went into.
    home: Vec<Vec<usize>>,
    /// The level correction of the finished design at each issue.
    level: Vec<f64>,
    /// Rows to fit instead, for signals that change only with the epoch of the
    /// reference field, and the row of `windows` that each takes its value from.
    slow: Option<Slow>,
}

/// Rows of each window, and the first of the rows that went into each.
type Slow = (Vec<Vec<Row>>, Vec<Vec<usize>>);

/// One value for each row of each window.
type Values = Vec<Vec<f64>>;

impl Flat {
    fn new(world: &World, bands: Bands) -> Self {
        let mut issues: Vec<f64> = world
            .windows
            .iter()
            .flat_map(|w| w.spots.iter().map(|s| s.issue))
            .collect();
        issues.sort_by(f64::total_cmp);
        issues.dedup();
        let (mut windows, mut home) = (vec![], vec![]);
        for w in &world.windows {
            let (mut rows, mut place) = (vec![], vec![]);
            let mut known: BTreeMap<(usize, usize), usize> = BTreeMap::new();
            for (i, s) in w.spots.iter().enumerate() {
                let day = issues.partition_point(|t| *t < s.issue);
                let band = bands.of(world.grid.latlon[s.cell]);
                let at = *known.entry((day, band)).or_insert_with(|| {
                    rows.push(Row {
                        hit: 0.,
                        physics: 0.,
                        forest: 0.,
                        day,
                        band,
                    });
                    rows.len() - 1
                });
                let r: &mut Row = &mut rows[at];
                r.hit += w.hit(i);
                r.physics += w.mass(i);
                r.forest += w.forest.get(i).map_or(0., |c| s.mass * c);
                place.push(at);
            }
            windows.push(rows);
            home.push(place);
        }
        let mut out = Self {
            span: world.days,
            issues,
            windows,
            home,
            level: vec![],
            slow: None,
        };
        let none: Values = out.tested().iter().map(|w| vec![0.; w.len()]).collect();
        out.level = out.corrected(&none);
        if bands == Bands::Boxes {
            out.slow = Some(out.by_epoch());
        }
        out
    }
    /// Rows summed over all issues of a window that share an epoch and a box.
    fn by_epoch(&self) -> Slow {
        let epochs: Vec<usize> = self.issues.iter().map(|t| epoch(*t)).collect();
        let one = |w: &Vec<Row>| {
            let mut sums: BTreeMap<(usize, usize), (Row, usize)> = BTreeMap::new();
            for (i, r) in w.iter().enumerate() {
                sums.entry((epochs[r.day], r.band))
                    .and_modify(|(s, _)| {
                        s.hit += r.hit;
                        s.physics += r.physics;
                        s.forest += r.forest;
                    })
                    .or_insert((*r, i));
            }
            sums.into_values().unzip()
        };
        self.windows.iter().map(one).unzip()
    }
    fn tested(&self) -> &[Vec<Row>] {
        &self.windows[EARLY..]
    }
    /// The factor of `level::correct` at each issue, for forests times `exp(logs)`.
    fn corrected(&self, logs: &Values) -> Vec<f64> {
        let mut sums = vec![[0.; 2]; self.issues.len()];
        for (r, l) in self.tested().iter().flatten().zip(logs.iter().flatten()) {
            sums[r.day][0] += r.hit;
            sums[r.day][1] += r.forest * l.exp();
        }
        let mut past = vec![[0.; 2]];
        for s in &sums {
            let [a, b] = past[past.len() - 1];
            past.push([a + s[0], b + s[1]]);
        }
        // Forecasts that ended by then.
        let by = |t: f64| past[self.issues.partition_point(|i| i + self.span <= t + 1e-9)];
        self.issues
            .iter()
            .map(|t| {
                let (a, b) = (by(t - LEVEL.days), by(*t));
                (LEVEL.prior + b[0] - a[0]) / (LEVEL.prior + (b[1] - a[1]).max(0.))
            })
            .collect()
    }
    /// Gain in nats per event over the finished design.
    fn gain(&self, logs: &Values) -> f64 {
        let level = self.corrected(logs);
        let (mut sum, mut n) = (0., 0.);
        for (r, l) in self.tested().iter().flatten().zip(logs.iter().flatten()) {
            let (a, b) = (level[r.day], self.level[r.day]);
            sum += r.hit * (l + (a / b).ln()) - r.forest * (l.exp() * a - b);
            n += r.hit;
        }
        sum / n
    }
    /// The same through the code of `trial`, with ranges.
    fn slowly(&self, world: &World, logs: &Values) -> Gain {
        let raw: Counts = world.windows[EARLY..]
            .iter()
            .zip(&self.home[EARLY..])
            .zip(logs)
            .map(|((w, home), logs)| {
                let all = w.forest.iter().zip(home);
                all.map(|(c, &h)| c * logs[h].exp()).collect()
            })
            .collect();
        world.gain(&world.level(&raw), &world.finished())
    }
    /// For each scored window, the tilt that `Tilt::fit` would find on every window
    /// before it.
    fn fits(&self, x: &Values) -> Vec<Fit> {
        let last = self.windows.len() - 1;
        let gathered: Values;
        let (windows, x) = match &self.slow {
            None => (&self.windows, x),
            Some((rows, from)) => {
                let one =
                    |(x, from): (&Vec<f64>, &Vec<usize>)| from.iter().map(|i| x[*i]).collect();
                gathered = x.iter().zip(from).map(one).collect();
                (rows, &gathered)
            }
        };
        let rows = || {
            let all = windows[..last].iter().zip(x).enumerate();
            all.flat_map(|(w, (r, x))| r.iter().zip(x).map(move |(r, x)| (w, r, *x)))
        };
        // Drawn cells in order of the signal, and those where it is missing.
        let mut sorted: Vec<(f64, f64, usize)> = vec![];
        let mut gone = vec![0.; last];
        for (w, r, x) in rows().filter(|v| v.1.physics > 0.) {
            if x.is_nan() {
                gone[w] += r.physics;
            } else {
                sorted.push((x, r.physics, w));
            }
        }
        sorted.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let mut beta = 0.;
        let mut out = vec![];
        let (mut z, mut mass) = (vec![], vec![]);
        for b in EARLY..=last {
            let mine = || sorted.iter().filter(|v| v.2 < b);
            let gone: f64 = gone[..b].iter().sum();
            let known: f64 = mine().map(|v| v.1).sum();
            let total = known + gone;
            let fill = if known > 0. {
                mine().map(|v| v.0 * v.1).sum::<f64>() / known
            } else {
                0.
            };
            // Missing values stand at their mean among the others.
            let at = |share: f64| {
                let (mut sum, mut left) = (0., gone);
                for v in mine() {
                    if left > 0. && v.0 > fill {
                        sum += left;
                        left = 0.;
                        if sum >= share * total {
                            return fill;
                        }
                    }
                    sum += v.1;
                    if sum >= share * total {
                        return v.0;
                    }
                }
                mine().next_back().map_or(fill, |v| v.0)
            };
            let (low, high) = (at(0.01), at(0.99));
            let of = |f: &dyn Fn(f64) -> f64| {
                let sum: f64 = mine().map(|v| v.1 * f(v.0.clamp(low, high))).sum();
                (sum + gone * f(fill.clamp(low, high))) / total.max(1e-300)
            };
            let mean = of(&|v| v);
            let spread = of(&|v| (v - mean).powi(2)).sqrt();
            let mut fit = Fit {
                scale: Scale {
                    fill,
                    low,
                    high,
                    mean,
                    spread: if spread > 1e-9 * mean.abs().max(1e-9) {
                        spread
                    } else {
                        0.
                    },
                },
                beta: 0.,
                likelier: 0.,
            };
            let (mut hits, mut pull) = (0., 0.);
            z.clear();
            mass.clear();
            for (_, r, x) in rows().take_while(|v| v.0 < b) {
                let v = fit.scale.of(x);
                hits += r.hit;
                pull += r.hit * v;
                if r.physics > 0. {
                    z.push(v);
                    mass.push(r.physics);
                }
            }
            // The best level is known for each coefficient, so one is left to find.
            let sums = |beta: f64| {
                z.iter().zip(&mass).fold([0.; 3], |s, (z, m)| {
                    let a = m * (beta * z).exp();
                    [s[0] + a, s[1] + a * z, s[2] + a * z * z]
                })
            };
            for step in 0.. {
                let [a, b, c] = sums(beta);
                let slope = pull - hits * b / a - beta / PRIOR.powi(2);
                let bend = hits * (c / a - (b / a).powi(2)) + PRIOR.powi(-2);
                let by = (slope / bend).clamp(-0.2, 0.2);
                beta += by;
                if (by * slope).abs() < 1e-13 {
                    break;
                }
                assert!(step < 50, "a tilt did not converge");
            }
            fit.beta = beta;
            fit.likelier = pull * beta - hits * (sums(beta)[0] / total).ln();
            out.push(fit);
        }
        out
    }
    /// The logs of tilts for the scored windows.
    fn logs(&self, x: &Values, fits: &[Fit]) -> Values {
        let one = |(x, f): (&Vec<f64>, &Fit)| x.iter().map(|v| f.log(*v)).collect();
        x[EARLY..].iter().zip(fits).map(one).collect()
    }
    /// One signal as a tilt of its own.
    fn alone(&self, x: &Values) -> Alone {
        let fits = self.fits(x);
        let gain = self.gain(&self.logs(x, &fits));
        Alone { gain, fits }
    }
}

/// Spread of the normal prior on a coefficient, as in `tilt`.
const PRIOR: f64 = 0.1;

/// A tilt with one signal, without its level.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Fit {
    scale: Scale,
    beta: f64,
    /// How much likelier it makes the windows it was fitted to, in nats.
    likelier: f64,
}
impl Fit {
    fn log(&self, v: f64) -> f64 {
        self.beta * self.scale.of(v)
    }
}

/// A fit for each scored window, and the gain over all of them.
#[derive(Clone, Debug)]
struct Alone {
    gain: f64,
    fits: Vec<Fit>,
}

/// What a false sky does to time.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Bend {
    None,
    /// A record moved by some days.
    Days(i64),
    Speed(f64),
    /// The field of the Earth, turned by some boxes and some epochs older.
    Globe(usize, usize),
}

/// Where a signal comes from.
enum Source {
    /// One value for each day from the start of the table, and the first day that
    /// a false record wraps around.
    Record {
        start: i64,
        values: Vec<f64>,
        first: i64,
        /// What each band feels of it.
        weight: Vec<f64>,
    },
    /// A value every quarter of a day from `TABLE`, averaged over the window.
    Position(Vec<f64>),
    /// For each band of latitude, a value for a window that starts at each of
    /// those times.
    Swing(Vec<Vec<f64>>),
    /// For each epoch of the reference field, a value in each box. Delays are in
    /// years.
    Map(Vec<Vec<f64>>),
}

/// The start of the tables of positions, their step and their length: 1992-12-31
/// to 2023-02-12, which holds every false sky.
const TABLE: f64 = 8400.;
const STEP: f64 = 0.25;
const ENTRIES: usize = 44_001;

struct Signal {
    name: String,
    source: Source,
    delays: Vec<i64>,
}
impl Signal {
    /// The value for a window of `span` days from `issue`, `delay` days late.
    fn at(&self, (issue, band): (f64, usize), span: f64, delay: i64, bend: Bend) -> f64 {
        let start = match bend {
            Bend::Speed(k) => false_start(issue, k),
            _ => issue,
        } - delay as f64;
        let read = |values: &[f64], t: f64| {
            let at = (t - TABLE) / STEP;
            let i = at.floor();
            let (u, v) = (values[i as usize], values[i as usize + 1]);
            u + (at - i) * (v - u)
        };
        match &self.source {
            Source::Record {
                start,
                values,
                first,
                weight,
            } => {
                let mut day = issue.floor() as i64 - delay;
                if let Bend::Days(n) = bend {
                    day = first + (day - first + n).rem_euclid(END - first + 1);
                }
                let place = usize::try_from(day - start).ok();
                weight[band] * place.and_then(|i| values.get(i)).unwrap_or(&f64::NAN)
            }
            Source::Position(values) => {
                let one = |h: usize| read(values, start + h as f64 + 0.5);
                (0..span as usize).map(one).sum::<f64>() / span
            }
            Source::Swing(bands) => read(&bands[band], start),
            Source::Map(epochs) => {
                let (turn, older) = match bend {
                    Bend::Globe(t, o) => (t, o as i64),
                    _ => (0, 0),
                };
                let k = epoch(issue) as i64 - delay / EVERY - older;
                let (row, column) = (band / BOXES[1], band % BOXES[1]);
                epochs[k as usize][row * BOXES[1] + (column + turn) % BOXES[1]]
            }
        }
    }
    fn values(&self, flat: &Flat, delay: i64, bend: Bend) -> Values {
        let row = |r: &Row| self.at((flat.issues[r.day], r.band), flat.span, delay, bend);
        let one = |w: &Vec<Row>| w.iter().map(row).collect();
        flat.windows.iter().map(one).collect()
    }
    /// How far from its true place a moved record is read, if it is one.
    fn offset(&self, delay: i64, bend: Bend) -> Option<i64> {
        match (&self.source, bend) {
            (Source::Record { first, .. }, Bend::Days(n)) => {
                Some((n - delay).rem_euclid(END - first + 1))
            }
            _ => None,
        }
    }
}

/// A signal of a group, a delay, and whether a forecast could have used it.
type Pair = (usize, i64, bool);

struct Group {
    name: &'static str,
    signals: Vec<Signal>,
}
impl Group {
    /// Every signal and delay.
    fn pairs(&self) -> Vec<Pair> {
        let one = |(k, s): (usize, &Signal)| {
            let least = match s.source {
                Source::Record { .. } => READABLE,
                _ => 0,
            };
            let all = s.delays.iter();
            all.map(move |&d| (k, d, d >= least)).collect::<Vec<_>>()
        };
        self.signals.iter().enumerate().flat_map(one).collect()
    }
    /// False skies in a full set.
    fn skies(&self) -> usize {
        match self.name {
            "positions" => FALSE[1],
            "tides" => FALSE[2],
            _ => FALSE[0],
        }
    }
    fn bend(&self, rng: &mut Rng) -> Bend {
        match self.name {
            "positions" | "tides" => speed(rng),
            // From 30 to 330 degrees, and up to 65 years.
            "field" => Bend::Globe(15 + rng.below(151), rng.below(14)),
            "days" | "storms" => Bend::Days(moved(rng, &[END - LATE + 1])),
            _ => Bend::Days(moved(rng, &[END - EARLY_RECORD + 1, END - LATE + 1])),
        }
    }
}

/// A move that keeps every record of these lengths away from where it was.
fn moved(rng: &mut Rng, lengths: &[i64]) -> i64 {
    loop {
        let n = APART + rng.below((lengths[0] - 2 * APART) as usize) as i64;
        let far = |l: &i64| (APART..=l - APART).contains(&n.rem_euclid(*l));
        if lengths.iter().all(far) {
            return n;
        }
    }
}
fn speed(rng: &mut Rng) -> Bend {
    let k = 0.6 + 0.3 * rng.unit();
    Bend::Speed(if rng.unit() < 0.5 { k } else { k + 0.5 })
}

const WIND: [&str; 4] = ["wind_speed", "proton_density", "pressure", "imf"];

/// Highest less lowest areal strain of the tide over `span` days from each time of
/// the tables, against the usual, in 1e-9, for one band of latitude.
fn swings(s: &Signals, span: f64, entries: usize) -> Vec<Vec<f64>> {
    /// Samples in a quarter of a day, half an hour apart.
    const EACH: usize = 12;
    let whole = (span / STEP) as usize;
    let times: Vec<f64> = (0..=(entries + whole) * EACH)
        .map(|i| TABLE + STEP * i as f64 / EACH as f64)
        .collect();
    let sky = parallel::map(&times.chunks(4096).collect::<Vec<_>>(), |t| {
        t.iter()
            .map(|t| pulls(&Instant::at(*t)))
            .collect::<Vec<_>>()
    })
    .concat();
    parallel::map(&(0..BANDS).collect::<Vec<_>>(), |b| {
        let lat = 2. * *b as f64 + 1.;
        let site = Site::new(lat, 0.);
        let usual = s.usual_tide(lat, span).range;
        let e: Vec<f64> = sky.iter().map(|p| strain(&site, p).areal()).collect();
        // Both ends of each quarter count, as the tide is continuous.
        let ends: Vec<[f64; 2]> = (0..entries + whole)
            .map(|q| {
                let all = e[q * EACH..=(q + 1) * EACH].iter();
                all.fold([f64::INFINITY, f64::NEG_INFINITY], |a, v| {
                    [a[0].min(*v), a[1].max(*v)]
                })
            })
            .collect();
        ends.windows(whole)
            .take(entries)
            .map(|w| {
                let low = w.iter().fold(f64::INFINITY, |a, v| a.min(v[0]));
                let high = w.iter().fold(f64::NEG_INFINITY, |a, v| a.max(v[1]));
                (high - low - usual) * 1e9
            })
            .collect()
    })
}

/// Days and months of the measured records.
fn records(s: &Signals) -> [Group; 2] {
    let record = |name: &str, mean: usize, first: i64, delays: Vec<i64>| {
        let mut c = s.record().column(name);
        if name == "f107" {
            c = c.capped(FLUX_LIMIT);
        }
        let days = s.record().days();
        let value = |d: i64| match mean {
            1 => c.on(d),
            n => c.mean(d, n).half(),
        };
        Signal {
            name: if mean == 1 {
                name.into()
            } else {
                format!("{name}_{mean}")
            },
            source: Source::Record {
                start: days.start,
                values: days.map(value).collect(),
                first,
                weight: vec![1.],
            },
            delays,
        }
    };
    let sun = ["sunspots", "f107", "ap", "dst", "lod"];
    let days = ["kp_max"].iter().chain(&sun).chain(&WIND);
    let months = |n: i64| (0..n).map(|k| READABLE + 27 * k).collect::<Vec<_>>();
    [
        Group {
            name: "days",
            signals: days
                .map(|n| record(n, 1, LATE, (0..=60).collect()))
                .collect(),
        },
        Group {
            name: "months",
            signals: sun
                .iter()
                .map(|n| record(n, 27, EARLY_RECORD, months(130)))
                .chain(WIND.iter().map(|n| record(n, 27, LATE, months(13))))
                .collect(),
        },
    ]
}

fn positions(s: &Signals) -> Group {
    let times: Vec<f64> = (0..ENTRIES).map(|i| TABLE + STEP * i as f64).collect();
    let sky = parallel::map(&times, |&t| {
        let i = Instant::at(t);
        let spring = (2. * i.elongation()).to_radians().cos();
        [i.moon.km, spring, i.sun.km]
    });
    let position = |name: &str, values: Vec<f64>, delays: Vec<i64>| Signal {
        name: name.into(),
        source: Source::Position(values),
        delays,
    };
    let year: Vec<i64> = (0..=36).map(|k| 10 * k).collect();
    let mut positions: Vec<Signal> = [
        ("moon_distance", (0..=28).collect()),
        ("spring", (0..=28).collect()),
        ("sun_distance", year.clone()),
    ]
    .into_iter()
    .enumerate()
    .map(|(k, (name, delays))| position(name, sky.iter().map(|v| v[k]).collect(), delays))
    .collect();
    // The family gives its values at the middle of a window.
    let queries: Vec<Query> = times
        .iter()
        .map(|t| Query {
            lat: 0.,
            lon: 0.,
            issue: t - 0.5,
        })
        .collect();
    let planets = s.batch(Family::Planets, Sky::Real, 1., &queries);
    for (k, f) in Family::Planets.features().iter().enumerate() {
        let values = planets.rows().map(|r| r[k]).collect();
        positions.push(position(f.name, values, year.clone()));
    }
    Group {
        name: "positions",
        signals: positions,
    }
}

fn tides(s: &Signals, span: f64) -> Group {
    Group {
        name: "tides",
        signals: vec![Signal {
            name: "tidal_swing".into(),
            source: Source::Swing(swings(s, span, ENTRIES)),
            delays: (0..=28).collect(),
        }],
    }
}

/// Magnetic storms as each magnetic latitude feels them.
fn storms(s: &Signals) -> Group {
    let (dst, ap) = (s.record().column("dst"), s.record().column("ap"));
    let days = s.record().days();
    let change = |d: i64| (dst.on(d) - dst.on(d - 1)).abs();
    let changes: Vec<f64> = days.clone().map(change).collect();
    let year = |d: i64| {
        let i = (d - days.start) as usize;
        let past = &changes[(i + 1).saturating_sub(365)..=i];
        past.iter().sum::<f64>() / past.len() as f64
    };
    let bands = || (0..9).map(|b| 10. * f64::from(b) + 5.);
    let ring: Vec<f64> = bands().map(|l| l.to_radians().cos()).collect();
    let aurora = bands()
        .map(|l| (-((l - 65.) / 10.).powi(2)).exp())
        .collect();
    let one = |name: &str, value: &dyn Fn(i64) -> f64, weight: Vec<f64>| Signal {
        name: name.into(),
        source: Source::Record {
            start: days.start,
            values: days.clone().map(value).collect(),
            first: LATE,
            weight,
        },
        delays: (0..=60).collect(),
    };
    Group {
        name: "storms",
        signals: vec![
            one(
                "level",
                &|d| dst.on(d) - dst.mean(d, 365).half(),
                ring.clone(),
            ),
            one("change", &|d| change(d) - year(d), ring),
            one("aurora", &|d| ap.on(d) - ap.mean(d, 365).half(), aurora),
        ],
    }
}

/// The field that the Earth makes itself, and how it drifts.
fn field() -> Result<Group> {
    let model = Field::load()?;
    let at = |k: usize| -> Vec<Arrow> {
        (0..BOXES[0] * BOXES[1])
            .map(|b| {
                let (row, column) = (b / BOXES[1], b % BOXES[1]);
                model.at(k, 2. * row as f64 - 89., 2. * column as f64 - 179.)
            })
            .collect()
    };
    let arrows = parallel::map(&(0..EPOCHS).collect::<Vec<_>>(), |k| at(*k));
    let one = |kind: Kind| {
        let map = |k: usize| -> Vec<f64> {
            // Two epochs before this one are needed.
            let Some(first) = k.checked_sub(2) else {
                return vec![f64::NAN; BOXES[0] * BOXES[1]];
            };
            let [a, b, c] = [&arrows[k], &arrows[k - 1], &arrows[first]];
            (0..a.len()).map(|i| kind.of(a[i], b[i], c[i])).collect()
        };
        Signal {
            name: kind.name().into(),
            source: Source::Map((0..EPOCHS).map(map).collect()),
            delays: (-1..5).map(|k| EVERY * k).collect(),
        }
    };
    Ok(Group {
        name: "field",
        signals: Kind::ALL.map(one).into(),
    })
}

/// What a search over signals and delays gives under one sky.
struct Scan {
    /// For each signal and delay.
    gains: Vec<f64>,
    /// The last coefficient of each.
    beta: Vec<f64>,
    /// Before each scored window, the likeliest pair so far and its coefficient.
    picks: Vec<(usize, f64)>,
    /// The forecast that follows the picks.
    logs: Values,
    chosen: f64,
}

/// Every signal and delay of a group under one sky. `known` holds fits of moved
/// records by signal and offset.
fn scan(flat: &Flat, group: &Group, bend: Bend, known: &Known) -> Scan {
    let pairs = group.pairs();
    let values = |p: usize| group.signals[pairs[p].0].values(flat, pairs[p].1, bend);
    let all: Vec<Alone> = (0..pairs.len())
        .map(|p| {
            let (k, delay, _) = pairs[p];
            let offset = group.signals[k].offset(delay, bend);
            let kept = offset.and_then(|o| known.get(&(k, o)));
            kept.cloned().unwrap_or_else(|| flat.alone(&values(p)))
        })
        .collect();
    let (mut picks, mut logs) = (vec![], vec![]);
    for b in EARLY..flat.windows.len() {
        let of = |p: usize| all[p].fits[b - EARLY];
        let mut best = None;
        for p in (0..pairs.len()).filter(|p| pairs[*p].2) {
            if best.is_none_or(|q| of(p).likelier > of(q).likelier) {
                best = Some(p);
            }
        }
        let p = best.expect("a pair to choose");
        picks.push((p, of(p).beta));
        logs.push(values(p)[b].iter().map(|v| of(p).log(*v)).collect());
    }
    Scan {
        gains: all.iter().map(|a| a.gain).collect(),
        beta: all.iter().map(|a| a.fits[a.fits.len() - 1].beta).collect(),
        picks,
        chosen: flat.gain(&logs),
        logs,
    }
}

type Known = BTreeMap<(usize, i64), Alone>;

/// One fit for each offset that some moved records need.
fn know(flat: &Flat, group: &Group, bends: &[Bend]) -> Known {
    let mut jobs: BTreeMap<(usize, i64), (i64, Bend)> = BTreeMap::new();
    for bend in bends {
        for (k, delay, _) in group.pairs() {
            if let Some(o) = group.signals[k].offset(delay, *bend) {
                jobs.entry((k, o)).or_insert((delay, *bend));
            }
        }
    }
    let jobs: Vec<_> = jobs.into_iter().collect();
    let found = parallel::map(&jobs, |((k, _), (delay, bend))| {
        flat.alone(&group.signals[*k].values(flat, *delay, *bend))
    });
    jobs.into_iter().map(|j| j.0).zip(found).collect()
}

/// The largest gain among pairs that a forecast could have used.
fn top(gains: &[f64], used: &[bool]) -> (usize, f64) {
    let all = gains.iter().zip(used).enumerate().filter(|v| *v.1 .1);
    all.fold(
        (0, f64::NEG_INFINITY),
        |a, (i, (g, _))| {
            if *g > a.1 {
                (i, *g)
            } else {
                a
            }
        },
    )
}
/// Share of skies, the real one among them, that do at least as well.
fn share(real: f64, others: &[f64]) -> f64 {
    let above = others.iter().filter(|v| **v >= real).count();
    (1 + above) as f64 / (1 + others.len()) as f64
}
fn quantile(v: &[f64], q: f64) -> f64 {
    let mut v = v.to_vec();
    v.sort_by(f64::total_cmp);
    v[((v.len() as f64 * q).ceil() as usize).clamp(1, v.len()) - 1]
}

/// Print and keep one group at one time window.
fn report(
    world: &World,
    flat: &Flat,
    (group, names, pairs): (&str, &[String], &[Pair]),
    real: &Scan,
    others: &[Scan],
    slowly: impl Fn(usize) -> Gain,
) -> Value {
    let used: Vec<bool> = pairs.iter().map(|p| p.2).collect();
    let (best, gain) = top(&real.gains, &used);
    let tops: Vec<f64> = others.iter().map(|o| top(&o.gains, &used).1).collect();
    let chosen: Vec<f64> = others.iter().map(|o| o.chosen).collect();
    let score = flat.slowly(world, &real.logs);
    assert!((score.gain - real.chosen).abs() < 1e-9, "two ways to score");
    let full = slowly(best);
    assert!((full.gain - gain).abs() < 1e-9, "two ways to score");
    let p = share(gain, &tops);
    let unit = if group == "field" { "y" } else { "d" };
    let name = |i: usize| format!("{} {} {unit}", names[pairs[i].0], pairs[i].1);
    let rare = match group {
        "field" => RAREST,
        "storms" => RARER,
        _ => RARE,
    };
    let up = |s: &Scan| {
        let all = s.gains.iter().zip(&used);
        all.filter(|v| *v.1 && *v.0 > 0.).count()
    };
    let ups: Vec<f64> = others.iter().map(|o| up(o) as f64).collect();
    println!(
        "\n{group}, {} days: {} pairs, {} false skies",
        world.days,
        used.iter().filter(|u| **u).count(),
        others.len()
    );
    println!(
        "  best {:26} {}\n    false skies as good {:.3}{}, their best: middle {:+.5}, 95% {:+.5}",
        name(best),
        full.show(),
        p,
        if p <= rare { " STANDS OUT" } else { "" },
        quantile(&tops, 0.5),
        quantile(&tops, 0.95)
    );
    println!(
        "  pairs that gain {}, under false skies middle {} and 95% {}",
        up(real),
        quantile(&ups, 0.5),
        quantile(&ups, 0.95)
    );
    println!(
        "  chosen from the past {}\n    false skies as good {:.3}, middle {:+.5}, 95% {:+.5}",
        score.show(),
        share(real.chosen, &chosen),
        quantile(&chosen, 0.5),
        quantile(&chosen, 0.95)
    );
    let picks: Vec<Value> = real
        .picks
        .iter()
        .zip(&world.windows[EARLY..])
        .map(|(p, w)| {
            println!("    {} {:26} beta {:+.4}", w.start, name(p.0), p.1);
            json!({"start": w.start, "signal": names[pairs[p.0].0], "delay": pairs[p.0].1, "beta": p.1})
        })
        .collect();
    let mut rows = vec![];
    for (k, n) in names.iter().enumerate() {
        let mine: Vec<bool> = pairs.iter().map(|p| p.2 && p.0 == k).collect();
        let (i, g) = top(&real.gains, &mine);
        let tops: Vec<f64> = others.iter().map(|o| top(&o.gains, &mine).1).collect();
        let p = share(g, &tops);
        println!(
            "  {n:18} best {g:+.5} at {:4} {unit}, beta {:+.4}, false skies as good {p:.3}",
            pairs[i].1, real.beta[i]
        );
        let of = |v: &[f64]| -> Vec<f64> {
            let all = pairs.iter().zip(v).filter(|p| p.0 .0 == k);
            all.map(|p| *p.1).collect()
        };
        let delays: Vec<i64> = pairs.iter().filter(|p| p.0 == k).map(|p| p.1).collect();
        rows.push(json!({
            "signal": n, "delays": delays, "gains": of(&real.gains), "last_beta": of(&real.beta),
            "best_delay": pairs[i].1, "best_gain": g, "false_as_good": p,
        }));
    }
    for (i, p) in pairs.iter().enumerate().filter(|p| !p.1 .2) {
        let same: Vec<f64> = others.iter().map(|o| o.gains[i]).collect();
        println!(
            "  not a forecast: {:22} {:+.5}, beta {:+.4}, false skies as good {:.3}",
            name(i),
            real.gains[i],
            real.beta[i],
            share(real.gains[i], &same)
        );
        rows[p.0]["too_soon"][p.1.to_string()] =
            json!({"gain": real.gains[i], "false_as_good": share(real.gains[i], &same)});
    }
    json!({
        "group": group, "delays_in": if unit == "y" { "years" } else { "days" },
        "pairs": used.iter().filter(|u| **u).count(), "false_skies": others.len(),
        "best": {
            "signal": names[pairs[best].0], "delay": pairs[best].1, "score": full,
            "false_as_good": p, "stands_out": p <= rare,
            "false_best_middle": quantile(&tops, 0.5), "false_best_95": quantile(&tops, 0.95),
        },
        "pairs_that_gain": up(real), "false_pairs_that_gain": quantile(&ups, 0.5),
        "chosen": {
            "score": score, "false_as_good": share(real.chosen, &chosen), "picks": picks,
            "false_middle": quantile(&chosen, 0.5), "false_95": quantile(&chosen, 0.95),
        },
        "signals": rows,
    })
}

/// Signals that `sky dev` has scored already, whose last day is two days before
/// the issue, must score the same here.
fn check(days: f64) -> Result<()> {
    let world = World::open(Stage::Dev, days)?;
    let flat = Flat::new(&world, Bands::None);
    let path = crate::data::root().join(format!("research/sky/results/dev-{days}.json"));
    let old: Value = serde_json::from_slice(&std::fs::read(path)?)?;
    let all = records(&signals()?);
    let mut n = 0;
    for (group, signal, name) in [
        (0, "f107", "sun/f107_day"),
        (0, "ap", "sun/ap_day"),
        (0, "dst", "sun/dst_day"),
        (0, "wind_speed", "wind/speed_day"),
        (0, "proton_density", "wind/density_day"),
        (0, "pressure", "wind/pressure_day"),
        (0, "imf", "wind/field_day"),
        (1, "sunspots_27", "sun/sunspots_27"),
        (1, "f107_27", "sun/f107_27"),
        (1, "ap_27", "sun/ap_27"),
        (1, "dst_27", "sun/dst_27"),
        (1, "wind_speed_27", "wind/speed_27"),
        (1, "proton_density_27", "wind/density_27"),
        (1, "pressure_27", "wind/pressure_27"),
        (1, "imf_27", "wind/field_27"),
    ] {
        let s = all[group].signals.iter().find(|s| s.name == signal);
        let s = s.ok_or("no such signal")?;
        let x = s.values(&flat, READABLE, Bend::None);
        let logs = flat.logs(&x, &flat.fits(&x));
        let (fast, slow) = (flat.gain(&logs), flat.slowly(&world, &logs));
        let was = old["outcomes"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|o| o["idea"] == name && o["sky"] == "real")
            .and_then(|o| o["score"]["gain"].as_f64())
            .ok_or("not scored before")?;
        // `Tilt::fit` stops with up to 1e-9 nats still in reach, and `fits` later.
        let off = (fast - was).abs().max((slow.gain - was).abs());
        let same = off < 1e-7;
        println!(
            "  {name:20} {was:+.8} then, {fast:+.8} here, {off:.1e} apart: {}",
            if same { "agrees" } else { "DIFFERS" }
        );
        if !same {
            return Err("the fast way does not repeat the study".into());
        }
        n += 1;
    }
    // The Earth's own field is fitted on sums over years. Here on every row too.
    let mut flat = Flat::new(&world, Bands::Boxes);
    let sums = flat.slow.take();
    for s in &field()?.signals {
        let x = s.values(&flat, 0, Bend::None);
        let logs = flat.logs(&x, &flat.fits(&x));
        let slow = flat.slowly(&world, &logs).gain;
        flat.slow = sums.clone();
        let fast = flat.alone(&x).gain;
        flat.slow = None;
        let off = (fast - slow).abs();
        println!(
            "  field/{:14} {slow:+.8} on every row, {fast:+.8} on sums, {off:.1e} apart",
            s.name
        );
        if off >= 1e-7 {
            return Err("sums over years do not fit as every row does".into());
        }
        n += 1;
    }
    println!("{days} days: all {n} agree");
    Ok(())
}

/// Real earthquakes, each kept with a chance in step with `exp(e z)`.
fn thin(flat: &Flat, x: &Values, effect: f64, rng: &mut Rng) -> Flat {
    let e = (1. + effect).ln();
    let rows = || flat.windows.iter().flatten().zip(x.iter().flatten());
    let scale = Scale::new(rows().map(|(r, x)| (*x, r.physics)));
    let top = scale.of(scale.high);
    // Fewer earthquakes are due, by one factor for all years.
    let (mut with, mut without) = (0., 0.);
    for (r, x) in rows() {
        let due = if r.forest > 0. {
            r.forest * flat.level[r.day]
        } else {
            r.physics
        };
        with += due * (e * scale.of(*x)).exp();
        without += due;
    }
    let share = with / without * (-e * top).exp();
    let mut out = flat.clone();
    for (r, x) in out.windows.iter_mut().flatten().zip(x.iter().flatten()) {
        let keep = (e * (scale.of(*x) - top)).exp();
        r.hit = (0..r.hit as usize).filter(|_| rng.unit() < keep).count() as f64;
        r.physics *= share;
        r.forest *= share;
    }
    let none: Values = out.tested().iter().map(|w| vec![0.; w.len()]).collect();
    out.level = out.corrected(&none);
    if out.slow.is_some() {
        out.slow = Some(out.by_epoch());
    }
    out
}

/// Group, signal and delay of the effects that `planted` and `least` make.
const PLANTED: [(usize, &str, i64); 4] = [
    (0, "ap", 10),
    (0, "proton_density", 3),
    (1, "sunspots_27", 731),
    (2, "spring", 5),
];

/// The gain that an effect of a known size leaves at its own signal and delay, and
/// what it exceeds in 95% of worlds. The best of a scan is never less, so a scan
/// that finds less speaks against the effect.
fn least(days: f64, own: bool) -> Result<()> {
    let world = World::open(Stage::Dev, days)?;
    let (flat, all, planted) = if own {
        let flat = Flat::new(&world, Bands::Boxes);
        (flat, vec![field()?], vec![(0, "change", 0)])
    } else {
        let s = signals()?;
        let [first, second] = records(&s);
        let flat = Flat::new(&world, Bands::None);
        (flat, vec![first, second, positions(&s)], PLANTED.to_vec())
    };
    let mut out = vec![];
    println!("{days} days. 400 worlds for each line, with real clusters");
    for (group, name, delay) in planted {
        let g = &all[group];
        let s = g.signals.iter().find(|s| s.name == name);
        let s = s.ok_or("no such signal")?;
        for effect in [0.05, 0.10, 0.15, 0.20] {
            let seeds: Vec<u64> = (0..400).map(|w| 90_000 + w).collect();
            let gains = parallel::map(&seeds, |seed| {
                let mut rng = Rng::new(*seed);
                let x = s.values(&flat, delay, g.bend(&mut rng));
                thin(&flat, &x, effect, &mut rng).alone(&x).gain
            });
            let (low, middle) = (quantile(&gains, 0.05), quantile(&gains, 0.5));
            println!(
                "  {:28} {:3.0}%  middle {middle:+.5}, more than {low:+.5} in 95%",
                format!("{name} after {delay}"),
                100. * effect
            );
            out.push(json!({
                "group": g.name, "signal": name, "delay": delay, "effect": effect,
                "worlds": gains.len(), "middle": middle, "more_in_95": low,
            }));
        }
    }
    let kind = if own { "field-" } else { "" };
    write(&format!("lags-least-{kind}{days}.json"), &out)
}

/// Would the scan find a delayed effect of a known size? The true sky is never
/// scanned.
fn planted(days: f64, only: &[&str]) -> Result<()> {
    const WORLDS: usize = 20;
    /// False skies for each world, which together set what is rare.
    const SKIES: usize = 13;
    let world = World::open(Stage::Dev, days)?;
    let flat = Flat::new(&world, Bands::None);
    let s = signals()?;
    let [first, second] = records(&s);
    let all = [first, second, positions(&s)];
    let mut out = vec![];
    println!("{days} days. {WORLDS} worlds for each line, with real clusters");
    println!("planted                      effect   known exactly   best found   rare   right delay   chosen from the past   beats 95%");
    for (group, name, delay) in PLANTED {
        let g = &all[group];
        if !only.is_empty() && !only.contains(&g.name) {
            continue;
        }
        let pairs = g.pairs();
        let used: Vec<bool> = pairs.iter().map(|p| p.2).collect();
        let s = g.signals.iter().find(|s| s.name == name);
        let s = s.ok_or("no such signal")?;
        for effect in [0.05, 0.10] {
            let mut rng = Rng::new(7000 + 100 * group as u64 + (1000. * effect) as u64);
            // Each world has a sky of its own, moved or run at another speed, so that
            // whatever the true sky holds at this delay plays no part.
            let worlds: Vec<(Bend, Values, Flat)> = (0..WORLDS)
                .map(|_| {
                    let bend = g.bend(&mut rng);
                    let x = s.values(&flat, delay, bend);
                    let thinned = thin(&flat, &x, effect, &mut rng);
                    (bend, x, thinned)
                })
                .collect();
            let jobs: Vec<(usize, Bend)> = (0..WORLDS * (1 + SKIES))
                .map(|i| {
                    let bend = if i < WORLDS {
                        worlds[i].0
                    } else {
                        g.bend(&mut rng)
                    };
                    (i % WORLDS, bend)
                })
                .collect();
            let found = parallel::map(&jobs, |(w, bend)| {
                scan(&worlds[*w].2, g, *bend, &Known::new())
            });
            let (real, others) = found.split_at(WORLDS);
            let tops: Vec<f64> = others.iter().map(|o| top(&o.gains, &used).1).collect();
            let chosen: Vec<f64> = others.iter().map(|o| o.chosen).collect();
            let mean = |f: &dyn Fn(usize) -> f64| (0..WORLDS).map(f).sum::<f64>() / WORLDS as f64;
            let exact = mean(&|w| {
                let (_, x, thinned) = &worlds[w];
                let rows = flat.windows.iter().flatten().zip(x.iter().flatten());
                let scale = Scale::new(rows.map(|(r, x)| (*x, r.physics)));
                let one = |v: &f64| effect.ln_1p() * scale.of(*v);
                let truth = x[EARLY..].iter().map(|w| w.iter().map(one).collect());
                thinned.gain(&truth.collect())
            });
            let best: Vec<(usize, f64)> = real.iter().map(|r| top(&r.gains, &used)).collect();
            let rare = best.iter().filter(|b| share(b.1, &tops) <= RARE).count();
            let near = |i: usize| {
                let (k, d, _) = pairs[i];
                let step = if group == 1 { 27 } else { 1 };
                g.signals[k].name == name && (d - delay).abs() <= step
            };
            let right = best.iter().filter(|b| near(b.0)).count();
            let line = quantile(&chosen, 0.95);
            let beats = real
                .iter()
                .filter(|r| r.chosen > line && r.chosen > 0.)
                .count();
            let (found, honest) = (mean(&|w| best[w].1), mean(&|w| real[w].chosen));
            println!(
                "{:28} {:5.0}%   {exact:+.5}        {found:+.5}     {rare:2}      {right:2}            {honest:+.5}               {beats:2}",
                format!("{name} after {delay} d"),
                100. * effect
            );
            out.push(json!({
                "group": g.name, "signal": name, "delay": delay, "effect": effect, "worlds": WORLDS,
                "known_exactly": exact, "best_gain": found, "stands_out": rare, "right_delay": right,
                "chosen_gain": honest, "chosen_beats_95": beats,
            }));
        }
    }
    write(&format!("lags-planted-{days}.json"), &out)
}

/// `later` scores a group that joined after the others.
fn score(days: f64, later: Option<&str>) -> Result<()> {
    let clock = std::time::Instant::now();
    let world = World::open(Stage::Dev, days)?;
    let mut out = vec![];
    let s = signals()?;
    let (all, seed) = match later {
        Some("storms") => (vec![storms(&s)], 5),
        Some("field") => (vec![field()?], 6),
        Some(name) => return Err(format!("no later group named {name}").into()),
        None => {
            let [first, second] = records(&s);
            (vec![first, second, positions(&s), tides(&s, days)], 0)
        }
    };
    let whole = Flat::new(&world, Bands::None);
    for (k, g) in all.iter().enumerate() {
        let banded = match g.name {
            "tides" => Some(Flat::new(&world, Bands::Latitude)),
            "storms" => Some(Flat::new(&world, Bands::Magnetic)),
            "field" => Some(Flat::new(&world, Bands::Boxes)),
            _ => None,
        };
        let flat = banded.as_ref().unwrap_or(&whole);
        let mut rng = Rng::new(10 * days as u64 + k as u64 + seed);
        let skies: Vec<Bend> = (0..g.skies()).map(|_| g.bend(&mut rng)).collect();
        let known = know(flat, g, &skies);
        let real = scan(flat, g, Bend::None, &known);
        let others = parallel::map(&skies, |b| scan(flat, g, *b, &known));
        let names: Vec<String> = g.signals.iter().map(|s| s.name.clone()).collect();
        let pairs = g.pairs();
        let about = (g.name, names.as_slice(), pairs.as_slice());
        out.push(report(&world, flat, about, &real, &others, |p| {
            let x = g.signals[pairs[p].0].values(flat, pairs[p].1, Bend::None);
            flat.slowly(&world, &flat.logs(&x, &flat.fits(&x)))
        }));
        eprintln!("{:7.1} s  {}", clock.elapsed().as_secs_f64(), g.name);
    }
    write(
        &format!(
            "lags-{}{days}.json",
            later.map_or(String::new(), |g| format!("{g}-"))
        ),
        &json!({"days": days, "years": "2000-2013", "rival": "the finished design of docs/next.md",
            "groups": out}),
    )
}

pub fn run(words: &[&str]) -> Result<()> {
    let days = |s: &str| -> Result<f64> {
        let d: f64 = s.parse()?;
        DAYS.contains(&d)
            .then_some(d)
            .ok_or_else(|| "days are 1, 7 or 30".into())
    };
    match words {
        ["check", d] => check(days(d)?),
        ["least", d] => least(days(d)?, false),
        ["least", d, "field"] => least(days(d)?, true),
        ["planted", d, only @ ..] => planted(days(d)?, only),
        [d] => score(days(d)?, None),
        [d, later] => score(days(d)?, Some(*later)),
        _ => Err("say sky lags <days> [storms or field], check, planted or least <days>".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::signals::Table;
    use crate::trial::tests::small;
    use crate::trial::{forecast, Design, Part};

    /// Independent values for every day from 1985 to the end of the record.
    fn noise(name: &str, delays: Vec<i64>, seed: u64) -> Signal {
        let mut rng = Rng::new(seed);
        let values = (EARLY_RECORD..=END).map(|_| rng.normal()).collect();
        Signal {
            name: name.into(),
            source: Source::Record {
                start: EARLY_RECORD,
                values,
                first: LATE,
                weight: vec![1.; BANDS],
            },
            delays,
        }
    }

    #[test]
    fn sums_over_days_score_as_the_study_does() {
        let part = Part {
            family: Family::Orbit,
            sky: Sky::Real,
            only: Some(2),
        };
        let (world, _) = small(5, 0., 3);
        let flat = Flat::new(&world, Bands::None);
        let s = noise("noise", vec![4], 5);
        let mut rng = Rng::new(6);
        let x = s.values(&flat, 4, Bend::None);
        let width = Family::Orbit.features().len();
        // As the study sees it: one row for each spot, some without a value.
        for holes in [false, true] {
            let mut x = x.clone();
            if holes {
                for v in x.iter_mut().flatten() {
                    if rng.unit() < 0.05 {
                        *v = f64::NAN;
                    }
                }
            }
            let tables = x.iter().zip(&flat.home).map(|(x, home)| Table {
                width,
                values: home.iter().flat_map(|&h| vec![x[h]; width]).collect(),
            });
            let mut sheets = crate::trial::Sheets::default();
            sheets.add(Family::Orbit, Sky::Real, tables.collect());
            let f = forecast(&world, &sheets, &Design::tilt(part));
            let fits = flat.fits(&x);
            for (a, b) in fits.iter().zip(&f.tilts[0]) {
                let (s, t) = (a.scale, b.scales[0]);
                assert_eq!((s.low, s.high), (t.low, t.high));
                assert!((s.fill - t.fill).abs() < 1e-9 && (s.mean - t.mean).abs() < 1e-9);
                assert!((s.spread / t.spread - 1.).abs() < 1e-9);
                assert!((a.beta - b.beta[0]).abs() < 1e-6, "{a:?} {b:?}");
            }
            let want = world.gain(&f.counts, &world.finished());
            let logs = flat.logs(&x, &fits);
            assert!((flat.gain(&logs) - want.gain).abs() < 1e-8);
            assert!((flat.slowly(&world, &logs).gain - want.gain).abs() < 1e-8);
        }
        // Bands of latitude hold the same rows.
        let bands = Flat::new(&world, Bands::Latitude);
        assert!(bands.windows[0].len() > flat.windows[0].len());
        let y = s.values(&bands, 4, Bend::None);
        assert!((bands.alone(&y).gain - flat.alone(&x).gain).abs() < 1e-9);
        // Nothing gained by changing nothing.
        let none: Values = flat.tested().iter().map(|w| vec![0.; w.len()]).collect();
        assert_eq!(flat.gain(&none), 0.);
    }

    #[test]
    fn a_planted_delay_is_found_and_a_moved_record_finds_nothing() {
        let (world, _) = small(6, 0., 8);
        let g = Group {
            name: "days",
            signals: vec![
                noise("one", (0..20).collect(), 1),
                noise("two", (0..20).collect(), 2),
            ],
        };
        let flat = Flat::new(&world, Bands::None);
        let x = g.signals[1].values(&flat, 11, Bend::None);
        let mut rng = Rng::new(4);
        let flat = thin(&flat, &x, 0.3, &mut rng);
        let pairs = g.pairs();
        assert_eq!(pairs.len(), 40);
        let used: Vec<bool> = pairs.iter().map(|p| p.2).collect();
        assert_eq!(used.iter().filter(|u| !**u).count(), 4);
        let none = Known::new();
        let real = scan(&flat, &g, Bend::None, &none);
        let (i, gain) = top(&real.gains, &used);
        assert_eq!((pairs[i].0, pairs[i].1), (1, 11));
        assert!(gain > 0.01, "{gain}");
        // It is picked from the past alone, and worth as much.
        assert!(real.picks.iter().all(|p| p.0 == i), "{:?}", real.picks);
        assert!((real.chosen - gain).abs() < 1e-12);
        let bends: Vec<Bend> = (0..10).map(|_| g.bend(&mut rng)).collect();
        let known = know(&flat, &g, &bends);
        assert!(known.len() <= 400);
        for bend in bends {
            let other = scan(&flat, &g, bend, &known);
            // The fits by offset are those of the moved record itself.
            let again = scan(&flat, &g, bend, &none);
            assert_eq!(other.gains, again.gains);
            assert_eq!(other.picks, again.picks);
            assert!(top(&other.gains, &used).1 < gain / 3.);
            assert!(other.chosen < gain / 3.);
        }
    }

    #[test]
    fn picks_and_fits_see_only_earlier_windows() {
        let (world, _) = small(6, 0., 9);
        let g = Group {
            name: "days",
            signals: vec![noise("one", (2..12).collect(), 1)],
        };
        let flat = Flat::new(&world, Bands::None);
        let old = scan(&flat, &g, Bend::None, &Known::new());
        let mut later = flat.clone();
        for r in later.windows[EARLY + 2..].iter_mut().flatten() {
            r.hit += 3.;
            r.physics *= 5.;
        }
        let new = scan(&later, &g, Bend::None, &Known::new());
        assert_eq!(old.picks[..=2], new.picks[..=2]);
        assert_eq!(old.logs[..=2], new.logs[..=2]);
        assert_ne!(old.picks[3], new.picks[3]);
    }

    #[test]
    fn a_delay_looks_back_and_a_false_record_stays_apart() {
        let s = Signal {
            name: "day".into(),
            source: Source::Record {
                start: EARLY_RECORD,
                values: (EARLY_RECORD..=END).map(|d| d as f64).collect(),
                first: LATE,
                weight: vec![1.],
            },
            delays: vec![],
        };
        assert_eq!(s.at((12_000., 0), 1., 2, Bend::None), 11_998.);
        assert_eq!(s.at((12_000., 0), 7., 60, Bend::None), 11_940.);
        assert_eq!(s.at((12_000., 0), 1., 2, Bend::Days(500)), 12_498.);
        // Around the end, back to the first day of the record.
        assert_eq!(
            s.at((20_780., 0), 1., 2, Bend::Days(400)),
            (LATE + 399) as f64
        );
        assert!(s.at((5_000., 0), 1., 2, Bend::None).is_nan());
        let mut rng = Rng::new(1);
        let lengths = [END - EARLY_RECORD + 1, END - LATE + 1];
        for _ in 0..2000 {
            let n = moved(&mut rng, &lengths);
            for l in lengths {
                let near = n.rem_euclid(l);
                assert!(near >= APART && l - near >= APART);
            }
            let Bend::Speed(k) = speed(&mut rng) else {
                panic!("a speed")
            };
            assert!((0.6..0.9).contains(&k) || (1.1..1.4).contains(&k));
        }
    }

    #[test]
    fn positions_come_from_the_sky() {
        let s = Signals::new(Default::default());
        let (all, g) = (records(&s), positions(&s));
        let at = |name: &str, t: f64, span: f64, delay: i64| {
            let s = g.signals.iter().find(|s| s.name == name).unwrap();
            s.at((t, 0), span, delay, Bend::None)
        };
        let t = 12_345.;
        let km = Instant::at(t - 3. + 0.5).moon.km;
        assert!((at("moon_distance", t, 1., 3) / km - 1.).abs() < 1e-5);
        let q = Query {
            lat: 0.,
            lon: 0.,
            issue: t - 40.,
        };
        let v = s.vector(Family::Planets, Sky::Real, 7., q);
        for (f, want) in Family::Planets.features().iter().zip(v) {
            let got = at(f.name, t, 7., 40);
            assert!((got - want).abs() < 2e-3 * want.abs().max(1.), "{}", f.name);
        }
        // Every false sky of every issue lies inside the tables.
        for k in [0.6, 1.4] {
            for issue in [9_496., 16_071.] {
                for (span, delay) in [(1., 360), (30., 0)] {
                    let v = g.signals[2].at((issue, 0), span, delay, Bend::Speed(k));
                    assert!(v > 1.4e8 && v < 1.6e8);
                }
            }
        }
        // 27-day means end on the same day as the study's.
        assert_eq!(all[1].signals[0].delays[..3], [2, 29, 56]);
        assert_eq!(all[1].signals[0].delays.last(), Some(&3485));
        assert_eq!(all[0].signals.len(), 10);
    }

    #[test]
    fn bands_of_latitude_give_the_tide_of_every_place() {
        let s = Signals::new(Default::default());
        for span in [1., 7.] {
            let swing = Signal {
                name: "swing".into(),
                source: Source::Swing(swings(&s, span, 4 * 1200)),
                delays: vec![],
            };
            let mut rng = Rng::new(3);
            let (mut a, mut b) = (vec![], vec![]);
            for _ in 0..1500 {
                let lat = (2. * rng.unit() - 1.).asin().to_degrees();
                let (lon, issue) = (360. * rng.unit() - 180., 8410. + 1180. * rng.unit());
                let q = Query {
                    lat,
                    lon,
                    issue: issue - 6.,
                };
                a.push(s.vector(Family::Tides, Sky::Real, span, q)[0]);
                let band = (lat.abs() / 2.) as usize;
                b.push(swing.at((issue, band), span, 6, Bend::None));
            }
            let n = a.len() as f64;
            let mean = |v: &[f64]| v.iter().sum::<f64>() / n;
            let (p, q) = (mean(&a), mean(&b));
            let both = |f: &dyn Fn(usize) -> f64| (0..a.len()).map(f).sum::<f64>() / n;
            let r = both(&|i| (a[i] - p) * (b[i] - q))
                / (both(&|i| (a[i] - p).powi(2)) * both(&|i| (b[i] - q).powi(2))).sqrt();
            println!("{span} days: correlation {r:.4}, means {p:.3} and {q:.3}");
            assert!(r > 0.98, "{span} {r}");
        }
    }

    #[test]
    fn storms_fall_on_magnetic_latitudes() {
        // The pole, its opposite, and a place on the magnetic equator.
        assert!((magnetic(POLE) - 90.).abs() < 1e-6);
        assert!((magnetic([-POLE[0], POLE[1] + 180.]) + 90.).abs() < 1e-6);
        assert!(magnetic([0., POLE[1] + 90.]).abs() < 1e-9);
        // Fairbanks lies below the aurora, and Lima near the magnetic equator.
        assert!((magnetic([64.84, -147.72]) - 65.).abs() < 1.5);
        assert!(magnetic([-12.05, -77.04]).abs() < 3.);
        let n = 3000;
        let dst: Vec<f64> = (0..n)
            .map(|d| if d % 100 == 0 { -200. } else { -10. })
            .collect();
        let ap: Vec<f64> = dst.iter().map(|v| -v / 2.).collect();
        let s = Signals::new(crate::series::Series::made(
            9000,
            vec![("dst", dst), ("ap", ap)],
        ));
        let g = storms(&s);
        let at = |k: usize, day: i64, band: usize| {
            g.signals[k].at((day as f64, band), 1., 2, Bend::None)
        };
        // Day 11,000 is a storm. A year holds three or four of them.
        let usual = -10. - 190. * 4. / 365.;
        let storm = -200. - usual;
        assert!((at(0, 11_002, 0) - storm * 5f64.to_radians().cos()).abs() < 1e-9);
        assert!((at(0, 11_002, 8) - storm * 85f64.to_radians().cos()).abs() < 1e-9);
        // A storm begins and ends, so Dst changes on two days.
        let changes = 190. * (1. - 7. / 365.);
        assert!((at(1, 11_002, 0) / 5f64.to_radians().cos() - changes).abs() < 1e-9);
        assert!((at(1, 11_003, 0) / at(1, 11_002, 0) - 1.).abs() < 0.02);
        assert!((at(2, 11_002, 6) + storm / 2.).abs() < 1e-9);
        assert!(at(2, 11_002, 0) < 1e-10);
        // Quiet days are a little below the mean at every latitude.
        assert!(at(0, 11_050, 0) > 0. && at(1, 11_050, 0) < 0.);
    }

    #[test]
    fn maps_of_the_field_are_read_by_epoch_and_box() {
        let day = |y: i64, m: i64, d: i64| crate::dates::civil(y, m, d) as f64;
        assert_eq!(epoch(day(1999, 12, 31)), 19);
        assert_eq!(epoch(day(2000, 1, 1)), 20);
        assert_eq!(epoch(day(2013, 6, 1)), 22);
        assert_eq!(Bands::Boxes.of([-90., -180.]), 0);
        assert_eq!(Bands::Boxes.of([-89.5, 180.]), 0);
        assert_eq!(Bands::Boxes.of([90., 179.9]), 16_199);
        assert_eq!(Bands::Boxes.of([0.5, 0.5]), 45 * 180 + 90);
        // A map whose values name their epoch and box.
        let s = Signal {
            name: "map".into(),
            source: Source::Map(
                (0..EPOCHS)
                    .map(|k| (0..16_200).map(|b| (100_000 * k + b) as f64).collect())
                    .collect(),
            ),
            delays: (-1..5).map(|k| EVERY * k).collect(),
        };
        let b = 45 * 180 + 170;
        let at = |delay: i64, bend: Bend| s.at((day(2003, 1, 1), b), 1., delay, bend);
        assert_eq!(at(0, Bend::None), (2_000_000 + b) as f64);
        assert_eq!(at(20, Bend::None), (1_600_000 + b) as f64);
        assert_eq!(at(-5, Bend::None), (2_100_000 + b) as f64);
        // Turned by 15 boxes, around the date line, and ten years older.
        assert_eq!(at(0, Bend::Globe(15, 2)), (1_800_000 + b + 15 - 180) as f64);
        let g = Group {
            name: "field",
            signals: vec![s],
        };
        let used: Vec<bool> = g.pairs().iter().map(|p| p.2).collect();
        assert_eq!(used, [false, true, true, true, true, true]);
        let mut rng = Rng::new(2);
        for _ in 0..2000 {
            let Bend::Globe(t, o) = g.bend(&mut rng) else {
                panic!("a globe")
            };
            // The first training year, twenty years late, needs two epochs more.
            assert!((15..=165).contains(&t) && 19 - 4 - 2 >= o);
        }
    }

    #[test]
    fn each_box_reads_the_field_of_its_own_place() {
        let (Ok(model), Ok(g)) = (Field::load(), field()) else {
            println!("skipped, no coefficients");
            return;
        };
        let issue = crate::dates::civil(2023, 5, 1) as f64;
        for at in [[-26., -59.], [51., 179.5], [-59.5, -179.9], [0.3, 0.3]] {
            let b = Bands::Boxes.of(at);
            let read = |k: usize, delay: i64| g.signals[k].at((issue, b), 1., delay, Bend::None);
            // The centre of the box is at most a degree away each way.
            let size = |year: i64| {
                let k = ((year - FIRST) / EVERY) as usize;
                crate::field::size(model.at(k, at[0], at[1]))
            };
            assert!((read(0, 0) - size(2020)).abs() < 900., "{at:?}");
            assert!((read(0, 10) - size(2010)).abs() < 900., "{at:?}");
            let change = (size(2020) - size(2015)) / 5.;
            assert!((read(1, 0) - change).abs() < 5., "{at:?}");
            // Drift is never less than the change of size.
            assert!(read(2, 0) >= read(1, 0).abs());
        }
    }

    #[test]
    fn sums_over_epochs_fit_as_every_row_does() {
        let (world, _) = small(5, 0., 3);
        let fast = Flat::new(&world, Bands::Boxes);
        let mut slow = fast.clone();
        slow.slow = None;
        // One value for each epoch and box, as a map gives.
        let map: Vec<Vec<f64>> = {
            let mut rng = Rng::new(8);
            let one = |_| (0..16_200).map(|_| rng.normal()).collect();
            (0..EPOCHS).map(one).collect()
        };
        let s = Signal {
            name: "map".into(),
            source: Source::Map(map),
            delays: vec![0],
        };
        let x = s.values(&fast, 0, Bend::Globe(20, 3));
        let mut rng = Rng::new(9);
        let planted = thin(&fast, &x, 0.3, &mut rng);
        let mut same = planted.clone();
        same.slow = None;
        for (a, b) in [(&fast, &slow), (&planted, &same)] {
            let rows = |f: &Flat| f.slow.as_ref().map(|s| s.0.iter().flatten().count());
            assert!(rows(a).unwrap() <= a.windows.iter().flatten().count());
            assert!(rows(b).is_none());
            let (p, q) = (a.alone(&x), b.alone(&x));
            assert!((p.gain - q.gain).abs() < 1e-9);
            for (f, g) in p.fits.iter().zip(&q.fits) {
                assert!((f.beta - g.beta).abs() < 1e-7);
                assert!((f.likelier - g.likelier).abs() < 1e-6);
            }
        }
        // What was planted is found.
        assert!(planted.alone(&x).gain > fast.alone(&x).gain + 0.01);
        let logs = fast.logs(&x, &fast.fits(&x));
        let whole = fast.slowly(&world, &logs).gain;
        assert!((whole - fast.gain(&logs)).abs() < 1e-9);
    }

    #[test]
    fn shares_and_quantiles_by_hand() {
        assert_eq!(share(2., &[1., 2., 3.]), 0.75);
        assert_eq!(share(9., &[1., 2., 3.]), 0.25);
        let v: Vec<f64> = (1..=100).rev().map(f64::from).collect();
        assert_eq!((quantile(&v, 0.95), quantile(&v, 0.5)), (95., 50.));
        assert_eq!(top(&[1., 5., 3.], &[true, false, true]), (2, 3.));
    }
}
