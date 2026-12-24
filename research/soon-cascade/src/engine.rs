//! ETAS on the grid, with room for what the live model leaves out.
//!
//! The expected number of M5+ earthquakes in cell c over the h days after T is
//!
//!   mu h sum_k w_k u_k(c) + sum over i of N_i [S_i(T-t_i) - S_i(T+h-t_i)] f_i(c)
//!
//! `f_i` is the distance kernel averaged over the cell, so the fit sees the
//! numbers that are scored. Beyond the live model, triggering events may be
//! smaller than M5, productivity N_i may depend on where the event struck, the
//! decay S_i may depend on magnitude, and the background may mix three maps.
use crate::cascade::{node, Cascade, Sizes, NODES};
use crate::data::Quake;
use crate::geo::{enu, unit};
use crate::grid::Grid;
use crate::reference::{cutoff, Span, M0, MEMORY};
use curved_patches::{dot, parallel};

pub const P: usize = 14;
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
];
pub const START: Vector = [
    0.8, 0.2, 1.25, -5., -2., 2.3, 0.95, 0., 0., 0., 0., 0., -4., -4.,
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
];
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
pub const SOON: f64 = 1e-4;

/// Position of an age in the tables of time.
fn place(age: f64) -> f32 {
    position(age, MEMORY + 1.)
}
/// The same in a table that ends at an age `top`.
pub fn position(age: f64, top: f64) -> f32 {
    let (a, z) = (SOON.ln(), top.ln());
    (((age + SOON).ln() - a) / (z - a) * LATE as f64) as f32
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
    pub sizes: Vec<f64>,
    pub class: Vec<u16>,
    first: Vec<u32>,
    slots: Vec<Slot>,
    /// Position of each sample in the kernel table of its magnitude.
    samples: Vec<f32>,
    /// For each cell, the earthquakes that reach it, in time order, and slots.
    pub reach: Vec<Vec<(u32, u32)>>,
}

impl Book {
    pub fn new(grid: &Grid, events: Vec<Quake>) -> Self {
        let km = grid.km();
        let ids: Vec<usize> = (0..events.len()).collect();
        let found = parallel::map(&ids, |&i| {
            let e = &events[i];
            let far = cutoff(e.mag);
            let [east, north, _] = enu(e.lat, e.lon);
            let (mut slots, mut samples) = (vec![], vec![]);
            grid.near(e.lat, e.lon, far.max(200.) + km, |cell, r| {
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
        let mut reach: Vec<Vec<(u32, u32)>> = (0..grid.len()).map(|_| vec![]).collect();
        for (i, (s, d)) in found.into_iter().enumerate() {
            let base = samples.len() as u32;
            for mut slot in s {
                slot.at += base;
                reach[slot.cell as usize].push((i as u32, slots.len() as u32));
                slots.push(slot);
            }
            samples.extend(d);
            first.push(slots.len() as u32);
        }
        let mut sizes: Vec<f64> = events.iter().map(|e| e.mag).collect();
        sizes.sort_by(f64::total_cmp);
        sizes.dedup();
        let class = |e: &Quake| sizes.partition_point(|m| *m < e.mag) as u16;
        Self {
            cells: events.iter().map(|e| grid.index(e.lat, e.lon)).collect(),
            class: events.iter().map(class).collect(),
            sizes,
            events,
            first,
            slots,
            samples,
            reach,
        }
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
    /// Earthquakes that reach a cell and struck in [from, to).
    pub fn seen(&self, cell: usize, from: f64, to: f64) -> &[(u32, u32)] {
        let list = &self.reach[cell];
        let time = |x: &(u32, u32)| self.events[x.0 as usize].time;
        let a = list.partition_point(|x| time(x) < from);
        let b = list.partition_point(|x| time(x) < to);
        &list[a..b.max(a)]
    }
}

/// Maps fixed at the start of a window, each summing to one, and two traits of
/// each place that may change how many aftershocks an earthquake has.
pub struct Maps {
    pub quiet: [Vec<f64>; 3],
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
    pub mix: [f64; 3],
}

impl Theta {
    pub fn new(x: &Vector) -> Self {
        let (a, b) = (x[12].exp(), x[13].exp());
        let total = 1. + a + b;
        Self {
            mu: x[0].exp(),
            x: *x,
            q: x[7].exp(),
            mix: [1. / total, a / total, b / total],
        }
    }
    pub fn own(&self, m: f64, lift: [f64; 2]) -> f64 {
        (self.x[1] + self.x[2] * (m - M0) + self.x[10] * lift[0] + self.x[11] * lift[1]).exp()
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
    /// Slope of ln productivity in the typical depth of the place.
    pub fn lean(&self) -> f64 {
        self.x[10]
    }
    /// Share of aftershocks inside the reach, with slopes in ln size and ln q.
    pub fn inside(&self, m: f64) -> [f64; 3] {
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
            * (0..3)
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
pub fn left_slopes([c, p]: [f64; 2], s: f64) -> [f64; 3] {
    if s <= 0. {
        return [1., 0., 0.];
    }
    let l = (s / c).ln_1p();
    let v = (-p * l).exp();
    [v, p * s / (c + s) * v, -p * l * v]
}

/// The unnormalized distance kernel out to `far`, with slopes in ln size and
/// ln q.
fn spread(size: f64, q: f64, far: f64) -> Vec<[f32; 4]> {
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
/// ln q. The masses add up to `inside`.
fn kernel(book: &Book, inside: [f64; 3], table: &[[f32; 4]], i: usize, out: &mut Vec<[f32; 3]>) {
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
    /// The same for later generations, whose slopes are in ln of their own
    /// size and ln q.
    wide: Vec<[f32; 3]>,
}
impl Kernels {
    pub fn new(
        book: &Book,
        t: &Theta,
        range: std::ops::Range<usize>,
        more: Option<&Cascade>,
    ) -> Self {
        let chunks: Vec<usize> = range.clone().step_by(500).collect();
        let all = |size: &dyn Fn(usize) -> f64, inside: &dyn Fn(f64) -> [f64; 3]| {
            let sizes = book.sizes.iter().enumerate();
            let tables: Vec<([f64; 3], Vec<[f32; 4]>)> = sizes
                .map(|(k, &m)| (inside(m), spread(size(k), t.q, cutoff(m))))
                .collect();
            let parts = parallel::map(&chunks, |&a| {
                let mut out = vec![];
                for i in a..(a + 500).min(range.end) {
                    let (inside, table) = &tables[book.class[i] as usize];
                    kernel(book, *inside, table, i, &mut out);
                }
                out
            });
            parts.into_iter().flatten().collect()
        };
        Self {
            base: book.first[range.start],
            parts: all(&|k| t.size(book.sizes[k]), &|m| t.inside(m)),
            wide: more.map_or(vec![], |more| {
                let inside = |m| {
                    let v = t.inside(m);
                    [v[0], 0., v[2]]
                };
                all(&|k| more.wide[k].size, &inside)
            }),
        }
    }
    pub fn part(&self, slot: u32) -> f64 {
        f64::from(self.parts[(slot - self.base) as usize][0])
    }
    /// Shares of a cell in an event's direct aftershocks and in later
    /// generations.
    pub fn both(&self, slot: u32) -> [f64; 2] {
        let i = (slot - self.base) as usize;
        [
            f64::from(self.parts[i][0]),
            self.wide.get(i).map_or(0., |v| f64::from(v[0])),
        ]
    }
}

/// One window with its maps, the traits of every earlier earthquake, and the
/// M5+ earthquakes to explain.
pub struct Block {
    pub span: Span,
    pub maps: std::sync::Arc<Maps>,
    /// Traits by event index, from `first`. None keeps an event from triggering.
    first: usize,
    lift: Vec<Option<[f32; 2]>>,
    pub targets: Vec<usize>,
    /// Triggering events that reach each target's cell before its issue: the
    /// event, its slot and the table position of its age.
    pairs: Vec<Vec<(u32, u32, f32)>>,
    /// Place of each event's lift in the tables of a cascade, by event index
    /// from `first`, and the share of each background map at each lift.
    nodes: Vec<u8>,
    calm: [Vec<f64>; 3],
}

pub struct Powers {
    first: usize,
    own: Vec<f64>,
    decay: Vec<[f64; 2]>,
    size: Vec<f64>,
    /// Set when forecasts count aftershocks of what strikes in the window.
    pub more: Option<std::sync::Arc<Cascade>>,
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
        let lift: Vec<Option<[f32; 2]>> = (first..last)
            .map(|i| {
                let (e, c) = (&book.events[i], book.cells[i]);
                let z = match read {
                    Trait::Place => maps.depth[c],
                    Trait::Own => (e.depth.max(0.) + 10.).ln(),
                };
                (e.mag >= smallest).then_some([deep(z) as f32, maps.region[c] as f32])
            })
            .collect();
        let targets: Vec<usize> = (book.before(span.start)..last)
            .filter(|&i| book.events[i].mag >= M0)
            .collect();
        let pairs = parallel::map(&targets, |&j| {
            let issue = span.issue(book.events[j].time);
            book.seen(book.cells[j], issue - MEMORY, issue)
                .iter()
                .filter(|(i, slot)| {
                    lift[*i as usize - first].is_some() && book.slots[*slot as usize].n > 0
                })
                .map(|&(i, slot)| (i, slot, place(issue - book.events[i as usize].time)))
                .collect()
        });
        let nodes = lift
            .iter()
            .map(|l| l.map_or(0, |l| node(f64::from(l[0])) as u8))
            .collect();
        let calm = maps.quiet.each_ref().map(|map| {
            let mut sums = vec![0.; NODES];
            for (v, z) in map.iter().zip(&maps.depth) {
                sums[node(deep(*z))] += v;
            }
            sums
        });
        Self {
            span,
            maps,
            first,
            lift,
            targets,
            pairs,
            nodes,
            calm,
        }
    }
    /// Place of an event's lift in the tables of a cascade.
    pub fn node(&self, event: usize) -> usize {
        self.nodes[event - self.first] as usize
    }
    /// Expected background in a cell over one window, with what it triggers.
    pub fn quiet(&self, t: &Theta, cell: usize, more: Option<&Cascade>) -> f64 {
        let days = more.map_or(self.span.days, |m| {
            m.quiet(node(deep(self.maps.depth[cell])))[0]
        });
        t.quiet(&self.maps, cell) * days
    }
    /// Aftershocks due in the window that opens at an age, for each one an
    /// event has ever: direct ones, then later generations.
    pub fn due(&self, event: usize, d: [f64; 2], age: f64, more: Option<&Cascade>) -> [f64; 2] {
        [
            left(d, age) - left(d, age + self.span.days),
            more.map_or(0., |m| m.due_at(self.node(event), age)),
        ]
    }
    pub fn lift(&self, event: usize) -> Option<[f64; 2]> {
        self.lift[event - self.first].map(|l| l.map(f64::from))
    }
    /// Productivity and decay of every event that may trigger, by event index
    /// from the first parent. Computed once, because exponentials are slow.
    pub fn powers(&self, book: &Book, t: &Theta, more: Option<std::sync::Arc<Cascade>>) -> Powers {
        Powers {
            more,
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
}

/// Direct aftershocks with their share of a cell, plus later generations with
/// theirs.
#[inline]
pub fn times(due: [f64; 2], part: [f64; 2]) -> f64 {
    due[0] * part[0] + due[1] * part[1]
}

/// Expected aftershocks an event sends to the whole span, inside its reach.
pub fn offspring(book: &Book, t: &Theta, b: &Block, i: usize, more: Option<&Cascade>) -> f64 {
    let Some(lift) = b.lift(i) else { return 0. };
    let e = &book.events[i];
    let d = t.decay(e.mag);
    let (from, to) = (b.known(e.time) - e.time, b.span.end - e.time);
    let rest = more.map_or(0., |m| m.rest(b.node(i), from, to)[0]);
    t.own(e.mag, lift) * t.inside(e.mag)[0] * (left(d, from) - left(d, to) + rest)
}

/// Expected count in one cell over the days after an issue.
pub fn count(
    book: &Book,
    t: &Theta,
    k: &Kernels,
    b: &Block,
    (cell, issue): (usize, f64),
    more: Option<&Cascade>,
) -> f64 {
    let mut sum = b.quiet(t, cell, more);
    for &(i, slot) in book.seen(cell, issue - MEMORY, issue) {
        let Some(lift) = b.lift(i as usize) else {
            continue;
        };
        let e = &book.events[i as usize];
        let d = t.decay(e.mag);
        let age = issue - e.time;
        sum += t.own(e.mag, lift) * times(b.due(i as usize, d, age, more), k.both(slot));
    }
    sum
}

/// How a number w of triggered events responds to each parameter. `time` and
/// `f` hold a value and two slopes each.
#[inline]
fn respond(
    g: &mut Vector,
    over: f64,
    lift: [f64; 2],
    own: f64,
    time: [f64; 3],
    f: [f64; 3],
) -> f64 {
    let w = own * time[0] * f[0];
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
    w
}

/// Minus the log likelihood of every target, with priors, and its slopes.
/// With `sizes`, expected counts include the aftershocks of earthquakes that
/// strike inside each window.
pub fn cost(book: &Book, blocks: &[&Block], x: &Vector, sizes: Option<&Sizes>) -> (f64, Vector) {
    let t = Theta::new(x);
    let from = blocks.iter().map(|b| b.first).min().unwrap_or(0);
    let to = blocks.iter().map(|b| b.parents().end).max().unwrap_or(0);
    let days = blocks.first().map_or(1., |b| b.span.days);
    let more = sizes.map(|s| Cascade::new(book, &t, s, days));
    let more = more.as_ref();
    let k = Kernels::new(book, &t, from..to, more);
    let inside: Vec<[f64; 3]> = book.sizes.iter().map(|&m| t.inside(m)).collect();
    // Share of aftershocks due in the h days after each age, by magnitude.
    let (a, z) = (SOON.ln(), (MEMORY + 1.).ln());
    let due: Vec<Vec<[f32; 4]>> = book
        .sizes
        .iter()
        .map(|&m| {
            let d = t.decay(m);
            (0..LATE + 2)
                .map(|i| {
                    let age = (a + (z - a) * i as f64 / LATE as f64).exp() - SOON;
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
            let u: [f64; 3] = std::array::from_fn(|k| b.maps.quiet[k][cell]);
            let mean: f64 = (0..3).map(|k| t.mix[k] * u[k]).sum();
            // Days of background, with slopes in ln c, ln p and ln n.
            let at = node(deep(b.maps.depth[cell]));
            let span = more.map_or([days, 0., 0., 0.], |m| m.quiet(at));
            let quiet = t.mu * span[0] * mean;
            let (mut rate, mut g) = (quiet, [0.; P]);
            // Slopes in ln n, plain and weighted by lift, and in what the
            // spread of descendants shares.
            let (mut branch, mut wider) = ([0.; 2], 0.);
            if let Some(m) = more {
                g[3] = t.mu * mean * span[1];
                g[4] = t.mu * mean * span[2];
                let n = t.mu * mean * span[3];
                branch = [n, n * m.lift(at)];
            }
            for &(i, slot, at) in pairs {
                let i = i as usize;
                let class = book.class[i] as usize;
                let lift = b.lift[i - b.first].unwrap_or([0.; 2]).map(f64::from);
                let time = between(&due[class], at).map(f64::from);
                let own = own[i - b.first];
                let f = k.parts[(slot - k.base) as usize].map(f64::from);
                let over = book.sizes[class] - M0;
                rate += respond(&mut g, over, lift, own, time, f);
                if let Some(m) = more {
                    let node = b.nodes[i - b.first] as usize;
                    let [e, c, p, n] = m.due(node, at);
                    let f = k.wide[(slot - k.base) as usize].map(f64::from);
                    let (wide, inside) = (m.wide[class], inside[class]);
                    // The kernel turns with the event's own size through its
                    // spread and through the share inside the reach.
                    let turn = 0.5 * f[1] * wide.own + f[0] * inside[1] / inside[0];
                    rate += respond(&mut g, over, lift, own, [e, c, p], [f[0], turn, f[2]]);
                    wider += own * e * f[1] * wide.shared;
                    branch[0] += own * n * f[0];
                    branch[1] += own * n * f[0] * m.lift(node);
                }
            }
            if let Some(m) = more {
                m.pass(&mut g, branch);
                (0..P).for_each(|k| g[k] += wider * m.shared[k]);
            }
            g[0] = quiet;
            for k in 1..3 {
                g[11 + k] = t.mu * span[0] * t.mix[k] * (u[k] - mean);
            }
            let rate = rate.max(1e-300);
            value -= rate.ln();
            for k in 0..P {
                slope[k] -= g[k] / rate;
            }
        }
        // Everything expected over the whole span: background, then offspring.
        let mut branch = [0.; 2];
        let quiet: [f64; 3] = std::array::from_fn(|k| {
            let rate = t.mu * t.mix[k];
            let Some(m) = more else {
                return rate * (b.span.end - b.span.start);
            };
            let rate = rate * ((b.span.end - b.span.start) / days).round();
            let mut sum = 0.;
            for (at, share) in b.calm[k].iter().enumerate().filter(|v| *v.1 > 0.) {
                let v = m.quiet(at).map(|v| rate * share * v);
                sum += v[0];
                slope[3] += v[1];
                slope[4] += v[2];
                branch[0] += v[3];
                branch[1] += v[3] * m.lift(at);
            }
            sum
        });
        let all: f64 = quiet.iter().sum();
        value += all;
        slope[0] += all;
        for k in 1..3 {
            slope[11 + k] += quiet[k] - t.mix[k] * all;
        }
        for i in b.parents() {
            let Some(lift) = b.lift(i) else { continue };
            let e = &book.events[i];
            let d = t.decay(e.mag);
            let (from, to) = (b.known(e.time) - e.time, b.span.end - e.time);
            let (a, z) = (left_slopes(d, from), left_slopes(d, to));
            let mut time = [a[0] - z[0], a[1] - z[1], a[2] - z[2]];
            if let Some(m) = more {
                let v = m.rest(b.node(i), from, to);
                (0..3).for_each(|k| time[k] += v[k]);
                let n = own[i - b.first] * v[3] * t.inside(e.mag)[0];
                branch[0] += n;
                branch[1] += n * m.lift(b.node(i));
            }
            value += respond(
                &mut slope,
                e.mag - M0,
                lift,
                own[i - b.first],
                time,
                t.inside(e.mag),
            );
        }
        if let Some(m) = more {
            m.pass(&mut slope, branch);
        }
        (value, slope)
    });
    let (mut value, mut slope) = (0., [0.; P]);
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

pub fn fit(
    book: &Book,
    blocks: &[&Block],
    start: Vector,
    free: &[usize],
    sizes: Option<&Sizes>,
) -> Vector {
    descend(|x| cost(book, blocks, x, sizes), start, free).0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reference::tests::quake;

    fn small() -> (Grid, Book, Block) {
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
        let book = Book::new(&grid, events);
        let n = grid.len();
        let ramp = |a: f64| -> Vec<f64> {
            let v: Vec<f64> = (0..n).map(|i| 1. + a * (i as f64 / n as f64)).collect();
            let s: f64 = v.iter().sum();
            v.iter().map(|x| x / s).collect()
        };
        let maps = Maps {
            quiet: [ramp(0.), ramp(3.), ramp(-0.9)],
            depth: (0..n).map(|i| 3. + 2. * (i as f64 / n as f64)).collect(),
            cluster: vec![0.; n],
            region: (0..n).map(|i| (i as f64 / 500.).sin()).collect(),
        };
        let span = Span::new(100., 130., 1.);
        let block = Block::new(&book, maps.into(), span, 4.75, Trait::Place);
        (grid, book, block)
    }
    const X: Vector = [
        -1., 0.3, 1.1, -3., -1.2, 2.6, 0.8, -0.3, 0.15, 0.3, -0.4, 0.5, -1., -0.5,
    ];

    /// A cascade needs one decay law for every magnitude, and few large
    /// earthquakes or a low productivity to stay finite.
    const Y: Vector = [
        -1., -2.5, 0.9, -3., -1.2, 2.6, 0.8, -0.3, 0., 0., -0.4, 0.5, -1., -0.5,
    ];

    /// The direct count, then whole cascades without spread and with it.
    fn ways(book: &Book) -> [(Vector, Option<Sizes>); 3] {
        let whole = |spread| (Y, Some(Sizes::new(book, 100., 4.75, spread)));
        [(X, None), whole(false), whole(true)]
    }

    #[test]
    fn slopes_match_finite_differences() {
        let (_, book, block) = small();
        for (x, sizes) in ways(&book) {
            let cost = |x: &Vector| cost(&book, &[&block], x, sizes.as_ref());
            let g = cost(&x).1;
            for k in (0..P).filter(|k| sizes.is_none() || ![8, 9].contains(k)) {
                let at = |h: f64| {
                    let mut y = x;
                    y[k] += h;
                    cost(&y).0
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
        let (_, book, block) = small();
        for (x, sizes) in ways(&book) {
            let t = Theta::new(&x);
            let more = sizes
                .as_ref()
                .map(|s| Cascade::new(&book, &t, s, block.span.days));
            let more = more.as_ref();
            let k = Kernels::new(&book, &t, block.parents(), more);
            // The likelihood reads tables. Here every direct count is exact.
            let mut value = (0..block.maps.depth.len())
                .map(|c| 30. * block.quiet(&t, c, more))
                .sum::<f64>()
                + block
                    .parents()
                    .map(|i| offspring(&book, &t, &block, i, more))
                    .sum::<f64>();
            for &j in &block.targets {
                let issue = block.span.issue(book.events[j].time);
                value -= count(&book, &t, &k, &block, (book.cells[j], issue), more).ln();
            }
            for k in 0..P {
                if let Some((m, w)) = PRIOR[k] {
                    value += 0.5 * ((x[k] - m) / w).powi(2);
                }
            }
            let got = cost(&book, &[&block], &x, sizes.as_ref()).0;
            assert!((got - value).abs() < 2e-3, "{got} {value}");
        }
        let t = Theta::new(&X);
        for (m, size) in [(5., t.size(5.)), (8.8, t.size(8.8))] {
            let table = spread(size, t.q, cutoff(m));
            for r in [0.5, 7., 33., 90.] {
                let at = (r / cutoff(m)).sqrt() * NEAR as f64;
                let exact = (1. + r * r / size).powf(-t.q - 1.);
                assert!((f64::from(between(&table, at as f32)[0]) / exact - 1.).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn cells_add_up_to_the_expected_total() {
        let (grid, book, block) = small();
        for (x, sizes) in ways(&book) {
            let t = Theta::new(&x);
            let more = sizes.map(|s| Cascade::new(&book, &t, &s, block.span.days));
            let more = more.as_ref();
            let k = Kernels::new(&book, &t, block.parents(), more);
            let mut sum = 0.;
            for d in 0..30 {
                let issue = 100. + f64::from(d);
                sum += (0..grid.len())
                    .map(|c| count(&book, &t, &k, &block, (c, issue), more))
                    .sum::<f64>();
            }
            let quiet = match more {
                None => t.mu * 30.,
                Some(_) => (0..grid.len())
                    .map(|c| 30. * block.quiet(&t, c, more))
                    .sum(),
            };
            let whole = quiet
                + block
                    .parents()
                    .map(|i| offspring(&book, &t, &block, i, more))
                    .sum::<f64>();
            assert!((sum / whole - 1.).abs() < 1e-4, "{sum} {whole}");
        }
    }

    #[test]
    fn a_cascade_adds_nothing_when_nothing_triggers() {
        let (_, book, block) = small();
        let sizes = Sizes::new(&book, 120., 4.75, false);
        let at = |ln: f64| {
            let mut x = Y;
            x[1] = ln;
            let t = Theta::new(&x);
            let more = Cascade::new(&book, &t, &sizes, 1.);
            let one = |more: Option<&Cascade>| offspring(&book, &t, &block, 1, more);
            (more.branch, one(Some(&more)) / one(None))
        };
        assert!((at(-9.).1 - 1.).abs() < 1e-3);
        let (n, ratio) = at(-2.5);
        assert!(
            n > 0.1 && ratio > 1.05 && ratio < 1. / (1. - n),
            "{n} {ratio}"
        );
    }
}
