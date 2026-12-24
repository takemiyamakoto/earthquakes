//! ETAS on the grid, with room for what the live model leaves out.
//!
//! The expected number of M5+ earthquakes in cell c over the h days after T is
//!
//!   mu h sum_k w_k u_k(c) + sum over i of N_i [S_i(T-t_i) - S_i(T+h-t_i)] f_i(c)
//!
//! `f_i` is the distance kernel averaged over the cell, so the fit sees the
//! numbers that are scored. Beyond the live model, triggering events may be
//! smaller than M5, productivity N_i may depend on where the event struck, the
//! decay S_i may depend on magnitude, and the background may mix four maps.
//!
//! Earthquakes below M4.8 may trigger too. The law for their productivity has
//! its own level and slope, and one recorded earthquake may stand for several
//! that were missed.
use crate::data::Quake;
use crate::gap::{Law, Loud, WHOLE};
use crate::geo::{enu, unit};
use crate::grid::Grid;
use crate::reference::{cutoff, Span, M0, MEMORY};
use curved_patches::{dot, parallel};

pub const P: usize = 19;
pub type Vector = [f64; P];
#[allow(dead_code)]
pub const NAMES: [&str; P] = [
    "ln background per day",
    "ln productivity",
    "magnitude exponent",
    "ln c days",
    "ln (p-1)",
    "ln d km",
    "distance exponent",
    "ln (q-1)",
    "decay by magnitude",
    "ln c by magnitude",
    "productivity by depth",
    "productivity by region",
    "weight of all epicenters",
    "weight of broad background",
    "productivity below M4.8",
    "magnitude exponent below M4.8",
    "productivity of small ones by local record",
    "productivity of small ones in a gap",
    "weight of small epicenters",
];
pub const START: Vector = [
    0.8, 0.2, 1.25, -5., -2., 2.3, 0.95, 0., 0., 0., 0., 0., -4., -4., 0., 0., 0., 0., -40.,
];
/// Weak normal priors: center and width.
const PRIOR: [Option<(f64, f64)>; P] = [
    None,
    None,
    None,
    Some((-4., 1.5)),
    Some((-1.6, 0.7)),
    None,
    None,
    Some((-0.5, 0.5)),
    Some((0., 0.3)),
    Some((0., 1.)),
    Some((0., 1.)),
    Some((0., 2.)),
    Some((-2., 2.)),
    Some((-2., 2.)),
    Some((0., 1.)),
    Some((0., 1.)),
    Some((0., 0.5)),
    Some((0., 0.5)),
    Some((-2., 2.)),
];
/// Earthquakes below this are the small ones. The rest are in data/.
pub const LESS: f64 = 4.75;
/// Parameters behind the weights of the second, third and fourth maps.
const MIX: [usize; 3] = [12, 13, 18];
/// What may change an earthquake's productivity: typical depth, the region's
/// past, how well small earthquakes are recorded there, and how much of the
/// record a recent large earthquake hid when it struck.
pub type Lift = [f64; 4];
/// Parameters of the live model.
pub const LIVE: std::ops::Range<usize> = 0..8;

/// One earthquake's share of one cell. `at` and `n` point to the sample
/// distances behind the cell average.
struct Slot {
    cell: u32,
    r: f32,
    at: u32,
    n: u16,
    of: u16,
}

/// Steps in the tables of distance and of time.
const NEAR: usize = 1024;
pub const LATE: usize = 768;
/// Ages are tabulated in ln(days + SOON).
const SOON: f64 = 1e-4;

/// Position of an age in the tables of time.
pub fn place(age: f64) -> f32 {
    let (a, z) = (SOON.ln(), (MEMORY + 1.).ln());
    (((age + SOON).ln() - a) / (z - a) * LATE as f64) as f32
}
/// The age at a step of the tables.
pub fn age(i: usize) -> f64 {
    let (a, z) = (SOON.ln(), (MEMORY + 1.).ln());
    (a + (z - a) * i as f64 / LATE as f64).exp() - SOON
}
/// Linear interpolation of three values at once.
#[inline]
fn between(table: &[[f32; 4]], at: f32) -> [f32; 3] {
    let i = at as usize;
    let (w, a, b) = (at - i as f32, &table[i], &table[i + 1]);
    [
        a[0] + w * (b[0] - a[0]),
        a[1] + w * (b[1] - a[1]),
        a[2] + w * (b[2] - a[2]),
    ]
}

/// Every earthquake with the geometry of the cells it can reach. Only this
/// geometry is fixed. Kernels are recomputed for each set of parameters.
pub struct Book {
    pub events: Vec<Quake>,
    pub cells: Vec<usize>,
    /// Catalogs round magnitudes, so few distinct ones exist and kernels can
    /// be tabulated for each.
    sizes: Vec<f64>,
    pub class: Vec<u16>,
    first: Vec<u32>,
    slots: Vec<Slot>,
    /// Position of each sample in the kernel table of its magnitude.
    samples: Vec<f32>,
    /// For each cell, the earthquakes that reach it, in time order, and slots.
    /// Those below M4.8 are kept apart.
    pub reach: Vec<[Vec<(u32, u32)>; 2]>,
    /// Days for which small earthquakes are remembered.
    pub fade: f64,
    /// Days before a small earthquake is reported.
    pub delay: f64,
    /// Large earthquakes that hide small ones.
    pub loud: Loud,
    /// Log of small earthquakes recorded per larger one, where and when each
    /// earthquake struck, and minus the log share recorded in a gap.
    pub record: Vec<[f32; 2]>,
    /// Totals by day of small and larger earthquakes, for the whole Earth.
    days: Vec<[f64; 2]>,
}

/// Small earthquakes per larger one: years counted nearby, distance in km,
/// and larger earthquakes' worth of the worldwide ratio of the past year.
const LOCAL: (f64, f64, f64) = (1095., 150., 15.);

impl Book {
    pub fn new(grid: &Grid, events: Vec<Quake>) -> Self {
        Self::small(grid, events, MEMORY, 0., WHOLE)
    }
    /// A book in which earthquakes below M4.8 fade and may be reported late.
    pub fn small(grid: &Grid, events: Vec<Quake>, fade: f64, delay: f64, law: Law) -> Self {
        let km = grid.km();
        let ids: Vec<usize> = (0..events.len()).collect();
        let found = parallel::map(&ids, |&i| {
            let e = &events[i];
            let far = cutoff(e.mag);
            let [east, north, _] = enu(e.lat, e.lon);
            let (mut slots, mut samples) = (vec![], vec![]);
            // Features count M4.8+ out to 200 km. Small earthquakes only trigger.
            let reach = if e.mag < LESS { far } else { far.max(200.) };
            grid.near(e.lat, e.lon, reach + km, |cell, r| {
                let at = samples.len() as u32;
                let mut k = 0;
                if r < far + km {
                    let p = unit(grid.latlon[cell][0], grid.latlon[cell][1]);
                    let (a, b) = (dot(p, east), dot(p, north));
                    let scale = r / a.hypot(b).max(1e-12);
                    k = if r < 1.5 * km {
                        6
                    } else if r < 3. * km {
                        2
                    } else {
                        1
                    };
                    let shift = |a: i32| ((f64::from(a) + 0.5) / f64::from(k) - 0.5) * km;
                    for u in 0..k {
                        for v in 0..k {
                            let r2 =
                                (a * scale + shift(u)).powi(2) + (b * scale + shift(v)).powi(2);
                            if r2 < far * far {
                                let at = (r2.sqrt() / far).sqrt() * NEAR as f64;
                                samples.push(at as f32);
                            }
                        }
                    }
                }
                slots.push(Slot {
                    cell: cell as u32,
                    r: r as f32,
                    at,
                    n: (samples.len() as u32 - at) as u16,
                    of: (k * k) as u16,
                });
            });
            (slots, samples)
        });
        let (mut first, mut slots, mut samples) = (vec![0], vec![], vec![]);
        let mut reach: Vec<[Vec<(u32, u32)>; 2]> =
            (0..grid.len()).map(|_| [vec![], vec![]]).collect();
        for (i, (s, d)) in found.into_iter().enumerate() {
            let base = samples.len() as u32;
            let small = usize::from(events[i].mag < LESS);
            for mut slot in s {
                slot.at += base;
                reach[slot.cell as usize][small].push((i as u32, slots.len() as u32));
                slots.push(slot);
            }
            samples.extend(d);
            first.push(slots.len() as u32);
        }
        let mut sizes: Vec<f64> = events.iter().map(|e| e.mag).collect();
        sizes.sort_by(f64::total_cmp);
        sizes.dedup();
        let class = |e: &Quake| sizes.partition_point(|m| *m < e.mag) as u16;
        // Magnitudes are rounded to 0.1, so M4.5 covers 4.45 and up.
        let least = sizes
            .first()
            .map_or(LESS, |m| (10. * m).round() / 10. - 0.05);
        let floor = least.min(LESS);
        let mut out = Self {
            cells: events.iter().map(|e| grid.index(e.lat, e.lon)).collect(),
            class: events.iter().map(class).collect(),
            sizes,
            loud: Loud::new(&events, floor, law),
            days: vec![],
            record: vec![[0.; 2]; events.len()],
            events,
            first,
            slots,
            samples,
            reach,
            fade,
            delay,
        };
        if floor < LESS {
            out.survey();
        }
        out
    }
    /// Work out how well small earthquakes are recorded, for each earthquake
    /// from earlier ones only.
    fn survey(&mut self) {
        let end = self.events.last().map_or(0., |e| e.time);
        let mut days = vec![[0.; 2]; end as usize + 2];
        for e in &self.events {
            days[e.time as usize + 1][usize::from(e.mag >= LESS)] += 1.;
        }
        for i in 1..days.len() {
            days[i] = [0, 1].map(|k| days[i][k] + days[i - 1][k]);
        }
        self.days = days;
        let ids: Vec<usize> = (0..self.events.len()).collect();
        self.record = parallel::map(&ids, |&i| {
            let e = &self.events[i];
            let hiding = self.loud.hiding(&e.unit, e.time, None);
            let seen = self.loud.recorded(&hiding, e.time).max(0.01);
            [self.ratio(self.cells[i], e.time) as f32, -seen.ln() as f32]
        });
    }
    /// Log of small earthquakes per larger one recorded near a cell before a
    /// time, shrunk toward the worldwide ratio of the past year.
    pub fn ratio(&self, cell: usize, time: f64) -> f64 {
        if self.days.is_empty() {
            return 0.;
        }
        // Whole days that ended before anything still to be reported.
        let at = |t: f64| self.days[(t.max(0.) as usize).min(self.days.len() - 1)];
        let (a, b) = (at(time - self.delay - 365.), at(time - self.delay));
        let world = (b[0] - a[0] + 100.) / (b[1] - a[1] + 100.);
        let (past, far, prior) = LOCAL;
        let near = |small: usize| {
            let list = &self.reach[cell][small];
            let when = |x: &(u32, u32)| self.events[x.0 as usize].time;
            let a = list.partition_point(|x| when(x) < time - past);
            let b = list.partition_point(|x| when(x) < time - self.delay);
            let close = |x: &&(u32, u32)| self.distance(x.1) < far;
            list[a..b.max(a)].iter().filter(close).count() as f64
        };
        ((near(1) + prior * world) / (near(0) + prior)).ln()
    }
    pub fn before(&self, time: f64) -> usize {
        self.events.partition_point(|e| e.time < time)
    }
    pub fn distance(&self, slot: u32) -> f64 {
        f64::from(self.slots[slot as usize].r)
    }
    pub fn cell(&self, slot: u32) -> usize {
        self.slots[slot as usize].cell as usize
    }
    pub fn slots(&self, event: usize) -> std::ops::Range<u32> {
        self.first[event]..self.first[event + 1]
    }
    fn slice(&self, cell: usize, small: usize, from: f64, to: f64) -> &[(u32, u32)] {
        let list = &self.reach[cell][small];
        let time = |x: &(u32, u32)| self.events[x.0 as usize].time;
        let a = list.partition_point(|x| time(x) < from);
        let b = list.partition_point(|x| time(x) < to);
        &list[a..b.max(a)]
    }
    /// Earthquakes that reach a cell and are known and remembered at a time.
    pub fn seen(&self, cell: usize, time: f64) -> impl Iterator<Item = &(u32, u32)> {
        let small = self.slice(cell, 1, time - self.fade, time - self.delay);
        self.slice(cell, 0, time - MEMORY, time).iter().chain(small)
    }
    /// When an earthquake is reported.
    pub fn told(&self, i: usize) -> f64 {
        let e = &self.events[i];
        e.time + if e.mag < LESS { self.delay } else { 0. }
    }
}

/// Maps fixed at the start of a window, each summing to one, and two traits of
/// each place that may change how many aftershocks an earthquake has.
#[derive(Clone)]
pub struct Maps {
    /// Alone, all, broad, and one sharpened by small earthquakes.
    pub quiet: [Vec<f64>; 4],
    pub depth: Vec<f64>,
    pub cluster: Vec<f64>,
    pub region: Vec<f64>,
}

/// Parameters in natural units.
#[derive(Clone, Copy, Debug)]
pub struct Theta {
    pub mu: f64,
    x: Vector,
    q: f64,
    pub mix: [f64; 4],
}

impl Theta {
    pub fn new(x: &Vector) -> Self {
        let [a, b, c] = MIX.map(|k| x[k].exp());
        let total = 1. + a + b + c;
        Self {
            mu: x[0].exp(),
            x: *x,
            q: x[7].exp(),
            mix: [1. / total, a / total, b / total, c / total],
        }
    }
    pub fn own(&self, m: f64, lift: Lift) -> f64 {
        let x = &self.x;
        let mut sum = x[1] + x[2] * (m - M0) + x[10] * lift[0] + x[11] * lift[1];
        if m < LESS {
            sum += x[14] + x[15] * (m - LESS) + x[16] * lift[2] + x[17] * lift[3];
        }
        sum.exp()
    }
    /// c and p - 1 for a magnitude.
    pub fn decay(&self, m: f64) -> [f64; 2] {
        [
            (self.x[3] + self.x[9] * (m - M0)).exp(),
            (self.x[4] + self.x[8] * (m - M0)).exp(),
        ]
    }
    pub fn size(&self, m: f64) -> f64 {
        (2. * self.x[5] + self.x[6] * (m - M0)).exp()
    }
    /// Share of aftershocks inside the reach, with slopes in ln size and ln q.
    fn inside(&self, m: f64) -> [f64; 3] {
        let u = cutoff(m).powi(2) / self.size(m);
        let out = (-self.q * u.ln_1p()).exp();
        [
            1. - out,
            -self.q * u / (1. + u) * out,
            self.q * u.ln_1p() * out,
        ]
    }
    pub fn quiet(&self, maps: &Maps, cell: usize) -> f64 {
        self.mu
            * (0..4)
                .map(|k| self.mix[k] * maps.quiet[k][cell])
                .sum::<f64>()
    }
}

/// Share of aftershocks still to come at age s.
pub fn left([c, p]: [f64; 2], s: f64) -> f64 {
    if s <= 0. {
        1.
    } else {
        (-p * (s / c).ln_1p()).exp()
    }
}
/// The same with slopes in ln c and ln p.
fn left_slopes([c, p]: [f64; 2], s: f64) -> [f64; 3] {
    if s <= 0. {
        return [1., 0., 0.];
    }
    let l = (s / c).ln_1p();
    let v = (-p * l).exp();
    [v, p * s / (c + s) * v, -p * l * v]
}

/// The unnormalized distance kernel for one magnitude, with slopes in
/// ln size and ln q.
fn spread(t: &Theta, m: f64) -> Vec<[f32; 4]> {
    let (size, q, far) = (t.size(m), t.q, cutoff(m));
    (0..NEAR + 2)
        .map(|i| {
            let r = far * (i as f64 / NEAR as f64).powi(2);
            let u = r * r / size;
            let l = u.ln_1p();
            let k = (-(q + 1.) * l).exp();
            [
                k as f32,
                (k * ((q + 1.) * u / (1. + u) - 1.)) as f32,
                (k * (1. - q * l)) as f32,
                0.,
            ]
        })
        .collect()
}

/// Kernel mass of an event in each of its cells, with slopes in ln size and
/// ln q.
fn kernel(book: &Book, t: &Theta, table: &[[f32; 4]], i: usize, out: &mut Vec<[f32; 3]>) {
    let e = &book.events[i];
    let slots = &book.slots[book.first[i] as usize..book.first[i + 1] as usize];
    let (from, mut total) = (out.len(), [0_f64; 3]);
    for s in slots {
        let mut v = [0_f32; 3];
        for at in &book.samples[s.at as usize..s.at as usize + s.n as usize] {
            let k = between(table, *at);
            v[0] += k[0];
            v[1] += k[1];
            v[2] += k[2];
        }
        let w = 1. / f32::from(s.of.max(1));
        let v = v.map(|x| x * w);
        for k in 0..3 {
            total[k] += f64::from(v[k]);
        }
        out.push(v);
    }
    let inside = t.inside(e.mag);
    for v in &mut out[from..] {
        let f = f64::from(v[0]) / total[0];
        let turn = |k: usize| {
            (f64::from(v[k]) / total[0] - f * total[k] / total[0]) * inside[0] + f * inside[k]
        };
        *v = [(f * inside[0]) as f32, turn(1) as f32, turn(2) as f32];
    }
}

/// Kernels for a run of events.
pub struct Kernels {
    base: u32,
    parts: Vec<[f32; 3]>,
}
impl Kernels {
    pub fn new(book: &Book, t: &Theta, range: std::ops::Range<usize>) -> Self {
        let tables: Vec<Vec<[f32; 4]>> = book.sizes.iter().map(|&m| spread(t, m)).collect();
        let chunks: Vec<usize> = range.clone().step_by(500).collect();
        let parts = parallel::map(&chunks, |&a| {
            let mut out = vec![];
            for i in a..(a + 500).min(range.end) {
                kernel(book, t, &tables[book.class[i] as usize], i, &mut out);
            }
            out
        });
        Self {
            base: book.first[range.start],
            parts: parts.into_iter().flatten().collect(),
        }
    }
    pub fn part(&self, slot: u32) -> f64 {
        f64::from(self.parts[(slot - self.base) as usize][0])
    }
}

/// One window with its maps, the traits of every earlier earthquake, and the
/// M5+ earthquakes to explain.
pub struct Block {
    pub span: Span,
    pub maps: std::sync::Arc<Maps>,
    /// Traits by event index, from `first`. None keeps an event from triggering.
    first: usize,
    lift: Vec<Option<[f32; 4]>>,
    pub smallest: f64,
    pub targets: Vec<usize>,
    /// Triggering events that reach each target's cell before its issue: the
    /// event, its slot and the table position of its age.
    pairs: Vec<Vec<(u32, u32, f32)>>,
}

pub struct Powers {
    first: usize,
    own: Vec<f64>,
    decay: Vec<[f64; 2]>,
    size: Vec<f64>,
}
impl Powers {
    /// Productivity, zero for events that may not trigger.
    pub fn own(&self, i: usize) -> f64 {
        i.checked_sub(self.first)
            .and_then(|i| self.own.get(i))
            .copied()
            .unwrap_or(0.)
    }
    pub fn decay(&self, book: &Book, i: usize) -> [f64; 2] {
        self.decay[book.class[i] as usize]
    }
    /// Aftershocks per day at an age, as a share of all to come, by
    /// magnitude: tables to read at `place(age)`.
    pub fn pulse(&self) -> Vec<Vec<f32>> {
        let one = |[c, p]: [f64; 2], s: f64| p / (c + s) * left([c, p], s);
        let ages: Vec<f64> = (0..LATE + 2).map(age).collect();
        self.decay
            .iter()
            .map(|d| ages.iter().map(|s| one(*d, *s) as f32).collect())
            .collect()
    }
    pub fn size(&self, book: &Book, i: usize) -> f64 {
        self.size[book.class[i] as usize]
    }
}

/// What the model may read about a triggering earthquake.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trait {
    /// Typical depth of past earthquakes where it struck.
    Place,
    /// Its own reported depth. The live page discards this.
    Own,
}

pub fn deep(ln: f64) -> f64 {
    (ln - 3.7) / 0.7
}

impl Block {
    pub fn new(
        book: &Book,
        maps: std::sync::Arc<Maps>,
        span: Span,
        smallest: f64,
        read: Trait,
    ) -> Self {
        let first = book.before(span.start - MEMORY);
        let last = book.before(span.end);
        let lift: Vec<Option<[f32; 4]>> = (first..last)
            .map(|i| {
                let (e, c) = (&book.events[i], book.cells[i]);
                let z = match read {
                    Trait::Place => maps.depth[c],
                    Trait::Own => (e.depth.max(0.) + 10.).ln(),
                };
                let [record, gap] = book.record[i];
                let lift = [deep(z) as f32, maps.region[c] as f32, record, gap];
                (e.mag >= smallest).then_some(lift)
            })
            .collect();
        let targets: Vec<usize> = (book.before(span.start)..last)
            .filter(|&i| book.events[i].mag >= M0)
            .collect();
        let pairs = parallel::map(&targets, |&j| {
            let issue = span.issue(book.events[j].time);
            book.seen(book.cells[j], issue)
                .filter(|(i, slot)| {
                    lift[*i as usize - first].is_some() && book.slots[*slot as usize].n > 0
                })
                .map(|&(i, slot)| (i, slot, place(issue - book.events[i as usize].time)))
                .collect()
        });
        Self {
            span,
            maps,
            first,
            lift,
            smallest,
            targets,
            pairs,
        }
    }
    pub fn lift(&self, event: usize) -> Option<Lift> {
        self.lift[event - self.first].map(|l| l.map(f64::from))
    }
    /// Productivity and decay of every event that may trigger, by event index
    /// from the first parent. Computed once, because exponentials are slow.
    pub fn powers(&self, book: &Book, t: &Theta) -> Powers {
        Powers {
            first: self.first,
            own: (self.parents())
                .map(|i| self.lift(i).map_or(0., |l| t.own(book.events[i].mag, l)))
                .collect(),
            decay: book.sizes.iter().map(|&m| t.decay(m)).collect(),
            size: book.sizes.iter().map(|&m| t.size(m)).collect(),
        }
    }
    pub fn parents(&self) -> std::ops::Range<usize> {
        self.first..self.first + self.lift.len()
    }
    /// First issue that can know an event.
    pub fn known(&self, time: f64) -> f64 {
        // An event at the very moment of an issue waits for the next one.
        let s = &self.span;
        if time < s.start {
            s.start
        } else {
            s.start + (((time - s.start) / s.days).floor() + 1.) * s.days
        }
    }
    /// Ages of an event at its first issue and at the end of its last one.
    pub fn ages(&self, book: &Book, i: usize) -> [f64; 2] {
        let (e, s) = (&book.events[i], &self.span);
        let from = self.known(book.told(i));
        let to = if e.mag < LESS {
            let n = ((e.time + book.fade - s.start) / s.days).floor() + 1.;
            (s.start + n * s.days).clamp(from, s.end.max(from))
        } else {
            s.end
        };
        [from - e.time, to - e.time]
    }
}

/// Expected aftershocks an event sends to the whole span, inside its reach.
pub fn offspring(book: &Book, t: &Theta, b: &Block, i: usize) -> f64 {
    let Some(lift) = b.lift(i) else { return 0. };
    let e = &book.events[i];
    let (d, [a, z]) = (t.decay(e.mag), b.ages(book, i));
    t.own(e.mag, lift) * t.inside(e.mag)[0] * (left(d, a) - left(d, z))
}

/// Expected count in one cell over the days after an issue.
pub fn count(book: &Book, t: &Theta, k: &Kernels, b: &Block, cell: usize, issue: f64) -> f64 {
    let mut sum = t.quiet(&b.maps, cell) * b.span.days;
    for &(i, slot) in book.seen(cell, issue) {
        let Some(lift) = b.lift(i as usize) else {
            continue;
        };
        let e = &book.events[i as usize];
        let d = t.decay(e.mag);
        let age = issue - e.time;
        sum += t.own(e.mag, lift) * (left(d, age) - left(d, age + b.span.days)) * k.part(slot);
    }
    sum
}

/// How a number w of triggered events responds to each parameter. `time` and
/// `f` hold a value and two slopes each.
#[inline]
fn respond(g: &mut Vector, m: f64, lift: Lift, own: f64, time: [f64; 3], f: [f64; 3]) -> f64 {
    let w = own * time[0] * f[0];
    let over = m - M0;
    let (c, p) = (own * time[1] * f[0], own * time[2] * f[0]);
    let (size, q) = (own * time[0] * f[1], own * time[0] * f[2]);
    g[1] += w;
    g[2] += w * over;
    g[3] += c;
    g[9] += c * over;
    g[4] += p;
    g[8] += p * over;
    g[5] += 2. * size;
    g[6] += size * over;
    g[7] += q;
    g[10] += w * lift[0];
    g[11] += w * lift[1];
    if m < LESS {
        g[14] += w;
        g[15] += w * (m - LESS);
        g[16] += w * lift[2];
        g[17] += w * lift[3];
    }
    w
}

/// Minus the log likelihood of every target, with priors, and its slopes.
pub fn cost(book: &Book, blocks: &[&Block], x: &Vector) -> (f64, Vector) {
    let t = Theta::new(x);
    let from = blocks.iter().map(|b| b.first).min().unwrap_or(0);
    let to = blocks.iter().map(|b| b.parents().end).max().unwrap_or(0);
    let k = Kernels::new(book, &t, from..to);
    // Share of aftershocks due in the h days after each age, by magnitude.
    let days = blocks.first().map_or(1., |b| b.span.days);
    let due: Vec<Vec<[f32; 4]>> = book
        .sizes
        .iter()
        .map(|&m| {
            let d = t.decay(m);
            (0..LATE + 2)
                .map(|i| {
                    let age = age(i);
                    let (u, v) = (left_slopes(d, age), left_slopes(d, age + days));
                    [
                        (u[0] - v[0]) as f32,
                        (u[1] - v[1]) as f32,
                        (u[2] - v[2]) as f32,
                        0.,
                    ]
                })
                .collect()
        })
        .collect();
    let parts = parallel::map(blocks, |b| {
        let (mut value, mut slope) = (0., [0.; P]);
        let own: Vec<f64> = b
            .parents()
            .map(|i| b.lift(i).map_or(0., |l| t.own(book.events[i].mag, l)))
            .collect();
        for (&j, pairs) in b.targets.iter().zip(&b.pairs) {
            let cell = book.cells[j];
            let u: [f64; 4] = std::array::from_fn(|k| b.maps.quiet[k][cell]);
            let mean: f64 = (0..4).map(|k| t.mix[k] * u[k]).sum();
            let quiet = t.mu * b.span.days * mean;
            let (mut rate, mut g) = (quiet, [0.; P]);
            for &(i, slot, at) in pairs {
                let i = i as usize;
                let class = book.class[i] as usize;
                let lift = b.lift[i - b.first].unwrap_or([0.; 4]).map(f64::from);
                let time = between(&due[class], at).map(f64::from);
                let f = k.parts[(slot - k.base) as usize].map(f64::from);
                let m = book.sizes[class];
                rate += respond(&mut g, m, lift, own[i - b.first], time, f);
            }
            g[0] = quiet;
            for k in 1..4 {
                g[MIX[k - 1]] = t.mu * b.span.days * t.mix[k] * (u[k] - mean);
            }
            let rate = rate.max(1e-300);
            value -= rate.ln();
            for k in 0..P {
                slope[k] -= g[k] / rate;
            }
        }
        for i in b.parents() {
            let Some(lift) = b.lift(i) else { continue };
            let e = &book.events[i];
            let d = t.decay(e.mag);
            let [a, z] = b.ages(book, i).map(|s| left_slopes(d, s));
            let time = [a[0] - z[0], a[1] - z[1], a[2] - z[2]];
            value += respond(
                &mut slope,
                e.mag,
                lift,
                own[i - b.first],
                time,
                t.inside(e.mag),
            );
        }
        (value, slope)
    });
    let days: f64 = blocks.iter().map(|b| b.span.end - b.span.start).sum();
    let (mut value, mut slope) = (t.mu * days, [0.; P]);
    slope[0] = t.mu * days;
    for (v, s) in parts {
        value += v;
        slope.iter_mut().zip(s).for_each(|(a, b)| *a += b);
    }
    for k in 0..P {
        if let Some((m, w)) = PRIOR[k] {
            value += 0.5 * ((x[k] - m) / w).powi(2);
            slope[k] += (x[k] - m) / (w * w);
        }
    }
    (value, slope)
}

/// Quasi-Newton descent over the free parameters.
pub fn descend<const N: usize>(
    f: impl Fn(&[f64; N]) -> (f64, [f64; N]),
    start: [f64; N],
    free: &[usize],
) -> ([f64; N], f64) {
    let d = free.len();
    let mask = |g: [f64; N]| -> Vec<f64> { free.iter().map(|&k| g[k]).collect() };
    let scaled = |g: &[f64]| {
        let n = g.iter().map(|v| v * v).sum::<f64>().sqrt().max(1e-9);
        let mut h = vec![0.; d * d];
        (0..d).for_each(|i| h[i * d + i] = 0.2 / n);
        h
    };
    let mut x = start;
    let (mut value, g) = f(&x);
    let mut g = mask(g);
    let (mut h, mut fresh) = (scaled(&g), true);
    for _ in 0..120 {
        let mut step: Vec<f64> = (0..d)
            .map(|i| -(0..d).map(|j| h[i * d + j] * g[j]).sum::<f64>())
            .collect();
        let most = step.iter().map(|s| s.abs()).fold(0., f64::max);
        if most > 0.7 {
            step.iter_mut().for_each(|s| *s *= 0.7 / most);
        }
        let slope: f64 = step.iter().zip(&g).map(|(a, b)| a * b).sum();
        let (mut k, mut moved) = (1., None);
        while k > 1e-5 {
            let mut y = x;
            free.iter().zip(&step).for_each(|(&i, s)| y[i] += k * s);
            let (v, w) = f(&y);
            if v.is_finite() && v < value + 1e-4 * k * slope {
                moved = Some((v, y, mask(w)));
                break;
            }
            k *= 0.35;
        }
        let Some((v, y, next)) = moved else {
            if fresh {
                break;
            }
            (h, fresh) = (scaled(&g), true);
            continue;
        };
        let s: Vec<f64> = free.iter().map(|&i| y[i] - x[i]).collect();
        let q: Vec<f64> = next.iter().zip(&g).map(|(a, b)| a - b).collect();
        let sq: f64 = s.iter().zip(&q).map(|(a, b)| a * b).sum();
        if sq > 1e-10 {
            let hq: Vec<f64> = (0..d)
                .map(|i| (0..d).map(|j| h[i * d + j] * q[j]).sum())
                .collect();
            let qhq: f64 = q.iter().zip(&hq).map(|(a, b)| a * b).sum();
            for i in 0..d {
                for j in 0..d {
                    h[i * d + j] +=
                        (1. + qhq / sq) * s[i] * s[j] / sq - (hq[i] * s[j] + s[i] * hq[j]) / sq;
                }
            }
            fresh = false;
        }
        let gain = value - v;
        (x, value, g) = (y, v, next);
        if gain < 0.01 {
            break;
        }
    }
    (x, value)
}

pub fn fit(book: &Book, blocks: &[&Block], start: Vector, free: &[usize]) -> Vector {
    descend(|x| cost(book, blocks, x), start, free).0
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::reference::tests::quake;

    pub(crate) fn plain() -> (Grid, Book, Block) {
        let grid = Grid::new(180);
        let mut events = vec![
            quake(-3600., 38., 142., 8.8),
            quake(20., 38.4, 142.3, 5.4),
            quake(99., 10., 179.95, 7.),
            quake(99.5, -88., 0., 4.8),
            quake(100.2, 10.2, -179.9, 5.1),
            quake(104., 37., 143., 5.),
            quake(105., 9.7, 179.6, 6.),
            quake(117., 10.1, 179.7, 5.3),
        ];
        events[4].depth = 300.;
        small(&grid, events, MEMORY, 0.)
    }
    /// The same with earthquakes below M4.8, some forgotten within the window.
    pub(crate) fn tiny() -> (Grid, Book, Block) {
        let events = vec![
            quake(60., 37.9, 142.2, 4.3),
            quake(88., 10.1, -179.8, 4.6),
            quake(99., 10., 179.95, 7.),
            quake(99.01, 10.1, 179.9, 4.5),
            quake(99.8, 10.2, 179.9, 4.1),
            quake(100.2, 10.2, -179.9, 5.1),
            quake(103.9, 37.1, 142.8, 4.7),
            quake(104.05, 37., 143., 5.),
            quake(104.9, 9.6, 179.7, 4.4),
            quake(105.3, 9.7, 179.6, 6.),
            quake(116.95, 10.1, 179.6, 4.2),
            quake(117., 10.1, 179.7, 5.3),
        ];
        small(&Grid::new(180), events, 14.3, 0.2)
    }
    fn small(grid: &Grid, events: Vec<Quake>, fade: f64, delay: f64) -> (Grid, Book, Block) {
        let smallest = if delay > 0. { 4.05 } else { 4.75 };
        let mut book = Book::small(grid, events, fade, delay, WHOLE);
        if delay > 0. {
            assert!(book.record.iter().any(|r| r[1] > 0.));
            for (i, r) in book.record.iter_mut().enumerate() {
                r[0] = (i as f32).sin();
            }
        }
        let n = grid.len();
        let ramp = |a: f64| -> Vec<f64> {
            let v: Vec<f64> = (0..n).map(|i| 1. + a * (i as f64 / n as f64)).collect();
            let s: f64 = v.iter().sum();
            v.iter().map(|x| x / s).collect()
        };
        let maps = Maps {
            quiet: [ramp(0.), ramp(3.), ramp(-0.9), ramp(9.)],
            depth: (0..n).map(|i| 3. + 2. * (i as f64 / n as f64)).collect(),
            cluster: vec![0.; n],
            region: (0..n).map(|i| (i as f64 / 500.).sin()).collect(),
        };
        let span = Span::new(100., 130., 1.);
        let block = Block::new(&book, maps.into(), span, smallest, Trait::Place);
        (Grid::new(180), book, block)
    }
    pub(crate) const X: Vector = [
        -1., 0.3, 1.1, -3., -1.2, 2.6, 0.8, -0.3, 0.15, 0.3, -0.4, 0.5, -1., -0.5, 0.4, -0.3, 0.2,
        0.3, -0.7,
    ];

    #[test]
    fn slopes_match_finite_differences() {
        for (_, book, block) in [plain(), tiny()] {
            let g = cost(&book, &[&block], &X).1;
            for k in 0..P {
                let at = |h: f64| {
                    let mut y = X;
                    y[k] += h;
                    cost(&book, &[&block], &y).0
                };
                let n = (at(1e-3) - at(-1e-3)) / 2e-3;
                assert!(
                    (g[k] - n).abs() < 2e-3 * (1. + n.abs()),
                    "{} {} {n}",
                    NAMES[k],
                    g[k]
                );
            }
        }
    }

    #[test]
    fn tables_match_the_exact_formulas() {
        for (_, book, block) in [plain(), tiny()] {
            exact(&book, &block);
        }
        let t = Theta::new(&X);
        for (m, size) in [(5., t.size(5.)), (8.8, t.size(8.8))] {
            let table = spread(&t, m);
            for r in [0.5, 7., 33., 90.] {
                let at = (r / cutoff(m)).sqrt() * NEAR as f64;
                let exact = (1. + r * r / size).powf(-t.q - 1.);
                assert!((f64::from(between(&table, at as f32)[0]) / exact - 1.).abs() < 1e-4);
            }
        }
    }
    fn exact(book: &Book, block: &Block) {
        let t = Theta::new(&X);
        let k = Kernels::new(book, &t, block.parents());
        // The likelihood reads tables. Here every count is exact.
        let mut value = t.mu * 30.
            + block
                .parents()
                .map(|i| offspring(book, &t, block, i))
                .sum::<f64>();
        for &j in &block.targets {
            let issue = block.span.issue(book.events[j].time);
            value -= count(book, &t, &k, block, book.cells[j], issue).ln();
        }
        for k in 0..P {
            if let Some((m, w)) = PRIOR[k] {
                value += 0.5 * ((X[k] - m) / w).powi(2);
            }
        }
        let got = cost(book, &[block], &X).0;
        assert!((got - value).abs() < 2e-3, "{got} {value}");
    }

    #[test]
    fn cells_add_up_to_the_expected_total() {
        for (grid, book, block) in [plain(), tiny()] {
            let t = Theta::new(&X);
            let k = Kernels::new(&book, &t, block.parents());
            let mut sum = 0.;
            for d in 0..30 {
                let issue = 100. + f64::from(d);
                sum += (0..grid.len())
                    .map(|c| count(&book, &t, &k, &block, c, issue))
                    .sum::<f64>();
            }
            let whole = t.mu * 30.
                + block
                    .parents()
                    .map(|i| offspring(&book, &t, &block, i))
                    .sum::<f64>();
            assert!((sum / whole - 1.).abs() < 1e-4, "{sum} {whole}");
        }
    }
}
