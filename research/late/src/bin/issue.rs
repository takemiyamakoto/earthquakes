//! Issues the forecasts of this study for every cell of the Earth, for its test on
//! 2027.
//!
//! `issue <soon folder> <next folder> <shares.json> <ledger.json> <replace> <start>
//! <end> <events.csv> <out folder> [arms]` reads the forecasts that ../soon and
//! ../next saved and fits nothing. One forecast a day looks a day ahead. Dates are
//! midnight UTC.
//!
//! The events file holds every report of M4.0+ from `replace` on, with the time USGS
//! first listed it. It takes the place of all frozen rows from that moment on.
//! Earlier rows count as listed when they struck. An issue reads only what was listed
//! before it. No depth is read, and a file that carries one is refused.
//!
//! - `unchanged`: the design in docs/soon.md on those reports.
//! - `aware`: the same with offspring still to be listed taken out of those due
//!   (known.rs), here and in the level.
//! - `large`: the design in docs/next.md, which reads M4.8+ only.
//! - `complete`: `unchanged` if every report were listed as it struck.
//!
//! The physics, features, forests and level are the locked ones of ../late, read by
//! path. What they keep private is written again here: the maps of earlier windows,
//! which are those of ../soon/src/trial.rs.
#[allow(dead_code)]
#[path = "../../../atlas/src/choice.rs"]
mod choice;
#[allow(dead_code)]
#[path = "../../../atlas/src/data.rs"]
mod data;
#[allow(dead_code)]
#[path = "../engine.rs"]
mod engine;
#[allow(dead_code)]
#[path = "../../../atlas/src/etas.rs"]
mod etas;
#[allow(dead_code)]
#[path = "../../../atlas/src/features.rs"]
mod features;
#[allow(dead_code)]
#[path = "../../../outlook/src/fold.rs"]
mod fold;
#[allow(dead_code)]
#[path = "../gap.rs"]
mod gap;
#[allow(dead_code)]
#[path = "../../../atlas/src/geo.rs"]
mod geo;
#[allow(dead_code)]
#[path = "../../../../model/src/geometry.rs"]
mod geometry;
#[allow(dead_code)]
#[path = "../../../atlas/src/grid.rs"]
mod grid;
#[allow(dead_code)]
#[path = "../known.rs"]
mod known;
#[allow(dead_code)]
#[path = "../learn.rs"]
mod learn;
#[allow(dead_code)]
#[path = "../level.rs"]
mod level;
#[allow(dead_code)]
#[path = "../old.rs"]
mod old;
#[allow(dead_code)]
#[path = "../../../atlas/src/places.rs"]
mod places;
#[allow(dead_code)]
#[path = "../../../outlook/src/publish.rs"]
mod publish;
#[allow(dead_code)]
#[path = "../../../outlook/src/reference.rs"]
mod reference;
#[allow(dead_code)]
#[path = "../../../atlas/src/score.rs"]
mod score;
#[allow(dead_code)]
#[path = "../../../atlas/src/sequences.rs"]
mod sequences;
#[allow(dead_code)]
#[path = "../sharp.rs"]
mod sharp;
#[allow(dead_code)]
#[path = "../../../outlook/src/space.rs"]
mod space;
#[allow(dead_code)]
#[path = "../../../outlook/src/study.rs"]
mod study;
#[allow(dead_code)]
#[path = "../trees.rs"]
mod trees;
#[allow(dead_code)]
#[path = "../trial.rs"]
mod trial;
#[allow(dead_code)]
#[path = "../../../atlas/src/world.rs"]
mod world;

use curved_patches::parallel;
use data::{threshold, timestamp, year, Quake, Result};
use engine::{left, Block, Book, Kernels, Maps, Theta, Vector, LESS};
use features::{smooth, spacing};
use gap::Loud;
use grid::Grid;
use known::Shares;
use learn::{features as look, view, Form, Honest, Links, Moment, Pace, STEADY};
use level::{Factors, Waiting};
use old::Record;
use reference::{Span, M0};
use serde::de::{DeserializeOwned, IgnoredAny, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::Arc;
use trees::Grove;
use trial::{even, Spot, Variant, HALVES, LEAN, LEVEL};

/// The row type expected by the original hierarchy code in model/src.
#[derive(Clone)]
pub struct Event {
    pub point: [f64; 3],
    #[allow(dead_code)]
    pub depth: f64,
}

const USAGE: &str =
    "usage: issue <soon folder> <next folder> <shares.json> <ledger.json> <replace> \
    <start> <end> <events.csv> <out folder> [aware|unchanged|large|complete ...]";
const ARMS: [&str; 4] = ["aware", "unchanged", "large", "complete"];
/// Length of a forecast.
const DAYS: f64 = 1.;
/// Smallest earthquake of the table in data/, as rounded.
const ALL: f64 = 4.75;
/// When the record in data/ starts, and the one behind the maps only ends.
const LATER: i64 = 1990;

/// A forest as ../soon and ../next saved it. A node is a column, the last bin of its
/// first child, the place of that child and a value.
#[derive(Deserialize)]
struct Forest {
    columns: Vec<usize>,
    edges: Vec<Vec<f64>>,
    bias: f64,
    trees: Vec<Vec<(usize, u8, usize, f64)>>,
}
/// The same forests as the locked code holds them.
fn grove(forests: &[Forest]) -> Grove {
    let mut out = vec![forests.len() as f64];
    for f in forests {
        out.push(f.columns.len() as f64);
        out.extend(f.columns.iter().map(|c| *c as f64));
        for e in &f.edges {
            out.push(e.len() as f64);
            out.extend(e);
        }
        out.extend([f.bias, f.trees.len() as f64]);
        for t in &f.trees {
            out.push(t.len() as f64);
            for &(column, cut, child, value) in t {
                out.extend([column as f64, f64::from(cut), child as f64, value]);
            }
        }
    }
    Grove::from_numbers(&out)
}

/// What this program reads of a forecast saved by `soon freeze`.
#[derive(Deserialize)]
struct Soon {
    days: f64,
    /// Data before this time shaped it, in days since 1970.
    through: f64,
    /// Starts of the two-year windows before it.
    windows: Vec<f64>,
    /// Fitted to 1992-1999, for the regional maps of those windows.
    early: Vector,
    parts: Vec<Half>,
}
#[derive(Deserialize)]
struct Half {
    variant: String,
    x: Vector,
    pace: Pace,
    forests: Forests,
}
#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Forests {
    /// Sets of forests, each of which gives a count. The counts are averaged.
    Own(Vec<Vec<Forest>>),
}
/// And of one saved by `next freeze`.
#[derive(Deserialize)]
struct Next {
    days: f64,
    through: f64,
    windows: Vec<f64>,
    x: [f64; 14],
    pace: [f64; 5],
    grove: Vec<Forest>,
}

/// One part of an arm. Its forests give counts that are averaged.
struct Part {
    form: Form,
    pace: Pace,
    sets: Vec<Grove>,
}

/// What one arm reads: a version of the physics, its fits and its parts.
struct Design {
    v: Variant,
    x: Vector,
    parts: Vec<Part>,
}
impl Design {
    fn soon(f: Soon) -> Result<Self> {
        let x = f.parts.first().ok_or("a forecast without parts")?.x;
        let same = f.parts.iter().zip(&HALVES);
        if f.parts.len() != HALVES.len() || !same.clone().all(|(p, v)| p.variant == v.name) {
            return Err("not the two halves of the design in docs/soon.md".into());
        }
        if f.parts.iter().any(|p| p.x != x) {
            return Err("both halves must share their fits".into());
        }
        let part = |(p, v): (&Half, &Variant)| {
            let Forests::Own(sets) = &p.forests;
            Part {
                form: v.form,
                pace: p.pace,
                sets: sets.iter().map(|s| grove(s)).collect(),
            }
        };
        Self {
            parts: same.map(part).collect(),
            v: HALVES[0].clone(),
            x,
        }
        .checked()
    }
    /// What the shorter lists of ../next lack is off.
    fn next(f: &Next) -> Result<Self> {
        let off = |i: usize| if i < 18 { 0. } else { -40. };
        let mut pace = STEADY;
        pace[..f.pace.len()].copy_from_slice(&f.pace);
        Self {
            v: LEAN,
            x: std::array::from_fn(|i| f.x.get(i).copied().unwrap_or_else(|| off(i))),
            parts: vec![Part {
                form: LEAN.form,
                pace,
                sets: vec![grove(&f.grove)],
            }],
        }
        .checked()
    }
    /// The locked physics leaves these two out.
    fn checked(self) -> Result<Self> {
        if self.x[16] != 0. || self.x[17] != 0. {
            return Err("a fit that uses the local record or gaps, see engine.rs".into());
        }
        Ok(self)
    }
}

/// An earthquake and when it was listed.
type Report = (Quake, f64);

/// The reports of an events file.
fn later(from: impl Read) -> Result<Vec<Report>> {
    let mut reader = csv::Reader::from_reader(from);
    let head = reader.headers()?.clone();
    if head.iter().any(|h| h.trim().eq_ignore_ascii_case("depth")) {
        return Err("events must not carry depth".into());
    }
    let mut at = [0; 6];
    let names = ["id", "time", "latitude", "longitude", "mag", "listed"];
    for (at, name) in at.iter_mut().zip(names) {
        let found = head.iter().position(|h| h == name);
        *at = found.ok_or_else(|| format!("the events have no column {name}"))?;
    }
    let mut out: Vec<Report> = vec![];
    let mut ids = HashSet::new();
    for row in reader.records() {
        let row = row?;
        let [id, time, lat, lon, mag, listed] = at.map(|k| &row[k]);
        let when = |s: &str| timestamp(s).ok_or_else(|| format!("{id}: bad time {s}"));
        let number = |s: &str| {
            let v = s.parse::<f64>().ok().filter(|v| v.is_finite());
            v.ok_or_else(|| format!("{id}: bad number {s}"))
        };
        let (time, told) = (when(time)?, when(listed)?);
        let (lat, lon, mag) = (number(lat)?, number(lon)?, number(mag)?);
        if told < time {
            return Err(format!("{id} was listed before it struck").into());
        }
        if out.last().is_some_and(|l| l.0.time > time) {
            return Err(format!("{id} is not in time order").into());
        }
        if !ids.insert(id.to_string()) {
            return Err(format!("{id} comes twice").into());
        }
        // Nothing here has a depth, so that anything touching it would show.
        let e = Quake {
            id: id.into(),
            time,
            lat,
            lon,
            depth: f64::NAN,
            mag,
            unit: geo::unit(lat, lon),
            at: [f64::NAN; 3],
        };
        out.push((e, told));
    }
    Ok(out)
}

/// Frozen rows of M4.8+ and of M4.0 to M4.7 before `from`, then the new reports, by
/// the rule of ../soon/src/frozen.rs: a magnitude of 4.75 to 4.79 is in neither. A
/// frozen row whose report now has a time in the new ones gives way to it.
fn replaced(old: [Vec<Quake>; 2], new: Vec<Report>, from: f64) -> Result<[Vec<Report>; 2]> {
    if let Some((e, _)) = new.first().filter(|r| r.0.time < from) {
        return Err(format!("{} struck before the replaced time", e.id).into());
    }
    let again: HashSet<&str> = new.iter().map(|r| r.0.id.as_str()).collect();
    let kept = |e: &Quake| e.time < from && !again.contains(e.id.as_str());
    let prompt = |e: Quake| (e.clone(), e.time);
    let mut out: [Vec<Report>; 2] =
        old.map(|all| all.into_iter().filter(kept).map(prompt).collect());
    for r in new {
        if r.0.mag >= 4.8 {
            out[0].push(r);
        } else if (4. ..LESS).contains(&r.0.mag) {
            out[1].push(r);
        }
    }
    Ok(out)
}
/// Two tables as one in time order.
fn merged([a, b]: [&[Report]; 2]) -> Vec<Report> {
    let mut all = [a, b].concat();
    all.sort_by(|a, b| a.0.time.total_cmp(&b.0.time));
    all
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

/// Maps from earthquakes of M4.8+ with their log proximities, as in ../next. A
/// fourth background is flat and the regional map is zero.
fn plain(grid: &Grid, past: &[Quake], near: &[f64]) -> Maps {
    let (n, cut) = (past.len(), threshold(near));
    let lone: Vec<bool> = near.iter().map(|v| *v > cut).collect();
    let both = past.iter().zip(&lone);
    let quiet: Vec<Quake> = both.filter(|p| *p.1).map(|p| p.0.clone()).collect();
    let widths = spacing(past, 3, 18., 120.);
    let cells: Vec<usize> = past.iter().map(|e| grid.index(e.lat, e.lon)).collect();
    let mean = |km: f64, prior: f64, value: &dyn Fn(usize) -> f64| -> Vec<f64> {
        let items: Vec<_> = (0..n).map(|i| (cells[i], 1., value(i))).collect();
        let all = items.iter().map(|v| v.2).sum::<f64>() / n as f64;
        let [a, b] = pool(grid, km, &items);
        let each = a.iter().zip(b);
        each.map(|(a, b)| (b + prior * all) / (a + prior)).collect()
    };
    Maps {
        quiet: [
            sequences::share(grid, past, &lone),
            even(smooth(grid, past, |i| widths[i], |_| 1.)),
            even(smooth(grid, &quiet, |_| 180., |_| 1.)),
            vec![1. / grid.len() as f64; grid.len()],
        ],
        depth: mean(60., 0.5, &|i| (past[i].depth.max(0.) + 10.).ln()),
        cluster: mean(100., 2., &|i| f64::from(u8::from(!lone[i]))),
        region: vec![0.; grid.len()],
    }
}

/// Where earthquakes have had more or fewer aftershocks than their size explains,
/// for the start of each window, as in ../soon.
fn regions(
    grid: &Grid,
    past: &[Quake],
    maps: &[Maps],
    windows: &[f64],
    x: &Vector,
) -> Vec<Vec<f64>> {
    const KM: f64 = 200.;
    const PRIOR: f64 = 10.;
    let book = Book::new(grid, past.to_vec(), past.iter().map(|e| e.time).collect());
    let ids: Vec<usize> = (0..windows.len()).collect();
    let blocks = parallel::map(&ids, |&i| {
        let end = windows.get(i + 1).unwrap_or(&windows[i]);
        let span = Span::new(windows[i], *end, 1.);
        Block::new(&book, Arc::new(maps[i].clone()), span, ALL)
    });
    let every: Vec<&Block> = blocks.iter().collect();
    let t = Theta::new(x);
    let k = Kernels::new(&book, &t, 0..past.len());
    let links = Links::new(&book, &t, &k, &every, Honest::default());
    parallel::map(windows, |&start| {
        let n = book.before(start);
        let born = links.born(&book, &k, 0..n, f64::NEG_INFINITY, start);
        let one = |i: usize| {
            let e = &book.events[i];
            let due = t.own(e.mag, [0.; 4]) * (1. - left(t.decay(e.mag), start - e.time));
            (book.cells[i], due, born[i].iter().sum())
        };
        let items: Vec<(usize, f64, f64)> = (0..n).map(one).collect();
        let sum = |of: &dyn Fn(&(usize, f64, f64)) -> f64| items.iter().map(of).sum::<f64>();
        let ratio = sum(&|v| v.2) / sum(&|v| v.1);
        let [due, born] = pool(grid, KM, &items);
        let each = due.iter().zip(born);
        each.map(|(d, b)| ((b / ratio + PRIOR) / (d + PRIOR)).ln())
            .collect()
    })
}

/// Maps of the windows before a forecast. They say how earlier earthquakes were
/// shared out among those that may have triggered them.
struct Behind {
    next: Vec<Arc<Maps>>,
    soon: Vec<Arc<Maps>>,
}
impl Behind {
    /// From M4.8+ and smaller ones before the last window, and M4.8+ of 1973-1989.
    fn new(
        grid: &Grid,
        [large, small, old]: [&[Quake]; 3],
        windows: &[f64],
        early: &Vector,
    ) -> Self {
        let near = sharp::isolation(large);
        let base = parallel::map(windows, |start| {
            let n = large.partition_point(|e| e.time < *start);
            plain(grid, &large[..n], &near[..n])
        });
        let region = regions(grid, large, &base, windows, early);
        let record = |more: &[Quake]| {
            let mut all = [large, more].concat();
            all.sort_by(|a, b| a.time.total_cmp(&b.time));
            let all = [old, &all].concat();
            let mut near = sharp::isolation(&all);
            near[0] = f64::MAX;
            Record {
                told: all.iter().map(|e| e.time).collect(),
                all,
                near,
                since: year(LATER),
            }
        };
        let (large, every) = (record(&[]), record(small));
        let how = HALVES[0].sharp.expect("a map from small earthquakes");
        let ids: Vec<usize> = (0..windows.len()).collect();
        let soon = parallel::map(&ids, |&i| {
            let base = Maps {
                region: region[i].clone(),
                ..base[i].clone()
            };
            Arc::new(old::maps(grid, &base, [&large, &every], how, windows[i]))
        });
        Self {
            next: base.into_iter().map(Arc::new).collect(),
            soon,
        }
    }
}

/// Maps that a forecast was saved with, as 32-bit numbers one after another: its
/// backgrounds, typical depth, clustering and regional productivity.
fn unpack(bytes: &[u8], cells: usize, quiet: usize) -> Result<Maps> {
    if bytes.len() != (quiet + 3) * 4 * cells {
        return Err("the maps do not match the grid".into());
    }
    let mut all = bytes.chunks_exact(4 * cells).map(|m| -> Vec<f64> {
        let v = m.chunks_exact(4);
        v.map(|b| f64::from(f32::from_le_bytes([b[0], b[1], b[2], b[3]])))
            .collect()
    });
    let mut next = || all.next().expect("a map");
    let flat = || vec![1. / cells as f64; cells];
    let quiet = std::array::from_fn(|k| if k < quiet { next() } else { flat() });
    Ok(Maps {
        quiet,
        depth: next(),
        cluster: next(),
        region: next(),
    })
}

/// Issues at a time. What every earthquake has shown by each is kept.
const TOGETHER: usize = 24;
/// Cells at a time.
const STEP: usize = 250;

/// The physics of a design on a book, ready to look at any cell and issue.
struct Sight<'a> {
    book: &'a Book,
    grid: &'a Grid,
    t: &'a Theta,
    k: &'a Kernels,
    b: &'a Block,
    links: Links,
}
impl Sight<'_> {
    /// Counts of the average of all parts with their forests, by issue and cell.
    fn read(&self, parts: &[Part], issues: &[f64]) -> Vec<Vec<f64>> {
        let (book, t, k, b, links) = (self.book, self.t, self.k, self.b, &self.links);
        let q = links.powers.last().expect("a window");
        let shown = parallel::map(issues, |&issue| -> Vec<Moment> {
            let one = |p: &Part| Moment::new((book, k), b, q, links, &p.form, issue);
            parts.iter().map(one).collect()
        });
        let n = self.grid.len();
        let jobs: Vec<(usize, usize)> = (0..issues.len())
            .flat_map(|i| (0..n).step_by(STEP).map(move |a| (i, a)))
            .collect();
        let found = parallel::map(&jobs, |&(i, a)| {
            let cells = a..(a + STEP).min(n);
            let mut sum = vec![0.; cells.len()];
            for (p, m) in parts.iter().zip(&shown[i]) {
                let one = |cell: usize| {
                    // Zones are learned by every variant kept here.
                    let c = view(book, t, k, b, links, m, true, cell);
                    let pace = Some(&p.pace);
                    let x = look(book, self.grid, k, b, q, links, m, &c, pace, cell);
                    (c.count(pace), x.to_vec())
                };
                let (counts, x): (Vec<f64>, Vec<Vec<f64>>) = cells.clone().map(one).unzip();
                let logs: Vec<Vec<f64>> = p.sets.iter().map(|g| g.logs(&x)).collect();
                for (j, (sum, count)) in sum.iter_mut().zip(counts).enumerate() {
                    let up = logs.iter().map(|l| l[j].exp()).sum::<f64>();
                    *sum += count * (up / logs.len() as f64);
                }
            }
            sum.iter()
                .map(|v| v / parts.len() as f64)
                .collect::<Vec<_>>()
        });
        let mut out: Vec<Vec<f64>> = issues.iter().map(|_| Vec::with_capacity(n)).collect();
        for ((i, _), chunk) in jobs.iter().zip(found) {
            out[*i].extend(chunk);
        }
        out
    }
}

/// What finished forecasts of an arm expected in each region, before the level.
#[derive(Clone, Default, Serialize, Deserialize)]
struct Past {
    /// When each ended, in days since 1970.
    ends: Vec<f64>,
    expected: Vec<Vec<f64>>,
}
/// The past of every arm.
#[derive(Serialize, Deserialize)]
struct Ledger {
    regions: Vec<String>,
    arms: std::collections::BTreeMap<String, Past>,
}
impl Ledger {
    /// With regions in another order.
    fn sorted(mut self, names: &[String]) -> Result<Self> {
        let at = |name: &String| self.regions.iter().position(|r| r == name);
        let from: Option<Vec<usize>> = names.iter().map(at).collect();
        let from = from.filter(|f| f.len() == self.regions.len());
        let from = from.ok_or("the ledger and the shares have other regions")?;
        for p in self.arms.values_mut() {
            let whole = p.expected.iter().all(|v| v.len() == from.len());
            if !whole || p.ends.len() != p.expected.len() || !p.ends.windows(2).all(|w| w[0] < w[1])
            {
                return Err("a ledger needs one row for each forecast, in time order".into());
            }
            for v in &mut p.expected {
                *v = from.iter().map(|&k| v[k]).collect();
            }
        }
        self.regions = names.to_vec();
        Ok(self)
    }
}

/// The factor on the forecasts issued at some times, by the rule of level.rs. `came`
/// holds when each M5+ struck and was listed. Only those in a forecast of the
/// ledger count, once it has ended and they are listed. With `waiting`, no more is
/// expected of a forecast than should be listed.
fn factors(past: &Past, came: &[(f64, f64)], issues: &[f64], waiting: Option<Waiting>) -> Vec<f64> {
    let spot = |end: f64, cell: usize, event: Option<usize>, told: f64| Spot {
        cell,
        issue: end - DAYS,
        event,
        mass: 1.,
        told,
    };
    let (mut spots, mut counts) = (vec![], vec![]);
    for (&end, by) in past.ends.iter().zip(&past.expected) {
        spots.extend((0..by.len()).map(|r| spot(end, r, None, 0.)));
        counts.extend(by);
    }
    for &(time, told) in came {
        let next = past.ends.partition_point(|e| *e <= time);
        let end = past.ends.get(next).filter(|e| time >= **e - DAYS);
        if let Some(&end) = end {
            spots.push(spot(end, 0, Some(0), told));
            counts.push(0.);
        }
    }
    let all = Factors::new(&[&spots], &[counts], DAYS, LEVEL, waiting);
    issues.iter().map(|t| all.at(*t)).collect()
}

/// Names of the regions in the order of a file, which a JSON object may lose.
struct Names(Vec<String>);
impl<'a> Deserialize<'a> for Names {
    fn deserialize<D: Deserializer<'a>>(d: D) -> std::result::Result<Self, D::Error> {
        struct Keys;
        impl<'a> Visitor<'a> for Keys {
            type Value = Names;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("regions by name")
            }
            fn visit_map<M: MapAccess<'a>>(self, mut m: M) -> std::result::Result<Names, M::Error> {
                let mut out = vec![];
                while let Some((name, _)) = m.next_entry::<String, IgnoredAny>()? {
                    out.push(name);
                }
                Ok(Names(out))
            }
        }
        d.deserialize_map(Keys)
    }
}
/// The regions of a table of shares.
struct Places {
    names: Vec<String>,
    /// The place in `names` of each region as known.rs numbers them, and back.
    here: Vec<usize>,
    there: Vec<u8>,
}
impl Places {
    fn read(text: &[u8]) -> Result<Self> {
        #[derive(Deserialize)]
        struct Table {
            regions: Names,
        }
        let names = serde_json::from_slice::<Table>(text)?.regions.0;
        let all: Value = serde_json::from_slice(text)?;
        let all = all["regions"].as_object().ok_or("regions")?;
        let at = |name: &String| names.iter().position(|n| n == name).ok_or("a region");
        let here = all
            .keys()
            .map(at)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let mut there = vec![0; names.len()];
        for (r, k) in here.iter().enumerate() {
            there[*k] = r as u8;
        }
        Ok(Self { names, here, there })
    }
}

fn read<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let text = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(serde_json::from_slice(&text)?)
}

/// What is the same for every arm.
struct Task<'a> {
    shares: &'a Arc<Shares>,
    places: &'a Places,
    /// The region of every cell in `places`.
    homes: Vec<usize>,
    /// When every M5+ struck and was listed.
    came: Vec<(f64, f64)>,
    windows: &'a [f64],
    start: f64,
    end: f64,
    out: &'a Path,
    clock: std::time::Instant,
}
/// The level of each forecast, what it expected after it, and before it by region.
struct Made {
    level: Vec<f64>,
    expected: Vec<f64>,
    past: Past,
}
impl Task<'_> {
    fn note(&self, s: &str) {
        eprintln!("{:7.1} s  {s}", self.clock.elapsed().as_secs_f64());
    }
    /// Windows with their maps, the last one for the forecast.
    fn blocks(
        &self,
        book: &Book,
        past: &[Arc<Maps>],
        now: &Arc<Maps>,
        smallest: f64,
    ) -> Vec<Block> {
        let ids: Vec<usize> = (0..=self.windows.len()).collect();
        parallel::map(&ids, |&i| {
            let from = self.windows.get(i).copied().unwrap_or(self.start);
            let next = self.windows.get(i + 1).copied().unwrap_or(self.start);
            let to = if i == self.windows.len() {
                self.end
            } else {
                next
            };
            let maps = past.get(i).unwrap_or(now).clone();
            Block::new(book, maps, Span::new(from, to, DAYS), smallest)
        })
    }
    /// Issue one arm and write it as 32-bit numbers, day by day.
    fn issue(&self, name: &str, sight: &Sight, parts: &[Part], mut past: Past) -> Result<Made> {
        let n = ((self.end - self.start) / DAYS).round() as usize;
        let issues: Vec<f64> = (0..n).map(|i| self.start + i as f64 * DAYS).collect();
        let shares = self.shares;
        let wait = |r: usize, age: f64| shares.waiting(self.places.there[r], age);
        let waiting: Option<Waiting> = (name == "aware").then_some(&wait);
        let came: Vec<(f64, f64)> = match name {
            "complete" => self.came.iter().map(|c| (c.0, c.0)).collect(),
            _ => self.came.clone(),
        };
        let from = past.ends.len();
        let file = std::fs::File::create(self.out.join(format!("{name}.bin")))?;
        let mut stream = std::io::BufWriter::with_capacity(1 << 20, file);
        let (mut level, mut expected) = (vec![], vec![]);
        for some in issues.chunks(TOGETHER) {
            let counts = sight.read(parts, some);
            for (issue, counts) in some.iter().zip(&counts) {
                let mut sums = vec![0.; self.places.names.len()];
                for (v, home) in counts.iter().zip(&self.homes) {
                    sums[*home] += v;
                }
                past.ends.push(issue + DAYS);
                past.expected.push(sums);
            }
            // A factor reads only forecasts that ended by its issue.
            let up = factors(&past, &came, some, waiting);
            for (counts, up) in counts.iter().zip(&up) {
                let mut sum = 0.;
                for v in counts {
                    // Rounded in the two steps of ../soon, to compare with it.
                    let v = (f64::from(*v as f32) * up) as f32;
                    sum += f64::from(v);
                    stream.write_all(&v.to_le_bytes())?;
                }
                expected.push(sum);
            }
            level.extend(up);
        }
        stream.flush()?;
        past.ends.drain(..from);
        past.expected.drain(..from);
        let sum: f64 = expected.iter().sum();
        self.note(&format!("{name}: {n} issues, {sum:.1} expected"));
        Ok(Made {
            level,
            expected,
            past,
        })
    }
}

fn main() -> Result<()> {
    let clock = std::time::Instant::now();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [soon, next, shares, ledger, from, start, end, events, out, arms @ ..] = &args[..] else {
        return Err(USAGE.into());
    };
    let some = |a: &&str| arms.is_empty() || arms.iter().any(|b| b == a);
    let wanted: Vec<&str> = ARMS.into_iter().filter(some).collect();
    if arms.iter().any(|a| !ARMS.contains(&a.as_str())) {
        return Err(USAGE.into());
    }
    let day = |s: &str| timestamp(&format!("{s}T00:00:00.000Z")).ok_or("bad date");
    let (from, start, end) = (day(from)?, day(start)?, day(end)?);
    let at = |p: &str| data::root().join(p);
    let (soon, next, out) = (at(soon), at(next), at(out));
    let (a, b): (Soon, Next) = (read(&soon.join("1.json"))?, read(&next.join("1.json"))?);
    let through = a.through.max(b.through);
    if (a.days, b.days) != (DAYS, DAYS) || a.windows != b.windows || a.windows.is_empty() {
        return Err("not two forecasts for a day with the same windows".into());
    }
    if through > start || start >= end {
        return Err("the forecast has seen part of the window, or it is empty".into());
    }
    let windows = a.windows.clone();
    let last = windows[windows.len() - 1];
    if from < last {
        return Err("maps of earlier windows read what is to be replaced".into());
    }

    let grid = Grid::new(places::BANDS);
    let text = std::fs::read(at(shares))?;
    let (table, regions) = (Arc::new(Shares::read(&at(shares))?), Places::read(&text)?);
    let mut ledger = read::<Ledger>(&at(ledger))?.sorted(&regions.names)?;
    let mut large = data::full()?;
    large.extend(data::read("data/confirm-2026.csv")?);
    let [small, old] =
        ["small.csv", "old.csv"].map(|n| data::read(&soon.join(n).to_string_lossy()));
    let (small, old) = (small?, old?);
    let until = |all: &[Quake]| all[..all.partition_point(|e| e.time < last)].to_vec();
    let tables = [until(&large), until(&small), old];
    let new = later(std::fs::File::open(at(events))?)?;
    let count = new.len();
    let tables_now = replaced([large, small], new, from)?;
    let [large, small] = &tables_now;
    println!(
        "{count} reports from the events file. Now {} of M4.8+ and {} of M4.0 to M4.7",
        large.len(),
        small.len()
    );
    std::fs::create_dir_all(&out)?;
    let task = Task {
        homes: (grid.latlon.iter())
            .map(|p| regions.here[usize::from(table.region(p[0], p[1]))])
            .collect(),
        came: (large.iter())
            .filter(|r| r.0.mag >= M0)
            .map(|r| (r.0.time, r.1))
            .collect(),
        shares: &table,
        places: &regions,
        windows: &windows,
        start,
        end,
        out: &out,
        clock,
    };
    let behind = Behind::new(
        &grid,
        [&tables[0], &tables[1], &tables[2]],
        &windows,
        &a.early,
    );
    task.note("maps of earlier windows");
    let now = |folder: &Path, quiet: usize| -> Result<Arc<Maps>> {
        let bytes = std::fs::read(folder.join("maps.bin"))?;
        Ok(Arc::new(unpack(&bytes, grid.len(), quiet)?))
    };
    let (soon, next) = (now(&soon, 4)?, now(&next, 3)?);
    let mut made: Vec<(&str, Made)> = vec![];
    let mut past = |name: &str| {
        ledger
            .arms
            .remove(name)
            .ok_or(format!("no ledger of {name}"))
    };

    let few: Vec<&str> = wanted.iter().copied().filter(|a| *a != "large").collect();
    if !few.is_empty() {
        let d = Design::soon(a)?;
        let (t, v) = (Theta::new(&d.x), &d.v);
        let (all, told): (Vec<Quake>, Vec<f64>) = merged([large, small]).into_iter().unzip();
        let shares = Some(table.clone());
        let mut book = Book::small(&grid, all, told, v.fade, v.law, shares);
        let k = {
            let last = book.before(end);
            Kernels::new(&book, &t, 0..last)
        };
        // No block reads when anything was listed.
        let blocks = task.blocks(&book, &behind.soon, &soon, v.smallest);
        let every: Vec<&Block> = blocks.iter().collect();
        task.note("the book of M4.0+");
        for name in ["aware", "unchanged", "complete"] {
            // One book after another, because each fills gigabytes. They differ in
            // nothing else.
            if name != "aware" {
                book.shares = None;
            }
            if name == "complete" {
                book.told = book.events.iter().map(|e| e.time).collect();
                book.loud = Loud::new(&book.events, &book.told, book.loud.floor, v.law);
            }
            if !few.contains(&name) {
                continue;
            }
            let sight = Sight {
                links: Links::new(&book, &t, &k, &every, v.honest),
                book: &book,
                grid: &grid,
                t: &t,
                k: &k,
                b: every[every.len() - 1],
            };
            task.note(&format!("{name}: parents of every earthquake"));
            made.push((name, task.issue(name, &sight, &d.parts, past(name)?)?));
        }
    }
    if wanted.contains(&"large") {
        let d = Design::next(&b)?;
        let t = Theta::new(&d.x);
        let (all, told): (Vec<Quake>, Vec<f64>) = large.iter().cloned().unzip();
        let book = Book::new(&grid, all, told);
        let k = Kernels::new(&book, &t, 0..book.before(end));
        let blocks = task.blocks(&book, &behind.next, &next, d.v.smallest);
        let every: Vec<&Block> = blocks.iter().collect();
        let sight = Sight {
            links: Links::new(&book, &t, &k, &every, d.v.honest),
            book: &book,
            grid: &grid,
            t: &t,
            k: &k,
            b: every[every.len() - 1],
        };
        made.push((
            "large",
            task.issue("large", &sight, &d.parts, past("large")?)?,
        ));
    }

    let starts: Vec<f64> = made[0].1.past.ends.iter().map(|e| e - DAYS).collect();
    let mut about = Map::new();
    let mut ledger = Ledger {
        regions: regions.names.clone(),
        arms: Default::default(),
    };
    for (name, m) in made {
        let of = json!({"level": m.level, "expected": m.expected});
        about.insert(name.into(), of);
        ledger.arms.insert(name.into(), m.past);
    }
    let about = json!({
        "days": DAYS,
        "cells": grid.len(),
        "through": through,
        "starts": starts,
        "arms": about,
        "ledger": ledger,
    });
    std::fs::write(out.join("about.json"), about.to_string() + "\n")?;
    task.note("done");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::old::tests::flat;
    use crate::reference::tests::quake;

    const HEAD: &str = "id,time,latitude,longitude,mag,listed\n";
    fn file(rows: &str) -> Result<Vec<Report>> {
        later((HEAD.to_string() + rows).as_bytes())
    }
    fn named(id: &str, time: f64, mag: f64) -> Quake {
        Quake {
            id: id.into(),
            ..quake(time, 0., 0., mag)
        }
    }

    #[test]
    fn an_events_file_must_not_carry_depth() {
        let row = "a,2027-01-02T00:00:00.000Z,1,2,5.1,2027-01-02T00:20:00.000Z\n";
        let good = file(row).unwrap();
        assert!((good[0].0.mag, good.len()) == (5.1, 1) && good[0].0.depth.is_nan());
        assert!((good[0].1 - good[0].0.time - 1. / 72.).abs() < 1e-9);
        for name in ["depth", "Depth", " depth"] {
            let head = HEAD.replace("mag", &format!("mag,{name}"));
            let text = head + &row.replace("5.1", "5.1,10");
            assert!(later(text.as_bytes()).is_err());
        }
        let without = HEAD.replace(",listed", "") + "a,2027-01-02T00:00:00.000Z,1,2,5.1\n";
        assert!(later(without.as_bytes()).is_err());
    }

    #[test]
    fn a_report_is_not_listed_before_it_strikes() {
        let row = |told: &str| file(&format!("a,2027-01-02T00:00:00.000Z,1,2,5,{told}\n"));
        assert!(row("2027-01-02T00:00:00.000Z").is_ok());
        assert!(row("2027-01-01T23:59:59.999Z").is_err());
        assert!(row("").is_err() && row("soon").is_err());
        // Nor out of order or twice.
        let two = |a: &str, b: &str| {
            let row =
                |id, day| format!("{id},2027-01-0{day}T00:00:00Z,1,2,5,2027-02-01T00:00:00Z\n");
            file(&(row(a, 2) + &row(b, 1))).is_ok() || file(&(row(a, 1) + &row(b, 2))).is_ok()
        };
        assert!(two("a", "b") && !two("a", "a"));
        assert!(file("b,2027-01-02T00:00:00Z,1,2,5,2027-02-01T00:00:00Z\na,2027-01-01T00:00:00Z,1,2,5,2027-02-01T00:00:00Z\n").is_err());
    }

    #[test]
    fn new_reports_take_the_place_of_frozen_rows() {
        let old = || {
            [
                vec![named("a", 1., 5.), named("b", 9., 6.), named("c", 12., 7.)],
                vec![named("d", 2., 4.1), named("e", 11., 4.2)],
            ]
        };
        let sizes = [4.8, 4.79, 4.75, 4.74, 4., 3.99, 7.];
        let new = |from: f64| -> Vec<Report> {
            let each = sizes.iter().zip(0..);
            each.map(|(m, i)| (named(&format!("n{i}"), from + f64::from(i), *m), 50.))
                .collect()
        };
        let [large, small] = replaced(old(), new(10.), 10.).unwrap();
        let mags = |v: &[Report]| v.iter().map(|r| r.0.mag).collect::<Vec<_>>();
        assert_eq!(mags(&large), [5., 6., 4.8, 7.]);
        assert_eq!(mags(&small), [4.1, 4.74, 4.]);
        // Frozen rows count as listed when they struck.
        assert_eq!((large[1].1, large[2].1), (9., 50.));
        let both = merged([&large, &small]);
        assert!(both.windows(2).all(|w| w[0].0.time <= w[1].0.time) && both.len() == 7);
        // A new report from before that time is refused.
        assert!(replaced(old(), new(9.5), 10.).is_err());
        // One that has moved past it since is not counted twice.
        let moved = vec![(named("b", 10.1, 6.1), 10.2)];
        let [large, _] = replaced(old(), moved, 10.).unwrap();
        assert_eq!(mags(&large), [5., 6.1]);
    }

    #[test]
    fn the_level_knows_only_what_has_ended_and_is_listed() {
        // Two forecasts in two regions that expect three each day.
        let past = Past {
            ends: vec![1000., 1001., 1002.],
            expected: vec![vec![1., 2.], vec![1., 2.], vec![1e6, 1e6]],
        };
        let at = |came: &[(f64, f64)], waiting: Option<Waiting>| {
            factors(&past, came, &[1001.], waiting)[0]
        };
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-12, "{a} {b}");
        near(at(&[], None), 300. / 306.);
        // One that was listed, one that was not yet, one listed at the very issue, one
        // in a forecast that is still running and one before the ledger starts.
        near(at(&[(999.5, 1000.5)], None), 301. / 306.);
        for other in [
            (999.5, 1001.5),
            (999.5, 1001.),
            (1001.2, 1001.2),
            (998., 998.),
        ] {
            near(at(&[(999.5, 1000.5), other], None), 301. / 306.);
        }
        // The day of a forecast ends as the next begins.
        near(at(&[(1000., 1000.1)], None), 301. / 306.);
        // An aware arm is asked only for what should be listed by then. They struck
        // half a day before the end.
        let late = |region: usize, age: f64| if region == 1 { 0.5 / age } else { 0. };
        near(at(&[], Some(&late)), 300. / (306. - 2. * (1. + 1. / 3.)));
        // After a year a forecast no longer counts.
        near(
            factors(&past, &[], &[1365.], None)[0],
            300. / (300. + 3. + 2e6),
        );
        near(factors(&past, &[], &[1367.5], None)[0], 1.);
    }

    #[test]
    fn a_ledger_follows_the_regions_by_name() {
        let names = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let of = |regions: &[&str], expected: Vec<Vec<f64>>| Ledger {
            regions: names(regions),
            arms: [(
                "aware".into(),
                Past {
                    ends: vec![1.],
                    expected,
                },
            )]
            .into(),
        };
        let found = of(&["b", "a"], vec![vec![2., 1.]])
            .sorted(&names(&["a", "b"]))
            .unwrap();
        assert_eq!(found.arms["aware"].expected, [[1., 2.]]);
        assert!(of(&["b", "c"], vec![vec![2., 1.]])
            .sorted(&names(&["a", "b"]))
            .is_err());
        assert!(of(&["b", "a"], vec![vec![2.]])
            .sorted(&names(&["a", "b"]))
            .is_err());
        assert!(of(&["b", "a"], vec![]).sorted(&names(&["a", "b"])).is_err());
        // The order of the file is kept, whatever a JSON object does with it.
        let places =
            Places::read(br#"{"regions": {"z": {}, "a": {"boxes": []}, "m": {}}}"#).unwrap();
        assert_eq!(places.names, ["z", "a", "m"]);
        for (r, k) in places.here.iter().enumerate() {
            assert_eq!(usize::from(places.there[*k]), r);
        }
    }

    /// Two mainshocks with aftershocks of all sizes, each listed after some hours.
    fn reports() -> Vec<Report> {
        let mut out = vec![quake(60., 10., 20., 6.5), quake(101.3, 10., 20., 7.)];
        out.extend((0..20).map(|k| quake(60.1 + 0.3 * f64::from(k), 10.1, 20.2, 4.2)));
        out.extend((0..20).map(|k| quake(101.4 + 0.1 * f64::from(k), 10.2, 20.1, 5.2)));
        out.extend((0..40).map(|k| quake(101.35 + 0.05 * f64::from(k), 10.1, 20.3, 4.2)));
        out.sort_by(|a, b| a.time.total_cmp(&b.time));
        let wait = |(i, e): (usize, Quake)| (e.clone(), e.time + 0.13 * (i % 9) as f64);
        out.into_iter().enumerate().map(wait).collect()
    }
    /// Counts of four days by an arm, from a book made as `main` makes it.
    fn toy(reports: Vec<Report>, arm: &str) -> Vec<Vec<f64>> {
        const X: Vector = [
            -1., 0.8, 1.6, -3., -1.2, 2.8, 0.8, -0.3, 0., 0., 0.4, 0., -40., -40., 0.2, 0., 0., 0.,
            -1.,
        ];
        let grid = Grid::new(60);
        let ages = vec![0.01, 0.1, 1., 10., 120.];
        let late = [[0.9, 0.8, 0.5, 0.2, 0.]; 4].map(|v| v.to_vec());
        let all = vec![vec![[-90., 90., -180., 180.]]];
        let shares = Shares::new(all, ages, vec![late], vec![1.], "toy".into());
        let v = &HALVES[0];
        let (events, told) = reports.into_iter().unzip();
        let shares = Some(Arc::new(shares));
        let mut book = Book::small(&grid, events, told, v.fade, v.law, shares);
        if arm != "aware" {
            book.shares = None;
        }
        if arm == "complete" {
            book.told = book.events.iter().map(|e| e.time).collect();
            book.loud = Loud::new(&book.events, &book.told, book.loud.floor, v.law);
        }
        let t = Theta::new(&X);
        let k = Kernels::new(&book, &t, 0..book.before(104.));
        let maps = Arc::new(flat(&grid));
        let block = |a, z| Block::new(&book, maps.clone(), Span::new(a, z, 1.), v.smallest);
        let blocks = [block(50., 100.), block(100., 104.)];
        let forest = Forest {
            columns: vec![14],
            edges: vec![vec![0.05]],
            bias: 0.1,
            trees: vec![vec![(0, 0, 1, 0.), (0, 0, 0, -0.1), (0, 0, 0, 0.2)]],
        };
        let part = |form| Part {
            form,
            pace: [0.3, 0.2, 0.9, -0.1, 0.4, 0.4, 0.8, -0.6],
            sets: vec![grove(std::slice::from_ref(&forest))],
        };
        let sight = Sight {
            links: Links::new(&book, &t, &k, &blocks.iter().collect::<Vec<_>>(), v.honest),
            book: &book,
            grid: &grid,
            t: &t,
            k: &k,
            b: &blocks[1],
        };
        let parts = HALVES.map(|v| part(v.form));
        sight.read(&parts, &[100., 101., 102., 103.])
    }

    #[test]
    fn an_issue_ignores_what_is_listed_later() {
        for arm in ["aware", "unchanged", "complete"] {
            let all = toy(reports(), arm);
            for (n, issue) in [100., 101., 102., 103.].into_iter().enumerate() {
                let known = |r: &Report| (if arm == "complete" { r.0.time } else { r.1 }) < issue;
                let some: Vec<Report> = reports().into_iter().filter(known).collect();
                let cut = toy(some, arm);
                assert!(all[..=n] == cut[..=n], "{arm} {issue}");
                assert!(!(1..=2).contains(&n) || all[n + 1] != cut[n + 1]);
            }
        }
    }

    #[test]
    fn arms_differ_only_by_delays() {
        let prompt = || -> Vec<Report> {
            let at_once = |r: Report| (r.0.clone(), r.0.time);
            reports().into_iter().map(at_once).collect()
        };
        assert!(toy(prompt(), "unchanged") == toy(reports(), "complete"));
        let [a, b, c] = ["aware", "unchanged", "complete"].map(|arm| toy(reports(), arm));
        assert!(a != b && b != c);
        // Fewer aftershocks are asked for, so a sequence on record counts for more.
        let sum = |v: &[f64]| v.iter().sum::<f64>();
        assert!(sum(&a[3]) > sum(&b[3]));
    }
}
