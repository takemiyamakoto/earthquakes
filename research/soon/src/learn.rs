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
//!
//! Totals hide whether a sequence is still going. So up to two recent records
//! can come on top: what the past days brought against what they should have,
//! for the event alone or for its whole sequence. With (O_r, E_r) born and owed
//! in those days and F the factor so far,
//!
//!   F <- F ((c + O_r) / (c + F h E_r))^r,   E_r = E_i(s) - E_i(s - days).
//!
//! Offspring below M4.8 are many, but how many are recorded varies from one
//! sequence to the next. So a record may count each of them for v events of
//! M4.8+, on both sides: O = O_large + v O_small and E = E_large + v E_small.
use crate::engine::{descend, left, place, Block, Book, Kernels, Powers, Theta, LESS};
use crate::gap::{Loud, Missing};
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

/// Aftershocks of M4.8+ attributed to an event, and expected before scaling,
/// then the same for smaller ones.
pub type Tally = [f32; 4];

/// What offspring below M4.8 count for in a record.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Small {
    /// As much as the others.
    Count,
    /// Nothing.
    Ignore,
    /// A fitted number of the others, the same for every record.
    Weigh,
}
/// Whose record it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Whose {
    Own,
    /// That of its whole likely sequence.
    Clan,
}
/// What the past days brought against what they should have.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Late {
    pub whose: Whose,
    pub days: f64,
    /// Shape of the prior, in offspring counted. A small one asks whether there
    /// was anything at all, a large one how much.
    pub shape: f64,
    pub small: Small,
}
/// What sequences learn from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Form {
    /// How an event's own total counts small offspring.
    pub small: Small,
    /// Recent records, used in turn.
    pub late: [Option<Late>; 2],
}
/// Totals alone, as in docs/next.md.
pub const ALONE: Form = Form {
    small: Small::Count,
    late: [None; 2],
};

/// Short lists laid end to end, which are much faster to walk than many small
/// allocations.
struct Lists<T> {
    ends: Vec<u32>,
    all: Vec<T>,
}
impl<T: Copy> Lists<T> {
    fn new(lists: impl Iterator<Item = Vec<T>>) -> Self {
        let (mut ends, mut all) = (vec![], vec![]);
        for v in lists {
            all.extend(v);
            ends.push(all.len() as u32);
        }
        Self { ends, all }
    }
    fn of(&self, i: usize) -> &[T] {
        let from = if i == 0 { 0 } else { self.ends[i - 1] };
        &self.all[from as usize..self.ends[i] as usize]
    }
}

/// Which earlier events may have triggered each earthquake. Read only up to
/// the issue time, so nothing later leaks in.
pub struct Links {
    /// Likely parents of each event, with their shares. What is left of one is
    /// the share of the background.
    parents: Lists<(u32, f32)>,
    /// The same for parents that can learn a zone.
    large: Lists<(u32, f32)>,
    /// When each event struck, and whether it is below M4.8.
    struck: Vec<(f64, bool)>,
    /// Offspring of each event that a gap hid, as a share of all: of every one
    /// from the smallest up, then of M4.8+.
    missing: [Vec<Option<Missing>>; 2],
    /// Recorded earthquakes per M4.8+ for each event, over the usual number,
    /// and the share of them below M4.8.
    record: Vec<[f32; 2]>,
    /// M4.8+ earthquakes over the usual number recorded.
    few: f64,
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
        let parents = parallel::map(&ids, |&j| {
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
        let big = |p: &&(u32, f32)| book.events[p.0 as usize].mag >= LARGE;
        let large = Lists::new(
            parents
                .iter()
                .map(|p| p.iter().filter(big).copied().collect()),
        );
        let struck = |i: &usize| (book.events[*i].time, book.events[*i].mag < LESS);
        let hidden = |loud: &Loud| {
            parallel::map(&ids, |&i| {
                let e = &book.events[i];
                let some = honest.gaps && e.mag >= smallest;
                some.then(|| Missing::new(loud, e, t.decay(e.mag)))
                    .flatten()
            })
        };
        let missing = [hidden(&book.loud), hidden(&book.loud.above(LESS))];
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
            parents: Lists::new(parents.into_iter()),
            large,
            struck: ids.iter().map(struck).collect(),
            missing,
            record,
            few: if smallest >= LESS { 1. } else { 1. / usual },
            delay: book.delay,
        }
    }
    /// Offspring of an event that should be on record at an age, when it has
    /// `own` in all and `now` is the share still to come: M4.8+, then smaller
    /// ones. In the first minutes after a mainshock the two estimates can cross,
    /// and then no small ones are due.
    fn owed(&self, i: usize, own: f64, decay: [f64; 2], (age, now): (f64, f64)) -> [f64; 2] {
        let hidden = |k: usize, s: f64| self.missing[k][i].as_ref().map_or(0., |m| m.by(s));
        let large = own * self.few * (1. - now - hidden(1, age)).max(0.);
        let [all, small] = self.record[i].map(f64::from);
        let mut due = 1. - now - hidden(0, age);
        if self.delay > 0. && small > 0. {
            let s = age - self.delay;
            due = (1. - small) * due + small * (1. - left(decay, s) - hidden(0, s));
        }
        [large, (own * all * due.max(0.) - large).max(0.)]
    }
    /// Offspring attributed to each of some events and reported in a stretch
    /// of time, likewise.
    pub fn born(&self, events: std::ops::Range<usize>, from: f64, to: f64) -> Vec<[f64; 2]> {
        let mut out = vec![[0.; 2]; events.len()];
        // Offspring strike later than their parents. Small ones are told late.
        let start = self.struck.partition_point(|s| s.0 < from - self.delay);
        for j in start.max(events.start)..self.struck.len() {
            let (time, small) = self.struck[j];
            if time >= to {
                break;
            }
            let late = if small { self.delay } else { 0. };
            if !(from - late..to - late).contains(&time) {
                continue;
            }
            for &(i, w) in self.parents.of(j) {
                if let Some(v) = (i as usize)
                    .checked_sub(events.start)
                    .and_then(|i| out.get_mut(i))
                {
                    v[usize::from(small)] += f64::from(w);
                }
            }
        }
        out
    }
    /// Records summed over everything that an event's first ancestors set off,
    /// weighted by shares.
    fn clan(&self, first: usize, own: &[Tally]) -> Vec<Tally> {
        let parents = |i: usize| {
            (self.parents.of(first + i).iter())
                .filter_map(|&(p, w)| Some(((p as usize).checked_sub(first)?, w)))
        };
        let mut sum = own.to_vec();
        for i in (0..own.len()).rev() {
            let of = sum[i];
            if of == [0.; 4] {
                continue;
            }
            for (p, w) in parents(i) {
                (0..4).for_each(|k| sum[p][k] += w * of[k]);
            }
        }
        for i in 0..own.len() {
            let (mut rest, mut from) = (1., [0.; 4]);
            for (p, w) in parents(i) {
                rest -= w;
                (0..4).for_each(|k| from[k] += w * sum[p][k]);
            }
            (0..4).for_each(|k| sum[i][k] = from[k] + f32::max(rest, 0.) * sum[i][k]);
        }
        sum
    }
}

/// What every earthquake has shown by one issue. Computed once for all cells.
pub struct Moment {
    issue: f64,
    first: usize,
    /// Expected offspring in the span after the issue, before learning. Zero
    /// for events that are not reported yet, are forgotten or may not trigger.
    due: Vec<f64>,
    own: Vec<Tally>,
    late: [Vec<Tally>; 2],
    form: Form,
}
/// An event that counts at an issue: its productivity, decay and age, and the
/// share of its offspring still to come.
struct Living {
    event: usize,
    own: f64,
    decay: [f64; 2],
    age: f64,
    rest: f64,
}
impl Moment {
    pub fn new(book: &Book, b: &Block, q: &Powers, links: &Links, form: &Form, issue: f64) -> Self {
        let first = b.parents().start;
        let last = book.before(issue).min(b.parents().end);
        let known = |i: usize| {
            let ((time, small), own) = (links.struck[i], q.own(i));
            let (fade, delay) = if small {
                (book.fade, book.delay)
            } else {
                (MEMORY, 0.)
            };
            if own <= 0. || !(issue - fade..issue - delay).contains(&time) {
                return None;
            }
            let (age, decay) = (issue - time, q.decay(book, i));
            Some(Living {
                event: i,
                own,
                decay,
                age,
                rest: left(decay, age),
            })
        };
        let now: Vec<Living> = (first..last).filter_map(known).collect();
        let shown = |days: f64| -> Vec<Tally> {
            let born = links.born(first..last, issue - days, issue);
            let mut out = vec![[0.; 4]; last - first];
            for e in &now {
                let owed_by = |age, rest| links.owed(e.event, e.own, e.decay, (age, rest));
                let mut owed = owed_by(e.age, e.rest);
                if days < e.age {
                    let old = owed_by(e.age - days, left(e.decay, e.age - days));
                    owed = [0, 1].map(|k| (owed[k] - old[k]).max(0.));
                }
                let born = born[e.event - first];
                out[e.event - first] = [born[0], owed[0], born[1], owed[1]].map(|v| v as f32);
            }
            out
        };
        let late = form.late.map(|l| match l {
            None => vec![],
            Some(l) if l.whose == Whose::Own => shown(l.days),
            Some(l) => links.clan(first, &shown(l.days)),
        });
        let mut due = vec![0.; last - first];
        for e in &now {
            due[e.event - first] = e.own * (e.rest - left(e.decay, e.age + b.span.days));
        }
        Self {
            issue,
            first,
            due,
            own: shown(f64::INFINITY),
            late,
            form: *form,
        }
    }
    /// An event's own record, and the factor learned from everything it reads.
    pub fn shown(&self, event: usize) -> Option<[f64; 4]> {
        let own = self.own.get(event.checked_sub(self.first)?)?;
        Some(own.map(f64::from))
    }
    pub fn learned(&self, event: usize, x: &Pace) -> Option<f64> {
        let s = self.source(event.checked_sub(self.first)?, 1., ROUND)?;
        Some(grown(&s, &self.form, x, &x.map(f64::exp)).0.exp())
    }
    /// What an event, counted from the first, sends to a cell that gets `part`.
    fn source(&self, at: usize, part: f64, kind: u8) -> Option<Source> {
        let late = |n: usize| self.late[n].get(at).copied().unwrap_or([0.; 4]);
        Some(Source {
            due: (self.due.get(at)? * part) as f32,
            own: self.own[at],
            late: [late(0), late(1)],
            kind,
        })
    }
}

/// How forecasts learn. The first three are logarithms: prior shape a,
/// observed events per expected one, and prior weight b of the round zone. Two
/// corrections to the overall productivity and background follow, then the
/// power of each recent record and the logarithm of what a small offspring
/// counts for. A power of zero turns its record off, and the prior is centered
/// there.
pub const N: usize = 8;
pub type Pace = [f64; N];
pub const STEADY: Pace = [0.7, 0.5, 1.5, 0., 0., 0., 0., 0.];
const WIDTH: Pace = [1.5, 1., 1.5, 1., 1., 1., 1., 1.];

/// One source of expected events in one cell at one issue.
#[derive(Clone, Copy, Debug)]
struct Source {
    /// Expected events in the cell with no learning, or, for a learned zone,
    /// per unit of weight.
    due: f32,
    own: Tally,
    late: [Tally; 2],
    kind: u8,
}
const ROUND: u8 = 0;
const LARGE_ROUND: u8 = 1;
const ZONE: u8 = 2;
impl Source {
    /// Every offspring on record.
    fn born(&self) -> f32 {
        self.own[0] + self.own[2]
    }
}

pub struct Cellview {
    quiet: f64,
    sources: Vec<Source>,
    form: Form,
}

thread_local! {
    /// Weight gathered for each large event, reused so that adding to one
    /// needs no search. Every entry is zero between calls.
    static GATHER: std::cell::RefCell<Vec<f64>> = const { std::cell::RefCell::new(vec![]) };
}

/// Everything that sends expected events to a cell at the issue of `m`.
#[allow(clippy::too_many_arguments)]
pub fn view(
    book: &Book,
    t: &Theta,
    k: &Kernels,
    b: &Block,
    links: &Links,
    m: &Moment,
    zones: bool,
    cell: usize,
) -> Cellview {
    Cellview {
        quiet: t.quiet(&b.maps, cell) * b.span.days,
        sources: merge(gathered(book, k, links, m, zones, cell), &m.form),
        form: m.form,
    }
}
fn gathered(
    book: &Book,
    k: &Kernels,
    links: &Links,
    m: &Moment,
    zones: bool,
    cell: usize,
) -> Vec<Source> {
    let mut sources = vec![];
    let mut large: Vec<u32> = vec![];
    let mut gather = GATHER.take();
    if gather.len() < book.events.len() {
        gather.resize(book.events.len(), 0.);
    }
    for &(i, slot) in book.seen(cell, m.issue) {
        let part = k.part(slot);
        if part <= 0. {
            continue;
        }
        let zone = zones && book.events[i as usize].mag >= LARGE;
        let kind = if zone { LARGE_ROUND } else { ROUND };
        sources.extend(m.source(i as usize - m.first, part, kind));
        if zones {
            for &(p, w) in links.large.of(i as usize) {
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
        if p >= m.first {
            sources.extend(m.source(p - m.first, weight, ZONE));
        }
    }
    GATHER.set(gather);
    sources
}

/// Join sources that learning treats alike. Most have no offspring yet and
/// differ only slightly in how many were due. The key holds every number that
/// the factor reads, in finer steps for sources that send more.
fn merge(sources: Vec<Source>, form: &Form) -> Vec<Source> {
    let sent = |s: &Source| {
        let zone = if s.kind == ZONE { 1. + s.born() } else { 1. };
        s.due / zone
    };
    let small = 2e-3 * sources.iter().map(sent).sum::<f32>();
    let step = |v: f32, n: f32| ((n * (v + 0.01).ln()).round() + 80.).clamp(0., 255.) as u128;
    // What a factor reads of a record, and what a zone reads of all offspring.
    let read = |t: &Tally, small: Small, zone: bool| match small {
        Small::Count => [t[0] + t[2], t[1] + t[3], 0., 0.],
        Small::Ignore => [t[0], t[1], if zone { t[2] } else { 0. }, 0.],
        Small::Weigh => *t,
    };
    let late = form.late.map(|l| l.map_or(Small::Ignore, |l| l.small));
    let mut keyed: Vec<((u8, u128), Source)> = sources
        .into_iter()
        .filter(|s| s.due > 0.)
        .map(|s| {
            let all = [
                read(&s.own, form.small, s.kind != ROUND),
                read(&s.late[0], late[0], false),
                read(&s.late[1], late[1], false),
            ];
            let (fine, group) = if sent(&s) > small { (16., 0) } else { (4., 4) };
            let key = all.iter().flatten().fold(0, |a, v| a << 8 | step(*v, fine));
            ((group + s.kind, key), s)
        })
        .collect();
    keyed.sort_unstable_by_key(|k| k.0);
    let mut out: Vec<Source> = vec![];
    let mut last = None;
    for (key, s) in keyed {
        match out.last_mut() {
            Some(o) if last == Some(key) => {
                let due = o.due + s.due;
                let mean = |a: &mut Tally, b: Tally| {
                    (0..4).for_each(|k| a[k] = (a[k] * o.due + b[k] * s.due) / due);
                };
                mean(&mut o.own, s.own);
                mean(&mut o.late[0], s.late[0]);
                mean(&mut o.late[1], s.late[1]);
                o.due = due;
            }
            _ => out.push(s),
        }
        last = Some(key);
    }
    out
}

/// The learned factor of one source in logarithms, with its slopes in the
/// pace. `e` holds the exponentials of `x`.
#[inline]
fn grown(s: &Source, form: &Form, x: &Pace, e: &Pace) -> (f64, Pace) {
    let (a, h) = (e[0], e[1]);
    // Offspring counted, those due, and the slopes of both in ln v.
    let tell = |t: &Tally, small: Small| {
        let t = t.map(f64::from);
        let (v, turn) = match small {
            Small::Count => (1., 0.),
            Small::Ignore => (0., 0.),
            Small::Weigh => (e[7], e[7]),
        };
        (t[0] + v * t[2], t[1] + v * t[3], [turn * t[2], turn * t[3]])
    };
    let mut g = [0.; N];
    // The mean of the gamma prior after the event's own record.
    let (born, w, turn) = tell(&s.own, form.small);
    let d = a + h * w;
    let mut f = ((a + born) / d).ln();
    g[0] = a / (a + born) - a / d;
    g[1] = -h * w / d;
    g[7] = turn[0] / (a + born) - h * turn[1] / d;
    // Recent offspring against those expected after all of the above.
    for (n, l) in form.late.iter().enumerate() {
        let Some(l) = l else { continue };
        let (born, w, turn) = tell(&s.late[n], l.small);
        if born + w <= 0. {
            continue;
        }
        let (c, p) = (l.shape, x[5 + n]);
        let all = f.exp() * h;
        let due = all * w;
        let r = ((c + born) / (c + due)).ln();
        let pull = p * due / (c + due);
        for v in &mut g {
            *v *= 1. - pull;
        }
        g[1] -= pull;
        g[5 + n] = r;
        g[7] += p * (turn[0] / (c + born) - all * turn[1] / (c + due));
        f += p * r;
    }
    (f, g)
}

impl Cellview {
    /// Expected count and its slopes in the pace.
    fn rate(&self, x: &Pace) -> (f64, Pace) {
        let e = x.map(f64::exp);
        let (b, up, base) = (e[2], e[3], e[4]);
        let mut g = [0.; N];
        let mut sum = 0.;
        for s in &self.sources {
            let (f, slopes) = grown(s, &self.form, x, &e);
            let born = f64::from(s.born());
            let (zone, turn) = match s.kind {
                LARGE_ROUND => (b / (b + born), born / (b + born)),
                ZONE => (1. / (b + born), -b / (b + born)),
                _ => (1., 0.),
            };
            let v = f64::from(s.due) * f.exp() * zone;
            sum += v;
            for (g, s) in g.iter_mut().zip(slopes) {
                *g += v * s;
            }
            g[2] += v * turn;
        }
        let mut g = g.map(|v| up * v);
        (g[3], g[4]) = (up * sum, base * self.quiet);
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
    /// Mean log of the learned factor, weighted by what each source sends. With
    /// recent records, the fit trades their level against the overall
    /// productivity, so this includes both and means the same in every window.
    fn growth(&self, x: &Pace) -> f64 {
        let e = x.map(f64::exp);
        let (mut sum, mut all) = (0., 1e-12);
        for s in self.sources.iter().filter(|s| s.kind != ZONE) {
            let due = f64::from(s.due);
            sum += due * grown(s, &self.form, x, &e).0;
            all += due;
        }
        let level = if x[5] != 0. || x[6] != 0. { x[3] } else { 0. };
        level + sum / all
    }
}

/// Fit the pace to weighted cells: each hit adds ln count, each control takes
/// mass times count. With earthquakes recorded down to `floor`, more offspring
/// are seen for each one expected. The zone weight b is so weakly held that
/// the search ends in another valley from another start, so every model starts
/// from `STEADY`.
pub fn pace(views: &[(Cellview, bool, f64)], form: &Form, zones: bool, floor: f64) -> Pace {
    let chunks: Vec<&[(Cellview, bool, f64)]> = views.chunks(500).collect();
    let mut free: Vec<usize> = if zones {
        vec![0, 1, 2, 3, 4]
    } else {
        vec![0, 1, 3, 4]
    };
    free.extend((0..2).filter(|&n| form.late[n].is_some()).map(|n| 5 + n));
    let late = form.late.iter().flatten().map(|l| l.small);
    if late.chain([form.small]).any(|s| s == Small::Weigh) {
        free.push(7);
    }
    let mut center = STEADY;
    center[1] += std::f64::consts::LN_10 * (LESS - floor);
    let cost = |x: &Pace| {
        let parts = parallel::map(&chunks, |c| {
            let (mut v, mut g) = (0., [0.; N]);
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
        let (mut v, mut g) = (0., [0.; N]);
        for (a, b) in parts {
            v += a;
            g.iter_mut().zip(b).for_each(|(x, y)| *x += y);
        }
        for k in 0..N {
            v += 0.5 * ((x[k] - center[k]) / WIDTH[k]).powi(2);
            g[k] += (x[k] - center[k]) / (WIDTH[k] * WIDTH[k]);
        }
        (v, g)
    };
    descend(cost, center, &free).0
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
    use crate::engine::{Maps, Trait, Vector};
    use crate::reference::{tests::quake, Span};
    use curved_patches::rng::Rng;
    use std::sync::Arc;

    const X: Vector = [
        -1., 0.8, 1.6, -3., -1.2, 2.8, 0.8, -0.3, 0., 0., 0., 0., -30., -30., 0., 0., 0., 0., -30.,
    ];
    /// A pace in which recent records play a part.
    const BOLD: Pace = [0.3, 0.2, 0.9, -0.1, 0.4, 0.4, 0.8, -0.6];

    fn plain(grid: &Grid) -> Arc<Maps> {
        let n = grid.len();
        let flat = || vec![1. / n as f64; n];
        Arc::new(Maps {
            quiet: [flat(), flat(), flat(), flat()],
            depth: vec![3.7; n],
            cluster: vec![0.; n],
            region: vec![0.; n],
        })
    }
    fn setup(events: Vec<crate::data::Quake>) -> (Grid, Book, Block) {
        let grid = Grid::new(180);
        let book = Book::new(&grid, events);
        let span = Span::new(100., 130., 1.);
        let block = Block::new(&book, plain(&grid), span, 4.75, Trait::Place);
        (grid, book, block)
    }
    /// Every kind of record.
    fn forms() -> Vec<Form> {
        let mut out = vec![ALONE];
        for small in [Small::Count, Small::Ignore, Small::Weigh] {
            let of = |whose, days, shape| {
                Some(Late {
                    whose,
                    days,
                    shape,
                    small,
                })
            };
            let own = of(Whose::Own, 30., 0.01);
            for late in [
                [own, of(Whose::Clan, 1., 1.)],
                [own, of(Whose::Clan, 7., 1.)],
                [None, of(Whose::Clan, 7., 4.)],
                [None, None],
            ] {
                let form = Form { small, late };
                if form != ALONE {
                    out.push(form);
                }
            }
        }
        out
    }
    fn total(v: [f64; 2]) -> f64 {
        v[0] + v[1]
    }
    /// Some cells at one issue, as each form sees them.
    fn sights(
        book: &Book,
        t: &Theta,
        b: &Block,
        (honest, forms): (Honest, &[Form]),
        issue: f64,
        cells: &[usize],
    ) -> Vec<Vec<Cellview>> {
        let k = Kernels::new(book, t, 0..b.parents().end);
        let links = Links::new(book, t, &k, &[b], honest);
        let q = b.powers(book, t);
        let see = |form: &Form| {
            let m = Moment::new(book, b, &q, &links, form, issue);
            let of = |&c: &usize| view(book, t, &k, b, &links, &m, true, c);
            cells.iter().map(of).collect()
        };
        forms.iter().map(see).collect()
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
        let born = |time: f64| total(links.born(0..1, 0., time)[0]);
        assert!(born(100.) > 4. && born(100.) < 14.);
        assert_eq!(born(99.25), 0.);
        let how = (Honest::default(), &[ALONE][..]);
        let of = |lat: f64, lon: f64, x: Option<&Pace>| {
            sights(&book, &t, &block, how, 100., &[grid.index(lat, lon)])[0][0].count(x)
        };
        let ahead = of(0.8, 0.8, Some(&STEADY)) / of(0.8, 0.8, None);
        let behind = of(-0.8, -0.8, Some(&STEADY)) / of(-0.8, -0.8, None);
        assert!(ahead > 1.3 * behind, "{ahead} {behind}");
        // The same sequence with nothing after it is expected to be quiet.
        let (_, lone, block) = setup(vec![quake(70., 0., 0., 7.)]);
        let v = &sights(&lone, &t, &block, how, 100., &[grid.index(0., 0.)])[0][0];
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
        let maps = plain(&grid);
        let t = Theta::new(&X);
        let of = |honest: Honest, delay: f64, mag: f64, age: f64| {
            let book = Book::small(&grid, events.clone(), MEMORY, delay, crate::gap::WHOLE);
            let span = Span::new(100., 130., 1.);
            let block = Block::new(&book, maps.clone(), span, 4.45, Trait::Place);
            let k = Kernels::new(&book, &t, block.parents());
            let links = Links::new(&book, &t, &k, &[&block], honest);
            let i = events.iter().position(|e| e.mag == mag).unwrap();
            {
                let d = t.decay(mag);
                links.owed(i, 1., d, (age, left(d, age)))
            }
        };
        let owed = |honest, delay, mag, age| total(of(honest, delay, mag, age));
        let how = |gaps: bool, record: bool| Honest { gaps, record };
        for age in [0.05, 1., 100.] {
            let all = 1. - left(t.decay(8.), age);
            assert!((owed(how(false, false), 0., 8., age) - all).abs() < 1e-12);
            // A gap hides offspring of the M8 and none of the distant M5.
            let seen = owed(how(true, false), 0., 8., age);
            assert!(seen > 0. && seen < 0.8 * all, "{age} {seen} {all}");
            assert_eq!(
                owed(how(true, false), 0., 5., age),
                owed(how(false, false), 0., 5., age)
            );
            // More are due where more are recorded.
            let rich = how(false, true);
            assert!(owed(rich, 0., 8., age) / all > 1.5 * owed(rich, 0., 5., age) / all);
            // Fewer when the small ones come late.
            assert!(owed(rich, 0.04, 8., age) < owed(rich, 0., 8., age));
            // Of M4.8+, one for each 10^0.3 of M4.5+, wherever it is and
            // however late small ones come. A gap hides fewer of them.
            let usual = 10_f64.powf(LESS - 4.45);
            for (delay, mag) in [(0., 8.), (0.04, 8.), (0., 5.)] {
                let all = 1. - left(t.decay(mag), age);
                let large = of(rich, delay, mag, age)[0];
                assert!((large * usual / all - 1.).abs() < 1e-9);
            }
            let large = of(how(true, false), 0., 8., age)[0] * usual;
            assert!(seen < large && large < all, "{age} {seen} {large} {all}");
        }
    }

    /// Real earthquakes around the 2011 Tohoku mainshock.
    fn tohoku() -> (Vec<crate::data::Quake>, f64) {
        let from = crate::data::civil(2010, 6, 1) as f64;
        let start = crate::data::civil(2011, 3, 1) as f64;
        let all = crate::data::full().unwrap().into_iter();
        let near = all.filter(|e| (from..start + 60.).contains(&e.time));
        (near.collect(), start)
    }
    /// The same with three small earthquakes near each real one.
    fn crowded() -> (Vec<crate::data::Quake>, f64) {
        let (all, start) = tohoku();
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
        (merged, start)
    }

    #[test]
    fn deleting_the_future_changes_no_forecast() {
        let (all, start) = tohoku();
        same_without_the_future(&all, start, None);
        // Some of the small ones are reported up to six hours late.
        let (merged, start) = crowded();
        for delay in [0., 0.25] {
            same_without_the_future(&merged, start, Some(delay));
        }
    }
    /// Maps made from what is on record, whose first four months stand for the
    /// time before 1990.
    fn mapped(grid: &Grid, events: &[crate::data::Quake], start: f64) -> Arc<Maps> {
        let since = events[0].time + 120.;
        let base = crate::old::tests::flat(grid);
        let old = |e: &&crate::data::Quake| e.time >= since || e.mag >= LESS;
        let events: Vec<_> = events.iter().filter(old).cloned().collect();
        Arc::new(crate::old::tests::from(grid, &events, &base, since, start))
    }
    fn same_without_the_future(all: &[crate::data::Quake], start: f64, small: Option<f64>) {
        let grid = Grid::new(180);
        let mut x = X;
        x[12..14].copy_from_slice(&[-1., -1.]);
        x[18] = 0.;
        if small.is_some() {
            x[14..18].copy_from_slice(&[-0.3, 0.2, -0.4, 0.5]);
        }
        let t = Theta::new(&x);
        let delay = small.unwrap_or(0.);
        let honest = Honest {
            gaps: small.is_some(),
            record: small.is_some(),
        };
        let forms = forms();
        let cells: Vec<usize> = [36., 37.5, 38.3, 40., -20.]
            .iter()
            .flat_map(|&lat| [141.5, 142.4, 143.6, -178.].map(|lon| grid.index(lat, lon)))
            .collect();
        let look = |events: Vec<crate::data::Quake>, issue: f64| -> Vec<Vec<[f64; F]>> {
            // The maps as well know only what is left.
            let maps = mapped(&grid, &events, start);
            let book = Book::small(&grid, events, 40., delay, crate::gap::WHOLE);
            let span = Span::new(start, start + 60., 1.);
            let block = Block::new(&book, maps, span, 3.95, Trait::Place);
            let k = Kernels::new(&book, &t, block.parents());
            let q = block.powers(&book, &t);
            let read = |(form, found): (&Form, Vec<Cellview>)| {
                let x = if *form == ALONE { &STEADY } else { &BOLD };
                let of = |(&c, v): (&usize, &Cellview)| {
                    features(&book, &grid, &k, &block, &q, v, Some(x), (c, issue))
                };
                cells.iter().zip(&found).map(of).collect()
            };
            let found = sights(&book, &t, &block, (honest, &forms), issue, &cells);
            forms.iter().zip(found).map(read).collect()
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
            let found = look(all.to_vec(), issue);
            assert_eq!(found, look(past, issue), "day {day}");
            // Each form says something of its own near the sequence.
            if day == 30. {
                for (form, f) in forms.iter().zip(&found).skip(1) {
                    assert!((f[8][19] - found[0][8][19]).abs() > 1e-6, "{form:?}");
                }
            }
        }
    }

    #[test]
    fn clans_add_up_and_stay_apart() {
        // Event 1 is surely set off by 0, 2 half by 1, and 3 stands alone.
        let parents = [vec![], vec![(0, 1.)], vec![(1, 0.5)], vec![]];
        let links = Links {
            parents: Lists::new(parents.into_iter()),
            large: Lists::new(std::iter::empty()),
            struck: [1., 2., 3., 4.].map(|t| (t, t == 3.)).to_vec(),
            missing: [vec![], vec![]],
            record: vec![],
            few: 1.,
            delay: 0.,
        };
        let own = [
            [1., 2., 0., 4.],
            [0.5, 1., 1., 2.],
            [0., 4., 2., 0.],
            [3., 5., 7., 9.],
        ];
        let clan = links.clan(0, &own);
        // All of 0 and 1, and half of 2.
        assert_eq!(clan[0], [1.5, 5., 2., 6.]);
        assert_eq!(clan[1], clan[0]);
        // Half of that clan and half of its own.
        assert_eq!(clan[2], [0.75, 4.5, 2., 3.]);
        assert_eq!(clan[3], own[3]);
        // Offspring by when they struck and by size.
        assert_eq!(links.born(0..3, 0., 9.), [[1., 0.], [0., 0.5], [0.; 2]]);
        assert_eq!(links.born(1..3, 0., 9.), [[0., 0.5], [0.; 2]]);
        assert_eq!(links.born(0..2, 2.5, 3.), [[0.; 2]; 2]);
        assert_eq!(links.born(0..2, 0., 3.), [[1., 0.], [0.; 2]]);
        // Without event 0, the clan begins with 1.
        assert_eq!(links.clan(1, &own[1..])[0], [0.5, 3., 2., 2.]);
    }

    #[test]
    fn powers_of_zero_recover_the_simple_model() {
        let mut rng = Rng::new(8);
        for kind in 0..3 {
            let mut tally = || [3., 2., 9., 6.].map(|v| (v * rng.unit()) as f32);
            let s = Source {
                due: 1.,
                own: tally(),
                late: [tally(), tally()],
                kind,
            };
            let x: Pace = [0.3, 0.2, 0.9, 0., 0., 0., 0., 0.];
            let [o, w, p, q] = s.own.map(f64::from);
            for form in forms() {
                // Small offspring count in full when v is one.
                let v = f64::from(u8::from(form.small != Small::Ignore));
                let want = (x[0].exp() + o + v * p) / (x[0].exp() + x[1].exp() * (w + v * q));
                let got = grown(&s, &form, &x, &x.map(f64::exp)).0.exp();
                assert!((got / want - 1.).abs() < 1e-12, "{form:?} {got} {want}");
            }
        }
    }

    #[test]
    fn merging_sources_keeps_the_count() {
        let mut rng = Rng::new(9);
        let mut tally = |i: u32| {
            let born = if i.is_multiple_of(4) {
                5. * rng.unit().powi(3)
            } else {
                0.
            };
            let owed = 3. * rng.unit().powi(4);
            [born, owed, 2. * born, 3. * owed].map(|v| v as f32)
        };
        let own: Vec<[Tally; 3]> = (0..3000)
            .map(|i| [tally(i), tally(i / 2), tally(i / 3)])
            .collect();
        let full = |f: &Form| f.small == Small::Weigh && f.late.iter().all(Option::is_some);
        let bold = forms().into_iter().find(full).unwrap();
        let of = |sources: Vec<Source>, x: &Pace| {
            Cellview {
                quiet: 0.01,
                sources,
                form: if *x == BOLD { bold } else { ALONE },
            }
            .rate(x)
            .0
        };
        // Alone, then with every number in play.
        for (all, x) in [(false, STEADY), (true, BOLD)] {
            let sources: Vec<Source> = own
                .iter()
                .enumerate()
                .map(|(i, v)| Source {
                    due: (0.01 * rng.unit()) as f32,
                    own: v[0],
                    late: if all { [v[1], v[2]] } else { [[0.; 4]; 2] },
                    kind: (i % 3) as u8,
                })
                .collect();
            let joined = merge(sources.clone(), if all { &bold } else { &ALONE });
            assert!(joined.len() < if all { 3000 } else { 1000 });
            let r = of(joined, &x) / of(sources, &x);
            assert!((r - 1.).abs() < 2e-3, "{r}");
        }
    }

    #[test]
    fn merging_keeps_the_count_in_a_real_sequence() {
        let (all, start) = crowded();
        let grid = Grid::new(180);
        let book = Book::small(&grid, all, MEMORY, 0., crate::gap::EARLY);
        let span = Span::new(start, start + 60., 1.);
        let b = Block::new(&book, plain(&grid), span, 3.95, Trait::Place);
        let t = Theta::new(&X);
        let k = Kernels::new(&book, &t, 0..b.parents().end);
        let honest = Honest {
            gaps: true,
            record: true,
        };
        let links = Links::new(&book, &t, &k, &[&b], honest);
        let q = b.powers(&book, &t);
        for form in forms() {
            for day in [8., 11., 40.] {
                let m = Moment::new(&book, &b, &q, &links, &form, start + day);
                for (lat, lon) in [(38.3, 142.4), (36., 141.5), (40., 145.), (35., 137.)] {
                    let cell = grid.index(lat, lon);
                    let c = view(&book, &t, &k, &b, &links, &m, true, cell);
                    let every = Cellview {
                        sources: gathered(&book, &k, &links, &m, true, cell),
                        ..c
                    };
                    let r = c.rate(&BOLD).0 / every.rate(&BOLD).0;
                    assert!((r - 1.).abs() < 2e-3, "{form:?} {day} {lat} {r}");
                }
            }
        }
    }

    #[test]
    fn pace_slopes_match_finite_differences() {
        let mut rng = Rng::new(4);
        for form in forms() {
            let sources = (0..30)
                .map(|i| {
                    let mut tally = |v: [f64; 4]| -> Tally { v.map(|v| (v * rng.unit()) as f32) };
                    let own = tally([3., 2., 9., 7.]);
                    Source {
                        due: tally([1.; 4])[0],
                        own,
                        // The recent part of its own record.
                        late: [(); 2].map(|()| {
                            let part = tally([1.; 4]);
                            std::array::from_fn(|k| own[k] * part[k])
                        }),
                        kind: i % 3,
                    }
                })
                .collect();
            let v = Cellview {
                quiet: 0.01,
                sources,
                form,
            };
            for x in [BOLD, STEADY] {
                let g = v.rate(&x).1;
                for k in 0..N {
                    let at = |h: f64| {
                        let mut y = x;
                        y[k] += h;
                        v.rate(&y).0
                    };
                    let n = (at(1e-4) - at(-1e-4)) / 2e-4;
                    let close = (g[k] - n).abs() < 1e-5 * (1. + n.abs());
                    assert!(close, "{form:?} {k} {} {n}", g[k]);
                }
            }
        }
    }
}
