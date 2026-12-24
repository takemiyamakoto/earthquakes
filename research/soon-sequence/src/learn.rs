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
//! Totals hide whether a sequence is still going. So recent records come on
//! top: what the past days brought against what they should have, for the event
//! alone or for its whole sequence. An event can also start from what its
//! parents have shown, though that did not help.
use crate::engine::{descend, left, Block, Book, Kernels, Powers, Theta};
use crate::grid::Grid;
use crate::reference::MEMORY;
use curved_patches::parallel;

/// Which earlier events may have triggered each earthquake. Read only up to
/// the issue time, so nothing later leaks in.
pub struct Links {
    /// Likely parents of each event, with their shares. What is left of one is
    /// the share of the background.
    parents: Vec<Vec<(u32, f32)>>,
    /// The same for parents that can learn a zone.
    large: Vec<Vec<(u32, f32)>>,
    /// For each event, the times of its likely offspring and running counts.
    grown: Vec<Vec<(f64, f64)>>,
}

impl Links {
    /// `blocks` must be in time order. Events before the first use its maps.
    /// With `sharp`, the shape a and scale h of the plain model, parents that
    /// have already been productive get larger shares.
    pub fn new(
        book: &Book,
        t: &Theta,
        k: &Kernels,
        blocks: &[&Block],
        large: f64,
        sharp: Option<[f64; 2]>,
    ) -> Self {
        let last = blocks.last().map_or(0, |b| b.parents().end);
        let powers: Vec<Powers> = blocks.iter().map(|b| b.powers(book, t)).collect();
        let ids: Vec<usize> = (0..last).collect();
        let found = parallel::map(&ids, |&j| {
            let e = &book.events[j];
            let n = blocks.partition_point(|b| b.span.start <= e.time);
            let (b, q) = (blocks[n.max(1) - 1], &powers[n.max(1) - 1]);
            let cell = book.cells[j];
            let quiet = t.quiet(&b.maps, cell);
            let mut total = quiet;
            let mut parts = vec![];
            for &(i, slot) in book.seen(cell, e.time - MEMORY, e.time) {
                let (part, own) = (k.part(slot), q.own(i as usize));
                if i as usize >= j || part <= 0. || own <= 0. {
                    continue;
                }
                let [c, d] = q.decay(book, i as usize);
                let s = e.time - book.events[i as usize].time;
                let still = left([c, d], s);
                let w = own * d / (c + s) * still * part;
                total += w;
                parts.push((i, w, own * (1. - still)));
            }
            // Learning can raise a small share, so keep more of them for it.
            let least = if sharp.is_some() { 1e-4 } else { 1e-3 };
            parts.retain(|p| p.1 > least * total);
            (total, parts)
        });
        let mut grown: Vec<Vec<(f64, f64)>> = vec![vec![]; last];
        let mut parents: Vec<Vec<(u32, f32)>> = Vec::with_capacity(last);
        // In time order, because each share may depend on earlier ones.
        for (j, (mut total, mut parts)) in found.into_iter().enumerate() {
            let so =
                |i: u32, grown: &[Vec<(f64, f64)>]| grown[i as usize].last().map_or(0., |v| v.1);
            if let Some([a, h]) = sharp {
                for p in &mut parts {
                    let w = p.1 * (a + so(p.0, &grown)) / (a + h * p.2);
                    total += w - p.1;
                    p.1 = w;
                }
                parts.retain(|p| p.1 > 1e-3 * total);
            }
            let parts: Vec<(u32, f32)> = parts
                .into_iter()
                .map(|(i, w, _)| (i, (w / total) as f32))
                .collect();
            for &(i, w) in &parts {
                let so = so(i, &grown) + f64::from(w);
                grown[i as usize].push((book.events[j].time, so));
            }
            parents.push(parts);
        }
        let big = |p: &&(u32, f32)| book.events[p.0 as usize].mag >= large;
        let large = parents
            .iter()
            .map(|p| p.iter().filter(big).copied().collect())
            .collect();
        Self {
            parents,
            large,
            grown,
        }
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
    /// What the likely parents of each event of a window had shown when it
    /// struck, weighted by their shares.
    pub fn natal(&self, book: &Book, b: &Block, q: &Powers) -> Vec<Tally> {
        let first = b.parents().start;
        let ids: Vec<usize> = b.parents().collect();
        parallel::map(&ids, |&i| {
            let now = book.events[i].time;
            let mut sum = [0.; 2];
            for &(p, w) in &self.parents[i] {
                let (p, w) = (p as usize, f64::from(w));
                if p >= first {
                    let gone = 1. - left(q.decay(book, p), now - book.events[p].time);
                    sum[0] += w * self.born(p, now);
                    sum[1] += w * q.own(p) * gone;
                }
            }
            sum.map(|v| v as f32)
        })
    }
}

/// Aftershocks attributed, and expected before scaling.
pub type Tally = [f32; 2];

/// Whose record an event starts from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kin {
    /// Its likely parents, as they stood when it struck.
    Birth,
    /// Its likely parents, as they stand at the issue.
    Parents,
    /// Every likely ancestor at the issue.
    Line,
    /// Every member of its likely sequence at the issue, itself included.
    Clan,
}
/// Which part of a record counts as recent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Late {
    /// The event's own past days.
    Days(f64),
    /// The past days of its whole sequence.
    Clan(f64),
}
/// What sequences may learn from beyond their own totals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Form {
    pub kin: Option<Kin>,
    /// Recent records, used in turn, each with the shape of its prior. A small
    /// shape asks whether there was anything at all, a large one how much.
    pub late: [Option<(Late, f64)>; 2],
}
pub const ALONE: Form = Form {
    kin: None,
    late: [None; 2],
};

/// What every earthquake has shown by one issue. Computed once for all cells.
pub struct Moment {
    pub issue: f64,
    pub first: usize,
    /// Expected offspring in the span after the issue, before learning.
    pub due: Vec<f64>,
    pub own: Vec<Tally>,
    /// The record it starts from and its recent records, for each form.
    pub more: Vec<(Vec<Tally>, [Vec<Tally>; 2])>,
}

impl Moment {
    pub fn new(
        book: &Book,
        b: &Block,
        q: &Powers,
        links: &Links,
        natal: &[Tally],
        issue: f64,
        forms: &[Form],
    ) -> Self {
        let first = b.parents().start;
        let last = book.before(issue).min(b.parents().end);
        let ids = first..last;
        // Offspring born and owed in the past days.
        let shown = |days: f64| -> Vec<Tally> {
            ids.clone()
                .map(|i| {
                    let (age, d) = (issue - book.events[i].time, q.decay(book, i));
                    let since = days.min(age);
                    let born = links.born(i, issue) - links.born(i, issue - since);
                    let owed = q.own(i) * (left(d, age - since) - left(d, age));
                    [born as f32, owed as f32]
                })
                .collect()
        };
        let own = shown(f64::INFINITY);
        let blank = || vec![[0.; 2]; own.len()];
        let kin = |of: Kin| match of {
            Kin::Birth => natal[..own.len()].to_vec(),
            Kin::Parents => links.above(first, &own, false),
            Kin::Line => links.above(first, &own, true),
            Kin::Clan => links.clan(first, &own),
        };
        let late = |of: Late| match of {
            Late::Days(n) => shown(n),
            Late::Clan(n) => links.clan(first, &shown(n)),
        };
        Self {
            issue,
            first,
            due: ids
                .clone()
                .map(|i| {
                    let (age, d) = (issue - book.events[i].time, q.decay(book, i));
                    q.own(i) * (left(d, age) - left(d, age + b.span.days))
                })
                .collect(),
            more: forms
                .iter()
                .map(|f| {
                    (
                        f.kin.map_or_else(blank, kin),
                        f.late.map(|l| l.map_or_else(blank, |l| late(l.0))),
                    )
                })
                .collect(),
            own,
        }
    }
}

impl Links {
    /// Records of the likely parents, or of every likely ancestor, weighted by
    /// their shares.
    fn above(&self, first: usize, own: &[Tally], all: bool) -> Vec<Tally> {
        let mut out: Vec<Tally> = Vec::with_capacity(own.len());
        for i in 0..own.len() {
            let mut sum = [0.; 2];
            for &(p, w) in &self.parents[first + i] {
                let Some(p) = (p as usize).checked_sub(first) else {
                    continue;
                };
                for k in 0..2 {
                    sum[k] += w * (own[p][k] + if all { out[p][k] } else { 0. });
                }
            }
            out.push(sum);
        }
        out
    }
    /// Records summed over everything that an event's first ancestor set off,
    /// weighted by shares.
    fn clan(&self, first: usize, own: &[Tally]) -> Vec<Tally> {
        let parents = |i: usize| {
            self.parents[first + i]
                .iter()
                .filter_map(|&(p, w)| Some(((p as usize).checked_sub(first)?, w)))
        };
        let mut sum = own.to_vec();
        for i in (0..own.len()).rev() {
            let of = sum[i];
            for (p, w) in parents(i) {
                (0..2).for_each(|k| sum[p][k] += w * of[k]);
            }
        }
        for i in 0..own.len() {
            let (mut rest, mut from) = (1., [0.; 2]);
            for (p, w) in parents(i) {
                rest -= w;
                (0..2).for_each(|k| from[k] += w * sum[p][k]);
            }
            (0..2).for_each(|k| sum[i][k] = from[k] + f32::max(rest, 0.) * sum[i][k]);
        }
        sum
    }
}

/// How forecasts learn. The first three are logarithms: prior shape a,
/// observed events per expected one, and prior weight b of the round zone. Two
/// corrections to the overall productivity and background follow. Then the
/// power with which an event takes after its kin, the shape of the prior for
/// kin, and the power of each recent record. A power of zero turns its part
/// off, and the prior is centered there.
pub const N: usize = 9;
pub type Pace = [f64; N];
pub const STEADY: Pace = [0.7, 0.5, 1.5, 0., 0., 0., 0.7, 0., 0.];
const WIDTH: Pace = [1.5, 1., 1.5, 1., 1., 1., 1.5, 1., 1.];

/// One source of expected events in one cell at one issue.
#[derive(Clone, Copy, Debug)]
struct Source {
    /// Expected events in the cell with no learning, or, for a learned zone,
    /// per unit of weight.
    due: f32,
    own: Tally,
    kin: Tally,
    late: [Tally; 2],
    kind: u8,
}
const ROUND: u8 = 0;
const LARGE_ROUND: u8 = 1;
const ZONE: u8 = 2;

pub struct Cellview {
    quiet: f64,
    sources: Vec<Source>,
    /// Prior shapes of the recent records.
    shapes: [f64; 2],
}

thread_local! {
    /// Weight gathered for each large event, reused so that adding to one
    /// needs no search. Every entry is zero between calls.
    static GATHER: std::cell::RefCell<Vec<f64>> = const { std::cell::RefCell::new(vec![]) };
}

/// Everything that sends expected events to a cell. `n` picks one of the forms
/// that the moment was made for, and `large` is the least magnitude that can
/// learn a zone.
#[allow(clippy::too_many_arguments)]
pub fn view(
    book: &Book,
    t: &Theta,
    k: &Kernels,
    b: &Block,
    links: &Links,
    m: &Moment,
    (n, form): (usize, &Form),
    large: Option<f64>,
    cell: usize,
) -> Cellview {
    Cellview {
        quiet: t.quiet(&b.maps, cell) * b.span.days,
        sources: merge(gathered(book, k, links, m, n, large, cell)),
        shapes: form.late.map(|l| l.map_or(1., |l| l.1)),
    }
}

fn gathered(
    book: &Book,
    k: &Kernels,
    links: &Links,
    m: &Moment,
    n: usize,
    large: Option<f64>,
    cell: usize,
) -> Vec<Source> {
    let mut sources = vec![];
    let mut seen: Vec<u32> = vec![];
    let mut gather = GATHER.take();
    if gather.len() < book.events.len() {
        gather.resize(book.events.len(), 0.);
    }
    let source = |i: usize, part: f64, kind: u8| {
        let at = i - m.first;
        let (kin, late) = &m.more[n];
        Source {
            due: (m.due[at] * part) as f32,
            own: m.own[at],
            kin: kin[at],
            late: [late[0][at], late[1][at]],
            kind,
        }
    };
    for &(i, slot) in book.seen(cell, m.issue - MEMORY, m.issue) {
        let part = k.part(slot);
        if part <= 0. {
            continue;
        }
        let zone = large.is_some_and(|l| book.events[i as usize].mag >= l);
        let kind = if zone { LARGE_ROUND } else { ROUND };
        sources.push(source(i as usize, part, kind));
        if large.is_some() {
            for &(p, w) in &links.large[i as usize] {
                let sum = &mut gather[p as usize];
                if *sum == 0. {
                    seen.push(p);
                }
                *sum += f64::from(w) * part;
            }
        }
    }
    for p in seen {
        let p = p as usize;
        let weight = std::mem::take(&mut gather[p]);
        if p >= m.first && m.issue - book.events[p].time <= MEMORY {
            sources.push(source(p, weight, ZONE));
        }
    }
    GATHER.set(gather);
    sources
}

/// Join sources that learning treats alike. Most have no offspring yet and
/// differ only slightly in how many were due. The key holds every number that
/// the factor reads, in finer steps for sources that send more.
fn merge(sources: Vec<Source>) -> Vec<Source> {
    let sent = |s: &Source| {
        let zone = if s.kind == ZONE { 1. + s.own[0] } else { 1. };
        s.due / zone
    };
    let small = 2e-3 * sources.iter().map(sent).sum::<f32>();
    let step = |v: f32, n: f32| ((n * (v + 0.01).ln()).round() + 80.).clamp(0., 255.) as u64;
    let mut keyed: Vec<((u8, u64), Source)> = sources
        .into_iter()
        .filter(|s| s.due > 0.)
        .map(|s| {
            let all = [s.own, s.kin, s.late[0], s.late[1]];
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
                    (0..2).for_each(|k| a[k] = (a[k] * o.due + b[k] * s.due) / due);
                };
                mean(&mut o.own, s.own);
                mean(&mut o.kin, s.kin);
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

/// The learned factor of one source in logarithms, with its slopes in the pace.
/// See NOTES.md for the formulas.
#[inline]
fn grown(s: &Source, shapes: [f64; 2], x: &Pace, e: &Pace) -> (f64, Pace) {
    let [o, w] = s.own.map(f64::from);
    let [ko, kw] = s.kin.map(f64::from);
    let (a, h, k) = (e[0], e[1], e[6]);
    let mut g = [0.; N];
    // The prior mean m, from kin.
    let mut m = 0.;
    if ko + kw > 0. {
        let (p, q) = (k + ko, k + h * kw);
        let r = (p / q).ln();
        m = x[5] * r;
        g[5] = r;
        g[6] = x[5] * k * (1. / p - 1. / q);
        g[1] = -x[5] * h * kw / q;
    }
    // Its mean after the event's own record.
    let owed = m.exp() * h * w;
    let d = a + owed;
    let keep = a / d;
    let mut f = m + ((a + o) / d).ln();
    for v in &mut g {
        *v *= keep;
    }
    g[0] = a / (a + o) - keep;
    g[1] -= owed / d;
    // Recent offspring against those expected after all of the above.
    for n in 0..2 {
        let [lo, lw] = s.late[n].map(f64::from);
        if lo + lw <= 0. {
            continue;
        }
        let due = f.exp() * h * lw;
        let r = ((shapes[n] + lo) / (shapes[n] + due)).ln();
        let pull = x[7 + n] * due / (shapes[n] + due);
        for v in &mut g {
            *v *= 1. - pull;
        }
        g[1] -= pull;
        g[7 + n] = r;
        f += x[7 + n] * r;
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
            let (f, slopes) = grown(s, self.shapes, x, &e);
            let born = f64::from(s.own[0]);
            let zone = match s.kind {
                LARGE_ROUND => b / (b + born),
                ZONE => 1. / (b + born),
                _ => 1.,
            };
            let v = f64::from(s.due) * f.exp() * zone;
            sum += v;
            for (g, s) in g.iter_mut().zip(slopes) {
                *g += v * s;
            }
            g[2] += v * match s.kind {
                LARGE_ROUND => born / (b + born),
                ZONE => -b / (b + born),
                _ => 0.,
            };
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
            sum += due * grown(s, self.shapes, x, &e).0;
            all += due;
        }
        let level = if x[7] != 0. || x[8] != 0. { x[3] } else { 0. };
        level + sum / all
    }
    pub fn len(&self) -> usize {
        self.sources.len()
    }
}

/// Fit the pace to weighted cells: each hit adds ln count, each control takes
/// mass times count. The zone weight b is so weakly held that the search ends
/// in another valley from another start, so every model starts from `STEADY`.
pub fn pace(views: &[(&Cellview, bool, f64)], form: &Form, zones: bool) -> Pace {
    let chunks: Vec<&[(&Cellview, bool, f64)]> = views.chunks(500).collect();
    let mut free = vec![0, 1, 3, 4];
    if zones {
        free.push(2);
    }
    if form.kin.is_some() {
        free.extend([5, 6]);
    }
    free.extend((0..2).filter(|&n| form.late[n].is_some()).map(|n| 7 + n));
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
            v += 0.5 * ((x[k] - STEADY[k]) / WIDTH[k]).powi(2);
            g[k] += (x[k] - STEADY[k]) / (WIDTH[k] * WIDTH[k]);
        }
        (v, g)
    };
    descend(cost, STEADY, &free).0
}

pub const F: usize = 20;
/// The first eleven match the live model. The rest are new.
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
    for &(i, slot) in book.seen(cell, issue - MEMORY, issue) {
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
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::{Maps, Trait};
    use crate::reference::{tests::quake, Span};
    use curved_patches::rng::Rng;

    const X: crate::engine::Vector = [
        -1., 0.8, 1.6, -3., -1.2, 2.8, 0.8, -0.3, 0., 0., 0., 0., -30., -30.,
    ];

    fn setup(events: Vec<crate::data::Quake>) -> (Grid, Book, Block) {
        let grid = Grid::new(180);
        let book = Book::new(&grid, events);
        let n = grid.len();
        let flat = || vec![1. / n as f64; n];
        let maps = Maps {
            quiet: [flat(), flat(), flat()],
            depth: vec![3.7; n],
            cluster: vec![0.; n],
            region: vec![0.; n],
        };
        let span = Span::new(100., 130., 1.);
        let block = Block::new(&book, maps.into(), span, 4.75, Trait::Place);
        (grid, book, block)
    }

    /// One cell at one issue, as each form sees it.
    fn sights(
        book: &Book,
        t: &Theta,
        b: &Block,
        forms: &[Form],
        sharp: Option<[f64; 2]>,
        issue: f64,
        cells: &[usize],
    ) -> Vec<Vec<Cellview>> {
        let k = Kernels::new(book, t, 0..b.parents().end);
        let links = Links::new(book, t, &k, &[b], 6., sharp);
        let q = b.powers(book, t);
        let natal = links.natal(book, b, &q);
        let m = Moment::new(book, b, &q, &links, &natal, issue, forms);
        let of = |n: usize, c: usize| view(book, t, &k, b, &links, &m, (n, &forms[n]), Some(6.), c);
        cells
            .iter()
            .map(|&c| (0..forms.len()).map(|n| of(n, c)).collect())
            .collect()
    }
    /// Every record a form can read.
    fn every_form() -> Vec<Form> {
        let kin = [Kin::Birth, Kin::Parents, Kin::Line, Kin::Clan];
        let late = [
            Late::Days(7.),
            Late::Days(30.),
            Late::Clan(1.),
            Late::Clan(7.),
        ];
        // The plain model, then the one that won.
        let mut out = vec![
            ALONE,
            Form {
                kin: None,
                late: [Some((Late::Days(30.), 0.01)), Some((Late::Clan(7.), 1.))],
            },
        ];
        for k in kin {
            for l in late {
                out.push(Form {
                    kin: Some(k),
                    late: [Some((l, 0.01)), Some((Late::Days(1.), 1.))],
                });
            }
        }
        out
    }
    /// A pace in which everything new plays a part.
    const BOLD: Pace = [0.3, 0.2, 0.9, -0.1, 0.4, 0.6, 0.1, 0.4, 0.8];
    const SHAPES: [f64; 2] = [0.02, 1.2];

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
        let links = Links::new(&book, &t, &k, &[&block], 6., None);
        assert!(links.born(0, 100.) > 4. && links.born(0, 100.) < 14.);
        assert_eq!(links.born(0, 99.25), 0.);
        let of = |lat: f64, lon: f64, x: Option<&Pace>| {
            let cell = grid.index(lat, lon);
            sights(&book, &t, &block, &[ALONE], None, 100., &[cell])[0][0].count(x)
        };
        let ahead = of(0.8, 0.8, Some(&STEADY)) / of(0.8, 0.8, None);
        let behind = of(-0.8, -0.8, Some(&STEADY)) / of(-0.8, -0.8, None);
        assert!(ahead > 1.3 * behind, "{ahead} {behind}");
        // The same sequence with nothing after it is expected to be quiet.
        let (_, lone, block) = setup(vec![quake(70., 0., 0., 7.)]);
        let cell = grid.index(0., 0.);
        let v = sights(&lone, &t, &block, &[ALONE], None, 100., &[cell]);
        assert!(v[0][0].count(Some(&STEADY)) < 0.7 * v[0][0].count(None));
    }

    #[test]
    fn a_strong_aftershock_takes_after_its_mainshock() {
        // A mainshock with many aftershocks or none, then a strong one.
        let t = Theta::new(&X);
        let forms: Vec<Form> = [None, Some(Kin::Birth), Some(Kin::Parents), Some(Kin::Clan)]
            .map(|kin| Form { kin, ..ALONE })
            .to_vec();
        let of = |busy: bool| -> Vec<f64> {
            let mut events = vec![quake(80., 0., 0., 7.)];
            if busy {
                // West of the mainshock, out of reach of the cell below.
                (0..25).for_each(|i| {
                    events.push(quake(80.1 + 0.7 * f64::from(i), 0., -0.6, 5.));
                });
            }
            events.push(quake(99.5, 0., 0.3, 6.5));
            let (grid, book, block) = setup(events);
            let last = book.events.len() - 1;
            let k = Kernels::new(&book, &t, block.parents());
            let links = Links::new(&book, &t, &k, &[&block], 6., None);
            let q = block.powers(&book, &t);
            let natal = links.natal(&book, &block, &q);
            let m = Moment::new(&book, &block, &q, &links, &natal, 100., &forms);
            let _ = grid;
            (0..forms.len())
                .map(|n| {
                    let s = Source {
                        due: 1.,
                        own: m.own[last],
                        kin: m.more[n].0[last],
                        late: [[0.; 2]; 2],
                        kind: ROUND,
                    };
                    let mut x = STEADY;
                    x[5] = 1.;
                    grown(&s, SHAPES, &x, &x.map(f64::exp)).0
                })
                .collect()
        };
        let (busy, calm) = (of(true), of(false));
        // Alone, it knows nothing of its mainshock.
        assert!((busy[0] - calm[0]).abs() < 0.02, "{} {}", busy[0], calm[0]);
        for n in 1..forms.len() {
            assert!(busy[n] > calm[n] + 0.3, "{n} {} {}", busy[n], calm[n]);
        }
    }

    #[test]
    fn sharp_shares_favor_a_productive_parent() {
        // Two mainshocks on either side of the middle of a cell. Only the first
        // has aftershocks, and then one strikes in that cell.
        let mut events = vec![quake(80., 0.5, 0.1, 6.5), quake(80.1, 0.5, 0.9, 6.5)];
        (0..12).for_each(|i| events.push(quake(80.5 + f64::from(i), 0.5, -0.3, 5.)));
        events.push(quake(95., 0.5, 0.5, 5.));
        let (_, book, block) = setup(events);
        let t = Theta::new(&X);
        let k = Kernels::new(&book, &t, block.parents());
        let shares = |sharp| {
            let links = Links::new(&book, &t, &k, &[&block], 6., sharp);
            let last = links.parents.last().unwrap().clone();
            let sum: f32 = last.iter().map(|p| p.1).sum();
            assert!(sum <= 1. + 1e-6);
            let of = |i| last.iter().find(|p| p.0 == i).map_or(0., |p| p.1);
            (of(0), of(1))
        };
        let (plain, sharp) = (shares(None), shares(Some([0.5, 0.7])));
        assert!((plain.0 / plain.1 - 1.).abs() < 0.2, "{plain:?}");
        assert!(sharp.0 > 2. * sharp.1, "{sharp:?}");
    }

    #[test]
    fn clans_add_up_and_stay_apart() {
        // Event 1 is surely set off by 0, 2 half by 1, and 3 stands alone.
        let links = Links {
            parents: vec![vec![], vec![(0, 1.)], vec![(1, 0.5)], vec![]],
            large: vec![vec![]; 4],
            grown: vec![vec![]; 4],
        };
        let own = [[1., 2.], [0.5, 1.], [0., 4.], [3., 5.]];
        let clan = links.clan(0, &own);
        // All of 0 and 1, and half of 2.
        assert_eq!(clan[0], [1.5, 5.]);
        assert_eq!(clan[1], [1.5, 5.]);
        // Half of that clan and half of its own.
        assert_eq!(clan[2], [0.75, 4.5]);
        assert_eq!(clan[3], own[3]);
        assert_eq!(links.above(0, &own, false)[2], [0.25, 0.5]);
        assert_eq!(links.above(0, &own, true)[2], [0.75, 1.5]);
        // Without event 0, the clan begins with 1.
        assert_eq!(links.clan(1, &own[1..])[0], [0.5, 3.]);
    }

    #[test]
    fn powers_of_zero_recover_the_simple_model() {
        let mut rng = Rng::new(8);
        for kind in 0..3 {
            let mut tally = || [(3. * rng.unit()) as f32, (2. * rng.unit()) as f32];
            let s = Source {
                due: 1.,
                own: tally(),
                kin: tally(),
                late: [tally(), tally()],
                kind,
            };
            let x: Pace = [0.3, 0.2, 0.9, 0., 0., 0., 0.4, 0., 0.];
            let [o, w] = s.own.map(f64::from);
            let want = (x[0].exp() + o) / (x[0].exp() + x[1].exp() * w);
            let got = grown(&s, SHAPES, &x, &x.map(f64::exp)).0.exp();
            assert!((got / want - 1.).abs() < 1e-12, "{got} {want}");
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
    fn plain(grid: &Grid) -> std::sync::Arc<Maps> {
        let n = grid.len();
        let flat = || vec![1. / n as f64; n];
        std::sync::Arc::new(Maps {
            quiet: [flat(), flat(), flat()],
            depth: vec![3.7; n],
            cluster: vec![0.; n],
            region: vec![0.; n],
        })
    }

    #[test]
    fn deleting_the_future_changes_no_forecast() {
        let (all, start) = tohoku();
        let grid = Grid::new(180);
        let maps = plain(&grid);
        let t = Theta::new(&X);
        let forms = every_form();
        let cells: Vec<usize> = [36., 37.5, 38.3, 40., -20.]
            .iter()
            .flat_map(|&lat| [141.5, 142.4, 143.6, -178.].map(|lon| grid.index(lat, lon)))
            .collect();
        let look = |events: Vec<crate::data::Quake>, sharp, issue: f64| -> Vec<[f64; F]> {
            let book = Book::new(&grid, events);
            let span = Span::new(start, start + 60., 1.);
            let block = Block::new(&book, maps.clone(), span, 4.75, Trait::Place);
            let k = Kernels::new(&book, &t, block.parents());
            let q = block.powers(&book, &t);
            let mut out = vec![];
            let found = sights(&book, &t, &block, &forms, sharp, issue, &cells);
            for (&cell, views) in cells.iter().zip(&found) {
                for (n, c) in views.iter().enumerate() {
                    let x = if n == 0 { &STEADY } else { &BOLD };
                    let at = (cell, issue);
                    out.push(features(&book, &grid, &k, &block, &q, c, Some(x), at));
                }
            }
            out
        };
        // The day before the mainshock, a few hours after it, and later.
        for day in [10., 11., 12., 30.] {
            let issue = start + day;
            let past: Vec<_> = all.iter().filter(|e| e.time < issue).cloned().collect();
            assert!(past.len() < all.len());
            let sharp = Some([0.5, 0.7]);
            let (a, b) = (
                look(all.clone(), sharp, issue),
                look(past.clone(), sharp, issue),
            );
            assert_eq!(a, b, "day {day}");
            let (a, b) = (look(all.clone(), None, issue), look(past, None, issue));
            assert_eq!(a, b, "day {day}");
            // Each form says something of its own near the sequence.
            if day == 30. {
                let near: Vec<f64> = a[8 * forms.len()..9 * forms.len()]
                    .iter()
                    .map(|x| x[F - 1])
                    .collect();
                for (n, v) in near.iter().enumerate().skip(1) {
                    assert!((v - near[0]).abs() > 1e-6, "{:?}", forms[n]);
                }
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
            [born as f32, (3. * rng.unit().powi(4)) as f32]
        };
        let own: Vec<[Tally; 4]> = (0..3000)
            .map(|i| [tally(i), tally(i / 2), tally(i / 3), tally(i / 5)])
            .collect();
        let of = |sources: Vec<Source>, x: &Pace| {
            Cellview {
                quiet: 0.01,
                sources,
                shapes: SHAPES,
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
                    kin: if all { v[1] } else { [0.; 2] },
                    late: if all { [v[2], v[3]] } else { [[0.; 2]; 2] },
                    kind: (i % 3) as u8,
                })
                .collect();
            let joined = merge(sources.clone());
            assert!(joined.len() < if all { 3000 } else { 1000 });
            let r = of(joined, &x) / of(sources, &x);
            assert!((r - 1.).abs() < 2e-3, "{r}");
        }
    }

    #[test]
    fn merging_keeps_the_count_in_a_real_sequence() {
        let (all, start) = tohoku();
        let grid = Grid::new(180);
        let book = Book::new(&grid, all);
        let span = Span::new(start, start + 60., 1.);
        let b = Block::new(&book, plain(&grid), span, 4.75, Trait::Place);
        let t = Theta::new(&X);
        let k = Kernels::new(&book, &t, 0..b.parents().end);
        let links = Links::new(&book, &t, &k, &[&b], 6., None);
        let q = b.powers(&book, &t);
        let natal = links.natal(&book, &b, &q);
        let forms = every_form();
        for day in [8., 11., 40.] {
            let m = Moment::new(&book, &b, &q, &links, &natal, start + day, &forms);
            for (lat, lon) in [(38.3, 142.4), (36., 141.5), (40., 145.), (35., 137.)] {
                let cell = grid.index(lat, lon);
                for (n, form) in forms.iter().enumerate() {
                    let c = view(&book, &t, &k, &b, &links, &m, (n, form), Some(6.), cell);
                    let every = Cellview {
                        sources: gathered(&book, &k, &links, &m, n, Some(6.), cell),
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
        for shapes in [SHAPES, [1., 0.3]] {
            let sources = (0..30)
                .map(|i| {
                    let mut tally = |a: f64, b: f64| -> Tally {
                        [(a * rng.unit()) as f32, (b * rng.unit()) as f32]
                    };
                    let (own, kin) = (tally(3., 2.), tally(4., 5.));
                    Source {
                        due: tally(1., 1.)[0],
                        own,
                        kin,
                        // The recent part of its own record.
                        late: [(); 2].map(|()| {
                            let part = tally(1., 1.);
                            [own[0] * part[0], own[1] * part[1]]
                        }),
                        kind: i % 3,
                    }
                })
                .collect();
            let v = Cellview {
                quiet: 0.01,
                sources,
                shapes,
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
                    assert!(close, "{shapes:?} {k} {} {n}", g[k]);
                }
            }
        }
    }
}
