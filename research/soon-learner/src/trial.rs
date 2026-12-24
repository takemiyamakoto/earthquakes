//! Rolling trials of each idea against the live forecast.
//!
//! `soon dev <days> [variants] [chosen]` scores 2000-2013, the years used to
//! choose a design. With `chosen` it also grows the forests and compares the
//! result with the design in docs/next.md. With `joint` too, it does the same for
//! forests that the three horizons share in part.
use crate::data::{threshold, year, Quake, Result};
use crate::engine::{
    self, count, fit, offspring, Block, Book, Kernels, Maps, Theta, Trait, Vector,
};
use crate::features::{smooth, spacing};
use crate::fold::{self, Crease, Row, Surface};
use crate::grid::Grid;
use crate::joint::Horizon;
use crate::learn::{features, pace, view, Links, Pace, F};
use crate::level::{correct, Level};
use crate::reference::{Etas, Span};
use crate::space::{state, Footprints};
use crate::study::{last, World};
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
const FIVE: f64 = 4.95;

/// Where slow results are kept. The baseline files there are links to the
/// ones `next` left in .cache/next, which this crate never writes.
pub const CACHE: &str = ".cache/soon-learner";

/// Read a slow result from the cache, or make and keep it.
pub fn kept<T: serde::Serialize + serde::de::DeserializeOwned>(
    name: &str,
    make: impl FnOnce() -> T,
) -> T {
    let folder = crate::data::root().join(CACHE);
    let path = folder.join(format!("{name}-{VERSION}.json"));
    let old = std::fs::read(&path).ok();
    if let Some(v) = old.and_then(|t| serde_json::from_slice(&t).ok()) {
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
/// Whether a slow result is already in the cache.
pub fn stored(name: &str) -> bool {
    let folder = crate::data::root().join(CACHE);
    folder.join(format!("{name}-{VERSION}.json")).exists()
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
    pub event: Option<usize>,
    pub mass: f64,
    /// Counts under the live ETAS and, from 2000, the live folded surface.
    pub live: f64,
    pub folded: f64,
}

pub struct Setup {
    pub w: World,
    pub book: Book,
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
    let items: Vec<(usize, f64, f64)> = (0..n)
        .map(|i| {
            let e = &set.book.events[i];
            let due = t.own(e.mag, [0.; 2]) * (1. - engine::left(t.decay(e.mag), start - e.time));
            (set.book.cells[i], due, links.born(i, start))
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
        let mut set = Self {
            w,
            book,
            starts,
            ends,
            maps: found.into_iter().map(Arc::new).collect(),
            early: engine::START,
        };
        // Attribute aftershocks with one early model, so that no regional map
        // depends on anything a later window will be scored on.
        let blocks = set.blocks(1., ALL, Trait::Place);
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
        let links = Links::new(&set.book, &t, &k, &every);
        let found = parallel::map(&set.starts, |&s| regions(&set, &t, &links, s));
        drop(every);
        drop(blocks);
        set.early = x;
        for (m, region) in set.maps.iter_mut().zip(found) {
            Arc::get_mut(m).ok_or("a map is still in use")?.region = region;
        }
        Ok(set)
    }
    pub fn blocks(&self, days: f64, smallest: f64, read: Trait) -> Vec<Block> {
        let ids: Vec<usize> = (0..self.starts.len()).collect();
        parallel::map(&ids, |&i| {
            let span = Span::new(self.starts[i], self.ends[i], days);
            Block::new(&self.book, self.maps[i].clone(), span, smallest, read)
        })
    }

    /// The live model's cells: every scored earthquake, then `controls` drawn
    /// cells for each.
    pub fn spots(&self, days: f64, controls: usize) -> Result<Vec<Vec<Spot>>> {
        let blocks = self.blocks(days, FIVE, Trait::Place);
        let ids: Vec<usize> = (0..blocks.len()).collect();
        // Fit or read the references first. They parallelize inside.
        let live: Vec<Vector> = parallel::map(&ids, |&b| {
            let p = self.w.etas(self.starts[b.max(TRAINED)], days);
            let mut x = [0.; engine::P];
            x[..8].copy_from_slice(&p);
            (x[12], x[13]) = (-40., -40.);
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
            let mut out = self.sample(
                b,
                &blocks[b],
                &live[b],
                controls,
                17 + b as u64 * 101 + days as u64,
            );
            if let Some(f) = &folds[b] {
                let m = self.w.maps(self.starts[b]);
                let params = self.w.etas(self.starts[b], days);
                let q = Etas::new(&params);
                let span = &blocks[b].span;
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
    /// Every scored earthquake of a block in window `b`, then `controls` drawn
    /// cells for each, with their live ETAS counts.
    fn sample(&self, b: usize, block: &Block, x: &Vector, controls: usize, seed: u64) -> Vec<Spot> {
        let (t, days) = (Theta::new(x), block.span.days);
        let k = Kernels::new(&self.book, &t, block.parents());
        let mut rng = Rng::new(seed);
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
        out
    }
    /// The cells of one window for forecasts issued `shift` days later than
    /// usual. The window still ends where it did, so no target period runs on
    /// into the next one.
    fn shifted(&self, b: usize, days: f64, shift: f64) -> Vec<Spot> {
        let span = Span::new(self.starts[b] + shift, self.ends[b], days);
        let block = Block::new(&self.book, self.maps[b].clone(), span, FIVE, Trait::Place);
        let p = self.w.etas(self.starts[b.max(TRAINED)], days);
        let mut x = [0.; engine::P];
        x[..8].copy_from_slice(&p);
        (x[12], x[13]) = (-40., -40.);
        let seed = 900_017 + b as u64 * 101 + days as u64 + (1000. * shift) as u64 * 7919;
        self.sample(b, &block, &x, 6, seed)
    }
    fn wide(&self, b: usize, cell: usize) -> f64 {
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
    };
    let small = Variant {
        name: "small",
        smallest: ALL,
        ..base.clone()
    };
    let mix = Variant {
        name: "mix",
        free: with(&[12, 13]),
        ..small.clone()
    };
    let decay = Variant {
        name: "decay",
        free: with(&[12, 13, 8, 9]),
        ..small.clone()
    };
    let depth = Variant {
        name: "depth",
        free: with(&[12, 13, 8, 9, 10]),
        ..small.clone()
    };
    let region = Variant {
        name: "region",
        free: with(&[12, 13, 8, 9, 10, 11]),
        ..small.clone()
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
    vec![
        base, small, mix, decay, depth, region, learn, zones, own, lean, plain,
    ]
}

/// Bump after changing how a variant is fitted or read, so that nothing stale
/// is reused.
const VERSION: u32 = 1;

/// A variant's counts and features for the spots of one window.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Seen {
    pub x: Vector,
    pub pace: Option<Pace>,
    pub count: Vec<f64>,
    pub features: Vec<[f64; F]>,
}

/// Fit before each window from `from` on, then look at its spots.
pub fn look(set: &Setup, spots: &[Vec<Spot>], v: &Variant, days: f64, from: usize) -> Vec<Seen> {
    let blocks = set.blocks(days, v.smallest, v.read);
    let mut ids: Vec<usize> = (from..blocks.len()).collect();
    ids.reverse();
    let mut out = parallel::map(&ids, |&b| {
        let name = format!("{}-{days}-{}-{}", v.name, first_year(b), spots[b].len());
        kept(&name, || {
            let past: Vec<&Block> = blocks[b.saturating_sub(v.back)..b].iter().collect();
            let mut start = set.early;
            for k in [12, 13] {
                if !v.free.contains(&k) {
                    start[k] = -40.;
                }
            }
            let x = fit(&set.book, &past, start, &v.free);
            let t = Theta::new(&x);
            let every: Vec<&Block> = blocks[..=b].iter().collect();
            let k = Kernels::new(&set.book, &t, 0..blocks[b].parents().end);
            // Nothing learns before its time: links are read up to each issue.
            let links = Links::new(&set.book, &t, &k, &every);
            let powers: Vec<_> = every.iter().map(|b| b.powers(&set.book, &t)).collect();
            let sight = |b: usize, s: &Spot| {
                let at = (s.cell, s.issue);
                view(
                    &set.book, &t, &k, &blocks[b], &powers[b], &links, v.zones, at,
                )
            };
            let pace = v.learn.then(|| {
                let views: Vec<_> = (b.saturating_sub(3)..b)
                    .flat_map(|p| spots[p].iter().map(move |s| (p, s)))
                    .map(|(p, s)| (sight(p, s), s.event.is_some(), s.mass))
                    .collect();
                pace(&views, v.zones)
            });
            let (mut count, mut found) = (vec![], vec![]);
            for s in &spots[b] {
                let c = sight(b, s);
                count.push(c.count(pace.as_ref()));
                found.push(features(
                    &set.book,
                    &set.w.grid,
                    &k,
                    &blocks[b],
                    &powers[b],
                    &c,
                    pace.as_ref(),
                    (s.cell, s.issue),
                ));
            }
            Seen {
                x,
                pace,
                count,
                features: found,
            }
        })
    });
    out.reverse();
    out
}

/// Counts and features at some cells and issues.
pub type Look = (Vec<f64>, Vec<[f64; F]>);

/// Read cells of the last of `every` window with physics already fitted before
/// it, at the horizon of those blocks. `at` need not hold that horizon's issues.
fn glance(
    set: &Setup,
    v: &Variant,
    every: &[&Block],
    seen: &Seen,
    at: &[Vec<(usize, f64)>],
) -> Vec<Look> {
    let t = Theta::new(&seen.x);
    let own = every[every.len() - 1];
    let k = Kernels::new(&set.book, &t, 0..own.parents().end);
    let links = Links::new(&set.book, &t, &k, every);
    let q = own.powers(&set.book, &t);
    at.iter()
        .map(|list| {
            let each = parallel::map(list, |&at| {
                assert!(at.1 < own.span.end, "an issue beyond what was read");
                let c = view(&set.book, &t, &k, own, &q, &links, v.zones, at);
                let x = features(
                    &set.book,
                    &set.w.grid,
                    &k,
                    own,
                    &q,
                    &c,
                    seen.pace.as_ref(),
                    at,
                );
                (c.count(seen.pace.as_ref()), x)
            });
            each.into_iter().unzip()
        })
        .collect()
}

/// Days by which training forecasts are shifted, besides none.
pub fn shifts(days: f64) -> Vec<f64> {
    match days {
        1. => vec![0.25, 0.5, 0.75],
        7. => (1..7).map(f64::from).collect(),
        _ => (1..6).map(|k| 5. * f64::from(k)).collect(),
    }
}
/// Name of the shifted cells of one window in the cache.
pub fn shift_name(days: f64, year: i64, shift: f64) -> String {
    format!("shifted-{}-{days}-{year}-{shift}", CHOSEN.0)
}
/// Name of what the physics of `from` days says at the cells of `days`.
pub fn cross_name(from: f64, days: f64, year: i64) -> String {
    format!("cross-{}-{from}-at-{days}-{year}", CHOSEN.0)
}
/// Name of the M4.8 and M4.9 earthquakes of one window in the cache.
pub fn small_name(days: f64, year: i64) -> String {
    format!("small-{}-{days}-{year}", CHOSEN.0)
}

/// Physics at new cells: `small` reads the cells of earthquakes just below M5,
/// `shift` reads forecasts issued on other days, and
/// `cross` reads one horizon's cells with the physics of the others.
fn more(set: &Setup, what: &str, days: f64) -> Result<()> {
    let v = variants()
        .into_iter()
        .find(|v| v.name == CHOSEN.0)
        .ok_or("no such variant")?;
    let read = |d: f64| -> (Vec<Vec<Spot>>, Vec<Seen>) {
        let spots: Vec<Vec<Spot>> = kept(&format!("spots-{d}-2012"), || panic!("run dev first"));
        let seen = (TRAINED..spots.len())
            .map(|b| {
                let name = format!("{}-{d}-{}-{}", v.name, first_year(b), spots[b].len());
                kept(&name, || panic!("run dev first"))
            })
            .collect();
        (spots, seen)
    };
    let (spots, own) = read(days);
    let of = |s: &[Spot]| -> Vec<(usize, f64)> { s.iter().map(|s| (s.cell, s.issue)).collect() };
    if what == "small" {
        let blocks = set.blocks(days, v.smallest, v.read);
        // The last window is only ever forecast.
        for b in TRAINED..spots.len() - 1 {
            let span = blocks[b].span;
            let events = &set.book.events;
            let found: Vec<Spot> = (set.book.before(span.start)..set.book.before(span.end))
                .filter(|&i| (ALL..FIVE).contains(&events[i].mag))
                .map(|i| Spot {
                    cell: set.book.cells[i],
                    issue: span.issue(events[i].time),
                    event: Some(i),
                    mass: 0.,
                    live: 0.,
                    folded: 0.,
                })
                .collect();
            let every: Vec<&Block> = blocks[..=b].iter().collect();
            let n = found.len();
            let large = spots[b].iter().filter(|s| s.event.is_some()).count();
            let _: (Vec<Spot>, Look) = kept(&small_name(days, first_year(b)), || {
                let look = glance(set, &v, &every, &own[b - TRAINED], &[of(&found)]).remove(0);
                (found, look)
            });
            println!("  {}: {n} small beside {large} large", first_year(b));
        }
        return Ok(());
    }
    if what == "shift" {
        let blocks = set.blocks(days, v.smallest, v.read);
        // The last window is only ever forecast.
        for b in TRAINED..spots.len() - 1 {
            let year = first_year(b);
            let new: Vec<(f64, Vec<Spot>)> =
                parallel::map(&shifts(days), |&s| (s, set.shifted(b, days, s)));
            let mut at: Vec<_> = new.iter().map(|n| of(&n.1)).collect();
            // The usual cells must give what the cache already holds.
            at.push(of(&spots[b])[..500].to_vec());
            let mut found = glance(
                set,
                &v,
                &blocks[..=b].iter().collect::<Vec<_>>(),
                &own[b - TRAINED],
                &at,
            );
            let check = found.pop().ok_or("nothing read")?;
            let old = &own[b - TRAINED];
            // Reading JSON can change the last digit of a number.
            let gap = |a: f64, b: f64| (a - b).abs() / (1e-6 + b.abs());
            let counts = check.0.iter().zip(&old.count);
            let rows = check.1.iter().zip(&old.features);
            let off = counts
                .map(|(a, b)| gap(a.ln(), b.ln()))
                .chain(rows.flat_map(|(a, b)| a.iter().zip(b).map(|(a, b)| gap(*a, *b))))
                .fold(0., f64::max);
            println!("  {year}: cached rows reproduced to {off:.1e}");
            if off > 1e-6 {
                return Err("physics does not reproduce the cached rows".into());
            }
            for ((shift, spots), look) in new.into_iter().zip(found) {
                kept(&shift_name(days, year, shift), || (spots, look));
            }
        }
        return Ok(());
    }
    for from in [1., 7., 30.].into_iter().filter(|d| *d != days) {
        let blocks = set.blocks(from, v.smallest, v.read);
        let (_, other) = read(from);
        for b in TRAINED..spots.len() {
            // A long horizon's last forecast ends early. Read to the end.
            let span = Span {
                end: set.ends[b],
                ..blocks[b].span
            };
            let far = Block::new(&set.book, set.maps[b].clone(), span, v.smallest, v.read);
            let every: Vec<&Block> = blocks[..b].iter().chain([&far]).collect();
            let look = || glance(set, &v, &every, &other[b - TRAINED], &[of(&spots[b])]).remove(0);
            let _: Look = kept(&cross_name(from, days, first_year(b)), look);
        }
        println!("  {from} days read at {days} days");
    }
    Ok(())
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

pub fn rows(spots: &[Spot], count: &[f64], features: &[[f64; F]]) -> Vec<Row> {
    spots
        .iter()
        .zip(count)
        .zip(features)
        .map(|((s, c), x)| Row {
            x: x.to_vec(),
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
    let size = |s: &Spot| s.event.map(|i| set.book.events[i].mag);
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
    let folder = crate::data::root().join("research/soon-learner/results");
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
        Some("check" | "whole" | "dev" | "level" | "bench" | "shift" | "cross" | "small") => 2012,
        Some("final") => 2026,
        _ => {
            return Err(
                "usage: soon check|whole|dev|level|bench|shift|cross|small|final <days> [variants]"
                    .into(),
            )
        }
    };
    if args[0] == "level" {
        return levels(days);
    }
    if args[0] == "bench" {
        return crate::bench::run(days, &only);
    }
    let set = Setup::new(until, false)?;
    note("setup");
    if ["shift", "cross", "small"].contains(&args[0].as_str()) {
        return more(&set, &args[0], days);
    }
    let spots = kept(&format!("spots-{days}-{until}"), || {
        set.spots(days, 6).expect("live models")
    });
    note("spots");
    if args[0] == "final" {
        return finish(&set, &spots, days);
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
    if args[0] == "whole" {
        let v = variants()
            .into_iter()
            .find(|v| v.name == "lean")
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
        })
        .collect();
    // The design to beat: docs/next.md's forests and level, read from the
    // cache that `next` left. Printed for every variant that grows the chosen
    // forests, window by window.
    let goal: Option<Vec<Vec<f64>>> = ways.iter().any(|w| w.0 == CHOSEN.1).then(|| {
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
    let against = |c: &[Vec<f64>], goal: &[Vec<f64>]| {
        let level = correct(&set.w.grid, &tested, c, days, LEVEL);
        show("      with level, over live etas", score(&level, &live));
        show("      WITH LEVEL, OVER NEXT.MD DESIGN", score(&level, goal));
        let each: Vec<String> = (0..tested.len())
            .map(|i| {
                let g = gain(&set.w.grid, &tested[i..=i], &[&level[i]], &[&goal[i]]);
                format!("{} {:+.4}", 2000 + 2 * i, g.1)
            })
            .collect();
        println!("        by window: {}", each.join("  "));
    };
    let mut found: Vec<(String, Vec<Vec<f64>>)> = vec![];
    for v in variants() {
        if !only.is_empty() && !only.contains(&v.name) {
            continue;
        }
        let seen = look(&set, &spots, &v, days, TRAINED);
        note(v.name);
        let counts: Vec<Vec<f64>> = seen[TESTED - TRAINED..]
            .iter()
            .map(|s| s.count.clone())
            .collect();
        show(&format!("{} over live etas", v.name), score(&counts, &live));
        if let Some((name, c)) = found.last() {
            show(&format!("    over {name}"), score(&counts, c));
        }
        let end = &seen[seen.len() - 1];
        println!("    last fit {:.2?} pace {:.2?}", end.x, end.pace);
        found.push((v.name.into(), refs(&counts)));
        for ((name, _), c) in ways
            .iter()
            .zip(surfaces(v.name, days, &spots, &seen, &ways))
        {
            show(&format!("  {name} over live etas"), score(&c, &live));
            show("      over live folded", score(&c, &folded));
            let Some(goal) = goal.as_ref().filter(|_| *name == CHOSEN.1) else {
                continue;
            };
            against(&c, goal);
        }
        if only.contains(&"joint") {
            let c = joint(&set, &v, days, until)?;
            show("  joint forests over live etas", score(&c, &live));
            show("      over live folded", score(&c, &folded));
            against(&c, goal.as_ref().ok_or("add chosen")?);
        }
        note("surfaces");
    }
    Ok(())
}

/// Counts corrected by forests that horizons share in part, for every scored
/// window. Needs the physics of all three horizons.
fn joint(set: &Setup, v: &Variant, days: f64, until: i64) -> Result<Vec<Vec<f64>>> {
    let all = [1., 7., 30.];
    let mut seen = vec![];
    for d in all {
        let spots = kept(&format!("spots-{d}-{until}"), || {
            set.spots(d, 6).expect("live models")
        });
        seen.push((look(set, &spots, v, d, TRAINED), spots));
    }
    let logs = kept(&format!("joint, 16 forests-{}-{until}", v.name), || {
        let horizons: Vec<Horizon> = all
            .iter()
            .zip(&seen)
            .map(|(&days, (seen, spots))| Horizon {
                days,
                rows: seen
                    .iter()
                    .zip(&spots[TRAINED..])
                    .map(|(v, s)| rows(s, &v.count, &v.features))
                    .collect(),
            })
            .collect();
        crate::joint::logs(&horizons, TESTED - TRAINED)
    });
    let i = all.iter().position(|d| *d == days).ok_or("1, 7 or 30")?;
    let physics = seen[i].0[TESTED - TRAINED..].iter();
    Ok(physics
        .zip(&logs[i])
        .map(|(s, l)| s.count.iter().zip(l).map(|(c, l)| c * l.exp()).collect())
        .collect())
}

/// Ways to correct the physics-based count, trained on earlier windows.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Folds(usize),
    Trees(usize, u64),
}
const WAYS: [(&str, Way); 6] = [
    ("folds, 11 features", Way::Folds(11)),
    ("folds, 20 features", Way::Folds(F)),
    ("trees, 11 features", Way::Trees(11, 1)),
    ("trees, 20 features", Way::Trees(F, 1)),
    ("four forests, 11 features", Way::Trees(11, 4)),
    ("four forests, 20 features", Way::Trees(F, 4)),
];

enum Fitted {
    Folds(Surface),
    Trees(trees::Grove),
}
impl Fitted {
    fn new(way: Way, rows: &[Vec<Row>], b: usize) -> Self {
        let train: Vec<&Row> = rows[..b - 1].iter().flatten().collect();
        let check: Vec<&Row> = rows[b - 1].iter().collect();
        let seed = 100 + b as u64;
        match way {
            Way::Folds(n) => {
                let columns: Vec<usize> = (0..n).collect();
                Self::Folds(fold::fit(&train, Some(&check), &columns, seed))
            }
            Way::Trees(n, k) => {
                let columns: Vec<usize> = (0..n).collect();
                Self::Trees(trees::Grove::fit(&train, &check, &columns, seed, k))
            }
        }
    }
    fn log(&self, x: &[f64]) -> f64 {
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
                let s = Fitted::new(ways[k].1, &rows, b);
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

/// Sum a forecast over every cell of the globe for a few issues of one window
/// and compare with the estimate from drawn cells.
fn whole(set: &Setup, spots: &[Vec<Spot>], v: &Variant, days: f64, b: usize) {
    let seen = look(set, spots, v, days, TRAINED);
    let rows: Vec<Vec<Row>> = seen
        .iter()
        .enumerate()
        .map(|(i, s)| rows(&spots[i + TRAINED], &s.count, &s.features))
        .collect();
    let s = Fitted::new(Way::Trees(F, 1), &rows, b - TRAINED);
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
    let blocks = set.blocks(days, v.smallest, v.read);
    let every: Vec<&Block> = blocks[..=b].iter().collect();
    let t = Theta::new(&old.x);
    let k = Kernels::new(&set.book, &t, 0..blocks[b].parents().end);
    let links = Links::new(&set.book, &t, &k, &every);
    let q = blocks[b].powers(&set.book, &t);
    let span = blocks[b].span;
    let issues = ((span.end - span.start) / days).round() as usize;
    let cells: Vec<usize> = (0..set.w.grid.len()).step_by(2000).collect();
    let sums = parallel::map(&cells, |&a| {
        let mut sum = [0.; 2];
        for cell in a..(a + 2000).min(set.w.grid.len()) {
            for n in 0..issues {
                let at = (cell, span.start + n as f64 * days);
                let c = view(&set.book, &t, &k, &blocks[b], &q, &links, v.zones, at);
                let x = features(
                    &set.book,
                    &set.w.grid,
                    &k,
                    &blocks[b],
                    &q,
                    &c,
                    old.pace.as_ref(),
                    at,
                );
                let rate = c.count(old.pace.as_ref());
                sum[0] += rate;
                sum[1] += rate * s.log(&x).exp();
            }
        }
        sum
    });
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
