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
//!
//! O holds only what was listed by the issue. A record that is aware of that takes
//! the offspring still to be listed out of E (known.rs). And everything read here
//! is as the issue knows it: a report listed later has no share in parents, in
//! local records or in gaps, and leaves no trace.
use crate::engine::{descend, left, place, Block, Book, Kernels, Powers, Theta, Unlisted, LESS};
use crate::gap::{Loud, Missing, LONGEST, LOUD};
use crate::grid::Grid;
use crate::known::{Owing, Shares, PAST};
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

/// Likely parents of an event with their shares.
type Parents = Vec<(u32, f32)>;

/// Which earlier events may have triggered each earthquake. Read only up to
/// the issue time, so nothing later leaks in.
pub struct Links {
    /// Likely parents of each event, with their shares. What is left of one is
    /// the share of the background.
    parents: Lists<(u32, f32)>,
    /// The same for parents that can learn a zone.
    large: Lists<(u32, f32)>,
    /// When the last of all possible parents was listed. An issue before that
    /// shares the event out anew.
    last: Vec<f64>,
    /// When each event struck and was listed, and whether it is below M4.8.
    struck: Vec<(f64, f64, bool)>,
    /// What large earthquakes do to the record of each event's offspring.
    missing: Vec<Gone>,
    /// Log of small earthquakes recorded per larger one, where and when each
    /// event struck.
    ratio: Vec<f32>,
    /// The usual number recorded for each of M4.8+, and one over it.
    usual: f64,
    few: f64,
    /// When the windows begin, and the laws behind all this, for issues that know less.
    starts: Vec<f64>,
    pub powers: Vec<Powers>,
    pulse: Vec<Vec<f32>>,
    quiet: Vec<f64>,
    honest: Honest,
    smallest: f64,
    loud: Loud,
    /// Offspring still to be listed, by decay.
    owing: Vec<([f64; 2], Owing)>,
}
struct Gone {
    /// Offspring that a gap hid: every one, then M4.8+.
    hidden: [Option<Missing>; 2],
    /// Days since a large earthquake nearby when the event struck.
    since: f64,
}

/// What one issue knows otherwise than `Links` has it.
struct Kin {
    issue: f64,
    /// Events that had a possible parent which was not listed yet, in order.
    events: Vec<u32>,
    parents: Vec<[Parents; 2]>,
}
/// Offspring of an event that should be on record and those still to be listed:
/// M4.8+ and smaller ones for each span of `PAST`.
#[derive(Clone, Copy, Default)]
struct Owed {
    due: [[f64; 2]; 4],
    late: [[f64; 2]; 4],
}

impl Links {
    /// `blocks` must be in time order. Events before the first use its maps.
    pub fn new(book: &Book, t: &Theta, k: &Kernels, blocks: &[&Block], honest: Honest) -> Self {
        let last = blocks.last().map_or(0, |b| b.parents().end);
        let powers: Vec<Powers> = blocks.iter().map(|b| b.powers(book, t)).collect();
        let pulse = powers.first().map_or(vec![], Powers::pulse);
        let smallest = blocks.first().map_or(0., |b| b.smallest);
        let ids: Vec<usize> = (0..last).collect();
        let starts: Vec<f64> = blocks.iter().map(|b| b.span.start).collect();
        let quiet = parallel::map(&ids, |&j| {
            let b = blocks[window(&starts, book.events[j].time)];
            t.quiet(&b.maps, book.cells[j])
        });
        let decays: std::collections::BTreeMap<[u64; 2], [f64; 2]> = (ids.iter())
            .map(|&i| t.decay(book.events[i].mag))
            .map(|d| (d.map(f64::to_bits), d))
            .collect();
        let owing = book.shares.iter().flat_map(|s| {
            let some = decays.values();
            some.map(|d| (*d, s.owing(*d)))
        });
        let usual = if smallest >= LESS {
            1.
        } else {
            10_f64.powf(LESS - book.loud.floor.max(smallest))
        };
        let mut out = Self {
            parents: Lists::new(std::iter::empty()),
            large: Lists::new(std::iter::empty()),
            last: vec![],
            struck: (ids.iter())
                .map(|&i| (book.events[i].time, book.told[i], book.events[i].mag < LESS))
                .collect(),
            missing: vec![],
            ratio: vec![],
            usual,
            few: 1. / usual,
            starts,
            powers,
            pulse,
            quiet,
            honest,
            smallest,
            loud: book.loud.above(LESS),
            owing: owing.collect(),
        };
        let found = parallel::map(&ids, |&j| out.walk(book, k, j, f64::INFINITY));
        out.last = found.iter().map(|v| v.1).collect();
        out.large = Lists::new(found.iter().map(|v| v.0[1].clone()));
        out.parents = Lists::new(found.into_iter().map(|v| v.0.into_iter().next().unwrap()));
        let hid = |&i: &usize| out.hid(book, i, t.decay(book.events[i].mag), f64::INFINITY);
        out.missing = parallel::map(&ids, hid);
        let whole = book.unlisted(f64::INFINITY);
        out.ratio = book.record(0, last, &whole);
        out
    }
    /// Shares of the likely parents of an event as known at a time, and of those
    /// that can learn a zone, and when the last of all possible ones was listed.
    fn walk(&self, book: &Book, k: &Kernels, j: usize, until: f64) -> ([Parents; 2], f64) {
        let e = &book.events[j];
        let mut last = f64::NEG_INFINITY;
        if e.mag < self.smallest {
            return ([vec![], vec![]], last);
        }
        let q = &self.powers[window(&self.starts, e.time)];
        let mut total = self.quiet[j];
        let mut parts = vec![];
        for &(i, slot) in book.struck(book.cells[j], e.time) {
            let (part, own) = (k.part(slot), q.own(i as usize));
            if i as usize >= j || part <= 0. || own <= 0. || book.told[i as usize] >= until {
                continue;
            }
            last = last.max(book.told[i as usize]);
            let at = place(e.time - book.events[i as usize].time);
            let table = &self.pulse[book.class[i as usize] as usize];
            let (n, z) = (at as usize, f64::from(at.fract()));
            let now = f64::from(table[n]) * (1. - z) + f64::from(table[n + 1]) * z;
            let w = own * now * part;
            total += w;
            parts.push((i, w));
        }
        parts.retain(|p| p.1 > 1e-3 * total);
        let all: Parents = parts
            .into_iter()
            .map(|(i, w)| (i, (w / total) as f32))
            .collect();
        let big = |p: &&(u32, f32)| book.events[p.0 as usize].mag >= LARGE;
        let large = all.iter().filter(big).copied().collect();
        ([all, large], last)
    }
    /// Offspring of an event that gaps hid, as known at a time.
    fn hid(&self, book: &Book, i: usize, decay: [f64; 2], until: f64) -> Gone {
        let e = &book.events[i];
        let some = self.honest.gaps && e.mag >= self.smallest;
        let of = |loud: &Loud| some.then(|| Missing::new(loud, e, decay, until)).flatten();
        let shares = book.shares.as_ref().filter(|_| some);
        Gone {
            hidden: [of(&book.loud), of(&self.loud)],
            since: shares.map_or(f64::INFINITY, |s| s.since(&book.loud, e, until)),
        }
    }
    /// Parents of recent events as an issue knows them.
    fn kin(&self, book: &Book, k: &Kernels, issue: f64) -> Kin {
        let to = book.before(issue).min(self.struck.len());
        let some = |&j: &usize| self.last[j] >= issue && self.struck[j].1 < issue;
        let (events, parents) = (0..to)
            .filter(some)
            .map(|j| (j as u32, self.walk(book, k, j, issue).0))
            .unzip();
        Kin {
            issue,
            events,
            parents,
        }
    }
    /// Likely parents of an event as an issue knows them: all, or only those that
    /// can learn a zone.
    fn of<'a>(&'a self, kin: &'a Kin, i: usize, large: bool) -> &'a [(u32, f32)] {
        if self.last[i] < kin.issue {
            return (if large { &self.large } else { &self.parents }).of(i);
        }
        let at = kin.events.binary_search(&(i as u32));
        at.map_or(&[], |n| &kin.parents[n][usize::from(large)])
    }
    /// What offspring of an event should be on record at an age, when it has `own`
    /// in all. In the first minutes after a mainshock the two estimates can cross,
    /// and then no small ones are due.
    fn owed(
        &self,
        gone: &Gone,
        own: f64,
        decay: [f64; 2],
        ratio: f32,
        age: f64,
        late: Option<(&Shares, u8)>,
    ) -> Owed {
        let small = f64::from(ratio).exp();
        let all = if self.smallest >= LESS || !self.honest.record {
            1.
        } else {
            f64::from(((1. + small) / self.usual) as f32)
        };
        let by = |s: f64| {
            let now = left(decay, s);
            let hidden = |k: usize| gone.hidden[k].as_ref().map_or(0., |m| m.by(s));
            let large = own * self.few * (1. - now - hidden(1)).max(0.);
            let due = 1. - now - hidden(0);
            [large, (own * all * due.max(0.) - large).max(0.)]
        };
        let whole = by(age);
        let mut out = Owed {
            due: PAST.map(|days| {
                if days < age {
                    let old = by(age - days);
                    [0, 1].map(|k| (whole[k] - old[k]).max(0.))
                } else {
                    whole
                }
            }),
            late: Default::default(),
        };
        let Some((shares, region)) = late else {
            return out;
        };
        let owing = self.owing.iter().find(|o| o.0 == decay);
        let owing = &owing.expect("a table for every decay").1;
        let of = |k: usize| match &gone.hidden[k] {
            None if gone.since.is_infinite() => owing.at(region, age),
            some => shares.due(region, decay, (some.as_ref(), gone.since), age),
        };
        let every = of(0);
        let above = if gone.hidden.iter().all(Option::is_none) {
            every
        } else {
            of(1)
        };
        let mixed = |v: &[[f64; 4]; 4], mix: [f64; 4], n: usize| -> f64 {
            (0..4).map(|c| mix[c] * v[c][n]).sum()
        };
        let (few, many) = (Shares::mix(None), Shares::mix(Some(f64::from(ratio))));
        for n in 0..PAST.len() {
            // M4.8+ among all from the floor up are counted apart, as above.
            let large = own * self.few * mixed(&above, few, n);
            let small = own * (all * mixed(&every, many, n) - self.few * mixed(&above, many, n));
            for (k, late) in [large, small].into_iter().enumerate() {
                let was = out.due[n][k];
                out.due[n][k] = (was - late).max(0.);
                out.late[n][k] = was - out.due[n][k];
            }
        }
        out
    }
    /// Offspring attributed to each of some events that struck in a stretch of time
    /// and were listed before its end, likewise.
    pub fn born(
        &self,
        book: &Book,
        k: &Kernels,
        events: std::ops::Range<usize>,
        from: f64,
        to: f64,
    ) -> Vec<[f64; 2]> {
        self.sum(&self.kin(book, k, to), events, from, to)
    }
    fn sum(&self, kin: &Kin, events: std::ops::Range<usize>, from: f64, to: f64) -> Vec<[f64; 2]> {
        let mut out = vec![[0.; 2]; events.len()];
        // Offspring strike later than their parents.
        let start = self.struck.partition_point(|s| s.0 < from);
        for j in start.max(events.start)..self.struck.len() {
            let (time, told, small) = self.struck[j];
            if time >= to {
                break;
            }
            if told >= to {
                continue;
            }
            for &(i, w) in self.of(kin, j, false) {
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
    fn clan(&self, kin: &Kin, first: usize, own: &[Tally]) -> Vec<Tally> {
        let parents = |i: usize| {
            (self.of(kin, first + i, false).iter())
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

/// The window that holds each time, or the first.
fn window(starts: &[f64], time: f64) -> usize {
    starts.partition_point(|s| *s <= time).max(1) - 1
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
    kin: Kin,
    unlisted: Unlisted,
    /// Small offspring of each event that should be on record after 1, 7 and 30
    /// days, those of them still to be listed, and all still to be listed.
    /// Empty unless the record is aware of them.
    small: Vec<[f32; 7]>,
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
    pub fn new(
        (book, k): (&Book, &Kernels),
        b: &Block,
        q: &Powers,
        links: &Links,
        form: &Form,
        issue: f64,
    ) -> Self {
        let first = b.parents().start;
        let last = book.before(issue).min(b.parents().end);
        let known = |i: usize| {
            let ((time, told, small), own) = (links.struck[i], q.own(i));
            let fade = if small { book.fade } else { MEMORY };
            if own <= 0. || !(issue - fade..issue).contains(&time) || told >= issue {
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
        let kin = links.kin(book, k, issue);
        let unlisted = book.unlisted(issue);
        // Local records of recent events, which late reports may still change.
        let wait = book.shares.as_ref().map_or(0., |s| s.longest());
        let mut from = book
            .before(issue - wait.max(LONGEST) - 1.)
            .clamp(first, last);
        if let Some(&u) = unlisted.events.first() {
            from = from.min(u as usize).max(first);
        }
        let ratio = book.record(from, last, &unlisted);
        // Large earthquakes that nobody could know of hide nothing yet.
        let quiet: Vec<f64> = (unlisted.events.iter())
            .map(|&u| &book.events[u as usize])
            .filter(|e| e.mag >= LOUD)
            .map(|e| e.time)
            .collect();
        let owed: Vec<Owed> = now
            .iter()
            .map(|e| {
                let time = links.struck[e.event].0;
                let near = |t: &f64| (*t..*t + LONGEST).contains(&time);
                let again = quiet
                    .iter()
                    .any(near)
                    .then(|| links.hid(book, e.event, e.decay, issue));
                let gone = again.as_ref().unwrap_or(&links.missing[e.event]);
                let ratio = match e.event.checked_sub(from) {
                    Some(i) => ratio[i],
                    None => links.ratio[e.event],
                };
                let late = book.shares.as_ref().map(|s| (&**s, book.part[e.event]));
                links.owed(gone, e.own, e.decay, ratio, e.age, late)
            })
            .collect();
        let shown = |days: f64| -> Vec<Tally> {
            let n = PAST
                .iter()
                .position(|d| *d == days)
                .expect("a span that is counted");
            let born = links.sum(&kin, first..last, issue - days, issue);
            let mut out = vec![[0.; 4]; last - first];
            for (e, owed) in now.iter().zip(&owed) {
                let (born, owed) = (born[e.event - first], owed.due[n]);
                out[e.event - first] = [born[0], owed[0], born[1], owed[1]].map(|v| v as f32);
            }
            out
        };
        let late = form.late.map(|l| match l {
            None => vec![],
            Some(l) if l.whose == Whose::Own => shown(l.days),
            Some(l) => links.clan(&kin, first, &shown(l.days)),
        });
        let mut due = vec![0.; last - first];
        for e in &now {
            due[e.event - first] = e.own * (e.rest - left(e.decay, e.age + b.span.days));
        }
        let mut small = vec![];
        if book.shares.is_some() {
            small = vec![[0.; 7]; last - first];
            for (e, o) in now.iter().zip(&owed) {
                let [a, b, c, _] = o.due.map(|v| v[1]);
                let late = o.late.map(|v| v[1]);
                small[e.event - first] =
                    [a, b, c, late[0], late[1], late[2], late[3]].map(|v| v as f32);
            }
        }
        Self {
            issue,
            first,
            due,
            own: shown(f64::INFINITY),
            late,
            form: *form,
            kin,
            unlisted,
            small,
        }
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
            for &(p, w) in links.of(&m.kin, i as usize, true) {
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

/// Features of ../soon.
pub const KEPT: usize = 26;
/// The same and what tells how much of the record is still to come.
pub const F: usize = 32;
/// Features of the design in docs/next.md, which count M4.8+ only.
pub const OLD: usize = 20;
/// The first eleven match the live model. Those from the 21st on read small
/// earthquakes, and are constant without them. The last six are zero unless the
/// record allows for late reports.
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
    "small still to be listed",
    "share listed, past day",
    "share listed, past week",
    "share listed, past month",
    "small listed within a day, past week",
    "small listed within a day, past month",
];
/// M4.8+ earthquakes for each of M5+, and offspring of M4.8+ on record for each
/// expected one, when sizes thin out by a factor of ten per unit.
const ABOVE: f64 = 1.585;

/// Where a cell stands in feature space at an issue.
#[allow(clippy::too_many_arguments)]
pub fn features(
    book: &Book,
    grid: &Grid,
    k: &Kernels,
    b: &Block,
    q: &Powers,
    links: &Links,
    m: &Moment,
    seen: &Cellview,
    x: Option<&Pace>,
    cell: usize,
) -> [f64; F] {
    let issue = m.issue;
    let n = grid.len() as f64;
    let log = |m: &[f64]| (m[cell] * n + 1e-3).ln();
    let small_ones = |i: u32| {
        let i = (i as usize).checked_sub(m.first)?;
        m.small.get(i).map(|v| v.map(f64::from))
    };
    let (mut far, mut big, mut old, mut all) = (0., 0., 0., 1e-12);
    let mut near = [0.; 5];
    let (mut last, mut top, mut over) = (MEMORY, 0_f64, 0.);
    let mut little = [0.; 3];
    let (mut soon, mut owed) = ([0.; 2], [0.; 7]);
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
            if let Some(v) = small_ones(i) {
                (0..7).for_each(|k| owed[k] += part * v[k]);
            }
        }
        if e.mag < LESS {
            let w = (-0.5 * (r / 50.).powi(2)).exp();
            for (v, days) in little.iter_mut().zip([1., 7., 30.]) {
                if age < days {
                    *v += w;
                }
            }
            // One that had to wait longer says little about how busy it is now.
            if !m.small.is_empty() && book.told[i as usize] < e.time + 1. {
                (0..2).for_each(|k| soon[k] += if age < [7., 30.][k] { w } else { 0. });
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
        let hiding = book.loud.hiding(&grid.centers[cell], issue, None, issue);
        -book.loud.recorded(&hiding, issue).max(0.01).ln()
    } else {
        0.
    };
    let ratio = book.ratio(cell, &m.unlisted);
    let mut told = [0.; 4];
    if let Some(s) = &book.shares {
        // Expected offspring count M5+, and the background does too.
        let usual = ABOVE / links.few;
        let each = seen.quiet / b.span.days * ABOVE * ratio.exp();
        let of = |days: f64| s.listed(Some(book.parts[cell]), Some(ratio), 0., days);
        let wait = s.longest();
        told[0] = (usual * owed[6] + each * wait * (1. - of(wait))).ln_1p();
        for (k, days) in [1., 7., 30.].into_iter().enumerate() {
            let (quiet, share) = (each * days, of(days));
            let due = usual * owed[k] + quiet * share;
            told[1 + k] = due / (due + usual * owed[3 + k] + quiet * (1. - share));
        }
    }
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
        ratio,
        gap,
        log(&b.maps.quiet[3]),
        told[0],
        told[1],
        told[2],
        told[3],
        soon[0].ln_1p(),
        soon[1].ln_1p(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::Quake;
    use crate::engine::{Maps, Vector};
    use crate::gap::WHOLE;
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
    /// Times of listing when nothing has to wait.
    fn prompt(events: &[Quake]) -> Vec<f64> {
        events.iter().map(|e| e.time).collect()
    }
    fn setup(events: Vec<Quake>) -> (Grid, Book, Block) {
        let grid = Grid::new(180);
        let told = prompt(&events);
        let book = Book::new(&grid, events, told);
        let span = Span::new(100., 130., 1.);
        let block = Block::new(&book, plain(&grid), span, 4.75);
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
        let see = |form: &Form| {
            let m = Moment::new((book, &k), b, &links.powers[0], &links, form, issue);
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
        let born = |time: f64| total(links.born(&book, &k, 0..1, 0., time)[0]);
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
        // Among those listed `late` as a share of small ones, none of M4.8+.
        let of = |honest: Honest, late: f64, mag: f64, age: f64| {
            let shares = (late > 0.).then(|| {
                let small = vec![late, late, 0.];
                let four = [small.clone(), small, vec![0.; 3], vec![0.; 3]];
                Arc::new(halves(vec![1e-4, 119.9, 120.], four))
            });
            let told = prompt(&events);
            let book = Book::small(&grid, events.clone(), told, MEMORY, WHOLE, shares);
            let span = Span::new(100., 130., 1.);
            let block = Block::new(&book, maps.clone(), span, 4.45);
            let k = Kernels::new(&book, &t, block.parents());
            let links = Links::new(&book, &t, &k, &[&block], honest);
            let i = events.iter().position(|e| e.mag == mag).unwrap();
            let late = book.shares.as_ref().map(|s| (&**s, 0));
            links
                .owed(
                    &links.missing[i],
                    1.,
                    t.decay(mag),
                    links.ratio[i],
                    age,
                    late,
                )
                .due[3]
        };
        let owed = |honest, late, mag, age| total(of(honest, late, mag, age));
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
            // About three in ten fewer small ones when that many still have to come. None
            // comes in the first instants.
            let [a, b] = [0.3, 0.].map(|late| of(rich, late, 8., age)[1]);
            let [c, d] = [0.3, 0.].map(|late| of(how(true, true), late, 8., age)[1]);
            assert!(
                (a / b - 0.7).abs() < 0.03 && (c / d - 0.7).abs() < 0.03,
                "{a} {b} {c} {d}"
            );
            // Of M4.8+, one for each 10^0.3 of M4.5+, wherever it is and
            // however late small ones come. A gap hides fewer of them.
            let usual = 10_f64.powf(LESS - 4.45);
            for (late, mag) in [(0., 8.), (0.3, 8.), (0., 5.)] {
                let all = 1. - left(t.decay(mag), age);
                let large = of(rich, late, mag, age)[0];
                let near = if late > 0. { 0.02 } else { 1e-9 };
                assert!((large * usual / all - 1.).abs() < near);
            }
            let large = of(how(true, false), 0., 8., age)[0] * usual;
            assert!(seen < large && large < all, "{age} {seen} {large} {all}");
        }
    }

    /// Real earthquakes around the 2011 Tohoku mainshock.
    fn tohoku() -> (Vec<Quake>, f64) {
        let from = crate::data::civil(2010, 6, 1) as f64;
        let start = crate::data::civil(2011, 3, 1) as f64;
        let all = crate::data::full().unwrap().into_iter();
        let near = all.filter(|e| (from..start + 60.).contains(&e.time));
        (near.collect(), start)
    }
    /// The same with three small earthquakes near each real one.
    fn crowded() -> (Vec<Quake>, f64) {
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
        same_without_the_future(&all, &prompt(&all), start, false);
        let (merged, start) = crowded();
        same_without_the_future(&merged, &prompt(&merged), start, true);
        // Many wait for hours, days or weeks, the mainshock for nine hours.
        let mut rng = Rng::new(12);
        let mut late = |e: &Quake| match e.mag {
            m if m >= 8. => e.time + 0.4,
            m if m < 5. && rng.unit() < 0.6 => e.time + 30. * rng.unit().powi(3),
            _ => e.time + 0.1 * rng.unit(),
        };
        let told: Vec<f64> = merged.iter().map(&mut late).collect();
        same_without_the_future(&merged, &told, start, true);
        let told: Vec<f64> = all.iter().map(&mut late).collect();
        same_without_the_future(&all, &told, start, false);
    }
    /// Shares that differ by class and by region.
    fn halves(ages: Vec<f64>, late: [Vec<f64>; 4]) -> Shares {
        let half = [vec![[0., 90., -180., 180.]], vec![[-90., 0., -180., 180.]]];
        let all = vec![late.clone(), more(&late)];
        Shares::new(half.to_vec(), ages, all, vec![1.; 2], "test".into())
    }
    fn more(late: &[Vec<f64>; 4]) -> [Vec<f64>; 4] {
        late.each_ref()
            .map(|c| c.iter().map(|v| v.sqrt()).collect())
    }
    /// Maps made from what is on record, whose first four months stand for the
    /// time before 1990.
    fn mapped(grid: &Grid, events: &[Quake], start: f64) -> Arc<Maps> {
        let since = events[0].time + 120.;
        let base = crate::old::tests::flat(grid);
        let old = |e: &&Quake| e.time >= since || e.mag >= LESS;
        let events: Vec<_> = events.iter().filter(old).cloned().collect();
        Arc::new(crate::old::tests::from(grid, &events, &base, since, start))
    }
    fn same_without_the_future(all: &[Quake], told: &[f64], start: f64, small: bool) {
        let grid = Grid::new(180);
        let mut x = X;
        x[12..14].copy_from_slice(&[-1., -1.]);
        x[18] = 0.;
        if small {
            x[14..16].copy_from_slice(&[-0.3, 0.2]);
        }
        let t = Theta::new(&x);
        let honest = Honest {
            gaps: small,
            record: small,
        };
        let ages = vec![0.1, 1., 10., 40.];
        let late = [
            [0.9, 0.6, 0.2, 0.],
            [0.7, 0.4, 0.1, 0.],
            [0.5, 0.1, 0., 0.],
            [0.1, 0., 0., 0.],
        ];
        let late = late.map(|c| c.to_vec());
        // Just after a large earthquake more of them are late.
        let after = [more(&late), more(&more(&late))];
        let most = after.each_ref().map(more);
        let aware = Arc::new(
            halves(ages, late)
                .with(&most, 300., 1. / 24.)
                .with(&after, 300., 0.25),
        );
        let forms = forms();
        let cells: Vec<usize> = [36., 37.5, 38.3, 40., -20.]
            .iter()
            .flat_map(|&lat| [141.5, 142.4, 143.6, -178.].map(|lon| grid.index(lat, lon)))
            .collect();
        let look = |of: &[usize], issue: f64, aware: Option<Arc<Shares>>| -> Vec<Vec<[f64; F]>> {
            let events: Vec<Quake> = of.iter().map(|&i| all[i].clone()).collect();
            let told: Vec<f64> = of.iter().map(|&i| told[i]).collect();
            // The maps as well know only what is left and was listed by the start.
            let known = events.iter().zip(&told).filter(|v| *v.1 < start);
            let known: Vec<Quake> = known.map(|v| v.0.clone()).collect();
            let maps = mapped(&grid, &known, start);
            let book = Book::small(&grid, events, told, 40., WHOLE, aware);
            let span = Span::new(start, start + 60., 1.);
            let block = Block::new(&book, maps, span, 3.95);
            let k = Kernels::new(&book, &t, 0..block.parents().end);
            let l = Links::new(&book, &t, &k, &[&block], honest);
            let q = &l.powers[0];
            let read = |form: &Form| {
                let x = if *form == ALONE { &STEADY } else { &BOLD };
                let m = Moment::new((&book, &k), &block, q, &l, form, issue);
                let of = |&c: &usize| {
                    let v = view(&book, &t, &k, &block, &l, &m, true, c);
                    features(&book, &grid, &k, &block, q, &l, &m, &v, Some(x), c)
                };
                cells.iter().map(of).collect()
            };
            forms.iter().map(read).collect()
        };
        let whole: Vec<usize> = (0..all.len()).collect();
        // The day before the mainshock, a few hours after it, and later.
        for day in [10., 11., 12., 30.] {
            let issue = start + day;
            // Nothing later, and nothing that is still to be listed.
            let past: Vec<usize> = (whole.iter().copied())
                .filter(|&i| told[i] < issue)
                .collect();
            assert!(past.len() < all.len());
            for aware in [None, Some(aware.clone())] {
                let found = look(&whole, issue, aware.clone());
                assert_eq!(found, look(&past, issue, aware), "day {day}");
                // Each form says something of its own near the sequence.
                if day == 30. {
                    for (form, f) in forms.iter().zip(&found).skip(1) {
                        assert!((f[8][19] - found[0][8][19]).abs() > 1e-6, "{form:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn clans_add_up_and_stay_apart() {
        // Event 1 is surely set off by 0, 2 half by 1, and 3 stands alone.
        let parents = [vec![], vec![(0, 1.)], vec![(1, 0.5)], vec![]];
        // The third is listed two days late.
        let struck = [1., 2., 3., 4.].map(|t| (t, if t == 3. { 5. } else { t }, t == 3.));
        let links = Links {
            parents: Lists::new(parents.into_iter()),
            large: Lists::new([vec![], vec![], vec![], vec![]].into_iter()),
            last: vec![0.; 4],
            struck: struck.to_vec(),
            missing: vec![],
            ratio: vec![],
            usual: 1.,
            few: 1.,
            starts: vec![],
            powers: vec![],
            pulse: vec![],
            quiet: vec![],
            honest: Honest::default(),
            smallest: 0.,
            loud: Loud::new(&[], &[], 4., WHOLE),
            owing: vec![],
        };
        let kin = Kin {
            issue: 9.,
            events: vec![],
            parents: vec![],
        };
        let own = [
            [1., 2., 0., 4.],
            [0.5, 1., 1., 2.],
            [0., 4., 2., 0.],
            [3., 5., 7., 9.],
        ];
        let clan = links.clan(&kin, 0, &own);
        // All of 0 and 1, and half of 2.
        assert_eq!(clan[0], [1.5, 5., 2., 6.]);
        assert_eq!(clan[1], clan[0]);
        // Half of that clan and half of its own.
        assert_eq!(clan[2], [0.75, 4.5, 2., 3.]);
        assert_eq!(clan[3], own[3]);
        // Offspring by when they struck and by size.
        let born = |of: std::ops::Range<usize>, from: f64, to: f64| links.sum(&kin, of, from, to);
        assert_eq!(born(0..3, 0., 9.), [[1., 0.], [0., 0.5], [0.; 2]]);
        assert_eq!(born(1..3, 0., 9.), [[0., 0.5], [0.; 2]]);
        assert_eq!(born(0..2, 2.5, 3.), [[0.; 2]; 2]);
        assert_eq!(born(0..2, 0., 3.), [[1., 0.], [0.; 2]]);
        assert_eq!(born(0..2, 0., 5.), [[1., 0.], [0.; 2]], "not listed yet");
        // Without event 0, the clan begins with 1.
        assert_eq!(links.clan(&kin, 1, &own[1..])[0], [0.5, 3., 2., 2.]);
        // An issue that knows no parent of 2 leaves it alone.
        let kin = Kin {
            issue: 9.,
            events: vec![2],
            parents: vec![[vec![], vec![]]],
        };
        let links = Links {
            last: vec![0., 0., 9., 0.],
            ..links
        };
        assert_eq!(links.clan(&kin, 0, &own)[2], own[2]);
        assert_eq!(links.sum(&kin, 0..2, 0., 9.), [[1., 0.], [0.; 2]]);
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
        let told = prompt(&all);
        let book = Book::small(&grid, all, told, MEMORY, crate::gap::EARLY, None);
        let span = Span::new(start, start + 60., 1.);
        let b = Block::new(&book, plain(&grid), span, 3.95);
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
                let m = Moment::new((&book, &k), &b, &q, &links, &form, start + day);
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
