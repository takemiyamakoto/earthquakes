//! Rolling trials of sky signals against the finished design in ../next.
//!
//! Rows, the physics counts, the 20 known features and the forests to beat are
//! read from .cache/next, where `next dev` and `next final` leave them, and are
//! never written. docs/sky.md sets the rules that this file follows.
use crate::data::{root, Result};
use crate::fold::Row;
use crate::gain::Gain;
use crate::grid::Grid;
use crate::level::{correct, Level};
use crate::places::BANDS;
use crate::signals::{Family, Query, Signals, Sky, Table};
use crate::tilt::{usual, Data, Tilt};
use crate::trees::Grove;
use curved_patches::parallel;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// First window in the files, first window with features, first scored window.
const FIRST: i64 = 1992;
pub const TRAINED: i64 = 1996;
pub const TESTED: i64 = 2000;
/// Windows that only train.
pub const EARLY: usize = ((TESTED - TRAINED) / 2) as usize;
pub const KNOWN: usize = 20;
/// The level correction of the finished design.
pub const LEVEL: Level = Level {
    days: 365.,
    prior: 300.,
    region: None,
};
/// Bump after changing how a signal is computed or a forest is fitted, so that
/// nothing stale is reused.
const VERSION: u32 = 1;

/// A cell and an issue, as ../next keeps them. Real earthquakes carry an event.
/// The others are drawn cells that stand for `mass` cell-issues each.
#[derive(Clone, Debug, Deserialize)]
pub struct Spot {
    pub cell: usize,
    pub issue: f64,
    pub event: Option<usize>,
    pub mass: f64,
    /// Count under the live ETAS.
    pub live: f64,
    #[allow(dead_code)]
    pub folded: f64,
}

#[derive(Deserialize)]
struct Seen {
    count: Vec<f64>,
    features: Vec<[f64; KNOWN]>,
}

/// Which years a command may open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// 2000-2013, where every choice is made.
    Dev,
    /// Everything through 2026. Only `sky final` uses it.
    Final,
}
impl Stage {
    /// The last window that this stage may open.
    pub fn last(self) -> i64 {
        match self {
            Self::Dev => 2012,
            Self::Final => 2026,
        }
    }
}

enum File {
    Spots,
    Physics(i64, usize),
    Forests(i64, usize),
}

/// **The only function that names a file with earthquakes of a window.** It
/// refuses every window that a stage may not open.
fn name(stage: Stage, days: f64, file: &File) -> std::result::Result<String, String> {
    if let File::Physics(start, _) | File::Forests(start, _) = file {
        if *start > stage.last() {
            return Err(format!("the window from {start} is closed to {stage:?}"));
        }
    }
    Ok(match file {
        File::Spots => format!("spots-{days}-{}-1.json", stage.last()),
        File::Physics(start, n) => format!("lean-{days}-{start}-{n}-1.json"),
        File::Forests(start, n) => {
            format!("four forests, 20 features-lean-{days}-{start}-{n}-1.json")
        }
    })
}
fn read<T: DeserializeOwned>(stage: Stage, days: f64, file: File) -> Result<T> {
    let path = root().join(".cache/next").join(name(stage, days, &file)?);
    let bytes =
        std::fs::read(&path).map_err(|e| format!("{}: {e}. Run `next` first", path.display()))?;
    Ok(serde_json::from_slice(&bytes)?)
}

/// Two years of rows.
#[derive(Clone, Default)]
pub struct Window {
    pub start: i64,
    pub spots: Vec<Spot>,
    /// Counts of the physics.
    pub physics: Vec<f64>,
    pub known: Vec<[f64; KNOWN]>,
    /// The same counts after the four forests, before the level correction.
    /// Empty before 2000.
    pub forest: Vec<f64>,
}
impl Window {
    /// Expected events under the physics that row `i` stands for.
    pub fn mass(&self, i: usize) -> f64 {
        self.spots[i].mass * self.physics[i]
    }
    pub fn hit(&self, i: usize) -> f64 {
        f64::from(u8::from(self.spots[i].event.is_some()))
    }
}

pub struct World {
    pub days: f64,
    pub grid: Arc<Grid>,
    /// Windows from 1996.
    pub windows: Vec<Window>,
}

/// One list of counts for each scored window.
pub type Counts = Vec<Vec<f64>>;
pub fn refs(c: &Counts) -> Vec<&[f64]> {
    c.iter().map(Vec::as_slice).collect()
}

impl World {
    pub fn open(stage: Stage, days: f64) -> Result<Self> {
        let spots: Vec<Vec<Spot>> = read(stage, days, File::Spots)?;
        let starts: Vec<i64> = (FIRST..).step_by(2).take(spots.len()).collect();
        if starts.last() != Some(&stage.last()) {
            return Err("the file does not hold the windows it should".into());
        }
        let mut windows = vec![];
        for (start, spots) in starts.into_iter().zip(spots) {
            let (from, to) = (crate::data::year(start), crate::data::year(start + 2));
            if spots.iter().any(|s| !(from..to).contains(&s.issue)) {
                return Err(format!("a row lies outside the window from {start}").into());
            }
            if start < TRAINED {
                continue;
            }
            let n = spots.len();
            let seen: Seen = read(stage, days, File::Physics(start, n))?;
            let forest: Vec<f64> = if start < TESTED {
                vec![]
            } else {
                read(stage, days, File::Forests(start, n))?
            };
            if seen.count.len() != n || seen.features.len() != n {
                return Err(format!("the window from {start} is out of step").into());
            }
            windows.push(Window {
                start,
                spots,
                physics: seen.count,
                known: seen.features,
                forest,
            });
        }
        Ok(Self {
            days,
            grid: Arc::new(Grid::new(BANDS)),
            windows,
        })
    }
    pub fn tested(&self) -> Vec<&[Spot]> {
        let scored = self.windows[EARLY..].iter();
        scored.map(|w| w.spots.as_slice()).collect()
    }
    pub fn forests(&self) -> Counts {
        let scored = self.windows[EARLY..].iter();
        scored.map(|w| w.forest.clone()).collect()
    }
    pub fn live(&self) -> Counts {
        let of = |w: &Window| w.spots.iter().map(|s| s.live).collect();
        self.windows[EARLY..].iter().map(of).collect()
    }
    /// The level correction, learned from the counts themselves.
    pub fn level(&self, counts: &Counts) -> Counts {
        correct(&self.grid, &self.tested(), counts, self.days, LEVEL)
    }
    /// The design to beat.
    pub fn finished(&self) -> Counts {
        self.level(&self.forests())
    }
    pub fn gain(&self, a: &Counts, b: &Counts) -> Gain {
        Gain::new(&self.grid, &self.tested(), &refs(a), &refs(b))
    }
    /// Gain in each scored window, without a range.
    pub fn by_window(&self, a: &Counts, b: &Counts) -> Vec<f64> {
        let tested = self.tested();
        (0..tested.len())
            .map(|i| {
                let (mut sum, mut n) = (0., 0.);
                for ((s, a), b) in tested[i].iter().zip(&a[i]).zip(&b[i]) {
                    if s.event.is_some() {
                        sum += (a / b).ln();
                        n += 1.;
                    } else {
                        sum -= s.mass * (a - b);
                    }
                }
                sum / n
            })
            .collect()
    }
}

/// FNV-1a over words, to name a cache file by everything that went into it.
#[derive(Clone, Copy)]
pub struct Stamp(u64);
impl Stamp {
    pub fn new() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
    pub fn add(&mut self, word: u64) {
        self.0 = (self.0 ^ word).wrapping_mul(0x0100_0000_01b3);
        self.0 ^= self.0 >> 29;
    }
}

pub fn folder() -> PathBuf {
    root().join(".cache/sky")
}

/// Read numbers from a file in .cache/sky, or make and keep them. Written aside
/// first, so that no other run reads half a file.
fn kept(name: &str, len: usize, make: impl FnOnce() -> Vec<f64>) -> Vec<f64> {
    let path = folder().join(format!("{name}-{VERSION}.bin"));
    if let Ok(b) = std::fs::read(&path) {
        if b.len() == 8 * len {
            let word = |b: &[u8]| f64::from_le_bytes(b.try_into().expect("eight bytes"));
            return b.chunks_exact(8).map(word).collect();
        }
    }
    let out = make();
    let bytes: Vec<u8> = out.iter().flat_map(|v| v.to_le_bytes()).collect();
    let aside = path.with_extension(std::process::id().to_string());
    if std::fs::create_dir_all(folder())
        .and_then(|()| std::fs::write(&aside, bytes))
        .and_then(|()| std::fs::rename(&aside, &path))
        .is_err()
    {
        eprintln!("could not keep {}", path.display());
    }
    out
}

/// Signals for every row, for each family and sky asked for.
#[derive(Default)]
pub struct Sheets(BTreeMap<(usize, usize), Vec<Table>>);

fn place(family: Family, sky: Sky) -> (usize, usize) {
    let at = |v: Option<usize>| v.expect("a known family and sky");
    (
        at(Family::ALL.iter().position(|f| *f == family)),
        at(Sky::ALL.iter().position(|s| *s == sky)),
    )
}
/// The full record, or nothing: without sunspots and Dst this is another study.
pub fn signals() -> Result<Signals> {
    let s = Signals::load()?;
    let absent = s.record().absent();
    if absent.is_empty() {
        Ok(s)
    } else {
        Err(format!(
            "the record has no {}. Run scripts/sky.py for the full table",
            absent.join(" and no ")
        )
        .into())
    }
}

impl Sheets {
    pub fn new(world: &World, wanted: &[(Family, Sky)]) -> Result<Self> {
        let signals = signals()?;
        let source = signals.record().source().ok_or("a record without a file")?;
        let mut record = Stamp::new();
        for b in std::fs::read(source)? {
            record.add(u64::from(b));
        }
        let queries: Vec<Vec<Query>> = world
            .windows
            .iter()
            .map(|w| {
                w.spots
                    .iter()
                    .map(|s| {
                        let [lat, lon] = world.grid.latlon[s.cell];
                        Query {
                            lat,
                            lon,
                            issue: s.issue,
                        }
                    })
                    .collect()
            })
            .collect();
        let mut out = Self::default();
        for &(family, sky) in wanted {
            let width = family.features().len();
            let tables = world.windows.iter().zip(&queries).map(|(w, q)| {
                let mut stamp = record;
                for s in &w.spots {
                    stamp.add(s.cell as u64);
                    stamp.add(s.issue.to_bits());
                }
                let label = sky.label(family).replace(' ', "-");
                let name = format!(
                    "signals-{}-{label}-{}-{}-{}-{:016x}",
                    family.name(),
                    world.days,
                    w.start,
                    q.len(),
                    stamp.0
                );
                let values = kept(&name, width * q.len(), || {
                    signals.batch(family, sky, world.days, q).values
                });
                Table { width, values }
            });
            out.0.insert(place(family, sky), tables.collect());
        }
        Ok(out)
    }
    pub fn add(&mut self, family: Family, sky: Sky, tables: Vec<Table>) {
        self.0.insert(place(family, sky), tables);
    }
    /// One table for each window from 1996.
    pub fn of(&self, family: Family, sky: Sky) -> &[Table] {
        &self.0[&place(family, sky)]
    }
}

/// A family's signals, or one of them, under one sky.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Part {
    pub family: Family,
    pub sky: Sky,
    pub only: Option<usize>,
}
impl Part {
    pub fn whole(family: Family, sky: Sky) -> Self {
        Self {
            family,
            sky,
            only: None,
        }
    }
    fn columns(self) -> std::ops::Range<usize> {
        match self.only {
            Some(k) => k..k + 1,
            None => 0..self.family.features().len(),
        }
    }
    pub fn names(self) -> Vec<&'static str> {
        let f = self.family.features();
        self.columns().map(|k| f[k].name).collect()
    }
    fn about(self) -> String {
        let names = self.names().join(", ");
        format!(
            "{} ({names}), {}",
            self.family.name(),
            self.sky.label(self.family)
        )
    }
}

/// A forecast made of the finished design's parts and signals of the sky.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Design {
    /// Forests fitted again with these signals beside the 20 known features, and
    /// how far their seed lies from the finished design's. Without this, the
    /// finished design's own forests.
    pub grove: Option<(Vec<Part>, u64)>,
    pub tilts: Vec<Part>,
}
impl Design {
    pub fn tilt(part: Part) -> Self {
        Self {
            grove: None,
            tilts: vec![part],
        }
    }
    pub fn forests(parts: Vec<Part>, seed: u64) -> Self {
        Self {
            grove: Some((parts, seed)),
            tilts: vec![],
        }
    }
    pub fn about(&self) -> String {
        let list = |p: &[Part]| p.iter().map(|p| p.about()).collect::<Vec<_>>().join("; ");
        let base = match &self.grove {
            None => "the finished design's forest counts".into(),
            Some((p, seed)) => format!(
                "physics counts times exp of four forests on 20 known features{}{}, \
                 same windows and settings, seed {}+b",
                if p.is_empty() { "" } else { " and " },
                list(p),
                100 + seed
            ),
        };
        let tilts = if self.tilts.is_empty() {
            String::new()
        } else {
            format!(", times exp(beta.z) of {}", list(&self.tilts))
        };
        format!("{base}{tilts}, then the level correction")
    }
    fn parts(&self) -> impl Iterator<Item = &Part> {
        self.grove.iter().flat_map(|g| &g.0).chain(&self.tilts)
    }
}

/// Fit one tilt to every window before `b`.
pub fn tilt(world: &World, sheets: &Sheets, part: Part, b: usize) -> Tilt {
    let tables = sheets.of(part.family, part.sky);
    let mut data = Data {
        width: part.columns().len(),
        ..Default::default()
    };
    for (w, t) in world.windows[..b].iter().zip(tables) {
        for i in 0..w.spots.len() {
            data.x.extend(&t.row(i)[part.columns()]);
            data.hit.push(w.hit(i));
            data.mass.push(w.mass(i));
        }
    }
    Tilt::fit(&data)
}

/// Rows for a grove that forecasts window `b`: the known features, then signals,
/// with the mean of the windows before `b` where a signal has no value.
fn rows(world: &World, sheets: &Sheets, parts: &[Part], b: usize) -> Vec<Vec<Row>> {
    let columns: Vec<(&[Table], usize)> = parts
        .iter()
        .flat_map(|p| {
            let t = sheets.of(p.family, p.sky);
            p.columns().map(move |k| (t, k))
        })
        .collect();
    let past = || world.windows[..b].iter().enumerate();
    let fill: Vec<f64> =
        columns
            .iter()
            .map(|(t, k)| {
                usual(past().flat_map(|(w, v)| {
                    (0..v.spots.len()).map(move |i| (t[w].row(i)[*k], v.mass(i)))
                }))
            })
            .collect();
    world.windows[..=b]
        .iter()
        .enumerate()
        .map(|(at, w)| {
            (0..w.spots.len())
                .map(|i| {
                    let more = columns.iter().zip(&fill).map(|((t, k), fill)| {
                        let v = t[at].row(i)[*k];
                        if v.is_nan() {
                            *fill
                        } else {
                            v
                        }
                    });
                    Row {
                        x: w.known[i].iter().copied().chain(more).collect(),
                        hit: w.hit(i),
                        mass: w.mass(i),
                    }
                })
                .collect()
        })
        .collect()
}

/// What `Fitted::new` in ../next does for its trees, with a seed further on.
/// `rows` starts at the 1996 window and ends with the one to forecast.
fn grow(rows: &[Vec<Row>], seed: u64) -> Vec<f64> {
    let b = rows.len() - 1;
    let train: Vec<&Row> = rows[..b - 1].iter().flatten().collect();
    let check: Vec<&Row> = rows[b - 1].iter().collect();
    let columns: Vec<usize> = (0..rows[0][0].x.len()).collect();
    let grove = Grove::fit(&train, &check, &columns, 100 + b as u64 + seed, 4);
    rows[b].iter().map(|r| grove.log(&r.x)).collect()
}

/// Logs of the factors that forests put on window `b`, kept on disk under a name
/// that depends on every number that went in.
fn grove(world: &World, sheets: &Sheets, parts: &[Part], seed: u64, b: usize) -> Vec<f64> {
    let rows = rows(world, sheets, parts, b);
    let mut stamp = Stamp::new();
    stamp.add(seed);
    for r in rows.iter().flatten() {
        r.x.iter().for_each(|v| stamp.add(v.to_bits()));
        stamp.add(r.hit.to_bits());
        stamp.add(r.mass.to_bits());
    }
    let label: Vec<&str> = parts.iter().map(|p| p.family.name()).collect();
    let start = world.windows[b].start;
    let name = format!(
        "forests-{}-{}-{start}-{:016x}",
        if label.is_empty() {
            "known".into()
        } else {
            label.join("+")
        },
        world.days,
        stamp.0
    );
    kept(&name, rows[b].len(), || {
        let clock = std::time::Instant::now();
        let out = grow(&rows, seed);
        let n: usize = rows.iter().map(Vec::len).sum();
        let took = clock.elapsed().as_secs_f64();
        eprintln!("    {took:6.1} s  {name}, {n} rows");
        out
    })
}

pub struct Forecast {
    /// With the level correction.
    pub counts: Counts,
    /// For each tilt, one fit for every scored window.
    pub tilts: Vec<Vec<Tilt>>,
}

/// Fit every forest that some designs need, all at once, largest first.
pub fn warm(world: &World, sheets: &Sheets, designs: &[Design]) {
    let mut jobs: Vec<(usize, &Design)> = (EARLY..world.windows.len())
        .flat_map(|b| designs.iter().map(move |d| (b, d)))
        .filter(|j| j.1.grove.is_some())
        .collect();
    jobs.reverse();
    parallel::map(&jobs, |(b, d)| {
        if let Some((parts, seed)) = &d.grove {
            grove(world, sheets, parts, *seed, *b);
        }
    });
}

/// Counts before the level correction, and each tilt's fits.
fn build(world: &World, sheets: &Sheets, design: &Design) -> (Counts, Vec<Vec<Tilt>>) {
    let ids: Vec<usize> = (EARLY..world.windows.len()).collect();
    let found = parallel::map(&ids, |&b| {
        let w = &world.windows[b];
        let base: Vec<f64> = match &design.grove {
            None => w.forest.clone(),
            Some((parts, seed)) => {
                let logs = grove(world, sheets, parts, *seed, b);
                w.physics
                    .iter()
                    .zip(logs)
                    .map(|(c, l)| c * l.exp())
                    .collect()
            }
        };
        let tilts: Vec<Tilt> = design
            .tilts
            .iter()
            .map(|p| tilt(world, sheets, *p, b))
            .collect();
        let counts: Vec<f64> = base
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let logs = design.tilts.iter().zip(&tilts).map(|(p, t)| {
                    let row = sheets.of(p.family, p.sky)[b].row(i);
                    t.log(&row[p.columns()])
                });
                c * logs.sum::<f64>().exp()
            })
            .collect();
        (counts, tilts)
    });
    let (raw, fits): (Counts, Vec<Vec<Tilt>>) = found.into_iter().unzip();
    let by_tilt = |k: usize| fits.iter().map(|f| f[k].clone()).collect();
    (raw, (0..design.tilts.len()).map(by_tilt).collect())
}

/// Counts of a design before the level correction.
pub fn raw(world: &World, sheets: &Sheets, design: &Design) -> Counts {
    build(world, sheets, design).0
}

pub fn forecast(world: &World, sheets: &Sheets, design: &Design) -> Forecast {
    let (raw, tilts) = build(world, sheets, design);
    Forecast {
        counts: world.level(&raw),
        tilts,
    }
}

/// Coefficients of one tilt before one scored window.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Fit {
    pub start: i64,
    pub signals: Vec<String>,
    pub level: f64,
    pub beta: Vec<f64>,
    pub error: Vec<f64>,
}

/// One design scored against another.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Outcome {
    /// Such as `tides`, `tides/range_excess` or `seed +1000`.
    pub idea: String,
    pub way: String,
    /// `real`, `speed 0.70`, `moved 5 y` or `none`.
    pub sky: String,
    pub about: String,
    pub score: Gain,
    pub by_window: Vec<f64>,
    pub tilts: Vec<Fit>,
}

pub fn outcome(
    world: &World,
    sheets: &Sheets,
    (idea, sky): (&str, &str),
    design: &Design,
    rival: &Counts,
) -> Outcome {
    let f = forecast(world, sheets, design);
    let tilts = design.tilts.iter().zip(&f.tilts).flat_map(|(p, fits)| {
        fits.iter().zip(&world.windows[EARLY..]).map(|(t, w)| Fit {
            start: w.start,
            signals: p.names().iter().map(|n| n.to_string()).collect(),
            level: t.level,
            beta: t.beta.clone(),
            error: t.error.clone(),
        })
    });
    Outcome {
        idea: idea.into(),
        way: match (&design.grove, design.tilts.len()) {
            (None, _) => "tilt",
            (Some(_), 0) => "forests",
            _ => "both",
        }
        .into(),
        sky: sky.into(),
        about: design.about(),
        score: world.gain(&f.counts, rival),
        by_window: world.by_window(&f.counts, rival),
        tilts: tilts.collect(),
    }
}

/// A family entered one way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Idea {
    pub family: Family,
    pub trees: bool,
}
impl Idea {
    pub fn all() -> Vec<Self> {
        [false, true]
            .into_iter()
            .flat_map(|trees| Family::ALL.map(|family| Self { family, trees }))
            .collect()
    }
    pub fn way(self) -> &'static str {
        if self.trees {
            "forests"
        } else {
            "tilt"
        }
    }
    /// Such as `tides:tilt`.
    pub fn named(s: &str) -> Result<Self> {
        let (f, way) = s.split_once(':').unwrap_or((s, ""));
        let family = Family::named(f).ok_or_else(|| format!("no family named {f}"))?;
        match way {
            "tilt" => Ok(Self {
                family,
                trees: false,
            }),
            "forests" => Ok(Self {
                family,
                trees: true,
            }),
            _ => Err(format!("{s}: say {f}:tilt or {f}:forests").into()),
        }
    }
}
/// Several ideas as one forecast. Forest families share one grove, and tilts
/// multiply what it gives. Each idea comes with its own sky.
pub fn combine(ideas: &[(Idea, Sky)]) -> Design {
    let of = |trees: bool| -> Vec<Part> {
        let some = ideas.iter().filter(|i| i.0.trees == trees);
        some.map(|(i, sky)| Part::whole(i.family, *sky)).collect()
    };
    let grove = of(true);
    Design {
        grove: (!grove.is_empty()).then_some((grove, 0)),
        tilts: of(false),
    }
}

pub fn write(name: &str, value: &impl Serialize) -> Result<()> {
    let path = root().join("research/sky/results").join(name);
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
    std::fs::write(&path, serde_json::to_string_pretty(value)? + "\n")?;
    println!("wrote {}", path.display());
    Ok(())
}

/// Every signal of a design that `sheets` must hold.
pub fn wanted(designs: &[Design]) -> Vec<(Family, Sky)> {
    let mut out: Vec<(Family, Sky)> = vec![];
    for p in designs.iter().flat_map(Design::parts) {
        if !out.contains(&(p.family, p.sky)) {
            out.push((p.family, p.sky));
        }
    }
    out
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use curved_patches::rng::Rng;

    #[test]
    fn held_back_windows_cannot_be_named_before_the_end() {
        for days in [1., 7., 30.] {
            for start in (1992..2040).step_by(2) {
                for file in [File::Physics(start, 9), File::Forests(start, 9)] {
                    assert_eq!(name(Stage::Dev, days, &file).is_ok(), start <= 2012);
                    assert_eq!(name(Stage::Final, days, &file).is_ok(), start <= 2026);
                }
            }
            let spots = name(Stage::Dev, days, &File::Spots).unwrap();
            assert_eq!(spots, format!("spots-{days}-2012-1.json"));
        }
        assert!(read::<Seen>(Stage::Dev, 1., File::Physics(2014, 23240)).is_err());
        assert!(read::<Vec<f64>>(Stage::Dev, 1., File::Forests(2014, 23240)).is_err());
        assert_eq!(
            name(Stage::Dev, 7., &File::Forests(2000, 19866)).unwrap(),
            "four forests, 20 features-lean-7-2000-19866-1.json"
        );
        // Nothing else in this crate names a file of ../next.
        for (file, text) in [
            ("gain.rs", include_str!("gain.rs")),
            ("lag.rs", include_str!("lag.rs")),
            ("main.rs", include_str!("main.rs")),
            ("phase.rs", include_str!("phase.rs")),
            ("planted.rs", include_str!("planted.rs")),
            ("study.rs", include_str!("study.rs")),
        ] {
            assert!(!text.contains("cache/next"), "{file}");
            // Only `sky final` opens the later years.
            let count = text.matches("Stage::Final").count();
            assert_eq!(count, usize::from(file == "study.rs"), "{file}");
        }
    }

    /// Windows of random rows whose events follow a tilt of one known feature and
    /// of one signal, and tables of that signal's family.
    pub fn small(windows: usize, truth: f64, seed: u64) -> (World, Sheets) {
        let mut rng = Rng::new(seed);
        let grid = Grid::new(30);
        let width = Family::Orbit.features().len();
        let (mut out, mut tables) = (vec![], vec![]);
        for w in 0..windows {
            let start = TRAINED + 2 * w as i64;
            let first = crate::data::year(start);
            let mut now = Window {
                start,
                ..Default::default()
            };
            let mut values = vec![];
            for _ in 0..3000 {
                let known: [f64; KNOWN] = std::array::from_fn(|_| rng.normal());
                let sky: Vec<f64> = (0..width).map(|_| rng.normal()).collect();
                let (cell, issue) = (rng.below(grid.len()), first + rng.below(730) as f64);
                let count = 0.01 * (0.3 * rng.normal()).exp();
                let rate = (0.4 * known[0] + truth * sky[2] - 0.08).exp();
                // Each drawn row stands for about half an event.
                let mass = 0.5 / count;
                let event = (rng.unit() < 0.5 * rate).then_some(7);
                for (event, mass) in [(event, 0.), (None, mass)] {
                    if event.is_none() && mass == 0. {
                        continue;
                    }
                    now.spots.push(Spot {
                        cell,
                        issue,
                        event,
                        mass,
                        live: count,
                        folded: count,
                    });
                    now.known.push(known);
                    now.physics.push(count);
                    values.extend(&sky);
                }
            }
            now.forest = now.physics.clone();
            out.push(now);
            tables.push(Table { width, values });
        }
        let world = World {
            days: 1.,
            grid: Arc::new(grid),
            windows: out,
        };
        let mut sheets = Sheets::default();
        sheets.add(Family::Orbit, Sky::Real, tables);
        (world, sheets)
    }

    #[test]
    fn fits_see_only_earlier_windows() {
        let part = Part::whole(Family::Orbit, Sky::Real);
        let (world, sheets) = small(5, 0.2, 1);
        let b = 3;
        let fit = tilt(&world, &sheets, part, b);
        let old = rows(&world, &sheets, &[part], b);
        let logs = grow(&old, 0);
        assert!((fit.beta[2] - 0.2).abs() < 0.08, "{fit:?}");
        // Spoil the scored window's outcomes, and everything in the next one.
        let (mut later, mut tables) = small(5, 0.2, 1);
        for w in b..5 {
            for s in &mut later.windows[w].spots {
                s.event = if s.event.is_some() { None } else { Some(1) };
                s.mass *= 7.;
            }
        }
        let mut t = tables.of(Family::Orbit, Sky::Real).to_vec();
        t[4].values.fill(1e9);
        // A missing value in the scored window takes the mean of earlier ones.
        t[b].values[2] = f64::NAN;
        tables.add(Family::Orbit, Sky::Real, t);
        let again = tilt(&later, &tables, part, b);
        assert_eq!(fit.beta, again.beta);
        assert_eq!(fit.scales, again.scales);
        let new = rows(&later, &tables, &[part], b);
        assert_eq!(new.len(), b + 1);
        assert_eq!(new[b][0].x[KNOWN + 2], fit.scales[2].fill);
        // Same trees, so the same answers for every row but the changed one.
        assert_eq!(logs[1..], grow(&new, 0)[1..]);
    }

    #[test]
    fn a_design_is_built_as_the_rules_say() {
        let (world, sheets) = small(5, 0.25, 2);
        let part = Part::whole(Family::Orbit, Sky::Real);
        let one = Part {
            only: Some(2),
            ..part
        };
        let f = forecast(&world, &sheets, &Design::tilt(one));
        // By hand for the last window: forests, times the tilt, then the level.
        let raw: Counts = (EARLY..5)
            .map(|b| {
                let t = tilt(&world, &sheets, one, b);
                let w = &world.windows[b];
                (0..w.spots.len())
                    .map(|i| {
                        let v = sheets.of(Family::Orbit, Sky::Real)[b].row(i)[2];
                        w.forest[i] * (t.beta[0] * t.scales[0].of(v)).exp()
                    })
                    .collect()
            })
            .collect();
        let hand = world.level(&raw);
        for (a, b) in f.counts.iter().flatten().zip(hand.iter().flatten()) {
            assert!((a / b - 1.).abs() < 1e-12);
        }
        // A real signal is worth about half its squared size.
        let g = world.gain(&f.counts, &world.finished());
        println!("{}", g.show());
        assert!(g.gain > 0.015 && g.gain < 0.05);
        assert!(
            (world
                .by_window(&f.counts, &world.finished())
                .iter()
                .sum::<f64>()
                / 3.
                - g.gain)
                .abs()
                < 0.002
        );
        let ideas = [
            (Idea::named("tides:forests").unwrap(), Sky::Real),
            (Idea::named("sun:tilt").unwrap(), Sky::Placebo(1)),
            (Idea::named("orbit:forests").unwrap(), Sky::Placebo(1)),
        ];
        let d = combine(&ideas);
        let (parts, seed) = d.grove.clone().unwrap();
        assert_eq!((parts.len(), seed, d.tilts.len()), (2, 0, 1));
        assert_eq!(wanted(&[d]).len(), 3);
        assert!(Idea::named("tides").is_err() && Idea::named("moon:tilt").is_err());
        assert_eq!(Idea::all().len(), 12);
    }
}
