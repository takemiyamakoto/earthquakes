//! What every arm shares: tables, windows, maps, the physics of a variant at cells
//! and issues, and scores.
//!
//! The fits, scored cells and new cells are those of ../soon, read from its cache
//! and never written there. Whatever depends on when reports were listed is made
//! here, under names that hold a digest of the listing.
use crate::data::{threshold, year, Quake, Result};
use crate::engine::{self, Block, Book, Kernels, Maps, Theta, Vector, LESS};
use crate::features::{smooth, spacing};
use crate::fold::Row;
use crate::gap::{Law, EARLY, WHOLE};
use crate::grid::Grid;
use crate::known::{Listing, Shares};
use crate::learn::{
    features, pace, view, Cellview, Form, Honest, Late, Links, Moment, Pace, Small, Whose, ALONE,
    F, STEADY,
};
use crate::level::Level;
use crate::old::Record;
use crate::reference::{Span, MEMORY};
use crate::sharp::Sharp;
use crate::study::{last, World};
use curved_patches::{parallel, rng::Rng};
use serde::{de::DeserializeOwned, Deserialize, Deserializer, Serialize};
use std::sync::Arc;

/// When the record in data/ starts, and the one behind the maps only ends.
const LATER: i64 = 1990;
/// First window. 1990 and 1991 serve as history only.
const FIRST: i64 = 1992;
/// Windows before 2000 only train.
pub const TESTED: usize = 4;
/// Windows whose cells train forests, starting in 1996.
pub const TRAINED: usize = 2;
const ALL: f64 = 4.75;

/// M4.0 to M4.7 since 1990, from scripts/small.py.
const SMALL: &str = ".cache/soon/small.csv";
/// Where this crate keeps what is slow.
const CACHE: &str = ".cache/late";
/// Read only: ../soon, and what the design in docs/next.md left.
const SOON: &str = ".cache/soon";
const NEXT: &str = ".cache/next";

/// Bump after changing how a step works, so that nothing stale is reused.
const VERSION: u32 = 3;

fn text(name: &str) -> Option<Vec<u8>> {
    [SOON, NEXT].iter().find_map(|folder| {
        let path = crate::data::root().join(folder);
        std::fs::read(path.join(format!("{name}-1.json"))).ok()
    })
}
/// What ../soon or ../next kept under a name.
pub fn given<T: DeserializeOwned>(name: &str) -> Option<T> {
    serde_json::from_slice(&text(name)?).ok()
}
pub fn needed<T: DeserializeOwned>(name: &str) -> T {
    given(name).unwrap_or_else(|| panic!("{name} is not in {SOON} or {NEXT}"))
}
fn aside(name: &str, make: impl FnOnce() -> Vec<u8>) -> Vec<u8> {
    let path = crate::data::root()
        .join(CACHE)
        .join(format!("{name}-{VERSION}"));
    if let Ok(v) = std::fs::read(&path) {
        return v;
    }
    let clock = std::time::Instant::now();
    let bytes = make();
    let seconds = clock.elapsed().as_secs_f64();
    if seconds > 5. {
        eprintln!("          {seconds:6.1} s for {name}");
    }
    let new = path.with_extension(format!("{}.new", std::process::id()));
    std::fs::write(&new, &bytes)
        .and_then(|()| std::fs::rename(&new, &path))
        .unwrap_or_else(|e| panic!("could not keep {name}: {e}"));
    bytes
}
/// Read a slow result from the cache, or make and keep it.
pub fn kept<T: Serialize + DeserializeOwned>(name: &str, make: impl FnOnce() -> T) -> T {
    let text = aside(name, || serde_json::to_vec(&make()).expect("finite values"));
    serde_json::from_slice(&text).expect("a result kept before")
}
/// The same for a long list of numbers, eight bytes each.
pub fn numbers(name: &str, make: impl FnOnce() -> Vec<f64>) -> Vec<f64> {
    let bytes = aside(name, || {
        make().iter().flat_map(|v| v.to_le_bytes()).collect()
    });
    let each = bytes.chunks_exact(8);
    each.map(|b| f64::from_le_bytes(b.try_into().unwrap()))
        .collect()
}

pub fn first_year(b: usize) -> i64 {
    FIRST + 2 * b as i64
}

/// A cell and an issue. Real earthquakes carry an event. The others are drawn
/// from a known mixture and stand for `mass` cell-issues each, so any
/// forecast's expected total is the sum of mass times its count.
#[derive(Clone, Serialize, Deserialize)]
pub struct Spot {
    pub cell: usize,
    pub issue: f64,
    /// Index in the M4.8+ catalog, whatever else may trigger.
    pub event: Option<usize>,
    pub mass: f64,
    /// When that earthquake was listed.
    #[serde(default)]
    pub told: f64,
}

/// What a run reads besides the catalogs.
#[derive(Clone, Default)]
pub struct Given {
    pub listing: Arc<Listing>,
    pub shares: Option<Arc<Shares>>,
    /// Draw the maps from the finished catalog, as ../soon did.
    pub finished: bool,
    /// Round numbers wherever ../soon passed them through a file, to compare with
    /// it to the last digit.
    pub replay: bool,
}
impl Given {
    /// Names everything that depends on the listing alone.
    pub fn tag(&self) -> String {
        self.listing.tag.clone() + if self.finished { " finished maps" } else { "" }
    }
}

pub struct Setup {
    pub grid: Grid,
    /// M4.8 and above, as in docs/next.md.
    pub book: Book,
    /// The same earthquakes for the maps. Events of spots count here.
    pub all: Record,
    /// M4.0 to M4.7, in time order.
    little: Vec<Quake>,
    /// M4.8+ and everything, both after the record of 1973-1989.
    behind: [Record; 2],
    pub starts: Vec<f64>,
    pub ends: Vec<f64>,
    pub maps: Vec<Arc<Maps>>,
    /// Fitted to 1992-1999 by ../soon, for the regional map.
    early: Vector,
    pub given: Given,
}

/// Kernel sums of a count and a value, pooled by cell first.
fn pool(grid: &Grid, km: f64, items: &[(usize, f64, f64)]) -> [Vec<f64>; 2] {
    let mut cells: std::collections::BTreeMap<usize, [f64; 2]> = Default::default();
    for (cell, a, b) in items {
        let c = cells.entry(*cell).or_default();
        c[0] += a;
        c[1] += b;
    }
    let mut out = [vec![0.; grid.len()], vec![0.; grid.len()]];
    for (cell, c) in cells {
        let [lat, lon] = grid.latlon[cell];
        grid.near(lat, lon, 3. * km + grid.km(), |i, d| {
            let w = (-0.5 * (d / km).powi(2)).exp();
            out[0][i] += c[0] * w;
            out[1][i] += c[1] * w;
        });
    }
    out
}

/// A map made to sum to one, with a little spread evenly.
pub fn even(f: Vec<f64>) -> Vec<f64> {
    let total: f64 = f.iter().sum();
    f.iter()
        .map(|v| 0.98 * v / total + 0.02 / f.len() as f64)
        .collect()
}
/// Maps from every earthquake in a record, which ends before the window starts.
fn maps(grid: &Grid, record: &Record) -> Maps {
    let (past, n) = (&record.all[..], record.all.len());
    let cut = threshold(&record.near);
    let lone: Vec<bool> = record.near.iter().map(|v| *v > cut).collect();
    let quiet: Vec<Quake> = past
        .iter()
        .zip(&lone)
        .filter(|p| *p.1)
        .map(|p| p.0.clone())
        .collect();
    let widths = spacing(past, 3, 18., 120.);
    let cells: Vec<usize> = past.iter().map(|e| grid.index(e.lat, e.lon)).collect();
    let mean = |km: f64, prior: f64, value: &dyn Fn(usize) -> f64| -> Vec<f64> {
        let items: Vec<_> = (0..n).map(|i| (cells[i], 1., value(i))).collect();
        let all = items.iter().map(|v| v.2).sum::<f64>() / n as f64;
        let [a, b] = pool(grid, km, &items);
        a.iter()
            .zip(b)
            .map(|(a, b)| (b + prior * all) / (a + prior))
            .collect()
    };
    Maps {
        quiet: [
            crate::sequences::share(grid, past, &lone),
            even(smooth(grid, past, |i| widths[i], |_| 1.)),
            even(smooth(grid, &quiet, |_| 180., |_| 1.)),
            // A variant that wants it puts a sharper map here.
            vec![1. / grid.len() as f64; grid.len()],
        ],
        depth: mean(60., 0.5, &|i| (past[i].depth.max(0.) + 10.).ln()),
        cluster: mean(100., 2., &|i| f64::from(u8::from(!lone[i]))),
        region: vec![0.; grid.len()],
    }
}

impl Setup {
    /// Windows from 1992 whose start is no later than `until`.
    pub fn new(until: i64, given: Given) -> Result<Self> {
        let w = World::new()?;
        let years: Vec<i64> = (FIRST..=until).step_by(2).collect();
        let starts: Vec<f64> = years.iter().map(|&y| year(y)).collect();
        let ends = years.iter().map(|&y| year(y + 2).min(last())).collect();
        let little = crate::data::read(SMALL)?;
        let before = crate::data::read(crate::old::FILE)?;
        if before.last().is_none_or(|e| e.time >= year(LATER)) {
            return Err("the old record must end before the later one starts".into());
        }
        let lacks = given.listing.lacks(&w.all) + given.listing.lacks(&little);
        if lacks > 0 {
            eprintln!("{lacks} reports have no time of listing and count as listed at once");
        }
        let end = starts[starts.len() - 1];
        let behind = [ALL, 3.95].map(|floor| {
            let mut all = before.clone();
            all.extend(
                merged(&w.all, &little, floor)
                    .into_iter()
                    .filter(|e| e.time < end),
            );
            let name = format!("proximity-1973-{floor}-{}", all.len());
            let near = self::given(&name).unwrap_or_else(|| {
                kept(&name, || {
                    let mut v = crate::sharp::isolation(&all);
                    v[0] = f64::MAX;
                    v
                })
            });
            let told = given.listing.all(&all);
            Record {
                all,
                near,
                told,
                since: year(LATER),
            }
        });
        let all = Record {
            told: given.listing.all(&w.all),
            all: w.all,
            near: w.near,
            since: f64::NEG_INFINITY,
        };
        Self::from((w.grid, all, little, behind), (starts, ends), given, true)
    }
    /// The same from tables that lack every report listed at a time or later.
    /// With `finished`, maps of every window read all that is left.
    pub fn cut(&self, time: f64, finished: bool) -> Result<Self> {
        let given = Given {
            finished: finished || self.given.finished,
            ..self.given.clone()
        };
        let mut little = self.little.clone();
        little.retain(|e| self.given.listing.of(e) < time);
        let n = self.starts.partition_point(|s| *s < time);
        let tables = (
            Grid::new(crate::places::BANDS),
            self.all.known(time),
            little,
            [0, 1].map(|k| self.behind[k].known(time)),
        );
        let windows = (self.starts[..n].to_vec(), self.ends[..n].to_vec());
        Self::from(tables, windows, given, false)
    }
    fn from(
        (grid, all, little, behind): (Grid, Record, Vec<Quake>, [Record; 2]),
        (starts, ends): (Vec<f64>, Vec<f64>),
        given: Given,
        keep: bool,
    ) -> Result<Self> {
        let until = first_year(starts.len() - 1);
        let (x, soon): (Vec<f64>, Vec<Vec<f64>>) =
            needed(&format!("regions-{}-false", until.max(2012)));
        let mut out = Self {
            book: listed(&all.all, &given.listing, &ends, |e, t| {
                Book::new(&grid, e, t)
            }),
            maps: vec![],
            early: std::array::from_fn(|i| x[i]),
            grid,
            all,
            little,
            behind,
            starts,
            ends,
            given,
        };
        let found = parallel::map(&out.starts, |&s| maps(&out.grid, &out.known(&out.all, s)));
        out.maps = found.into_iter().map(Arc::new).collect();
        let make = || out.regions();
        let regions = if out.given.listing.tag.is_empty() || out.given.finished {
            soon
        } else if keep {
            kept(&format!("regions-{until}, {}", out.given.tag()), make)
        } else {
            // As a file gives them back, so that the last digit agrees too.
            let all = make().into_iter();
            all.map(|m| m.into_iter().map(stored).collect()).collect()
        };
        for (m, region) in out.maps.iter_mut().zip(regions) {
            Arc::get_mut(m).ok_or("a map is still in use")?.region = region;
        }
        Ok(out)
    }
    /// What the maps of a window that starts at a time may read.
    fn known(&self, record: &Record, start: f64) -> Record {
        if !self.given.finished {
            return record.known(start);
        }
        let mut all = record.clone();
        all.told = all.all.iter().map(|e| e.time).collect();
        all.known(start)
    }
    /// Where earthquakes have had more or fewer aftershocks than their size
    /// explains, as a log ratio shrunk toward zero where little happened, for the
    /// start of each window. One early model attributes them.
    pub fn regions(&self) -> Vec<Vec<f64>> {
        const KM: f64 = 200.;
        const PRIOR: f64 = 10.;
        let t = Theta::new(&self.early);
        let blocks = self.blocks(&self.book, &self.maps, 1., ALL);
        let every: Vec<&Block> = blocks.iter().collect();
        let end = every.last().map_or(0, |b| b.parents().end);
        let k = Kernels::new(&self.book, &t, 0..end);
        let links = Links::new(&self.book, &t, &k, &every, Honest::default());
        parallel::map(&self.starts, |&start| {
            let n = self.book.before(start);
            let born = links.born(&self.book, &k, 0..n, f64::NEG_INFINITY, start);
            let items: Vec<(usize, f64, f64)> = (0..n)
                .filter(|&i| self.book.told[i] < start)
                .map(|i| {
                    let e = &self.book.events[i];
                    let gone = engine::left(t.decay(e.mag), start - e.time);
                    let due = t.own(e.mag, [0.; 4]) * (1. - gone);
                    (self.book.cells[i], due, born[i].iter().sum())
                })
                .collect();
            let sum = |of: &dyn Fn(&(usize, f64, f64)) -> f64| items.iter().map(of).sum::<f64>();
            let ratio = sum(&|v| v.2) / sum(&|v| v.1);
            let [due, born] = pool(&self.grid, KM, &items);
            due.iter()
                .zip(born)
                .map(|(d, b)| ((b / ratio + PRIOR) / (d + PRIOR)).ln())
                .collect()
        })
    }
    pub fn blocks(&self, book: &Book, maps: &[Arc<Maps>], days: f64, smallest: f64) -> Vec<Block> {
        let ids: Vec<usize> = (0..self.starts.len()).collect();
        parallel::map(&ids, |&i| {
            let span = Span::new(self.starts[i], self.ends[i], days);
            Block::new(book, maps[i].clone(), span, smallest)
        })
    }
    /// The maps of a variant: with a fourth background from small earthquakes and
    /// the old record behind all four, if it wants them.
    pub fn maps_for(&self, v: &Variant) -> Vec<Arc<Maps>> {
        let Some(how) = v.sharp else {
            return self.maps.clone();
        };
        let windows: Vec<(&f64, &Arc<Maps>)> = self.starts.iter().zip(&self.maps).collect();
        parallel::map(&windows, |&(&start, base)| {
            let [large, every] = [0, 1].map(|k| self.known(&self.behind[k], start));
            Arc::new(crate::old::maps(
                &self.grid,
                base,
                [&large, &every],
                how,
                start,
            ))
        })
    }
    /// The merged catalog that a variant reads, if it reads small earthquakes.
    pub fn merged(&self, v: &Variant, shares: Option<Arc<Shares>>) -> Option<Book> {
        (v.least < ALL).then(|| {
            let all = merged(&self.all.all, &self.little, v.least);
            listed(&all, &self.given.listing, &self.ends, |e, told| {
                Book::small(&self.grid, e, told, v.fade, v.law, shares)
            })
        })
    }
    /// Share of the M5+ of a forecast still to be listed at a time after it. They
    /// struck half a forecast before its end, on average.
    pub fn waiting(&self, shares: &Shares, s: &Spot, days: f64, time: f64) -> f64 {
        let [lat, lon] = self.grid.latlon[s.cell];
        shares.waiting(shares.region(lat, lon), time - s.issue - days / 2.)
    }
    /// The scored cells of ../soon: every earthquake, then six drawn cells for each.
    pub fn spots(&self, days: f64, until: i64) -> Vec<Vec<Spot>> {
        let mut spots: Vec<Vec<Spot>> = needed(&format!("spots-{days}-{until}"));
        for s in spots.iter_mut().flatten() {
            s.told = s.event.map_or(0., |i| self.all.told[i]);
        }
        spots
    }
}
/// Earthquakes with their times of listing. No window learns of those listed when
/// the last one has ended.
fn listed<T>(
    all: &[Quake],
    listing: &Listing,
    ends: &[f64],
    then: impl FnOnce(Vec<Quake>, Vec<f64>) -> T,
) -> T {
    let end = ends[ends.len() - 1];
    let each = all.iter().map(|e| (e.clone(), listing.of(e)));
    let late = |v: &(Quake, f64)| v.1 > v.0.time && v.1 >= end;
    let (events, told) = each.filter(|v| !late(v)).unzip();
    then(events, told)
}
/// Every earthquake from `least` up, in time order.
fn merged(large: &[Quake], little: &[Quake], least: f64) -> Vec<Quake> {
    let mut all = large.to_vec();
    all.extend(little.iter().filter(|e| e.mag >= least).cloned());
    all.sort_by(|a, b| a.time.total_cmp(&b.time));
    all
}

/// One version of the physics-based part. Fits come from ../soon.
#[derive(Clone, Debug, PartialEq)]
pub struct Variant {
    pub name: &'static str,
    pub smallest: f64,
    /// Smallest earthquake in the book. Below M4.8 it is the merged catalog.
    pub least: f64,
    /// Days for which earthquakes below M4.8 are remembered.
    pub fade: f64,
    pub honest: Honest,
    /// Smallest earthquake in a fourth background map (sharp.rs), if any.
    pub sharp: Option<Sharp>,
    /// How the record thins after a large earthquake (gap.rs).
    pub law: Law,
    /// Recent records that sequences learn from, beyond their totals.
    pub form: Form,
}
/// The physics of the design in docs/next.md.
pub const LEAN: Variant = Variant {
    name: "lean",
    smallest: ALL,
    least: ALL,
    fade: MEMORY,
    honest: Honest {
        gaps: false,
        record: false,
    },
    sharp: None,
    law: WHOLE,
    form: ALONE,
};
/// The two halves of the design in docs/soon.md. The first also learns from the
/// event's own past month, then from the past week of its sequence.
pub const HALVES: [Variant; 2] = [
    Variant {
        name: "m40 old quiet recent weigh",
        form: Form {
            small: Small::Weigh,
            late: [
                Some(Late {
                    whose: Whose::Own,
                    days: 30.,
                    shape: 0.01,
                    small: Small::Weigh,
                }),
                Some(Late {
                    whose: Whose::Clan,
                    days: 7.,
                    shape: 1.,
                    small: Small::Weigh,
                }),
            ],
        },
        ..HALF
    },
    HALF,
];
const HALF: Variant = Variant {
    name: "m40 old quiet",
    smallest: 3.95,
    least: 3.95,
    fade: 1095.,
    honest: Honest {
        gaps: true,
        record: true,
    },
    sharp: Some(Sharp {
        floor: 3.95,
        broad: 150.,
        kth: 2,
    }),
    law: EARLY,
    form: ALONE,
};

/// A variant's counts and features for the spots of one window.
#[derive(Serialize, Deserialize)]
pub struct Seen {
    /// Fewer than `engine::P` in files that `next` left.
    pub x: Vec<f64>,
    #[serde(deserialize_with = "padded")]
    pub pace: Option<Pace>,
    pub count: Vec<f64>,
    pub features: Vec<Vec<f64>>,
}
impl Seen {
    /// The fits. What older files lack is off.
    pub fn vector(&self) -> Vector {
        vector(&self.x)
    }
    /// What ../soon or ../next kept for the spots of a window.
    pub fn given(name: &str, days: f64, b: usize, spots: &[Vec<Spot>]) -> Self {
        needed(&format!(
            "{name}-{days}-{}-{}",
            first_year(b),
            spots[b].len()
        ))
    }
    /// Its fits and pace as they were before the file rounded their last digit.
    pub fn exact(name: &str, days: f64, b: usize, spots: &[Vec<Spot>]) -> (Vector, Pace) {
        let name = format!("{name}-{days}-{}-{}", first_year(b), spots[b].len());
        let text = text(&name).unwrap_or_else(|| panic!("{name} is missing"));
        let text = String::from_utf8_lossy(&text);
        let list = |key: &str| -> Vec<f64> {
            let after = text.split_once(&format!("\"{key}\":[")).map_or("", |v| v.1);
            let all = after.split(']').next().unwrap_or("").split(',');
            all.filter_map(|v| v.parse().ok()).collect()
        };
        let [x, pace] = ["x", "pace"].map(list);
        let mut out = STEADY;
        out.iter_mut().zip(pace).for_each(|(a, b)| *a = b);
        (vector(&x), out)
    }
}
fn vector(x: &[f64]) -> Vector {
    std::array::from_fn(|i| x.get(i).copied().unwrap_or(if i < 18 { 0. } else { -40. }))
}
/// A number as a file of ../soon gives it back. Its reader may miss the last digit.
pub fn stored(v: f64) -> f64 {
    let text = serde_json::to_string(&v).expect("a finite value");
    serde_json::from_str(&text).expect("a number")
}
/// Older files hold a shorter pace. What they lack plays no part there.
fn padded<'a, D: Deserializer<'a>>(d: D) -> std::result::Result<Option<Pace>, D::Error> {
    let old: Option<Vec<f64>> = Deserialize::deserialize(d)?;
    Ok(old.map(|v| {
        let mut out = STEADY;
        out.iter_mut().zip(&v).for_each(|(a, b)| *a = *b);
        out
    }))
}

/// Physics fitted before one window, ready to look at that window and earlier
/// ones.
pub struct Sight<'a> {
    set: &'a Setup,
    book: &'a Book,
    blocks: &'a [Block],
    v: &'a Variant,
    t: Theta,
    k: Kernels,
    links: Links,
}
impl<'a> Sight<'a> {
    pub fn new(
        set: &'a Setup,
        book: &'a Book,
        blocks: &'a [Block],
        v: &'a Variant,
        x: &Vector,
    ) -> Self {
        assert!(x[16] == 0. && x[17] == 0., "see Block::new");
        let t = Theta::new(x);
        let every: Vec<&Block> = blocks.iter().collect();
        let end = every.last().map_or(0, |b| b.parents().end);
        let k = Kernels::new(book, &t, 0..end);
        // Nothing learns before its time: links are read up to each issue.
        let links = Links::new(book, &t, &k, &every, v.honest);
        Self {
            set,
            book,
            blocks,
            v,
            t,
            k,
            links,
        }
    }
    /// Look at cells and issues of window `b`, and hand each view to `then`
    /// with its position. Works issue by issue, because what an earthquake has
    /// shown by then is the same for every cell.
    fn each<R: Send>(
        &self,
        b: usize,
        at: &[(usize, f64)],
        then: impl Fn(usize, &Moment, Cellview) -> R + Sync,
    ) -> Vec<R> {
        let (book, block, q) = (self.book, &self.blocks[b], &self.links.powers[b]);
        let mut order: Vec<usize> = (0..at.len()).collect();
        order.sort_by(|&i, &j| at[i].1.total_cmp(&at[j].1).then(i.cmp(&j)));
        let groups: Vec<&[usize]> = order.chunk_by(|&i, &j| at[i].1 == at[j].1).collect();
        let found = parallel::map(&groups, |group| {
            let (t, k, l) = (&self.t, &self.k, &self.links);
            let m = Moment::new((book, k), block, q, l, &self.v.form, at[group[0]].1);
            // Zones are learned by every variant kept here.
            let see = |cell| view(book, t, k, block, l, &m, true, cell);
            let one = |&i: &usize| (i, then(i, &m, see(at[i].0)));
            group.iter().map(one).collect::<Vec<_>>()
        });
        let mut found: Vec<(usize, R)> = found.into_iter().flatten().collect();
        found.sort_by_key(|v| v.0);
        found.into_iter().map(|v| v.1).collect()
    }
    /// Expected count and features at cells and issues of window `b`.
    pub fn read(&self, b: usize, at: &[(usize, f64)], x: &Pace) -> Vec<(f64, [f64; F])> {
        let (book, grid) = (self.book, &self.set.grid);
        let (block, q) = (&self.blocks[b], &self.links.powers[b]);
        self.each(b, at, |i, m, c| {
            let l = &self.links;
            let f = features(book, grid, &self.k, block, q, l, m, &c, Some(x), at[i].0);
            (c.count(Some(x)), f)
        })
    }
    /// The pace learned from the three windows before `b`, from what had been
    /// listed when it starts. Then no more is expected than should be listed.
    pub fn learn(&self, b: usize, spots: &[Vec<Spot>]) -> Pace {
        let start = self.set.starts[b];
        let views: Vec<_> = (b.saturating_sub(3)..b)
            .flat_map(|p| {
                let of: Vec<&Spot> = spots[p].iter().filter(|s| s.told < start).collect();
                let at: Vec<(usize, f64)> = of.iter().map(|s| (s.cell, s.issue)).collect();
                let late = |s: &Spot| match &self.book.shares {
                    Some(shares) => self.set.waiting(shares, s, self.blocks[p].span.days, start),
                    None => 0.,
                };
                self.each(p, &at, |i, _, c| {
                    let s = of[i];
                    (c, s.event.is_some(), s.mass * (1. - late(s)))
                })
            })
            .collect();
        pace(&views, &self.v.form, true, self.v.smallest.min(LESS))
    }
}
pub fn places(spots: &[Spot]) -> Vec<(usize, f64)> {
    spots.iter().map(|s| (s.cell, s.issue)).collect()
}

/// Gain in log score per event of counts `a` over counts `b`, for windows in
/// step with `spots`. Ranges resample areas 1,100 km across by quarter. Each
/// holds its earthquakes and the difference in expected counts.
pub fn gain(grid: &Grid, spots: &[&[Spot]], a: &[&[f64]], b: &[&[f64]]) -> (usize, f64, [f64; 2]) {
    let wide = Grid::new(18);
    let mut sums: std::collections::BTreeMap<usize, [f64; 2]> = Default::default();
    for ((spots, a), b) in spots.iter().zip(a).zip(b) {
        for ((s, a), b) in spots.iter().zip(*a).zip(*b) {
            let [lat, lon] = grid.latlon[s.cell];
            let v = sums
                .entry(wide.index(lat, lon) + 10_000 * (s.issue / 91.3125) as usize)
                .or_default();
            if s.event.is_some() {
                v[0] += (a / b).ln();
                v[1] += 1.;
            } else {
                v[0] -= s.mass * (a - b);
            }
        }
    }
    let blocks: Vec<[f64; 2]> = sums.into_values().collect();
    let n: f64 = blocks.iter().map(|b| b[1]).sum();
    let mean = blocks.iter().map(|b| b[0]).sum::<f64>() / n;
    let mut rng = Rng::new(3);
    let mut found: Vec<f64> = (0..2000)
        .map(|_| {
            let (mut g, mut m) = (0., 0.);
            for _ in 0..blocks.len() {
                let b = blocks[rng.below(blocks.len())];
                g += b[0];
                m += b[1];
            }
            g / m
        })
        .collect();
    found.sort_by(f64::total_cmp);
    (n as usize, mean, [found[50], found[1949]])
}

pub fn rows(spots: &[Spot], count: &[f64], features: &[Vec<f64>]) -> Vec<Row> {
    spots
        .iter()
        .zip(count)
        .zip(features)
        .map(|((s, c), x)| Row {
            x: x.clone(),
            hit: f64::from(u8::from(s.event.is_some())),
            mass: s.mass * c,
        })
        .collect()
}

pub const LEVEL: Level = Level {
    days: 365.,
    prior: 300.,
};
