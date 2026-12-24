//! Rolling trials of each idea against the live forecast.
//!
//! `soon-dense dev <days> [variants] [chosen]` scores 2000-2013, the years used to
//! choose a design. With `chosen` it also grows the forests and compares the
//! result with the design in docs/next.md. `wide` grows them on the features
//! that read small earthquakes too. To compare finished designs with enough
//! forests, use `soon-dense mix` (mix.rs).
use crate::data::{threshold, year, Quake, Result};
use crate::engine::{
    self, count, fit, offspring, Block, Book, Kernels, Maps, Theta, Trait, Vector, LESS,
};
use crate::features::{smooth, spacing};
use crate::fold::{self, Crease, Row, Surface};
use crate::gap::{Law, EARLY, WHOLE};
use crate::grid::Grid;
use crate::learn::{
    features, pace, view, Cellview, Form, Honest, Late, Links, Moment, Pace, Small, Whose, ALONE,
    F, OLD, STEADY,
};
use crate::level::{correct, Level};
use crate::reference::{Etas, Span, MEMORY};
use crate::sharp::{Pool, Sharp};
use crate::space::{state, Footprints};
use crate::study::{last, World};
use crate::thick::Draw;
use crate::trees;
use curved_patches::{parallel, rng::Rng};
use serde_json::{json, Value};
use std::sync::Arc;

/// First window. 1990 and 1991 serve as history only.
const FIRST: i64 = 1992;
/// Windows before 2000 only train, as for the live model.
pub const TESTED: usize = 4;
/// Windows whose cells train the surfaces, starting in 1996.
pub const TRAINED: usize = 2;
const ALL: f64 = 4.75;
pub const FIVE: f64 = 4.95;

/// M4.0 to M4.7 since 1990, from scripts/small.py.
const SMALL: &str = ".cache/soon/small.csv";

/// Where slow results are kept. The baseline files there are links to the
/// ones `next` left in .cache/next, which this crate never writes.
pub const CACHE: &str = ".cache/soon-dense";

fn file(name: &str) -> std::path::PathBuf {
    let folder = crate::data::root().join(CACHE);
    folder.join(format!("{name}-{VERSION}.json"))
}
fn old<T: serde::de::DeserializeOwned>(name: &str) -> Option<T> {
    serde_json::from_slice(&std::fs::read(file(name)).ok()?).ok()
}
/// Read a slow result from the cache, or make and keep it.
pub fn kept<T: serde::Serialize + serde::de::DeserializeOwned>(
    name: &str,
    make: impl FnOnce() -> T,
) -> T {
    let (folder, path) = (crate::data::root().join(CACHE), file(name));
    if let Some(v) = old(name) {
        return v;
    }
    let out = make();
    let text = serde_json::to_vec(&out).expect("finite values");
    let aside = path.with_extension(std::process::id().to_string());
    if std::fs::create_dir_all(&folder)
        .and_then(|()| std::fs::write(&aside, text))
        .and_then(|()| std::fs::rename(&aside, &path))
        .is_err()
    {
        eprintln!("could not cache {}", path.display());
    }
    out
}
/// Numbers that long lists are kept as. Text would take five times the room.
pub trait Number: Copy {
    const SIZE: usize;
    fn put(self, out: &mut Vec<u8>);
    fn get(bytes: &[u8]) -> Self;
}
impl Number for f32 {
    const SIZE: usize = 4;
    fn put(self, out: &mut Vec<u8>) {
        out.extend(self.to_le_bytes());
    }
    fn get(bytes: &[u8]) -> Self {
        Self::from_le_bytes(bytes.try_into().expect("four bytes"))
    }
}
impl Number for f64 {
    const SIZE: usize = 8;
    fn put(self, out: &mut Vec<u8>) {
        out.extend(self.to_le_bytes());
    }
    fn get(bytes: &[u8]) -> Self {
        Self::from_le_bytes(bytes.try_into().expect("eight bytes"))
    }
}
/// `kept` for a long list of numbers.
pub fn flat<T: Number>(name: &str, make: impl FnOnce() -> Vec<T>) -> Vec<T> {
    let path = file(name).with_extension("bin");
    if let Ok(bytes) = std::fs::read(&path) {
        return bytes.chunks_exact(T::SIZE).map(T::get).collect();
    }
    let out = make();
    let mut bytes = Vec::with_capacity(out.len() * T::SIZE);
    out.iter().for_each(|v| v.put(&mut bytes));
    let aside = path.with_extension(std::process::id().to_string());
    if std::fs::write(&aside, bytes)
        .and_then(|()| std::fs::rename(&aside, &path))
        .is_err()
    {
        eprintln!("could not cache {}", path.display());
    }
    out
}
/// Whether `flat` has kept a list.
pub fn held(name: &str) -> bool {
    file(name).with_extension("bin").exists()
}
pub fn first_year(b: usize) -> i64 {
    FIRST + 2 * b as i64
}

/// A cell and an issue. Real earthquakes carry an event. The others are drawn
/// from a known mixture and stand for `mass` cell-issues each, so any
/// forecast's expected total is the sum of mass times its count.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Spot {
    pub cell: usize,
    pub issue: f64,
    /// Index in the M4.8+ catalog, `World::all`, whatever else may trigger.
    pub event: Option<usize>,
    pub mass: f64,
    /// Counts under the live ETAS and, from 2000, the live folded surface.
    pub live: f64,
    pub folded: f64,
}

pub struct Setup {
    pub w: World,
    /// M4.8 and above, as in docs/next.md. Spots are drawn from this one.
    pub book: Book,
    /// M4.0 to M4.7, in time order.
    pub little: Vec<Quake>,
    pub starts: Vec<f64>,
    pub ends: Vec<f64>,
    pub maps: Vec<Arc<Maps>>,
    /// Fitted to 1992-1999, a good place for later fits to begin.
    pub early: Vector,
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

pub fn maps(w: &World, book: &Book, start: f64) -> Maps {
    let n = book.before(start);
    let (past, grid) = (&w.all[..n], &w.grid);
    let cut = threshold(&w.near[..n]);
    let lone: Vec<bool> = w.near[..n].iter().map(|v| *v > cut).collect();
    let quiet: Vec<Quake> = past
        .iter()
        .zip(&lone)
        .filter(|p| *p.1)
        .map(|p| p.0.clone())
        .collect();
    let even = |f: Vec<f64>| -> Vec<f64> {
        let total: f64 = f.iter().sum();
        f.iter()
            .map(|v| 0.98 * v / total + 0.02 / grid.len() as f64)
            .collect()
    };
    let widths = spacing(past, 3, 18., 120.);
    let mean = |km: f64, prior: f64, value: &dyn Fn(usize) -> f64| -> Vec<f64> {
        let items: Vec<_> = (0..n).map(|i| (book.cells[i], 1., value(i))).collect();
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

/// Where earthquakes have had more or fewer aftershocks than their size
/// explains, as a log ratio shrunk toward zero where little happened.
fn regions(set: &Setup, t: &Theta, links: &Links, start: f64) -> Vec<f64> {
    const KM: f64 = 200.;
    const PRIOR: f64 = 10.;
    let n = set.book.before(start);
    let born = links.born(0..n, f64::NEG_INFINITY, start);
    let items: Vec<(usize, f64, f64)> = (0..n)
        .map(|i| {
            let e = &set.book.events[i];
            let due = t.own(e.mag, [0.; 4]) * (1. - engine::left(t.decay(e.mag), start - e.time));
            (set.book.cells[i], due, born[i].iter().sum())
        })
        .collect();
    let ratio = items.iter().map(|v| v.2).sum::<f64>() / items.iter().map(|v| v.1).sum::<f64>();
    let [due, born] = pool(&set.w.grid, KM, &items);
    due.iter()
        .zip(born)
        .map(|(d, b)| ((b / ratio + PRIOR) / (d + PRIOR)).ln())
        .collect()
}

impl Setup {
    /// Windows from 1992 whose start is no later than `until`. With `live`, an
    /// empty one follows at the end of the data, for a forecast of the future.
    pub fn new(until: i64, live: bool) -> Result<Self> {
        let w = World::new()?;
        let book = Book::new(&w.grid, w.all.clone());
        let years: Vec<i64> = (FIRST..=until).step_by(2).collect();
        let mut starts: Vec<f64> = years.iter().map(|&y| year(y)).collect();
        let mut ends: Vec<f64> = years.iter().map(|&y| year(y + 2).min(last())).collect();
        if live {
            starts.push(last());
            ends.push(last());
        }
        let found = parallel::map(&starts, |&s| maps(&w, &book, s));
        let little = crate::data::read(SMALL)?;
        let mut set = Self {
            w,
            book,
            little,
            starts,
            ends,
            maps: found.into_iter().map(Arc::new).collect(),
            early: engine::START,
        };
        // The same steps as in docs/next.md, so they are kept once.
        let (x, found): (Vec<f64>, Vec<Vec<f64>>) =
            kept(&format!("regions-{until}-{live}"), || set.regional());
        set.early = std::array::from_fn(|i| x[i]);
        for (m, region) in set.maps.iter_mut().zip(found) {
            Arc::get_mut(m).ok_or("a map is still in use")?.region = region;
        }
        Ok(set)
    }
    /// The early fit and a regional map for the start of each window.
    fn regional(&self) -> (Vec<f64>, Vec<Vec<f64>>) {
        let set = self;
        // Attribute aftershocks with one early model, so that no regional map
        // depends on anything a later window will be scored on.
        let blocks = set.blocks(&set.book, &set.maps, 1., ALL, Trait::Place);
        let early: Vec<&Block> = blocks[..TESTED].iter().collect();
        let x = fit(
            &set.book,
            &early,
            engine::START,
            &[0, 1, 2, 3, 4, 5, 6, 7, 12, 13],
        );
        let t = Theta::new(&x);
        let every: Vec<&Block> = blocks.iter().collect();
        let end = every.last().map_or(0, |b| b.parents().end);
        let k = Kernels::new(&set.book, &t, 0..end);
        let links = Links::new(&set.book, &t, &k, &every, Honest::default());
        let found = parallel::map(&set.starts, |&s| regions(set, &t, &links, s));
        (x.to_vec(), found)
    }
    pub fn blocks(
        &self,
        book: &Book,
        maps: &[Arc<Maps>],
        days: f64,
        smallest: f64,
        read: Trait,
    ) -> Vec<Block> {
        let ids: Vec<usize> = (0..self.starts.len()).collect();
        parallel::map(&ids, |&i| {
            let span = Span::new(self.starts[i], self.ends[i], days);
            Block::new(book, maps[i].clone(), span, smallest, read)
        })
    }
    /// The maps, with a fourth background from every earthquake down to `floor`
    /// if there is one.
    pub fn maps_for(&self, sharp: Option<Sharp>) -> Vec<Arc<Maps>> {
        let Some(how) = sharp else {
            return self.maps.clone();
        };
        let end = self.starts.last().map_or(0., |s| *s);
        let mut all = self.merged(how.floor);
        all.retain(|e| e.time < end);
        let name = format!("proximity-{}-{}", how.floor, all.len());
        let near: Vec<f64> = kept(&name, || {
            let mut v = crate::sharp::isolation(&all);
            v[0] = f64::MAX;
            v
        });
        let ids: Vec<usize> = (0..self.starts.len()).collect();
        parallel::map(&ids, |&b| {
            let n = all.partition_point(|e| e.time < self.starts[b]);
            let cut = threshold(&near[1..n]);
            let lone: Vec<bool> = near[..n].iter().map(|v| *v > cut).collect();
            let mut m = Maps::clone(&self.maps[b]);
            m.quiet[3] = crate::sharp::share(&self.w.grid, &all[..n], &lone, how);
            Arc::new(m)
        })
    }
    /// Every earthquake from `least` up, in time order.
    pub fn merged(&self, least: f64) -> Vec<Quake> {
        let mut all = self.w.all.clone();
        all.extend(self.little.iter().filter(|e| e.mag >= least).cloned());
        all.sort_by(|a, b| a.time.total_cmp(&b.time));
        all
    }

    /// The live model's cells: every scored earthquake, then `controls` drawn
    /// cells for each.
    pub fn spots(&self, days: f64, controls: usize) -> Result<Vec<Vec<Spot>>> {
        let blocks = self.blocks(&self.book, &self.maps, days, FIVE, Trait::Place);
        let ids: Vec<usize> = (0..blocks.len()).collect();
        // Fit or read the references first. They parallelize inside.
        let live: Vec<Vector> = parallel::map(&ids, |&b| {
            let p = self.w.etas(self.starts[b.max(TRAINED)], days);
            let mut x = [0.; engine::P];
            x[..8].copy_from_slice(&p);
            (x[12], x[13], x[18]) = (-40., -40., -40.);
            x
        });
        let folds: Vec<Option<Surface>> = ids
            .iter()
            .map(|&b| {
                (b >= TESTED)
                    .then(|| surface(self.starts[b], days))
                    .transpose()
            })
            .collect::<Result<_>>()?;
        Ok(parallel::map(&ids, |&b| {
            let block = &blocks[b];
            let t = Theta::new(&live[b]);
            let k = Kernels::new(&self.book, &t, block.parents());
            let mut rng = Rng::new(17 + b as u64 * 101 + days as u64);
            let mut out: Vec<Spot> = block
                .targets
                .iter()
                .map(|&i| Spot {
                    cell: self.book.cells[i],
                    issue: block.span.issue(self.book.events[i].time),
                    event: Some(i),
                    mass: 0.,
                    live: 0.,
                    folded: 0.,
                })
                .collect();
            let n = controls * out.len();
            let drawn = self.draw(block, &t, &k, n, &mut rng);
            out.extend(drawn);
            for s in &mut out {
                s.live = count(&self.book, &t, &k, block, s.cell, s.issue);
            }
            let issues = ((block.span.end - block.span.start) / days).round();
            let total = t.mu * (block.span.end - block.span.start)
                + block
                    .parents()
                    .map(|i| offspring(&self.book, &t, block, i))
                    .sum::<f64>();
            for s in out.iter_mut().filter(|s| s.event.is_none()) {
                let wide = self.wide(b, s.cell) / issues;
                s.mass = 1. / (n as f64 * (NARROW * s.live / total + (1. - NARROW) * wide));
            }
            if let Some(f) = &folds[b] {
                let m = self.w.maps(self.starts[b]);
                let params = self.w.etas(self.starts[b], days);
                let q = Etas::new(&params);
                let span = &block.span;
                let prints = Footprints::new(&self.w.book, &self.w.grid, &q, span.start, span.end);
                for s in &mut out {
                    let at = (s.cell, s.issue);
                    let x = state(&self.w.book, &prints, &self.w.grid, &m, &q, days, at);
                    s.folded = x.0 * f.log(&x.1).exp();
                }
            }
            out
        }))
    }
    pub fn wide(&self, b: usize, cell: usize) -> f64 {
        0.5 * (self.maps[b].quiet[1][cell] + self.maps[b].quiet[2][cell])
    }
    /// Cells from the live ETAS, plus some spread along all known seismicity
    /// so that a forecast higher elsewhere is still measured.
    fn draw(&self, b: &Block, t: &Theta, k: &Kernels, n: usize, rng: &mut Rng) -> Vec<Spot> {
        let running = |v: &mut dyn Iterator<Item = f64>| -> Vec<f64> {
            let mut s = 0.;
            v.map(|x| {
                s += x;
                s
            })
            .collect()
        };
        let pick = |sums: &[f64], u: f64| {
            sums.partition_point(|&s| s <= u * sums[sums.len() - 1])
                .min(sums.len() - 1)
        };
        let ids: Vec<usize> = b.parents().collect();
        let due = running(&mut ids.iter().map(|&i| offspring(&self.book, t, b, i)));
        let quiet = running(&mut b.maps.quiet[0].iter().copied());
        let at = self
            .maps
            .iter()
            .position(|m| Arc::ptr_eq(m, &b.maps))
            .unwrap_or(0);
        let wide = running(&mut (0..quiet.len()).map(|c| self.wide(at, c)));
        let days = b.span.end - b.span.start;
        let total = t.mu * days + due[due.len() - 1];
        let spot = |cell, issue| Spot {
            cell,
            issue,
            event: None,
            mass: 0.,
            live: 0.,
            folded: 0.,
        };
        (0..n)
            .map(|_| {
                let broad = rng.unit() >= NARROW;
                if broad || rng.unit() * total < t.mu * days {
                    let cell = pick(if broad { &wide } else { &quiet }, rng.unit());
                    return spot(
                        cell,
                        b.span.issue(b.span.start + rng.unit() * (days - 1e-6)),
                    );
                }
                let i = ids[pick(&due, rng.unit())];
                let e = &self.book.events[i];
                let slots = self.book.slots(i);
                let parts = running(&mut slots.clone().map(|s| k.part(s)));
                let cell = self
                    .book
                    .cell(slots.start + pick(&parts, rng.unit()) as u32);
                let d = t.decay(e.mag);
                let known = b.known(e.time);
                let (a, z) = (
                    engine::left(d, known - e.time),
                    engine::left(d, b.span.end - e.time),
                );
                let u = z + rng.unit() * (a - z);
                let age = d[0] * ((-u.ln() / d[1]).exp() - 1.);
                let time = (e.time + age).clamp(known, b.span.end - 1e-6);
                spot(cell, b.span.issue(time))
            })
            .collect()
    }
}
const NARROW: f64 = 0.8;

/// The live model's folded surface as fitted before a window.
fn surface(start: f64, days: f64) -> Result<Surface> {
    let y = 1970 + (start / 365.2425).round() as i64;
    let path = crate::data::root().join(format!(".cache/outlook/windows/{y}/outlook-model.json"));
    let text =
        std::fs::read(&path).map_err(|e| format!("{}: {e}. Run `outlook past`", path.display()))?;
    let model: Value = serde_json::from_slice(&text)?;
    let s = model["horizons"]
        .as_array()
        .and_then(|h| h.iter().find(|h| h["days"].as_f64() == Some(days)))
        .map(|h| h["surface"].clone())
        .ok_or("no such horizon")?;
    let list = |v: &Value| -> Vec<f64> {
        v.as_array()
            .map_or(vec![], |a| a.iter().filter_map(Value::as_f64).collect())
    };
    Ok(Surface {
        columns: list(&s["columns"]).iter().map(|v| *v as usize).collect(),
        mean: list(&s["mean"]),
        deviation: list(&s["deviation"]),
        bias: s["bias"].as_f64().ok_or("bias")?,
        tilt: list(&s["tilt"]),
        creases: s["creases"]
            .as_array()
            .ok_or("creases")?
            .iter()
            .map(|c| Crease {
                axes: c["axes"].as_array().map_or(vec![], |a| {
                    a.iter()
                        .map(|p| {
                            (
                                p[0].as_u64().unwrap_or(0) as usize,
                                p[1].as_f64().unwrap_or(0.),
                            )
                        })
                        .collect()
                }),
                bias: c["bias"].as_f64().unwrap_or(0.),
                weight: c["weight"].as_f64().unwrap_or(0.),
            })
            .collect(),
    })
}

/// One version of the physics-based part.
#[derive(Clone, Debug)]
pub struct Variant {
    pub name: &'static str,
    pub smallest: f64,
    pub read: Trait,
    pub free: Vec<usize>,
    /// Two-year windows used for each fit.
    pub back: usize,
    pub learn: bool,
    pub zones: bool,
    /// Smallest earthquake in the book. Below M4.8 it is the merged catalog.
    pub least: f64,
    /// Days for which earthquakes below M4.8 are remembered.
    pub fade: f64,
    /// Days before an earthquake below M4.8 is reported.
    pub delay: f64,
    pub honest: Honest,
    /// Smallest earthquake in a fourth background map (sharp.rs), if any.
    pub sharp: Option<Sharp>,
    /// How the record thins after a large earthquake (gap.rs).
    pub law: Law,
    /// Recent records that sequences learn from, beyond their totals.
    pub form: Form,
    /// Take the fits from this variant instead of fitting.
    pub like: Option<&'static str>,
    /// Take the pace from it as well.
    pub alike: bool,
    /// Cells that the pace learns from besides the earthquakes, if not the
    /// scored ones (thick.rs).
    pub paced: Option<Draw>,
}
impl Variant {
    /// Names a fit. Variants that differ only in what they learn share one.
    fn fitted(&self) -> String {
        let free: Vec<String> = self.free.iter().map(usize::to_string).collect();
        let map = match self.sharp {
            None => "0".into(),
            Some(s) if s == Sharp::new(s.floor) => s.floor.to_string(),
            Some(s) if (s.broad, s.kth) == (300., 3) => format!("{} {:?}", s.floor, s.pool),
            Some(s) => format!("{} {:?} {} {}", s.floor, s.pool, s.broad, s.kth),
        };
        format!(
            "fit-{map}-{}-{}-{}-{}-{}-{}",
            self.least,
            self.smallest,
            self.fade,
            self.delay,
            self.back,
            free.join("_")
        )
    }
}

pub fn variants() -> Vec<Variant> {
    let live: Vec<usize> = engine::LIVE.collect();
    let with = |more: &[usize]| [live.clone(), more.to_vec()].concat();
    let base = Variant {
        name: "cells",
        smallest: FIVE,
        read: Trait::Place,
        free: live.clone(),
        back: 5,
        learn: false,
        zones: false,
        least: ALL,
        fade: MEMORY,
        delay: 0.,
        honest: Honest::default(),
        sharp: None,
        law: WHOLE,
        form: ALONE,
        like: None,
        alike: false,
        paced: None,
    };
    let small_only = Variant {
        name: "small",
        smallest: ALL,
        ..base.clone()
    };
    let mix = Variant {
        name: "mix",
        free: with(&[12, 13]),
        ..small_only.clone()
    };
    let decay = Variant {
        name: "decay",
        free: with(&[12, 13, 8, 9]),
        ..small_only.clone()
    };
    let depth = Variant {
        name: "depth",
        free: with(&[12, 13, 8, 9, 10]),
        ..small_only.clone()
    };
    let region = Variant {
        name: "region",
        free: with(&[12, 13, 8, 9, 10, 11]),
        ..small_only.clone()
    };
    let learn = Variant {
        name: "learn",
        learn: true,
        ..region.clone()
    };
    let zones = Variant {
        name: "zones",
        zones: true,
        ..learn.clone()
    };
    let own = Variant {
        name: "own depth",
        read: Trait::Own,
        ..zones.clone()
    };
    // The simplest version that keeps every part that helped.
    let lean = Variant {
        name: "lean",
        free: with(&[10]),
        ..zones.clone()
    };
    let plain = Variant {
        name: "plain",
        free: live.clone(),
        ..zones.clone()
    };
    // The merged catalog with small earthquakes barred from triggering must
    // reproduce `lean`.
    let same = Variant {
        name: "same",
        least: 4.45,
        ..lean.clone()
    };
    // Earthquakes down to M4.5 under the law for larger ones.
    let m45 = Variant {
        name: "m45",
        smallest: 4.45,
        least: 4.45,
        fade: YEARS,
        ..lean.clone()
    };
    let m45_long = Variant {
        name: "m45 long",
        fade: MEMORY,
        ..m45.clone()
    };
    let m45_law = Variant {
        name: "m45 law",
        free: with(&[10, 14, 15]),
        ..m45.clone()
    };
    let gaps = Honest {
        gaps: true,
        record: false,
    };
    let both = Honest {
        gaps: true,
        record: true,
    };
    let m45_gaps = Variant {
        name: "m45 gaps",
        honest: gaps,
        ..m45_law.clone()
    };
    let m45_both = Variant {
        name: "m45 both",
        honest: both,
        ..m45_law.clone()
    };
    let m45_stand = Variant {
        name: "m45 stand",
        free: with(&[10, 14, 15, 16, 17]),
        honest: both,
        ..m45_law.clone()
    };
    let m45_map = Variant {
        name: "m45 map",
        free: with(&[10, 14, 15, 18]),
        sharp: Some(Sharp::new(4.45)),
        ..m45_law.clone()
    };
    // The map without small triggers, and with everything that helped.
    let lean_map = Variant {
        name: "lean map",
        free: with(&[10, 18]),
        sharp: Some(Sharp::new(4.45)),
        ..lean.clone()
    };
    let lean_map40 = Variant {
        name: "lean map40",
        sharp: Some(Sharp::new(3.95)),
        ..lean_map.clone()
    };
    let lean_map40_plain = Variant {
        name: "lean map40 plain",
        sharp: Some(Sharp {
            pool: Pool::Plain,
            ..Sharp::new(3.95)
        }),
        ..lean_map.clone()
    };
    let lean_map40_apart = Variant {
        name: "lean map40 apart",
        sharp: Some(Sharp {
            pool: Pool::Apart,
            ..Sharp::new(3.95)
        }),
        ..lean_map.clone()
    };
    let lean_map45_plain = Variant {
        name: "lean map45 plain",
        sharp: Some(Sharp {
            pool: Pool::Plain,
            ..Sharp::new(4.45)
        }),
        ..lean_map.clone()
    };
    let setting = |name: &'static str, broad: f64, kth: usize| Variant {
        name,
        sharp: Some(Sharp {
            broad,
            kth,
            ..Sharp::new(3.95)
        }),
        ..lean_map.clone()
    };
    let settings = vec![
        setting("lean map40 b150", 150., 3),
        setting("lean map40 b600", 600., 3),
        setting("lean map40 k2", 300., 2),
        setting("lean map40 k6", 300., 6),
        setting("lean map40 k1", 300., 1),
        setting("lean map40 k2 b150", 150., 2),
    ];
    let m45_all = Variant {
        name: "m45 all",
        honest: both,
        ..m45_map.clone()
    };
    // One law for every size.
    let m45_one = Variant {
        name: "m45 one",
        free: with(&[10, 18]),
        ..m45_all.clone()
    };
    let m45_map40 = Variant {
        name: "m45 map40",
        sharp: Some(Sharp::new(3.95)),
        ..m45_one.clone()
    };
    let lean_gaps = Variant {
        name: "lean gaps",
        honest: gaps,
        ..lean.clone()
    };
    let m45_decay = Variant {
        name: "m45 decay",
        free: with(&[8, 9, 10]),
        ..m45.clone()
    };
    // Down to M4.0. Fewer than half of M4.0 to M4.4 are on record.
    let m40 = Variant {
        name: "m40",
        smallest: 3.95,
        least: 3.95,
        ..m45.clone()
    };
    let m40_law = Variant {
        name: "m40 law",
        smallest: 3.95,
        least: 3.95,
        ..m45_law.clone()
    };
    let m40_both = Variant {
        name: "m40 both",
        honest: both,
        ..m40_law.clone()
    };
    let m40_stand = Variant {
        name: "m40 stand",
        smallest: 3.95,
        least: 3.95,
        ..m45_stand.clone()
    };
    let m45_mix = Variant {
        name: "m45 map40 mix",
        free: with(&[10, 12, 13, 18]),
        ..m45_map40.clone()
    };
    let m45_map40_decay = Variant {
        name: "m45 map40 decay",
        free: with(&[8, 9, 10, 18]),
        ..m45_map40.clone()
    };
    let m40_all = Variant {
        name: "m40 all",
        smallest: 3.95,
        least: 3.95,
        sharp: Some(Sharp::new(3.95)),
        ..m45_all.clone()
    };
    let tuned = Some(Sharp {
        broad: 150.,
        kth: 2,
        ..Sharp::new(3.95)
    });
    let m45_best = Variant {
        name: "m45 best",
        sharp: tuned,
        ..m45_map40.clone()
    };
    let m40_best = Variant {
        name: "m40 best",
        sharp: tuned,
        ..m40_all.clone()
    };
    // `m40 all` with one part changed at a time.
    let with40 = |name: &'static str, free: &[usize], fade: f64, honest: Honest| Variant {
        name,
        free: with(free),
        fade,
        honest,
        ..m40_all.clone()
    };
    let law = [10, 14, 15, 18];
    let parts = vec![
        with40("m40 bare", &law, YEARS, Honest::default()),
        with40("m40 only gaps", &law, YEARS, gaps),
        with40("m40 long", &law, MEMORY, both),
        with40("m40 short", &law, 365., both),
        with40("m40 mix", &[10, 12, 13, 14, 15, 18], YEARS, both),
        with40("m40 decay", &[8, 9, 10, 14, 15, 18], YEARS, both),
    ];
    // Small earthquakes may count for less where more of them are recorded.
    let m40_full = Variant {
        name: "m40 full",
        free: with(&[10, 14, 15, 16, 17, 18]),
        ..m40_all.clone()
    };
    let small = vec![
        m45,
        m45_law,
        m45_gaps,
        m45_both,
        m45_stand,
        m45_map,
        m45_all,
        m45_one,
        m45_map40,
        m45_mix,
        m45_map40_decay,
        m45_decay,
        m40,
        m40_law,
        m40_both,
        m40_stand,
        m40_all,
        m40_full,
    ];
    let early = |name: &'static str, v: &Variant| Variant {
        name,
        law: EARLY,
        ..v.clone()
    };
    let more = vec![
        early("m45 early", &m45_best),
        early("m40 early", &m40_best),
        m45_best,
        m40_best,
    ];
    let small = [small, more].concat();
    let recent = recent(&small);
    let late: Vec<Variant> = small.iter().flat_map(late).collect();
    let mut out = vec![
        base,
        small_only,
        mix,
        decay,
        depth,
        region,
        learn,
        zones,
        own,
        lean,
        plain,
        same,
        m45_long,
        lean_gaps,
        lean_map,
        lean_map40,
        lean_map40_plain,
        lean_map40_apart,
        lean_map45_plain,
    ];
    out.extend(settings);
    out.extend(parts);
    out.extend(small);
    out.extend(late);
    out.extend(recent);
    out
}
/// Sequences that also learn from what the past days brought. The fits are
/// those of the variant that each is built on.
fn recent(small: &[Variant]) -> Vec<Variant> {
    // The event's own past month, then the past week of its sequence.
    let form = |[a, b]: [f64; 2], own: Small, small: Small| -> Form {
        let of = |whose, days, shape| Late {
            whose,
            days,
            shape,
            small,
        };
        Form {
            small: own,
            late: [Some(of(Whose::Own, 30., a)), Some(of(Whose::Clan, 7., b))],
        }
    };
    use Small::{Count, Ignore, Weigh};
    let all = form([0.01, 1.], Count, Count);
    // About four earthquakes from M4.0 up are recorded for one from M4.8 up.
    let wide = form([0.04, 4.], Count, Count);
    let large = form([0.01, 1.], Count, Ignore);
    let only = |n: usize| {
        let mut late = all.late;
        late[1 - n] = None;
        Form { late, ..all }
    };
    let alone = |small: Small| Form { small, ..ALONE };
    let on = |name: &'static str, base: &'static str, form: Form| Variant {
        name,
        form,
        like: Some(base),
        ..small
            .iter()
            .find(|v| v.name == base)
            .expect("a variant to build on")
            .clone()
    };
    vec![
        // The same model through the same steps, which must change nothing.
        on("m40 again", "m40 early", ALONE),
        on("m40 recent", "m40 early", all),
        on("m40 recent wide", "m40 early", wide),
        on("m40 recent large", "m40 early", large),
        on("m40 late own", "m40 early", only(0)),
        on("m40 late clan", "m40 early", only(1)),
        // What small offspring tell about their sequence: nothing, or as much
        // as earlier windows found.
        on("m40 ignore", "m40 early", alone(Ignore)),
        on("m40 weigh", "m40 early", alone(Weigh)),
        on(
            "m40 recent weigh",
            "m40 early",
            form([0.01, 1.], Weigh, Weigh),
        ),
        on(
            "m40 recent ignore",
            "m40 early",
            form([0.01, 1.], Ignore, Ignore),
        ),
    ]
}
/// A variant when earthquakes below M4.8 are reported 1 or 6 hours late: with
/// its own fits ("late"), and fitted to such reports ("told").
fn late(v: &Variant) -> Vec<Variant> {
    let of = |word: &str, hours: f64, like: Option<&'static str>| Variant {
        name: format!("{} {word}{hours}", v.name).leak(),
        delay: hours / 24.,
        like,
        alike: like.is_some(),
        ..v.clone()
    };
    vec![
        of("late", 1., Some(v.name)),
        of("late", 6., Some(v.name)),
        of("told", 1., None),
        of("told", 6., None),
    ]
}
/// Three years. A small earthquake has sent nearly all it will by then.
const YEARS: f64 = 1095.;

/// Bump after changing how a variant is fitted or read, so that nothing stale
/// is reused.
const VERSION: u32 = 1;

/// A variant's counts and features for the spots of one window.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Seen {
    /// Fewer than `engine::P` or `F` in files that `next` left.
    pub x: Vec<f64>,
    #[serde(deserialize_with = "padded")]
    pub pace: Option<Pace>,
    pub count: Vec<f64>,
    pub features: Vec<Vec<f64>>,
}
impl Seen {
    /// The fits. What older files lack is off.
    pub fn vector(&self) -> Vector {
        std::array::from_fn(|i| {
            self.x
                .get(i)
                .copied()
                .unwrap_or(if i < 18 { 0. } else { -40. })
        })
    }
}
/// Older files hold a shorter pace. What they lack plays no part there.
fn padded<'a, D: serde::Deserializer<'a>>(d: D) -> std::result::Result<Option<Pace>, D::Error> {
    let old: Option<Vec<f64>> = serde::Deserialize::deserialize(d)?;
    Ok(old.map(|v| {
        let mut out = STEADY;
        out.iter_mut().zip(&v).for_each(|(a, b)| *a = *b);
        out
    }))
}
/// Variants whose results come from `next` and must not be made again here.
const GIVEN: [&str; 1] = ["lean"];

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
    powers: Vec<engine::Powers>,
}
impl<'a> Sight<'a> {
    pub fn new(
        set: &'a Setup,
        book: &'a Book,
        blocks: &'a [Block],
        v: &'a Variant,
        x: &Vector,
    ) -> Self {
        let t = Theta::new(x);
        let every: Vec<&Block> = blocks.iter().collect();
        let end = every.last().map_or(0, |b| b.parents().end);
        let k = Kernels::new(book, &t, 0..end);
        // Nothing learns before its time: links are read up to each issue.
        let links = Links::new(book, &t, &k, &every, v.honest);
        let powers = every.iter().map(|b| b.powers(book, &t)).collect();
        Self {
            set,
            book,
            blocks,
            v,
            t,
            k,
            links,
            powers,
        }
    }
    /// Look at cells and issues of window `b`, and hand each view to `then`
    /// with its position. Works issue by issue, because what an earthquake has
    /// shown by then is the same for every cell.
    fn each<R: Send>(
        &self,
        b: usize,
        at: &[(usize, f64)],
        then: impl Fn(usize, Cellview) -> R + Sync,
    ) -> Vec<R> {
        let (book, block, q) = (self.book, &self.blocks[b], &self.powers[b]);
        let mut order: Vec<usize> = (0..at.len()).collect();
        order.sort_by(|&i, &j| at[i].1.total_cmp(&at[j].1).then(i.cmp(&j)));
        let groups: Vec<&[usize]> = order.chunk_by(|&i, &j| at[i].1 == at[j].1).collect();
        let found = parallel::map(&groups, |group| {
            let m = Moment::new(book, block, q, &self.links, &self.v.form, at[group[0]].1);
            let see = |cell| {
                let (t, k, l) = (&self.t, &self.k, &self.links);
                view(book, t, k, block, l, &m, self.v.zones, cell)
            };
            let one = |&i: &usize| (i, then(i, see(at[i].0)));
            group.iter().map(one).collect::<Vec<_>>()
        });
        let mut found: Vec<(usize, R)> = found.into_iter().flatten().collect();
        found.sort_by_key(|v| v.0);
        found.into_iter().map(|v| v.1).collect()
    }
    /// Expected count and features at cells and issues of window `b`.
    pub fn read(&self, b: usize, at: &[(usize, f64)], x: Option<&Pace>) -> Vec<(f64, [f64; F])> {
        let (book, grid) = (self.book, &self.set.w.grid);
        let (block, q) = (&self.blocks[b], &self.powers[b]);
        self.each(b, at, |i, c| {
            let f = features(book, grid, &self.k, block, q, &c, x, at[i]);
            (c.count(x), f)
        })
    }
}
/// What a cell expects and how much its sources have learned: all that a pace
/// changes in what `read` gives.
impl Sight<'_> {
    pub fn light(&self, b: usize, at: &[(usize, f64)], x: &Pace) -> Vec<[f64; 2]> {
        self.each(b, at, |_, c| [c.count(Some(x)), c.growth(x)])
    }
}
pub fn places(spots: &[Spot]) -> Vec<(usize, f64)> {
    spots.iter().map(|s| (s.cell, s.issue)).collect()
}

/// The merged catalog that a variant reads, if it reads small earthquakes.
pub fn merged(set: &Setup, v: &Variant) -> Option<Book> {
    (v.least < ALL).then(|| Book::small(&set.w.grid, set.merged(v.least), v.fade, v.delay, v.law))
}

/// Fit before each window from `from` on, then look at its spots.
pub fn look(set: &Setup, spots: &[Vec<Spot>], v: &Variant, days: f64, from: usize) -> Vec<Seen> {
    let name = |v: &str, b: usize| format!("{v}-{days}-{}-{}", first_year(b), spots[b].len());
    let ids: Vec<usize> = (from..spots.len()).collect();
    let done = |b: &usize| old::<Seen>(&name(v.name, *b)).is_some();
    if ids.iter().all(done) || GIVEN.contains(&v.name) {
        let missing = || -> Seen { panic!("{} must come from .cache/next", v.name) };
        return parallel::map(&ids, |&b| kept(&name(v.name, b), missing));
    }
    let thick = v.paced.map(|d| crate::thick::cells(set, spots, days, d));
    let other = merged(set, v);
    let book = other.as_ref().unwrap_or(&set.book);
    let maps = set.maps_for(v.sharp);
    let blocks = set.blocks(book, &maps, days, v.smallest, v.read);
    let one = |&b: &usize| {
        kept(&name(v.name, b), || {
            let like: Option<Seen> = v.like.map(|w| {
                old(&name(w, b)).unwrap_or_else(|| panic!("run {w} for {days} days first"))
            });
            let x: Vec<f64> = match &like {
                Some(s) => s.x.clone(),
                None => kept(&name(&v.fitted(), b), || {
                    let past: Vec<&Block> = blocks[b.saturating_sub(v.back)..b].iter().collect();
                    let mut start = set.early;
                    for k in [12, 13] {
                        if !v.free.contains(&k) {
                            start[k] = -40.;
                        }
                    }
                    if v.free.contains(&18) {
                        start[18] = -2.;
                    }
                    fit(book, &past, start, &v.free).to_vec()
                }),
            };
            let x: Vector = std::array::from_fn(|i| x[i]);
            let sight = Sight::new(set, book, &blocks[..=b], v, &x);
            let pace = match like {
                Some(s) if v.alike => s.pace,
                _ => v.learn.then(|| {
                    let views: Vec<_> = (b.saturating_sub(3)..b)
                        .flat_map(|p| {
                            assert!(blocks[p].span.end <= blocks[b].span.start);
                            let of: Vec<Spot> = match &thick {
                                None => spots[p].clone(),
                                Some(all) => {
                                    let hits = spots[p].iter().filter(|s| s.event.is_some());
                                    hits.chain(&all[p]).cloned().collect()
                                }
                            };
                            sight.each(p, &places(&of), |i, c| {
                                (c, of[i].event.is_some(), of[i].mass)
                            })
                        })
                        .collect();
                    pace(&views, &v.form, v.zones, v.smallest.min(LESS))
                }),
            };
            let found = sight.read(b, &places(&spots[b]), pace.as_ref());
            Seen {
                x: x.to_vec(),
                pace,
                count: found.iter().map(|f| f.0).collect(),
                features: found.iter().map(|f| f.1.to_vec()).collect(),
            }
        })
    };
    // The latest windows take longest, so they start first.
    let ids: Vec<usize> = ids.into_iter().rev().collect();
    // Every cell that a pace learns from is held in memory, so windows with many
    // take turns, and each uses all threads.
    let mut out: Vec<Seen> = if v.paced.is_some_and(|d| d.many > 10) {
        ids.iter().map(one).collect()
    } else {
        parallel::map(&ids, one)
    };
    out.reverse();
    out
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

pub fn show(name: &str, g: (usize, f64, [f64; 2])) {
    println!(
        "  {name:34} {:+.4} [{:+.4}, {:+.4}]  n {}",
        g.1, g.2[0], g.2[1], g.0
    );
}

/// Compare settings of the level correction on forests already in the cache.
fn levels(days: f64) -> Result<()> {
    let grid = Grid::new(crate::places::BANDS);
    let spots: Vec<Vec<Spot>> = kept(&format!("spots-{days}-2012"), || panic!("run dev first"));
    let tested: Vec<&[Spot]> = spots[TESTED..].iter().map(Vec::as_slice).collect();
    let found: Vec<Vec<f64>> = (TESTED..spots.len())
        .map(|b| {
            let name = "four forests, 20 features-lean";
            let of = format!("{name}-{days}-{}-{}", first_year(b), spots[b].len());
            kept(&of, || panic!("run dev with forests first"))
        })
        .collect();
    let live: Vec<Vec<f64>> = tested
        .iter()
        .map(|s| s.iter().map(|s| s.live).collect())
        .collect();
    let score = |a: &[Vec<f64>], b: &[Vec<f64>]| {
        let a: Vec<&[f64]> = a.iter().map(Vec::as_slice).collect();
        let b: Vec<&[f64]> = b.iter().map(Vec::as_slice).collect();
        gain(&grid, &tested, &a, &b)
    };
    println!("{days} days");
    show("four forests over live etas", score(&found, &live));
    let mut trials = vec![];
    for past in [180., 365., 730.] {
        for prior in [50., 300.] {
            trials.push(Level {
                days: past,
                prior,
                region: None,
            });
        }
        for bands in [10, 18] {
            for own in [10., 40.] {
                trials.push(Level {
                    days: past,
                    prior: 50.,
                    region: Some((bands, own)),
                });
            }
        }
    }
    for l in trials {
        let c = correct(&grid, &tested, &found, days, l);
        show(
            &format!("{} d, prior {}, {:?}", l.days, l.prior, l.region),
            score(&c, &found),
        );
    }
    Ok(())
}

/// The design chosen on 2000-2013. See docs/next.md.
pub const CHOSEN: (&str, &str) = ("lean", "four forests, 20 features");
pub const LEVEL: Level = Level {
    days: 365.,
    prior: 300.,
    region: None,
};

/// Score the chosen design once on every window through 2026.
fn finish(set: &Setup, spots: &[Vec<Spot>], days: f64) -> Result<()> {
    let v = variants()
        .into_iter()
        .find(|v| v.name == CHOSEN.0)
        .ok_or("no such variant")?;
    let way = WAYS
        .into_iter()
        .find(|w| w.0 == CHOSEN.1)
        .ok_or("no such surface")?;
    let seen = look(set, spots, &v, days, TRAINED);
    let grid = &set.w.grid;
    let tested: Vec<&[Spot]> = spots[TESTED..].iter().map(Vec::as_slice).collect();
    let column = |f: &dyn Fn(&Spot) -> f64| -> Vec<Vec<f64>> {
        tested.iter().map(|s| s.iter().map(f).collect()).collect()
    };
    let raw = surfaces(v.name, days, spots, &seen, &[way]).remove(0);
    let new = correct(grid, &tested, &raw, days, LEVEL);
    let physics: Vec<Vec<f64>> = seen[TESTED - TRAINED..]
        .iter()
        .map(|s| s.count.clone())
        .collect();
    let (live, folded) = (column(&|s| s.live), column(&|s| s.folded));
    // Keep part of the spots and score one forecast against another there.
    let part = |keep: &dyn Fn(&Spot) -> bool, scale: f64, a: &[Vec<f64>], b: &[Vec<f64>]| {
        let (mut s, mut x, mut y) = (vec![], vec![], vec![]);
        for ((t, a), b) in tested.iter().zip(a).zip(b) {
            for ((t, a), b) in t.iter().zip(a).zip(b).filter(|v| keep(v.0 .0)) {
                s.push(Spot {
                    mass: t.mass * scale,
                    ..t.clone()
                });
                x.push(*a);
                y.push(*b);
            }
        }
        gain(grid, &[&s], &[&x], &[&y])
    };
    let sheet = |keep: &dyn Fn(&Spot) -> bool, scale: f64| {
        let pairs = [
            ("live folded over live etas", &folded, &live),
            ("new physics over live etas", &physics, &live),
            ("new over live etas", &new, &live),
            ("new over live folded", &new, &folded),
            ("trees over new physics", &new, &physics),
        ];
        let found = pairs.map(|(name, a, b)| {
            let g = part(keep, scale, a, b);
            show(name, g);
            (
                name.to_string(),
                json!({"n": g.0, "gain": g.1, "interval": g.2}),
            )
        });
        let total = |c: &[Vec<f64>]| -> f64 {
            let all = tested.iter().zip(c).flat_map(|(s, c)| s.iter().zip(c));
            all.filter(|v| keep(v.0))
                .map(|(s, c)| scale * s.mass * c)
                .sum()
        };
        let mut out: serde_json::Map<String, Value> = found.into_iter().collect();
        let sums = json!({"etas": total(&live), "folded": total(&folded), "new": total(&new)});
        println!("    expected {sums}");
        out.insert("expected".into(), sums);
        Value::Object(out)
    };
    let within = |a: i64, b: i64| move |s: &Spot| (year(a)..year(b)).contains(&s.issue);
    let mut report = serde_json::Map::new();
    let periods = [
        ("chosen on, 2000-2013", 2000, 2014),
        ("held back, 2014-2025", 2014, 2026),
        ("rehearsal, 2026", 2026, 2027),
        ("all, 2000-2026", 2000, 2027),
    ];
    for (name, a, b) in periods {
        println!("{days} days, {name}");
        report.insert(name.into(), sheet(&within(a, b), 1.));
    }
    println!("{days} days, held back, M6 and above");
    let size = |s: &Spot| s.event.map(|i| set.w.all[i].mag);
    let late = within(2014, 2026);
    let (mut all, mut large) = (0., 0.);
    for m in tested
        .iter()
        .flat_map(|s| s.iter())
        .filter(|s| late(s))
        .filter_map(size)
    {
        all += 1.;
        large += f64::from(u8::from(m >= 6.));
    }
    let keep = |s: &Spot| late(s) && size(s).is_none_or(|m| m >= 6.);
    report.insert("held back, M6+".into(), sheet(&keep, large / all));
    // Each year alone, for every comparison that the 2027 test makes.
    let pairs = [
        ("new over live folded", &new, &folded),
        ("new over live etas", &new, &live),
        ("new over new physics", &new, &physics),
        ("new physics over live folded", &physics, &folded),
    ];
    for (name, a, b) in pairs {
        let years: Vec<Value> = (2000..=2026)
            .map(|y| {
                let g = part(&within(y, y + 1), 1., a, b);
                json!({"year": y, "n": g.0, "gain": g.1, "interval": g.2})
            })
            .collect();
        let clear = |from: u64| {
            let late = years.iter().filter(|v| v["year"].as_u64() >= Some(from));
            late.filter(|v| v["interval"][0].as_f64() > Some(0.))
                .count()
        };
        println!(
            "  years clearly ahead, {name}: {} of 27, {} since 2014",
            clear(2000),
            clear(2014)
        );
        report.insert(format!("years, {name}"), years.into());
    }
    let fits: Vec<Value> = seen
        .iter()
        .enumerate()
        .map(|(i, s)| json!({"start": first_year(i + TRAINED), "parameters": s.x, "pace": s.pace}))
        .collect();
    report.insert("fits".into(), fits.into());
    let folder = crate::data::root().join("research/soon-dense/results");
    std::fs::create_dir_all(&folder)?;
    let text = serde_json::to_string_pretty(&Value::Object(report))? + "\n";
    std::fs::write(folder.join(format!("{days}.json")), text)?;
    Ok(())
}

/// Expected against recorded, by a property of each cell.
fn table(
    name: &str,
    spots: &[Spot],
    count: &dyn Fn(&Spot) -> f64,
    key: &dyn Fn(&Spot) -> f64,
    cuts: &[f64],
) {
    let mut sums = vec![[0.; 2]; cuts.len() + 1];
    for s in spots {
        let k = cuts.partition_point(|c| *c <= key(s));
        if s.event.is_some() {
            sums[k][0] += 1.;
        } else {
            sums[k][1] += s.mass * count(s);
        }
    }
    let text: Vec<String> = sums
        .iter()
        .map(|s| format!("{:.0}/{:.0}={:.2}", s[0], s[1], s[0] / s[1].max(1e-9)))
        .collect();
    println!("  {name:22} cuts {cuts:?}: {}", text.join("  "));
}

pub fn run(args: &[String]) -> Result<()> {
    let clock = std::time::Instant::now();
    let note = |s: &str| eprintln!("{:6.1} s  {s}", clock.elapsed().as_secs_f64());
    let days: f64 = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(1.);
    let only: Vec<&str> = args.iter().skip(2).map(String::as_str).collect();
    let until = match args.first().map(String::as_str) {
        Some("check" | "whole" | "sums" | "told" | "dev" | "mix" | "globe" | "redraw" | "level") => 2012,
        Some("final") => 2026,
        _ => return Err(
            "usage: soon-dense check|whole|sums|told|dev|mix|globe|redraw|level|final <days> [variants]"
                .into(),
        ),
    };
    if args[0] == "level" {
        return levels(days);
    }
    let set = Setup::new(until, false)?;
    note("setup");
    let spots = kept(&format!("spots-{days}-{until}"), || {
        set.spots(days, 6).expect("live models")
    });
    note("spots");
    if args[0] == "final" {
        return finish(&set, &spots, days);
    }
    if args[0] == "redraw" {
        return crate::mix::redraw(set, spots, days, until);
    }
    if args[0] == "globe" {
        return crate::mix::globe(set, spots, days, until, &only);
    }
    if args[0] == "mix" {
        return crate::mix::run(set, spots, days, until, &only);
    }
    let tested: Vec<&[Spot]> = spots[TESTED..].iter().map(Vec::as_slice).collect();
    let live: Vec<Vec<f64>> = tested
        .iter()
        .map(|s| s.iter().map(|s| s.live).collect())
        .collect();
    let folded: Vec<Vec<f64>> = tested
        .iter()
        .map(|s| s.iter().map(|s| s.folded).collect())
        .collect();
    let refs = |v: &[Vec<f64>]| -> Vec<Vec<f64>> { v.to_vec() };
    let score = |a: &[Vec<f64>], b: &[Vec<f64>]| {
        let a: Vec<&[f64]> = a.iter().map(Vec::as_slice).collect();
        let b: Vec<&[f64]> = b.iter().map(Vec::as_slice).collect();
        gain(&set.w.grid, &tested, &a, &b)
    };
    println!("{days} days, windows from {}", FIRST + 2 * TESTED as i64);
    show("live folded over live etas", score(&folded, &live));
    for (i, s) in tested.iter().enumerate() {
        let one =
            |v: &[Vec<f64>]| -> f64 { gain(&set.w.grid, &tested[i..=i], &[&v[i]], &[&live[i]]).1 };
        let total: f64 = s.iter().map(|s| s.mass * s.live).sum();
        println!(
            "    {} folded {:+.3}  expected {total:.0}",
            2000 + 2 * i,
            one(&folded)
        );
    }
    if args[0] == "check" {
        for name in ["live", "folded"] {
            println!("recorded / expected, {name}");
            let c = |s: &Spot| if name == "live" { s.live } else { s.folded };
            for (b, s) in tested.iter().enumerate() {
                let m = &set.maps[b + TESTED];
                println!("  window {}", 2000 + 2 * b);
                table(
                    "typical depth km",
                    s,
                    &c,
                    &|s| m.depth[s.cell].exp() - 10.,
                    &[20., 35., 70., 150.],
                );
                table(
                    "regional productivity",
                    s,
                    &c,
                    &|s| m.region[s.cell],
                    &[-0.6, -0.2, 0.2, 0.6],
                );
                table(
                    "clustering",
                    s,
                    &c,
                    &|s| m.cluster[s.cell],
                    &[0.2, 0.35, 0.5],
                );
                table(
                    "times usual",
                    s,
                    &c,
                    &|s| s.live / (m.quiet[0][s.cell] * 3. * days),
                    &[1.5, 4., 20., 100.],
                );
            }
        }
        return Ok(());
    }
    if args[0] == "sums" {
        for v in variants().iter().filter(|v| only.contains(&v.name)) {
            sums(&set, &spots, v, days);
        }
        return Ok(());
    }
    if args[0] == "told" {
        for v in variants().iter().filter(|v| only.contains(&v.name)) {
            told(&set, &spots, v, days);
        }
        return Ok(());
    }
    if args[0] == "whole" {
        let v = variants()
            .into_iter()
            .find(|v| only.first().map_or(v.name == "lean", |n| v.name == *n))
            .ok_or("no such variant")?;
        whole(&set, &spots, &v, days, spots.len() - 1);
        return Ok(());
    }
    let ways: Vec<(&str, Way)> = WAYS
        .into_iter()
        .filter(|w| {
            only.contains(&"surfaces") && matches!(w.1, Way::Folds(_) | Way::Trees(_, 1))
                || only.contains(&"forests") && matches!(w.1, Way::Trees(_, 4))
                || only.contains(&"chosen") && w.0 == CHOSEN.1
                || only.contains(&"wide") && w.1 == Way::Trees(F, 4)
        })
        .collect();
    // The design to beat: docs/next.md's forests and level, read from the
    // cache that `next` left. Printed for every variant that grows the chosen
    // forests, window by window.
    let goal: Option<Vec<Vec<f64>>> = (!ways.is_empty()).then(|| {
        let raw: Vec<Vec<f64>> = (TESTED..spots.len())
            .map(|b| {
                let of = format!(
                    "{}-{}-{days}-{}-{}",
                    CHOSEN.1,
                    CHOSEN.0,
                    first_year(b),
                    spots[b].len()
                );
                kept(&of, || {
                    panic!("the baseline forests are missing from the cache")
                })
            })
            .collect();
        correct(&set.w.grid, &tested, &raw, days, LEVEL)
    });
    if let Some(goal) = &goal {
        show("next.md design over live etas", score(goal, &live));
        show("    over live folded", score(goal, &folded));
    }
    let mut found: Vec<(String, Vec<Vec<f64>>)> = vec![];
    let mut leveled: Vec<(String, Vec<Vec<f64>>)> = vec![];
    for v in variants() {
        if !only.is_empty() && !only.contains(&v.name) {
            continue;
        }
        // The two windows before 2000 only train forests.
        let from = if ways.is_empty() { TESTED } else { TRAINED };
        let seen = look(&set, &spots, &v, days, from);
        note(v.name);
        let counts: Vec<Vec<f64>> = seen[TESTED - from..]
            .iter()
            .map(|s| s.count.clone())
            .collect();
        show(&format!("{} over live etas", v.name), score(&counts, &live));
        for (name, c) in &found {
            show(&format!("    over {name}"), score(&counts, c));
        }
        let each: Vec<String> = (0..tested.len())
            .map(|i| {
                let g = gain(&set.w.grid, &tested[i..=i], &[&counts[i]], &[&live[i]]);
                format!("{} {:+.4}", 2000 + 2 * i, g.1)
            })
            .collect();
        println!("        by window: {}", each.join("  "));
        for (i, s) in seen[TESTED - from..].iter().enumerate() {
            println!("    fit {} {:.2?} pace {:.2?}", 2000 + 2 * i, s.x, s.pace);
        }
        found.push((v.name.into(), refs(&counts)));
        // Results that `next` left hold fewer features.
        let held = seen[0].features.first().map_or(0, Vec::len);
        let mut ways = ways.clone();
        ways.retain(|w| matches!(w.1, Way::Folds(n) | Way::Trees(n, _) if n <= held));
        for ((name, _), c) in ways
            .iter()
            .zip(surfaces(v.name, days, &spots, &seen, &ways))
        {
            show(&format!("  {name} over live etas"), score(&c, &live));
            show("      over live folded", score(&c, &folded));
            let Some(goal) = goal.as_ref().filter(|_| name.contains("four forests")) else {
                continue;
            };
            let level = correct(&set.w.grid, &tested, &c, days, LEVEL);
            show("      with level, over live etas", score(&level, &live));
            show("      WITH LEVEL, OVER NEXT.MD DESIGN", score(&level, goal));
            for (other, c) in &leveled {
                show(&format!("      with level, over {other}"), score(&level, c));
            }
            let each: Vec<String> = (0..tested.len())
                .map(|i| {
                    let g = gain(&set.w.grid, &tested[i..=i], &[&level[i]], &[&goal[i]]);
                    format!("{} {:+.4}", 2000 + 2 * i, g.1)
                })
                .collect();
            println!("        by window: {}", each.join("  "));
            leveled.push((format!("{}, {name}", v.name), level));
        }
        note("surfaces");
    }
    Ok(())
}

/// Ways to correct the physics-based count, trained on earlier windows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    Folds(usize),
    Trees(usize, u64),
}
const WAYS: [(&str, Way); 7] = [
    ("folds, 11 features", Way::Folds(11)),
    ("folds, 20 features", Way::Folds(OLD)),
    ("trees, 11 features", Way::Trees(11, 1)),
    ("trees, 20 features", Way::Trees(OLD, 1)),
    ("four forests, 11 features", Way::Trees(11, 4)),
    ("four forests, 20 features", Way::Trees(OLD, 4)),
    ("four forests, 26 features", Way::Trees(F, 4)),
];

pub enum Fitted {
    Folds(Surface),
    Trees(trees::Grove),
}
impl Fitted {
    pub fn new(way: Way, rows: &[Vec<Row>], b: usize, seed: u64) -> Self {
        let train: Vec<&Row> = rows[..b - 1].iter().flatten().collect();
        let check: Vec<&Row> = rows[b - 1].iter().collect();
        let seed = 100 + b as u64 + seed;
        match way {
            Way::Folds(n) => {
                let columns: Vec<usize> = (0..n).collect();
                Self::Folds(fold::fit(&train, Some(&check), &columns, seed))
            }
            Way::Trees(n, k) => {
                let columns: Vec<usize> = (0..n).collect();
                Self::Trees(trees::Grove::fit(
                    &train,
                    &check,
                    &columns,
                    &trees::PLAIN,
                    seed,
                    k,
                ))
            }
        }
    }
    pub fn log(&self, x: &[f64]) -> f64 {
        match self {
            Self::Folds(s) => s.log(x),
            Self::Trees(s) => s.log(x),
        }
    }
}

/// Corrected counts for every scored window, one list for each way.
fn surfaces(
    name: &str,
    days: f64,
    spots: &[Vec<Spot>],
    seen: &[Seen],
    ways: &[(&str, Way)],
) -> Vec<Vec<Vec<f64>>> {
    let rows: Vec<Vec<Row>> = seen
        .iter()
        .enumerate()
        .map(|(i, s)| rows(&spots[i + TRAINED], &s.count, &s.features))
        .collect();
    let first = TESTED - TRAINED;
    // The largest fits start first so that none is left running alone.
    let mut jobs: Vec<(usize, usize)> = (first..rows.len())
        .flat_map(|b| (0..ways.len()).map(move |k| (b, k)))
        .collect();
    jobs.reverse();
    let mut found = parallel::map(&jobs, |&(b, k)| -> Vec<f64> {
        let year = first_year(b + TRAINED);
        kept(
            &format!("{}-{name}-{days}-{year}-{}", ways[k].0, rows[b].len()),
            || {
                let s = Fitted::new(ways[k].1, &rows, b, 0);
                let counts = rows[b].iter().zip(&seen[b].count);
                counts.map(|(r, c)| c * s.log(&r.x).exp()).collect()
            },
        )
    });
    found.reverse();
    let mut out = vec![vec![]; ways.len()];
    for (i, v) in found.into_iter().enumerate() {
        out[i % ways.len()].push(v);
    }
    out
}

/// Expected totals before learning, exactly and from the drawn cells. The
/// cells were drawn for other maps, so a sharper one could hide some of its
/// total where few were drawn, and score too well.
fn sums(set: &Setup, spots: &[Vec<Spot>], v: &Variant, days: f64) {
    let other = merged(set, v);
    let book = other.as_ref().unwrap_or(&set.book);
    let blocks = set.blocks(book, &set.maps_for(v.sharp), days, v.smallest, v.read);
    let ids: Vec<usize> = (TESTED..blocks.len()).collect();
    let found = parallel::map(&ids, |&b| {
        let name = format!("{}-{days}-{}-{}", v.name, first_year(b), spots[b].len());
        let seen: Seen = old(&name).unwrap_or_else(|| panic!("run dev {days} {} first", v.name));
        let t = Theta::new(&std::array::from_fn(|i| seen.x[i]));
        let block = &blocks[b];
        let k = Kernels::new(book, &t, block.parents());
        let quiet = t.mu * (block.span.end - block.span.start);
        let all = quiet
            + block
                .parents()
                .map(|i| offspring(book, &t, block, i))
                .sum::<f64>();
        let drawn: Vec<f64> = spots[b]
            .iter()
            .filter(|s| s.event.is_none())
            .map(|s| s.mass * count(book, &t, &k, block, s.cell, s.issue))
            .collect();
        let sum: f64 = drawn.iter().sum();
        let mean = sum / drawn.len() as f64;
        let error = drawn.iter().map(|v| (v - mean).powi(2)).sum::<f64>().sqrt();
        let learned: f64 = spots[b]
            .iter()
            .zip(&seen.count)
            .map(|(s, c)| s.mass * c)
            .sum();
        let hits = spots[b].iter().filter(|s| s.event.is_some()).count();
        [all, sum, error, learned, hits as f64]
    });
    println!(
        "{} for {days} days: before learning, every cell and drawn cells. After, drawn cells",
        v.name
    );
    let mut total = [0.; 5];
    for (b, f) in ids.iter().zip(&found) {
        println!(
            "  {} exact {:.0}  drawn {:.0} +- {:.0}  learned {:.0}  recorded {:.0}",
            first_year(*b),
            f[0],
            f[1],
            f[2],
            f[3],
            f[4]
        );
        for k in 0..5 {
            total[k] += if k == 2 { f[k] * f[k] } else { f[k] };
        }
    }
    println!(
        "  all  exact {:.0}  drawn {:.0} +- {:.0}  learned {:.0}  recorded {:.0}",
        total[0],
        total[1],
        total[2].sqrt(),
        total[3],
        total[4]
    );
}

/// What each mainshock of M7+ had shown by the first issue a day or more after
/// it: offspring attributed to it so far against those due, M4.8+ and smaller
/// ones apart. The small ones recorded for each large one vary so much from one
/// sequence to the next that they can hide a productive one.
fn told(set: &Setup, spots: &[Vec<Spot>], v: &Variant, days: f64) {
    let other = merged(set, v);
    let book = other.as_ref().unwrap_or(&set.book);
    let blocks = set.blocks(book, &set.maps_for(v.sharp), days, v.smallest, v.read);
    let ids: Vec<usize> = (TESTED..blocks.len()).collect();
    let found = parallel::map(&ids, |&b| {
        let name = format!("{}-{days}-{}-{}", v.name, first_year(b), spots[b].len());
        let seen: Seen = old(&name).unwrap_or_else(|| panic!("run dev {days} {} first", v.name));
        let sight = Sight::new(set, book, &blocks[..=b], v, &seen.vector());
        let span = blocks[b].span;
        let pace = seen.pace.unwrap_or(STEADY);
        (book.before(span.start)..book.before(span.end))
            .filter(|&i| book.events[i].mag >= 7.)
            .filter_map(|i| {
                let e = &book.events[i];
                let issue = span.issue(e.time + 1.) + days;
                let m = Moment::new(
                    book,
                    &blocks[b],
                    &sight.powers[b],
                    &sight.links,
                    &v.form,
                    issue,
                );
                let [a, b, c, d] = m.shown(i)?;
                let h = pace[1].exp();
                Some((e.time, e.mag, [a, h * b, c, h * d], m.learned(i, &pace)?))
            })
            .collect::<Vec<_>>()
    });
    println!(
        "{} for {days} days: recorded and due by the first issue a day or more after each M7+",
        v.name
    );
    println!("  day since 1970, magnitude: M4.8+, smaller, learned factor");
    let mut all = vec![];
    for (time, mag, [a, b, c, d], f) in found.into_iter().flatten() {
        println!("  {time:.2} M{mag:.1}: {a:6.1} of {b:6.1}, {c:6.1} of {d:6.1}, {f:.2}");
        all.push([a, b, c, d]);
    }
    // If chance alone decided which offspring are small, their number would
    // scatter around its share of all by one binomial variance.
    let all: Vec<[f64; 4]> = all.into_iter().filter(|v| v[0] + v[2] >= 8.).collect();
    let share = |odds: f64, v: &[f64; 4]| odds * v[3] / (v[1] + odds * v[3]);
    let small: f64 = all.iter().map(|v| v[2]).sum();
    let mut odds = 1.;
    for _ in 0..200 {
        let due: f64 = all.iter().map(|v| (v[0] + v[2]) * share(odds, v)).sum();
        odds *= (small / due).powf(0.7);
    }
    let excess = |v: &[f64; 4]| {
        let (n, p) = (v[0] + v[2], share(odds, v));
        (v[2] - n * p).powi(2) / (n * p * (1. - p))
    };
    println!(
        "  {} mainshocks with 8 offspring or more: small ones scatter {:.2} times as much as chance",
        all.len(),
        all.iter().map(excess).sum::<f64>() / all.len() as f64
    );
}

/// Sum a forecast over every cell of the globe for a few issues of one window
/// and compare with the estimate from drawn cells.
fn whole(set: &Setup, spots: &[Vec<Spot>], v: &Variant, days: f64, b: usize) {
    let seen = look(set, spots, v, days, TRAINED);
    let rows: Vec<Vec<Row>> = seen
        .iter()
        .enumerate()
        .map(|(i, s)| rows(&spots[i + TRAINED], &s.count, &s.features))
        .collect();
    let s = Fitted::new(Way::Trees(OLD, 1), &rows, b - TRAINED, 0);
    let old = &seen[b - TRAINED];
    let drawn = |f: &dyn Fn(usize) -> f64| -> f64 {
        spots[b]
            .iter()
            .enumerate()
            .map(|(i, s)| s.mass * f(i))
            .sum()
    };
    let estimate = [
        drawn(&|i| old.count[i]),
        drawn(&|i| old.count[i] * s.log(&old.features[i]).exp()),
    ];
    let other = merged(set, v);
    let book = other.as_ref().unwrap_or(&set.book);
    let maps = set.maps_for(v.sharp);
    let blocks = set.blocks(book, &maps, days, v.smallest, v.read);
    // Weights that `next` had no use for keep a map out.
    let x = std::array::from_fn(|i| old.x.get(i).copied().unwrap_or([0., -40.][i / 18]));
    let sight = Sight::new(set, book, &blocks[..=b], v, &x);
    let span = blocks[b].span;
    let issues = ((span.end - span.start) / days).round() as usize;
    let mut sums = vec![];
    for n in 0..issues {
        let issue = span.start + n as f64 * days;
        let at: Vec<(usize, f64)> = (0..set.w.grid.len()).map(|c| (c, issue)).collect();
        let found = sight.read(b, &at, old.pace.as_ref());
        sums.extend(found.iter().map(|(c, x)| [*c, c * s.log(x).exp()]));
    }
    let exact = sums.iter().fold([0.; 2], |a, s| [a[0] + s[0], a[1] + s[1]]);
    println!(
        "  expected in the window from {}: every cell, then drawn cells",
        FIRST + 2 * b as i64
    );
    for (name, i) in [("without trees", 0), ("with trees", 1)] {
        println!(
            "    {name:14} {:.1}  {:.1}  ratio {:.4}",
            exact[i],
            estimate[i],
            estimate[i] / exact[i]
        );
    }
}
