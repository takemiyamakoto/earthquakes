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
//! its own level and slope. Nothing is fitted here. The fits are those of
//! ../soon.
//!
//! A report counts from the moment it was listed (known.rs). At an issue T the
//! book must look as if every report listed at T or later had never existed, so
//! anything an earthquake keeps from its past is worked out for that issue.
use crate::data::Quake;
use crate::gap::{Law, Loud, WHOLE};
use crate::geo::{enu, unit};
use crate::grid::Grid;
use crate::known::Shares;
use crate::reference::{cutoff, Span, M0, MEMORY};
use curved_patches::{dot, parallel};

pub const P: usize = 19;
pub type Vector = [f64; P];
/// Earthquakes below this are the small ones. The rest are in data/.
pub const LESS: f64 = 4.75;
/// Parameters behind the weights of the second, third and fourth maps.
const MIX: [usize; 3] = [12, 13, 18];
/// What may change an earthquake's productivity: typical depth, the region's
/// past, how well small earthquakes are recorded there, and how much of the
/// record a recent large earthquake hid when it struck.
pub type Lift = [f64; 4];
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
/// Linear interpolation.
#[inline]
pub fn between(table: &[f32], at: f32) -> f32 {
    let i = at as usize;
    let (a, b) = (table[i], table[i + 1]);
    a + (at - i as f32) * (b - a)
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
    /// When each was listed.
    pub told: Vec<f64>,
    /// Large earthquakes that hide small ones.
    pub loud: Loud,
    /// Small and larger earthquakes that struck near each one in the years before
    /// it, listed or not. Empty without small ones.
    near: Vec<[u32; 2]>,
    /// Totals by day of small and larger earthquakes, for the whole Earth.
    days: Vec<[f64; 2]>,
    /// Earthquakes in each cell, in time order.
    home: Vec<Vec<u32>>,
    /// Region of each earthquake, and of each cell, in the table of shares.
    pub part: Vec<u8>,
    pub parts: Vec<u8>,
    /// Shares listed by an age, when the count of a record allows for them.
    pub shares: Option<std::sync::Arc<Shares>>,
}

/// Small earthquakes per larger one: years counted nearby, distance in km,
/// and larger earthquakes' worth of the worldwide ratio of the past year.
const LOCAL: (f64, f64, f64) = (1095., 150., 15.);

/// What had struck before an issue and was listed only then or later. Everything
/// else about the past follows from the whole record and this short list.
pub struct Unlisted {
    pub issue: f64,
    /// In time order.
    pub events: Vec<u32>,
    /// Days since 1970 on which small and larger ones struck, in order.
    days: [Vec<usize>; 2],
}

impl Book {
    pub fn new(grid: &Grid, events: Vec<Quake>, told: Vec<f64>) -> Self {
        Self::small(grid, events, told, MEMORY, WHOLE, None)
    }
    /// A book in which earthquakes below M4.8 fade, each listed at its own time.
    pub fn small(
        grid: &Grid,
        events: Vec<Quake>,
        told: Vec<f64>,
        fade: f64,
        law: Law,
        shares: Option<std::sync::Arc<Shares>>,
    ) -> Self {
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
            loud: Loud::new(&events, &told, floor, law),
            days: vec![],
            near: vec![],
            home: vec![vec![]; grid.len()],
            part: (events.iter())
                .map(|e| shares.as_ref().map_or(0, |s| s.region(e.lat, e.lon)))
                .collect(),
            parts: (grid.latlon.iter())
                .map(|p| shares.as_ref().map_or(0, |s| s.region(p[0], p[1])))
                .collect(),
            shares,
            told,
            events,
            first,
            slots,
            samples,
            reach,
            fade,
        };
        for (i, c) in out.cells.iter().enumerate() {
            out.home[*c].push(i as u32);
        }
        if floor < LESS {
            out.survey();
        }
        out
    }
    /// Count the earthquakes on record by day, and near each one before it.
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
        self.near = parallel::map(&ids, |&i| {
            [1, 0].map(|k| self.close(self.cells[i], self.events[i].time, k, f64::INFINITY))
        });
    }
    /// Earthquakes that struck near a cell in the years before a time and were
    /// listed before `until`: small ones if `small` is 1, else larger ones.
    fn close(&self, cell: usize, time: f64, small: usize, until: f64) -> u32 {
        let (past, far, _) = LOCAL;
        let list = self.slice(cell, small, time - past, time);
        let some = |x: &&(u32, u32)| self.distance(x.1) < far && self.told[x.0 as usize] < until;
        list.iter().filter(some).count() as u32
    }
    /// What an issue does not know yet.
    pub fn unlisted(&self, issue: f64) -> Unlisted {
        let late = |i: &u32| self.told[*i as usize] >= issue;
        let events: Vec<u32> = (0..self.before(issue) as u32).filter(late).collect();
        let days = [false, true].map(|large| {
            let of = events.iter().map(|i| &self.events[*i as usize]);
            let some = of.filter(|e| (e.mag >= LESS) == large);
            some.map(|e| e.time as usize).collect()
        });
        Unlisted {
            issue,
            events,
            days,
        }
    }
    /// Small earthquakes per larger one recorded worldwide in the year before a
    /// time, as far as listed. `of` holds the shares of each that should be.
    fn world(&self, time: f64, late: &Unlisted, of: [f64; 2]) -> f64 {
        // Whole days that ended before the time.
        let at = |t: f64| {
            let day = t.max(0.) as usize;
            let all = self.days[day.min(self.days.len() - 1)];
            [0, 1].map(|k| all[k] - late.days[k].partition_point(|d| *d < day) as f64)
        };
        let (a, b) = (at(time - 365.), at(time));
        ((b[0] - a[0]) / of[0] + 100.) / ((b[1] - a[1]) / of[1] + 100.)
    }
    /// Log of small earthquakes per larger one, from the counts near a place
    /// and the worldwide ratio. Where few are recorded the latter decides.
    ///
    /// A count that allows for late reports is divided by the share of them that
    /// should be listed, over the years or the year counted. How many of the small
    /// ones are M4.5 and above follows from the ratio itself.
    fn blend(&self, part: u8, time: f64, late: &Unlisted, near: [u32; 2]) -> f64 {
        let (past, _, prior) = LOCAL;
        let [small, large] = near.map(f64::from);
        let ratio = |of: [f64; 2], all: [f64; 2]| {
            let world = self.world(time, late, all);
            ((small / of[0] + prior * world) / (large / of[1] + prior)).ln()
        };
        let plain = ratio([1.; 2], [1.; 2]);
        let Some(s) = &self.shares else { return plain };
        let age = late.issue - time;
        let of = |part: Option<u8>, days: f64| {
            [true, false].map(|small| s.listed(part, small.then_some(plain), age, age + days))
        };
        ratio(of(Some(part), past), of(None, 365.))
    }
    /// The log ratio at a cell for an issue at that very time.
    pub fn ratio(&self, cell: usize, late: &Unlisted) -> f64 {
        if self.days.is_empty() {
            return 0.;
        }
        let time = late.issue;
        let near = [1, 0].map(|k| self.close(cell, time, k, time));
        self.blend(self.parts[cell], time, late, near)
    }
    /// The log ratio where and when each earthquake from `from` on struck, before
    /// `to`, as an issue knows it.
    pub fn record(&self, from: usize, to: usize, late: &Unlisted) -> Vec<f32> {
        if self.days.is_empty() {
            return vec![0.; to - from];
        }
        // Few reports are missing, so take them from the counts of all.
        let mut near = self.near[from..to].to_vec();
        let (past, far, _) = LOCAL;
        for &u in &late.events {
            let e = &self.events[u as usize];
            let kind = usize::from(e.mag >= LESS);
            for s in self.slots(u as usize) {
                if self.distance(s) >= far {
                    continue;
                }
                let list = &self.home[self.cell(s)];
                let time = |i: &u32| self.events[*i as usize].time;
                let after = list.partition_point(|i| time(i) <= e.time);
                for i in &list[after..] {
                    let at = *i as usize;
                    if at >= to || e.time < time(i) - past {
                        break;
                    }
                    if at >= from {
                        near[at - from][kind] -= 1;
                    }
                }
            }
        }
        let one = |(i, near): (usize, &[u32; 2])| {
            let i = from + i;
            self.blend(self.part[i], self.events[i].time, late, *near) as f32
        };
        near.iter().enumerate().map(one).collect()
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
    /// Earthquakes that struck before a time, reach a cell and are remembered.
    pub fn struck(&self, cell: usize, time: f64) -> impl Iterator<Item = &(u32, u32)> {
        let small = self.slice(cell, 1, time - self.fade, time);
        self.slice(cell, 0, time - MEMORY, time).iter().chain(small)
    }
    /// Those of them that an issue knows.
    pub fn seen(&self, cell: usize, issue: f64) -> impl Iterator<Item = &(u32, u32)> {
        let known = move |x: &&(u32, u32)| self.told[x.0 as usize] < issue;
        self.struck(cell, issue).filter(known)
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
    /// Share of aftershocks inside the reach.
    fn inside(&self, m: f64) -> f64 {
        let u = cutoff(m).powi(2) / self.size(m);
        1. - (-self.q * u.ln_1p()).exp()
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
/// The unnormalized distance kernel for one magnitude.
fn spread(t: &Theta, m: f64) -> Vec<f32> {
    let (size, q, far) = (t.size(m), t.q, cutoff(m));
    (0..NEAR + 2)
        .map(|i| {
            let r = far * (i as f64 / NEAR as f64).powi(2);
            let l = (r * r / size).ln_1p();
            (-(q + 1.) * l).exp() as f32
        })
        .collect()
}

/// Kernel mass of an event in each of its cells.
fn kernel(book: &Book, t: &Theta, table: &[f32], i: usize, out: &mut Vec<f32>) {
    let e = &book.events[i];
    let slots = &book.slots[book.first[i] as usize..book.first[i + 1] as usize];
    let (from, mut total) = (out.len(), 0_f64);
    for s in slots {
        let mut v = 0_f32;
        for at in &book.samples[s.at as usize..s.at as usize + s.n as usize] {
            v += between(table, *at);
        }
        let v = v * (1. / f32::from(s.of.max(1)));
        total += f64::from(v);
        out.push(v);
    }
    let inside = t.inside(e.mag);
    for v in &mut out[from..] {
        *v = (f64::from(*v) / total * inside) as f32;
    }
}

/// Kernels for a run of events.
pub struct Kernels {
    base: u32,
    parts: Vec<f32>,
}
impl Kernels {
    pub fn new(book: &Book, t: &Theta, range: std::ops::Range<usize>) -> Self {
        let tables: Vec<Vec<f32>> = book.sizes.iter().map(|&m| spread(t, m)).collect();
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
        f64::from(self.parts[(slot - self.base) as usize])
    }
}

/// One window with its maps and the traits of every earlier earthquake.
pub struct Block {
    pub span: Span,
    pub maps: std::sync::Arc<Maps>,
    /// Traits by event index, from `first`. None keeps an event from triggering.
    first: usize,
    lift: Vec<Option<[f32; 4]>>,
    pub smallest: f64,
}

#[derive(Clone)]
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

pub fn deep(ln: f64) -> f64 {
    (ln - 3.7) / 0.7
}

impl Block {
    pub fn new(book: &Book, maps: std::sync::Arc<Maps>, span: Span, smallest: f64) -> Self {
        let first = book.before(span.start - MEMORY);
        let last = book.before(span.end);
        // The design gives the local record and gaps no part in productivity.
        let lift = (first..last)
            .map(|i| {
                let (e, c) = (&book.events[i], book.cells[i]);
                let lift = [deep(maps.depth[c]) as f32, maps.region[c] as f32, 0., 0.];
                (e.mag >= smallest).then_some(lift)
            })
            .collect();
        Self {
            span,
            maps,
            first,
            lift,
            smallest,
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
