//! Rolling trials of each idea against the live forecast.
//!
//! `soon dev <days> [variants] [chosen]` scores 2000-2013, the years used to
//! choose a design. With `chosen` it also grows the forests and compares the
//! result with the design in docs/next.md.
use crate::data::{threshold, year, Quake, Result};
use crate::engine::{
    self, count, fit, offspring, Block, Book, Kernels, Maps, Theta, Trait, Vector,
};
use crate::features::{smooth, spacing};
use crate::fold::{self, Crease, Row, Surface};
use crate::grid::Grid;
use crate::learn::{
    features, pace, view, Cellview, Form, Kin, Late, Links, Moment, Pace, ALONE, F, STEADY,
};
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
const TRAINED: usize = 2;
pub const ALL: f64 = 4.75;
const FIVE: f64 = 4.95;

/// Where slow results are kept. The baseline files there are links to the
/// ones `next` left in .cache/next, which this crate never writes.
pub const CACHE: &str = ".cache/soon-sequence";

/// Read a slow result from the cache.
fn known<T: serde::de::DeserializeOwned>(name: &str) -> Option<T> {
    let path = crate::data::root()
        .join(CACHE)
        .join(format!("{name}-{VERSION}.json"));
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// Read a slow result from the cache, or make and keep it.
fn kept<T: serde::Serialize + serde::de::DeserializeOwned>(
    name: &str,
    make: impl FnOnce() -> T,
) -> T {
    let folder = crate::data::root().join(CACHE);
    let path = folder.join(format!("{name}-{VERSION}.json"));
    if let Some(v) = known(name) {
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
fn first_year(b: usize) -> i64 {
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
        let links = Links::new(&set.book, &t, &k, &every, LARGE, None);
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
    /// What sequences learn from beyond their own totals.
    pub form: Form,
    /// Whether the forests also read the learned growth and the expected count
    /// of the variant in `like`.
    pub beside: bool,
    /// Least magnitude that can learn a zone.
    pub large: f64,
    /// Attribute more aftershocks to events that have already had many. Reads
    /// the pace of the variant in `like`.
    pub sharp: bool,
    /// A variant whose fitted ETAS is the same, so that it can be reused.
    pub like: Option<&'static str>,
}
const LARGE: f64 = 6.;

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
        form: ALONE,
        beside: false,
        large: LARGE,
        sharp: false,
        like: None,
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
    let mut out = vec![
        base,
        small,
        mix,
        decay,
        depth,
        region,
        learn,
        zones,
        own,
        lean.clone(),
        plain,
    ];
    out.extend(
        forms()
            .into_iter()
            .map(|(name, form, large, sharp)| Variant {
                name,
                form,
                large,
                sharp,
                like: Some("lean"),
                ..lean.clone()
            }),
    );
    let week = out.iter().find(|v| v.name == "recent").cloned();
    out.extend(week.map(|v| Variant {
        name: "recent beside lean",
        beside: true,
        ..v
    }));
    out
}

/// Ways to learn more from each sequence. All else is as in `lean`.
fn forms() -> Vec<(&'static str, Form, f64, bool)> {
    use {Kin::*, Late::Days};
    let kin = |k: Kin| Form {
        kin: Some(k),
        ..ALONE
    };
    // Whether anything followed in the past month, then how much lately.
    let month = Some((Days(30.), 0.01));
    let late = |l: Option<Late>| Form {
        kin: None,
        late: [month, l.map(|l| (l, 1.))],
    };
    let of = |name, form| (name, form, LARGE, false);
    vec![
        of("again", ALONE),
        of("birth", kin(Birth)),
        of("parents", kin(Parents)),
        of("line", kin(Line)),
        of("clan", kin(Kin::Clan)),
        of("late", late(None)),
        of("late day", late(Some(Days(1.)))),
        of("late week", late(Some(Days(7.)))),
        of("late clan day", late(Some(Late::Clan(1.)))),
        of("recent", late(Some(Late::Clan(7.)))),
        of(
            "late parents",
            Form {
                kin: Some(Parents),
                ..late(Some(Days(1.)))
            },
        ),
        of("late clan month", late(Some(Late::Clan(30.)))),
        of(
            "recent, parents",
            Form {
                kin: Some(Parents),
                ..late(Some(Late::Clan(7.)))
            },
        ),
        ("sharp", ALONE, LARGE, true),
        ("recent, sharp", late(Some(Late::Clan(7.))), LARGE, true),
        ("zones 5.5", ALONE, 5.5, false),
        ("recent, zones 5.5", late(Some(Late::Clan(7.))), 5.5, false),
    ]
}

/// Bump after changing how a variant is fitted or read, so that nothing stale
/// is reused.
const VERSION: u32 = 1;

/// A variant's counts and features for the spots of one window.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Seen {
    pub x: Vector,
    #[serde(deserialize_with = "padded")]
    pub pace: Option<Pace>,
    pub count: Vec<f64>,
    pub features: Vec<[f64; F]>,
    /// More columns for the forests, or nothing.
    #[serde(default)]
    pub told: Vec<Vec<f64>>,
}

/// Older files hold a shorter pace. What they lack plays no part there.
fn padded<'a, D: serde::Deserializer<'a>>(d: D) -> std::result::Result<Option<Pace>, D::Error> {
    let old: Option<Vec<f64>> = serde::Deserialize::deserialize(d)?;
    Ok(old.map(|v| pad(&v)))
}
fn pad(v: &[f64]) -> Pace {
    let mut out = STEADY;
    out.iter_mut().zip(v).for_each(|(a, b)| *a = *b);
    out
}

/// A variant fitted before one window, ready to look at cells of that window
/// and of earlier ones.
pub struct Sight<'a> {
    set: &'a Setup,
    blocks: &'a [Block],
    x: Vector,
    t: Theta,
    pub k: Kernels,
    pub links: Links,
    pub powers: Vec<engine::Powers>,
    zone: Option<f64>,
}
impl<'a> Sight<'a> {
    pub fn new(set: &'a Setup, blocks: &'a [Block], v: &Variant, b: usize, start: &Start) -> Self {
        let x = start.x;
        let t = Theta::new(&x);
        let every: Vec<&Block> = blocks[..=b].iter().collect();
        let k = Kernels::new(&set.book, &t, 0..blocks[b].parents().end);
        // Nothing learns before its time: links are read up to each issue.
        let links = Links::new(&set.book, &t, &k, &every, v.large, start.sharp);
        let powers = every.iter().map(|b| b.powers(&set.book, &t)).collect();
        Self {
            set,
            blocks,
            x,
            t,
            k,
            links,
            powers,
            zone: v.zones.then_some(v.large),
        }
    }
    /// What each form sees at the given cells and issues of window `b`, handed
    /// to `then` with the position of each. Works issue by issue, because what
    /// an earthquake has shown by then is the same for every cell.
    fn each<R: Send>(
        &self,
        b: usize,
        forms: &[Form],
        at: &[(usize, f64)],
        then: impl Fn(usize, Vec<Cellview>) -> R + Sync,
    ) -> Vec<R> {
        self.issues(b, forms, at, |i, m| {
            let of = |(n, f)| {
                let (book, block) = (&self.set.book, &self.blocks[b]);
                let (t, k, l) = (&self.t, &self.k, &self.links);
                view(book, t, k, block, l, m, (n, f), self.zone, at[i].0)
            };
            then(i, forms.iter().enumerate().map(of).collect())
        })
    }
    fn issues<R: Send>(
        &self,
        b: usize,
        forms: &[Form],
        at: &[(usize, f64)],
        then: impl Fn(usize, &Moment) -> R + Sync,
    ) -> Vec<R> {
        let (book, block, q) = (&self.set.book, &self.blocks[b], &self.powers[b]);
        let natal = self.links.natal(book, block, q);
        let mut order: Vec<usize> = (0..at.len()).collect();
        order.sort_by(|&i, &j| at[i].1.total_cmp(&at[j].1).then(i.cmp(&j)));
        let groups: Vec<&[usize]> = order.chunk_by(|&i, &j| at[i].1 == at[j].1).collect();
        let found = parallel::map(&groups, |group| {
            let issue = at[group[0]].1;
            let m = Moment::new(book, block, q, &self.links, &natal, issue, forms);
            group.iter().map(|&i| (i, then(i, &m))).collect::<Vec<_>>()
        });
        let mut found: Vec<(usize, R)> = found.into_iter().flatten().collect();
        found.sort_by_key(|v| v.0);
        found.into_iter().map(|v| v.1).collect()
    }
    /// Read something from the state of all sequences for each cell and issue.
    pub fn moments<R: Send>(
        &self,
        b: usize,
        forms: &[Form],
        at: &[(usize, f64)],
        read: impl Fn(usize, &Moment) -> R + Sync,
    ) -> Vec<R> {
        self.issues(b, forms, at, |i, m| read(at[i].0, m))
    }
    fn spots(&self, b: usize, forms: &[Form], spots: &[Spot]) -> Vec<Vec<Cellview>> {
        self.each(b, forms, &places(spots), |_, v| v)
    }
}
pub fn places(spots: &[Spot]) -> Vec<(usize, f64)> {
    spots.iter().map(|s| (s.cell, s.issue)).collect()
}

/// What a variant is fitted from: the ETAS parameters from the windows before
/// `b`, and the shape and scale to share out aftershocks with, if it does so.
pub struct Start {
    x: Vector,
    sharp: Option<[f64; 2]>,
}
pub fn begin(set: &Setup, blocks: &[Block], v: &Variant, days: f64, b: usize, n: usize) -> Start {
    let name = |of: &str| format!("{of}-{days}-{}-{n}", first_year(b));
    if let Some(old) = v.like.and_then(|of| known::<Seen>(&name(of))) {
        return Start {
            x: old.x,
            sharp: old
                .pace
                .filter(|_| v.sharp)
                .map(|p| [p[0].exp(), p[1].exp()]),
        };
    }
    assert!(!v.sharp, "score the variant that this one is like first");
    let past: Vec<&Block> = blocks[b.saturating_sub(v.back)..b].iter().collect();
    let mut start = set.early;
    for k in [12, 13] {
        if !v.free.contains(&k) {
            start[k] = -40.;
        }
    }
    Start {
        x: fit(&set.book, &past, start, &v.free),
        sharp: None,
    }
}

/// Fit before each window from `from` on, then look at its spots.
pub fn look(set: &Setup, spots: &[Vec<Spot>], v: &Variant, days: f64, from: usize) -> Vec<Seen> {
    let blocks = set.blocks(days, v.smallest, v.read);
    // One window at a time. Each step inside uses every thread.
    (from..blocks.len())
        .map(|b| {
            let n = spots[b].len();
            let name = format!("{}-{days}-{}-{n}", v.name, first_year(b));
            kept(&name, || {
                let start = begin(set, &blocks, v, days, b, n);
                let s = Sight::new(set, &blocks, v, b, &start);
                let pace = v.learn.then(|| {
                    let past = b.saturating_sub(3)..b;
                    let views: Vec<Vec<Vec<Cellview>>> = past
                        .clone()
                        .map(|p| s.spots(p, &[v.form], &spots[p]))
                        .collect();
                    let views: Vec<_> = past
                        .zip(&views)
                        .flat_map(|(p, c)| spots[p].iter().zip(c))
                        .map(|(s, c)| (&c[0], s.event.is_some(), s.mass))
                        .collect();
                    pace(&views, &v.form, v.zones)
                });
                let at = places(&spots[b]);
                let (count, features) = s
                    .each(b, &[v.form], &at, |i, c| {
                        let (book, grid, q) = (&set.book, &set.w.grid, &s.powers[b]);
                        let (c, p) = (&c[0], pace.as_ref());
                        (
                            c.count(p),
                            features(book, grid, &s.k, &blocks[b], q, c, p, at[i]),
                        )
                    })
                    .into_iter()
                    .unzip();
                let old = v.like.filter(|_| v.beside);
                let old = old.map(|of| format!("{of}-{days}-{}-{n}", first_year(b)));
                let told = old.map_or(vec![], |of| {
                    let old = known::<Seen>(&of).expect("score the other variant first");
                    old.features.iter().map(|x| vec![x[14], x[19]]).collect()
                });
                Seen {
                    x: s.x,
                    pace,
                    count,
                    features,
                    told,
                }
            })
        })
        .collect()
}

/// The pace and the counts of one form in each window.
type Screened = Vec<(Pace, Vec<f64>)>;

/// Score many forms by their physics alone. They share one ETAS fit and most
/// of the work, so this costs far less than `look` for each.
fn screen(
    set: &Setup,
    spots: &[Vec<Spot>],
    days: f64,
    only: &[&str],
) -> Vec<(&'static str, Screened)> {
    let all: Vec<Variant> = variants()
        .into_iter()
        .filter(|v| v.like == Some("lean") && (only.is_empty() || only.contains(&v.name)))
        .collect();
    let blocks = set.blocks(days, ALL, Trait::Place);
    let name = |v: &Variant, b: usize| {
        format!(
            "screen {}-{days}-{}-{}",
            v.name,
            first_year(b),
            spots[b].len()
        )
    };
    let mut out: Vec<(&str, Vec<_>)> = all.iter().map(|v| (v.name, vec![])).collect();
    for b in TESTED..spots.len() {
        for (large, sharp) in [(LARGE, false), (LARGE, true), (5.5, false), (5.5, true)] {
            let new: Vec<&Variant> = all
                .iter()
                .filter(|v| (v.large, v.sharp) == (large, sharp))
                .filter(|v| known::<[Vec<f64>; 2]>(&name(v, b)).is_none())
                .collect();
            if new.is_empty() {
                continue;
            }
            let clock = std::time::Instant::now();
            let start = begin(set, &blocks, new[0], days, b, spots[b].len());
            let s = Sight::new(set, &blocks, new[0], b, &start);
            let forms: Vec<Form> = new.iter().map(|v| v.form).collect();
            let views: Vec<Vec<Vec<Cellview>>> =
                (b - 3..=b).map(|p| s.spots(p, &forms, &spots[p])).collect();
            let took = clock.elapsed().as_secs_f64();
            for (n, v) in new.iter().enumerate() {
                kept(&name(v, b), || {
                    let past: Vec<_> = (b - 3..b)
                        .zip(&views)
                        .flat_map(|(p, c)| spots[p].iter().zip(c))
                        .map(|(s, c)| (&c[n], s.event.is_some(), s.mass))
                        .collect();
                    let pace = pace(&past, &v.form, v.zones);
                    let count: Vec<f64> =
                        views[3].iter().map(|c| c[n].count(Some(&pace))).collect();
                    [pace.to_vec(), count]
                });
            }
            let sizes: Vec<usize> = (0..new.len())
                .map(|n| views[3].iter().map(|c| c[n].len()).sum::<usize>() / views[3].len())
                .collect();
            eprintln!(
                "  {}: views {took:.0} s, all {:.0} s, sources per cell {sizes:?}",
                first_year(b),
                clock.elapsed().as_secs_f64()
            );
        }
        for (v, o) in all.iter().zip(&mut out) {
            let [pace, count] = known::<[Vec<f64>; 2]>(&name(v, b)).expect("made above");
            o.1.push((pad(&pace), count));
        }
    }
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

pub fn rows(spots: &[Spot], seen: &Seen) -> Vec<Row> {
    let more = |i: usize| seen.told.get(i).map_or(&[][..], Vec::as_slice);
    spots
        .iter()
        .zip(&seen.count)
        .zip(&seen.features)
        .enumerate()
        .map(|(i, ((s, c), x))| Row {
            x: [x, more(i)].concat(),
            hit: f64::from(u8::from(s.event.is_some())),
            mass: s.mass * c,
        })
        .collect()
}

fn show(name: &str, g: (usize, f64, [f64; 2])) {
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
    let raw = surfaces((v.name, 0), days, spots, &seen, &[way]).remove(0);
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
    let folder = crate::data::root().join("research/soon-sequence/results");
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
        Some("check" | "whole" | "dev" | "level" | "screen" | "probe" | "residue") => 2012,
        Some("final") => 2026,
        _ => {
            return Err(
                "usage: soon-sequence check|whole|dev|screen|level|final <days> [variants]".into(),
            )
        }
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
    if args[0] == "probe" {
        crate::probe::shares(&set, &spots, days);
        return Ok(());
    }
    if args[0] == "screen" {
        let lean: Vec<Seen> = (TESTED..spots.len())
            .map(|b| {
                let of = format!("lean-{days}-{}-{}", first_year(b), spots[b].len());
                known(&of).expect("the baseline")
            })
            .collect();
        let lean: Vec<Vec<f64>> = lean.into_iter().map(|s| s.count).collect();
        show("lean over live etas", score(&lean, &live));
        for (name, found) in screen(&set, &spots, days, &only) {
            let c: Vec<Vec<f64>> = found.iter().map(|f| f.1.clone()).collect();
            show(&format!("{name} over live etas"), score(&c, &live));
            show("    over lean", score(&c, &lean));
            let each: Vec<String> = (0..tested.len())
                .map(|i| {
                    let g = gain(&set.w.grid, &tested[i..=i], &[&c[i]], &[&lean[i]]);
                    format!("{:+.4}", g.1)
                })
                .collect();
            println!("        by window: {}", each.join("  "));
            for (i, f) in found.iter().enumerate() {
                let p: Vec<String> = f.0.iter().map(|v| format!("{v:+.2}")).collect();
                println!("        pace {}: {}", 2000 + 2 * i, p.join(" "));
            }
        }
        return Ok(());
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
            .find(|v| v.name == only.first().copied().unwrap_or("lean"))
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
    let base: Option<Vec<Vec<f64>>> = (!ways.is_empty()).then(|| {
        (TESTED..spots.len())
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
            .collect()
    });
    let leveled = |raw: &[Vec<f64>]| correct(&set.w.grid, &tested, raw, days, LEVEL);
    let goal = base.as_deref().map(leveled);
    if let Some(goal) = &goal {
        show("next.md design over live etas", score(goal, &live));
        show("    over live folded", score(goal, &folded));
    }
    if args[0] == "residue" {
        crate::probe::residue(&set, &spots, &goal.ok_or("say chosen")?, days);
        return Ok(());
    }
    // Four sets of four forests each, from seeds that every variant shares.
    // One set alone moves a score by up to 0.0014.
    const SEEDS: [u64; 4] = [0, 1000, 2000, 3000];
    let sets = |v: &Variant, seen: &[Seen]| -> Vec<Vec<Vec<f64>>> {
        let way = WAYS.into_iter().filter(|w| w.0 == CHOSEN.1);
        let way: Vec<_> = way.collect();
        let grow = |&s: &u64| surfaces((v.name, s), days, &spots, seen, &way).remove(0);
        SEEDS.iter().map(grow).collect()
    };
    // Averaged in the log, as within one set.
    let blend = |sets: &[&Vec<Vec<f64>>]| -> Vec<Vec<f64>> {
        let n = sets.len() as f64;
        (0..tested.len())
            .map(|w| {
                (0..tested[w].len())
                    .map(|i| (sets.iter().map(|s| s[w][i].ln()).sum::<f64>() / n).exp())
                    .collect()
            })
            .collect()
    };
    let versus = |name: &str, c: &[Vec<f64>], goal: &[Vec<f64>]| {
        show(name, score(c, goal));
        let each: Vec<String> = (0..tested.len())
            .map(|i| {
                let g = gain(&set.w.grid, &tested[i..=i], &[&c[i]], &[&goal[i]]);
                format!("{} {:+.4}", 2000 + 2 * i, g.1)
            })
            .collect();
        println!("        by window: {}", each.join("  "));
    };
    let old = only.contains(&"trees").then(|| {
        let lean = variants().into_iter().find(|v| v.name == CHOSEN.0);
        let lean = lean.expect("the design to beat");
        sets(&lean, &look(&set, &spots, &lean, days, TRAINED))
    });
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
            .zip(surfaces((v.name, 0), days, &spots, &seen, &ways))
        {
            show(&format!("  {name} over live etas"), score(&c, &live));
            show("      over live folded", score(&c, &folded));
            if *name != CHOSEN.1 {
                continue;
            }
            let (Some(base), Some(goal)) = (&base, &goal) else {
                continue;
            };
            let level = leveled(&c);
            show("      with level, over live etas", score(&level, &live));
            versus("      WITH LEVEL, OVER NEXT.MD DESIGN", &level, goal);
            // The average in the log with the forests of the old design.
            let pair: Vec<Vec<f64>> = c
                .iter()
                .zip(base)
                .map(|(a, b)| a.iter().zip(b).map(|(a, b)| (a * b).sqrt()).collect())
                .collect();
            let level = leveled(&pair);
            show("      averaged with the old", score(&level, &live));
            versus("      AVERAGED, OVER NEXT.MD DESIGN", &level, goal);
        }
        note("surfaces");
        if let Some(old) = &old {
            // Sixteen forests on every side, so that only the physics differs.
            let new = sets(&v, &seen);
            let all = |s: &[Vec<Vec<f64>>]| leveled(&blend(&s.iter().collect::<Vec<_>>()));
            let (base, mine) = (all(old), all(&new));
            show("    sixteen on the old physics", score(&base, &live));
            show("    sixteen on the new physics", score(&mine, &live));
            for (seed, (a, b)) in SEEDS.iter().zip(new.iter().zip(old)) {
                let g = score(&leveled(a), &leveled(b));
                show(&format!("      set {seed} over its match"), g);
            }
            versus("    SIXTEEN OVER SIXTEEN ON LEAN", &mine, &base);
            let half = leveled(&blend(&[&new[0], &new[1], &old[2], &old[3]]));
            versus("    EIGHT AND EIGHT OVER SIXTEEN ON LEAN", &half, &base);
            note("trees");
        }
    }
    Ok(())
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
    fn new(way: Way, rows: &[Vec<Row>], b: usize, seed: u64) -> Self {
        let train: Vec<&Row> = rows[..b - 1].iter().flatten().collect();
        let check: Vec<&Row> = rows[b - 1].iter().collect();
        let seed = 100 + b as u64 + seed;
        match way {
            Way::Folds(n) => {
                let columns: Vec<usize> = (0..n).collect();
                Self::Folds(fold::fit(&train, Some(&check), &columns, seed))
            }
            Way::Trees(n, k) => {
                // Every feature means what the variant adds as well.
                let n = if n == F { train[0].x.len() } else { n };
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

/// Corrected counts for every scored window, one list for each way. A `seed`
/// grows other trees on the same rows, to see how much forests vary.
fn surfaces(
    (name, seed): (&str, u64),
    days: f64,
    spots: &[Vec<Spot>],
    seen: &[Seen],
    ways: &[(&str, Way)],
) -> Vec<Vec<Vec<f64>>> {
    let rows: Vec<Vec<Row>> = seen
        .iter()
        .enumerate()
        .map(|(i, s)| rows(&spots[i + TRAINED], s))
        .collect();
    let first = TESTED - TRAINED;
    // The largest fits start first so that none is left running alone.
    let mut jobs: Vec<(usize, usize)> = (first..rows.len())
        .flat_map(|b| (0..ways.len()).map(move |k| (b, k)))
        .collect();
    jobs.reverse();
    let other = match seed {
        0 => String::new(),
        _ => format!(", trees {seed}"),
    };
    let mut found = parallel::map(&jobs, |&(b, k)| -> Vec<f64> {
        let year = first_year(b + TRAINED);
        kept(
            &format!(
                "{}-{name}{other}-{days}-{year}-{}",
                ways[k].0,
                rows[b].len()
            ),
            || {
                let s = Fitted::new(ways[k].1, &rows, b, seed);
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
        .map(|(i, s)| rows(&spots[i + TRAINED], s))
        .collect();
    let s = Fitted::new(Way::Trees(F, 1), &rows, b - TRAINED, 0);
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
    let start = begin(set, &blocks, v, days, b, spots[b].len());
    let sight = Sight::new(set, &blocks, v, b, &start);
    let span = blocks[b].span;
    let issues = ((span.end - span.start) / days).round() as usize;
    let mut sums = vec![];
    for n in 0..issues {
        let issue = span.start + n as f64 * days;
        let at: Vec<(usize, f64)> = (0..set.w.grid.len()).map(|c| (c, issue)).collect();
        sums.extend(sight.each(b, &[v.form], &at, |i, c| {
            let (book, grid, q) = (&set.book, &set.w.grid, &sight.powers[b]);
            let (c, p) = (&c[0], old.pace.as_ref());
            let x = features(book, grid, &sight.k, &blocks[b], q, c, p, at[i]);
            let rate = c.count(p);
            [rate, rate * s.log(&x).exp()]
        }));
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
