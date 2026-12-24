//! Forecasts that learn from each sequence as it unfolds.
//!
//! ETAS gives every earthquake of one size the same expected number of
//! aftershocks and a round zone. Real sequences differ. Each later earthquake
//! is shared out among the earlier ones that may have triggered it, in
//! proportion to their rates. An event that has produced O of an expected E
//! so far then counts for (a + O) / (a + E) times the usual number, which is
//! the mean of a gamma prior of shape a after seeing the data. For large
//! events the zone is learned the same way: b parts of the round kernel to one
//! part around each earthquake it seems to have triggered.
//!
//! O can only count what was recorded, so E must cover the same. For an event
//! i with productivity N_i, g the density of its aftershocks in time,
//!
//!   E_i(s) = N_i r_i [ integral from 0 to s of g(u) phi_i(u) du ]
//!
//! where phi_i(u) is the share recorded at that time (gap.rs) and r_i is how
//! many earthquakes above the floor are recorded there per M4.8+, over the
//! number that a slope of one would give.
use crate::engine::{descend, left, place, Block, Book, Kernels, Powers, Theta, LESS};
use crate::gap::Missing;
use crate::grid::Grid;
use crate::reference::MEMORY;
use curved_patches::parallel;

/// Events that can learn a zone.
const LARGE: f64 = 6.;

/// How the expected number of offspring allows for what the record misses.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Honest {
    /// Hours to days after a large earthquake.
    pub gaps: bool,
    /// Places and years with few small earthquakes on record.
    pub record: bool,
}

/// Which earlier events may have triggered each earthquake. Read only up to
/// the issue time, so nothing later leaks in.
pub struct Links {
    /// Large parents of each event, with their shares.
    large: Vec<Vec<(u32, f32)>>,
    /// For each event, when its likely offspring were reported and running
    /// counts.
    grown: Vec<Vec<(f64, f64)>>,
    /// Offspring of each event that a gap hid, as a share of all.
    missing: Vec<Option<Missing>>,
    /// Recorded earthquakes per M4.8+ for each event, over the usual number,
    /// and the share of them below M4.8.
    record: Vec<[f32; 2]>,
    delay: f64,
}

impl Links {
    /// `blocks` must be in time order. Events before the first use its maps.
    pub fn new(book: &Book, t: &Theta, k: &Kernels, blocks: &[&Block], honest: Honest) -> Self {
        let last = blocks.last().map_or(0, |b| b.parents().end);
        let powers: Vec<Powers> = blocks.iter().map(|b| b.powers(book, t)).collect();
        let pulse = powers.first().map_or(vec![], Powers::pulse);
        let smallest = blocks.first().map_or(0., |b| b.smallest);
        let ids: Vec<usize> = (0..last).collect();
        let found = parallel::map(&ids, |&j| {
            let e = &book.events[j];
            if e.mag < smallest {
                return vec![];
            }
            let n = blocks.partition_point(|b| b.span.start <= e.time);
            let (b, q) = (blocks[n.max(1) - 1], &powers[n.max(1) - 1]);
            let cell = book.cells[j];
            let quiet = t.quiet(&b.maps, cell);
            let mut total = quiet;
            let mut parts = vec![];
            for &(i, slot) in book.seen(cell, e.time) {
                let (part, own) = (k.part(slot), q.own(i as usize));
                if i as usize >= j || part <= 0. || own <= 0. {
                    continue;
                }
                let at = place(e.time - book.events[i as usize].time);
                let table = &pulse[book.class[i as usize] as usize];
                let (n, z) = (at as usize, f64::from(at.fract()));
                let now = f64::from(table[n]) * (1. - z) + f64::from(table[n + 1]) * z;
                let w = own * now * part;
                total += w;
                parts.push((i, w));
            }
            parts.retain(|p| p.1 > 1e-3 * total);
            parts
                .into_iter()
                .map(|(i, w)| (i, (w / total) as f32))
                .collect::<Vec<_>>()
        });
        let mut grown: Vec<Vec<(f64, f64)>> = vec![vec![]; last];
        for (j, parts) in found.iter().enumerate() {
            for &(i, w) in parts {
                grown[i as usize].push((book.told(j), f64::from(w)));
            }
        }
        for list in &mut grown {
            list.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut sum = 0.;
            for v in list {
                sum += v.1;
                v.1 = sum;
            }
        }
        let large = found
            .into_iter()
            .map(|p| {
                p.into_iter()
                    .filter(|(i, _)| book.events[*i as usize].mag >= LARGE)
                    .collect()
            })
            .collect();
        let missing = parallel::map(&ids, |&i| {
            let e = &book.events[i];
            let some = honest.gaps && e.mag >= smallest;
            some.then(|| Missing::new(&book.loud, e, t.decay(e.mag)))
                .flatten()
        });
        let usual = 10_f64.powf(LESS - book.loud.floor.max(smallest));
        let record = ids
            .iter()
            .map(|&i| {
                if smallest >= LESS || !honest.record && book.delay == 0. {
                    return [1., 0.];
                }
                let small = f64::from(book.record[i][0]).exp();
                let all = if honest.record {
                    (1. + small) / usual
                } else {
                    1.
                };
                [all as f32, (small / (1. + small)) as f32]
            })
            .collect();
        Self {
            large,
            grown,
            missing,
            record,
            delay: book.delay,
        }
    }
    /// Offspring of an event that should be on record at an age, when it has
    /// `own` in all and `now` is the share still to come.
    pub fn owed(&self, i: usize, own: f64, now: f64, age: f64, late: impl Fn(f64) -> f64) -> f64 {
        let hidden = |s: f64| self.missing[i].as_ref().map_or(0., |m| m.by(s));
        let [all, small] = self.record[i].map(f64::from);
        let mut due = 1. - now - hidden(age);
        if self.delay > 0. && small > 0. {
            let s = age - self.delay;
            due = (1. - small) * due + small * (1. - late(s) - hidden(s));
        }
        own * all * due.max(0.)
    }
    /// Offspring attributed to an event before a time.
    pub fn born(&self, event: usize, time: f64) -> f64 {
        let list = &self.grown[event];
        let n = list.partition_point(|v| v.0 < time);
        if n == 0 {
            0.
        } else {
            list[n - 1].1
        }
    }
}

/// How fast forecasts learn, in logarithms: prior shape a, observed events per
/// expected one, prior weight b of the round zone, then corrections to the
/// overall productivity and background.
pub type Pace = [f64; 5];
pub const STEADY: Pace = [0.7, 0.5, 1.5, 0., 0.];

/// One source of expected events in one cell at one issue.
#[derive(Clone, Copy)]
struct Source {
    /// Expected events in the cell with no learning, or, for a learned zone,
    /// per unit of weight.
    due: f32,
    born: f32,
    /// Expected offspring so far, before scaling.
    owed: f32,
    kind: u8,
}
const ROUND: u8 = 0;
const LARGE_ROUND: u8 = 1;
const ZONE: u8 = 2;

pub struct Cellview {
    quiet: f64,
    sources: Vec<Source>,
}

thread_local! {
    /// Weight gathered for each large event, reused so that adding to one
    /// needs no search. Every entry is zero between calls.
    static GATHER: std::cell::RefCell<Vec<f64>> = const { std::cell::RefCell::new(vec![]) };
}

/// Everything that sends expected events to a cell.
#[allow(clippy::too_many_arguments)]
pub fn view(
    book: &Book,
    t: &Theta,
    k: &Kernels,
    b: &Block,
    q: &Powers,
    links: &Links,
    zones: bool,
    (cell, issue): (usize, f64),
) -> Cellview {
    let mut sources = vec![];
    let mut large: Vec<u32> = vec![];
    let mut gather = GATHER.take();
    if gather.len() < book.events.len() {
        gather.resize(book.events.len(), 0.);
    }
    for &(i, slot) in book.seen(cell, issue) {
        let part = k.part(slot);
        if part <= 0. {
            continue;
        }
        let own = q.own(i as usize);
        if own > 0. {
            let e = &book.events[i as usize];
            let (d, age) = (q.decay(book, i as usize), issue - e.time);
            let now = left(d, age);
            sources.push(Source {
                due: (own * (now - left(d, age + b.span.days)) * part) as f32,
                born: links.born(i as usize, issue) as f32,
                owed: links.owed(i as usize, own, now, age, |s| left(d, s)) as f32,
                kind: if zones && e.mag >= LARGE {
                    LARGE_ROUND
                } else {
                    ROUND
                },
            });
        }
        if zones {
            for &(p, w) in &links.large[i as usize] {
                let sum = &mut gather[p as usize];
                if *sum == 0. {
                    large.push(p);
                }
                *sum += f64::from(w) * part;
            }
        }
    }
    for p in large {
        let p = p as usize;
        let weight = std::mem::take(&mut gather[p]);
        if issue - book.events[p].time > MEMORY {
            continue;
        }
        let (own, d, age) = (q.own(p), q.decay(book, p), issue - book.events[p].time);
        let now = left(d, age);
        sources.push(Source {
            due: (own * (now - left(d, age + b.span.days)) * weight) as f32,
            born: links.born(p, issue) as f32,
            owed: links.owed(p, own, now, age, |s| left(d, s)) as f32,
            kind: ZONE,
        });
    }
    GATHER.set(gather);
    Cellview {
        quiet: t.quiet(&b.maps, cell) * b.span.days,
        sources: merge(sources),
    }
}

/// Join sources that learning treats alike. Most have no offspring yet and
/// differ only slightly in how many were due.
fn merge(sources: Vec<Source>) -> Vec<Source> {
    let step = |v: f32| (16. * (v + 0.01).ln()).round() as i32;
    let mut keyed: Vec<((u8, i32, i32), Source)> = sources
        .into_iter()
        .filter(|s| s.due > 0.)
        .map(|s| ((s.kind, step(s.born), step(s.owed)), s))
        .collect();
    keyed.sort_unstable_by_key(|k| k.0);
    let mut out: Vec<Source> = vec![];
    let mut last = None;
    for (key, s) in keyed {
        match out.last_mut() {
            Some(o) if last == Some(key) => {
                let due = o.due + s.due;
                o.born = (o.born * o.due + s.born * s.due) / due;
                o.owed = (o.owed * o.due + s.owed * s.due) / due;
                o.due = due;
            }
            _ => out.push(s),
        }
        last = Some(key);
    }
    out
}

impl Cellview {
    /// Expected count and its slopes in the pace.
    fn rate(&self, x: &Pace) -> (f64, Pace) {
        let [a, h, b] = [x[0].exp(), x[1].exp(), x[2].exp()];
        let (up, base) = (x[3].exp(), x[4].exp());
        let mut g = [0.; 5];
        let mut sum = 0.;
        for s in &self.sources {
            let (due, born, owed) = (f64::from(s.due), f64::from(s.born), h * f64::from(s.owed));
            let grow = (a + born) / (a + owed);
            let (zone, turn) = match s.kind {
                LARGE_ROUND => (b / (b + born), b * born / (b + born).powi(2)),
                ZONE => (1. / (b + born), -b / (b + born).powi(2)),
                _ => (1., 0.),
            };
            let v = due * grow * zone;
            sum += v;
            g[0] += due * zone * a / (a + owed) * (1. - grow);
            g[1] -= v * owed / (a + owed);
            g[2] += due * grow * turn;
        }
        let g = [up * g[0], up * g[1], up * g[2], up * sum, base * self.quiet];
        (base * self.quiet + up * sum, g)
    }
    pub fn count(&self, x: Option<&Pace>) -> f64 {
        match x {
            Some(x) => self.rate(x).0,
            None => {
                self.quiet
                    + self
                        .sources
                        .iter()
                        .filter(|s| s.kind != ZONE)
                        .map(|s| f64::from(s.due))
                        .sum::<f64>()
            }
        }
    }
    /// Mean log of the learned factor, weighted by what each source sends.
    fn growth(&self, x: &Pace) -> f64 {
        let [a, h] = [x[0].exp(), x[1].exp()];
        let (mut sum, mut all) = (0., 1e-12);
        for s in self.sources.iter().filter(|s| s.kind != ZONE) {
            let due = f64::from(s.due);
            sum += due * ((a + f64::from(s.born)) / (a + h * f64::from(s.owed))).ln();
            all += due;
        }
        sum / all
    }
}

/// Fit the pace to weighted cells: each hit adds ln count, each control takes
/// mass times count. With earthquakes recorded down to `floor`, more offspring
/// are seen for each one expected.
pub fn pace(views: &[(Cellview, bool, f64)], zones: bool, floor: f64) -> Pace {
    let chunks: Vec<&[(Cellview, bool, f64)]> = views.chunks(500).collect();
    let free: &[usize] = if zones {
        &[0, 1, 2, 3, 4]
    } else {
        &[0, 1, 3, 4]
    };
    let mut center = STEADY;
    center[1] += std::f64::consts::LN_10 * (LESS - floor);
    let width = [1.5, 1., 1.5, 1., 1.];
    descend(
        |x| {
            let parts = parallel::map(&chunks, |c| {
                let (mut v, mut g) = (0., [0.; 5]);
                for (view, hit, mass) in *c {
                    let (r, s) = view.rate(x);
                    let r = r.max(1e-300);
                    let w = if *hit {
                        v -= r.ln();
                        -1. / r
                    } else {
                        v += mass * r;
                        *mass
                    };
                    g.iter_mut().zip(s).for_each(|(a, b)| *a += w * b);
                }
                (v, g)
            });
            let (mut v, mut g) = (0., [0.; 5]);
            for (a, b) in parts {
                v += a;
                g.iter_mut().zip(b).for_each(|(x, y)| *x += y);
            }
            for k in 0..5 {
                v += 0.5 * ((x[k] - center[k]) / width[k]).powi(2);
                g[k] += (x[k] - center[k]) / (width[k] * width[k]);
            }
            (v, g)
        },
        center,
        free,
    )
    .0
}

pub const F: usize = 26;
/// Features of the design in docs/next.md, which count M4.8+ only.
pub const OLD: usize = 20;
/// The first eleven match the live model. The last six read small
/// earthquakes, and are constant without them.
#[allow(dead_code)]
pub const FEATURES: [&str; F] = [
    "triggered share",
    "background",
    "history",
    "broad history",
    "depth",
    "clustering",
    "past month",
    "past year",
    "quiet time",
    "largest recent",
    "reach",
    "past day",
    "past week",
    "past decade",
    "learned growth",
    "regional productivity",
    "share from large",
    "age of sources",
    "size mix",
    "expected count",
    "small, past day",
    "small, past week",
    "small, past month",
    "small per larger",
    "gap in the record",
    "sharp background",
];

/// Where a cell stands in feature space at an issue.
#[allow(clippy::too_many_arguments)]
pub fn features(
    book: &Book,
    grid: &Grid,
    k: &Kernels,
    b: &Block,
    q: &Powers,
    seen: &Cellview,
    x: Option<&Pace>,
    (cell, issue): (usize, f64),
) -> [f64; F] {
    let n = grid.len() as f64;
    let log = |m: &[f64]| (m[cell] * n + 1e-3).ln();
    let (mut far, mut big, mut old, mut all) = (0., 0., 0., 1e-12);
    let mut near = [0.; 5];
    let (mut last, mut top, mut over) = (MEMORY, 0_f64, 0.);
    let mut little = [0.; 3];
    for &(i, slot) in book.seen(cell, issue) {
        let e = &book.events[i as usize];
        let (r, age) = (book.distance(slot), issue - e.time);
        let (part, own) = (k.part(slot), q.own(i as usize));
        if part > 0. && own > 0. {
            let d = q.decay(book, i as usize);
            let w = own * (left(d, age) - left(d, age + b.span.days)) * part;
            all += w;
            far += w * (r * r / q.size(book, i as usize)).ln_1p();
            old += w * age.ln_1p();
            if e.mag >= 6.5 {
                big += w;
            }
        }
        if e.mag < LESS {
            let w = (-0.5 * (r / 50.).powi(2)).exp();
            for (v, days) in little.iter_mut().zip([1., 7., 30.]) {
                if age < days {
                    *v += w;
                }
            }
            continue;
        }
        if r < 200. {
            let w = (-0.5 * (r / 50.).powi(2)).exp();
            for (v, days) in near.iter_mut().zip([1., 7., 30., 365., MEMORY]) {
                if age < days {
                    *v += w;
                }
            }
            over += w * (e.mag - 4.75);
        }
        if r < 100. && e.mag >= 5. {
            last = f64::min(last, age);
            if age < 1095. {
                top = top.max(e.mag - 4.5);
            }
        }
    }
    let rate = seen.count(x);
    let gap = if book.loud.floor < LESS {
        let hiding = book.loud.hiding(&grid.centers[cell], issue, None);
        -book.loud.recorded(&hiding, issue).max(0.01).ln()
    } else {
        0.
    };
    [
        (all / seen.quiet).ln_1p(),
        log(&b.maps.quiet[0]),
        log(&b.maps.quiet[1]),
        log(&b.maps.quiet[2]),
        b.maps.depth[cell],
        b.maps.cluster[cell],
        near[2].ln_1p(),
        near[3].ln_1p(),
        last.ln_1p(),
        top,
        far / (all + seen.quiet),
        near[0].ln_1p(),
        near[1].ln_1p(),
        near[4].ln_1p(),
        x.map_or(0., |x| seen.growth(x)),
        b.maps.region[cell],
        big / (all + seen.quiet),
        old / all,
        (over + 5. * 0.35) / (near[4] + 5.),
        rate.max(1e-12).ln(),
        little[0].ln_1p(),
        little[1].ln_1p(),
        little[2].ln_1p(),
        book.ratio(cell, issue),
        gap,
        log(&b.maps.quiet[3]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Maps, Trait};
    use crate::reference::{tests::quake, Span};
    use curved_patches::rng::Rng;

    const X: crate::engine::Vector = [
        -1., 0.8, 1.6, -3., -1.2, 2.8, 0.8, -0.3, 0., 0., 0., 0., -30., -30., 0., 0., 0., 0., -30.,
    ];

    fn setup(events: Vec<crate::data::Quake>) -> (Grid, Book, Block) {
        let grid = Grid::new(180);
        let book = Book::new(&grid, events);
        let n = grid.len();
        let flat = || vec![1. / n as f64; n];
        let maps = Maps {
            quiet: [flat(), flat(), flat(), flat()],
            depth: vec![3.7; n],
            cluster: vec![0.; n],
            region: vec![0.; n],
        };
        let span = Span::new(100., 130., 1.);
        let block = Block::new(&book, maps.into(), span, 4.75, Trait::Place);
        (grid, book, block)
    }

    #[test]
    fn a_busy_sequence_raises_its_own_forecast_and_moves_it() {
        // Fourteen aftershocks, all northeast of the mainshock.
        let mut events = vec![quake(99.2, 0., 0., 7.)];
        let mut rng = Rng::new(3);
        for i in 0..14 {
            let u = 0.8 * rng.unit();
            events.push(quake(99.3 + 0.05 * f64::from(i), 0.3 + u, 0.3 + u, 5.));
        }
        events.push(quake(110., 0.9, 0.9, 6.));
        let (grid, book, block) = setup(events);
        let t = Theta::new(&X);
        let k = Kernels::new(&book, &t, block.parents());
        let links = Links::new(&book, &t, &k, &[&block], Honest::default());
        assert!(links.born(0, 100.) > 4. && links.born(0, 100.) < 14.);
        assert_eq!(links.born(0, 99.25), 0.);
        let of = |lat: f64, lon: f64, x: Option<&Pace>| {
            let at = (grid.index(lat, lon), 100.);
            let q = block.powers(&book, &t);
            view(&book, &t, &k, &block, &q, &links, true, at).count(x)
        };
        let ahead = of(0.8, 0.8, Some(&STEADY)) / of(0.8, 0.8, None);
        let behind = of(-0.8, -0.8, Some(&STEADY)) / of(-0.8, -0.8, None);
        assert!(ahead > 1.3 * behind, "{ahead} {behind}");
        // The same sequence with nothing after it is expected to be quiet.
        let (_, lone, block) = setup(vec![quake(70., 0., 0., 7.)]);
        let k = Kernels::new(&lone, &t, block.parents());
        let links = Links::new(&lone, &t, &k, &[&block], Honest::default());
        let q = block.powers(&lone, &t);
        let v = view(
            &lone,
            &t,
            &k,
            &block,
            &q,
            &links,
            true,
            (grid.index(0., 0.), 100.),
        );
        assert!(v.count(Some(&STEADY)) < 0.7 * v.count(None));
    }

    #[test]
    fn expected_offspring_match_what_can_be_recorded() {
        // An M8 among small earthquakes, and an M5 far away with none.
        let mut events = vec![quake(80., -50., 0., 5.)];
        for i in 0..40 {
            events.push(quake(20. + f64::from(i), 0.5, 0.5, 4.5));
        }
        events.push(quake(95., 0., 0., 8.));
        events.sort_by(|a, b| a.time.total_cmp(&b.time));
        let grid = Grid::new(180);
        let n = grid.len();
        let flat = || vec![1. / n as f64; n];
        let maps = std::sync::Arc::new(Maps {
            quiet: [flat(), flat(), flat(), flat()],
            depth: vec![3.7; n],
            cluster: vec![0.; n],
            region: vec![0.; n],
        });
        let t = Theta::new(&X);
        let owed = |honest: Honest, delay: f64, mag: f64, age: f64| {
            let book = Book::small(&grid, events.clone(), MEMORY, delay, crate::gap::WHOLE);
            let span = Span::new(100., 130., 1.);
            let block = Block::new(&book, maps.clone(), span, 4.45, Trait::Place);
            let k = Kernels::new(&book, &t, block.parents());
            let links = Links::new(&book, &t, &k, &[&block], honest);
            let i = events.iter().position(|e| e.mag == mag).unwrap();
            let d = t.decay(mag);
            links.owed(i, 1., left(d, age), age, |s| left(d, s))
        };
        let of = |gaps: bool, record: bool| Honest { gaps, record };
        for age in [0.05, 1., 100.] {
            let all = 1. - left(t.decay(8.), age);
            assert_eq!(owed(of(false, false), 0., 8., age), all);
            // A gap hides offspring of the M8 and none of the distant M5.
            let seen = owed(of(true, false), 0., 8., age);
            assert!(seen > 0. && seen < 0.8 * all, "{age} {seen} {all}");
            assert_eq!(
                owed(of(true, false), 0., 5., age),
                owed(of(false, false), 0., 5., age)
            );
            // More are due where more are recorded.
            let (rich, poor) = (of(false, true), of(false, true));
            assert!(owed(rich, 0., 8., age) / all > 1.5 * owed(poor, 0., 5., age) / all);
            // Fewer when the small ones come late.
            assert!(owed(rich, 0.04, 8., age) < owed(rich, 0., 8., age));
        }
    }

    #[test]
    fn deleting_the_future_changes_no_forecast() {
        // Real earthquakes around the 2011 Tohoku mainshock.
        let from = crate::data::civil(2010, 6, 1) as f64;
        let start = crate::data::civil(2011, 3, 1) as f64;
        let all: Vec<_> = crate::data::full()
            .unwrap()
            .into_iter()
            .filter(|e| (from..start + 60.).contains(&e.time))
            .collect();
        same_without_the_future(&all, start, None);
        // Three small earthquakes near each real one, some of them reported
        // up to six hours late.
        let mut rng = Rng::new(8);
        let mut merged = all.clone();
        for e in &all {
            for _ in 0..3 {
                let [a, b, c, d] = std::array::from_fn(|_| rng.unit());
                let (lat, lon) = ((e.lat + a - 0.5).clamp(-89., 89.), e.lon + b - 0.5);
                merged.push(quake(e.time + 5. * c * c, lat, lon, 4. + 0.7 * d));
            }
        }
        merged.sort_by(|a, b| a.time.total_cmp(&b.time));
        for delay in [0., 0.25] {
            same_without_the_future(&merged, start, Some(delay));
        }
    }
    fn same_without_the_future(all: &[crate::data::Quake], start: f64, small: Option<f64>) {
        let grid = Grid::new(180);
        let n = grid.len();
        let flat = || vec![1. / n as f64; n];
        let maps = std::sync::Arc::new(Maps {
            quiet: [flat(), flat(), flat(), flat()],
            depth: vec![3.7; n],
            cluster: vec![0.; n],
            region: vec![0.; n],
        });
        let mut x = X;
        if small.is_some() {
            x[14..18].copy_from_slice(&[-0.3, 0.2, -0.4, 0.5]);
        }
        let t = Theta::new(&x);
        let (delay, all_gaps) = (small.unwrap_or(0.), small.is_some());
        let honest = Honest {
            gaps: all_gaps,
            record: all_gaps,
        };
        let look = |events: Vec<crate::data::Quake>, issue: f64| -> Vec<[f64; F]> {
            let book = Book::small(&grid, events, 40., delay, crate::gap::WHOLE);
            let span = Span::new(start, start + 60., 1.);
            let block = Block::new(&book, maps.clone(), span, 3.95, Trait::Place);
            let k = Kernels::new(&book, &t, block.parents());
            let links = Links::new(&book, &t, &k, &[&block], honest);
            let q = block.powers(&book, &t);
            let mut out = vec![];
            for lat in [36., 37.5, 38.3, 40., -20.] {
                for lon in [141.5, 142.4, 143.6, -178.] {
                    let at = (grid.index(lat, lon), issue);
                    let c = view(&book, &t, &k, &block, &q, &links, true, at);
                    out.push(features(
                        &book,
                        &grid,
                        &k,
                        &block,
                        &q,
                        &c,
                        Some(&STEADY),
                        at,
                    ));
                }
            }
            out
        };
        // The day before the mainshock, a few hours after it, and later.
        for day in [10., 11., 12., 30.] {
            let issue = start + day;
            // Nothing later, and no small one that is still to be reported.
            let known = |e: &&crate::data::Quake| {
                let late = if e.mag < LESS { delay } else { 0. };
                e.time < issue - late
            };
            let past: Vec<_> = all.iter().filter(known).cloned().collect();
            assert!(past.len() < all.len());
            assert_eq!(look(all.to_vec(), issue), look(past, issue), "day {day}");
        }
    }

    #[test]
    fn merging_sources_keeps_the_count() {
        let mut rng = Rng::new(9);
        let sources: Vec<Source> = (0..3000)
            .map(|i| Source {
                due: (0.01 * rng.unit()) as f32,
                born: if i % 4 == 0 {
                    (5. * rng.unit().powi(3)) as f32
                } else {
                    0.
                },
                owed: (3. * rng.unit().powi(4)) as f32,
                kind: (i % 3) as u8,
            })
            .collect();
        let of = |sources: Vec<Source>| {
            Cellview {
                quiet: 0.01,
                sources,
            }
            .rate(&STEADY)
            .0
        };
        let joined = merge(sources.clone());
        assert!(joined.len() < 1000);
        assert!((of(joined) / of(sources) - 1.).abs() < 2e-3);
    }

    #[test]
    fn pace_slopes_match_finite_differences() {
        let mut rng = Rng::new(4);
        let v = Cellview {
            quiet: 0.01,
            sources: (0..30)
                .map(|i| Source {
                    due: rng.unit() as f32,
                    born: (3. * rng.unit()) as f32,
                    owed: (2. * rng.unit()) as f32,
                    kind: i % 3,
                })
                .collect(),
        };
        let x = [0.3, 0.2, 0.9, -0.1, 0.4];
        let g = v.rate(&x).1;
        for k in 0..5 {
            let at = |h: f64| {
                let mut y = x;
                y[k] += h;
                v.rate(&y).0
            };
            let n = (at(1e-4) - at(-1e-4)) / 2e-4;
            assert!((g[k] - n).abs() < 1e-5 * (1. + n.abs()), "{k} {} {n}", g[k]);
        }
    }
}
