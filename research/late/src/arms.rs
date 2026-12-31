//! The arms of the plan at the cells of ../soon, from physics through forests to
//! the level.
//!
//! An arm is the average of the two halves of the design in docs/soon.md, each
//! with sixteen forests, and one level correction. `Large` has the one part and
//! the four forests of docs/next.md. Seeds, windows, cells and fits are theirs. The
//! arms differ in what they read and in what is trained:
//!
//! - `Complete`: the counts that ../soon kept.
//! - `Large`, `Unchanged`: the published pace and forests on what was listed.
//! - `Aware`: the same with offspring still to be listed taken out of those due.
//! - `Retrained`: aware, with the pace and forests trained on such records.
//! - `Informed`: retrained, with forests that also read how much is still due.
use crate::data::Result;
use crate::engine::{Block, Book};
use crate::fold::Row;
use crate::learn::{F, KEPT, OLD};
use crate::level::{correct, Waiting};
use crate::trees::Grove;
use crate::trial::{
    first_year, needed, numbers, places, rows, stored, Seen, Setup, Sight, Spot, Variant, HALVES,
    LEAN, LEVEL, TESTED, TRAINED,
};
use curved_patches::parallel;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Arm {
    Complete,
    Large,
    Unchanged,
    Aware,
    Retrained,
    Informed,
}
pub const ARMS: [Arm; 6] = [
    Arm::Complete,
    Arm::Large,
    Arm::Unchanged,
    Arm::Aware,
    Arm::Retrained,
    Arm::Informed,
];
impl Arm {
    pub fn name(self) -> String {
        format!("{self:?}").to_lowercase()
    }
    pub fn aware(self) -> bool {
        self >= Arm::Aware
    }
    fn taught(self) -> bool {
        self >= Arm::Retrained
    }
    /// Names kept files. Training once took what each forecast expected in full, even
    /// where reports were still to come.
    fn label(self) -> String {
        self.name() + if self.taught() { " by share" } else { "" }
    }
    fn columns(self) -> usize {
        match self {
            Arm::Large => OLD,
            Arm::Informed => F,
            _ => KEPT,
        }
    }
    fn parts(self) -> &'static [Variant] {
        match self {
            Arm::Large => std::slice::from_ref(&LEAN),
            _ => &HALVES,
        }
    }
    fn sets(self) -> u64 {
        if self == Arm::Large {
            1
        } else {
            4
        }
    }
}

/// Counts for the spots of each window from 2000, then for its new cells.
pub type Counts = Vec<Vec<f64>>;

/// Everything the arms are scored with.
pub struct Bench {
    pub set: Setup,
    pub days: f64,
    pub spots: Vec<Vec<Spot>>,
    /// Sixty new cells for each earthquake in each window from 2000.
    pub cells: Vec<Vec<Spot>>,
}

/// A part of an arm at every cell: counts before and after its forests, whose
/// sets are summed.
pub struct Part {
    pub physics: Counts,
    pub sum: Counts,
}

type Looked = Vec<(f64, Vec<f64>)>;
/// An arm, a window and a set of four forests.
type Which = (Arm, usize, u64);

impl Bench {
    pub fn new(set: Setup, days: f64, until: i64) -> Self {
        let spots = set.spots(days, until);
        assert_eq!(spots.len(), set.starts.len());
        let cells = (TESTED..spots.len()).map(|b| {
            let name = format!("60 from old, cells-{days}-{}", first_year(b));
            let drawn: Vec<(usize, f64, f64)> = needed(&name);
            let spot = |&(cell, issue, mass): &(usize, f64, f64)| Spot {
                cell,
                issue,
                mass,
                event: None,
                told: 0.,
            };
            drawn.iter().map(spot).collect()
        });
        Self {
            cells: cells.collect(),
            set,
            days,
            spots,
        }
    }
    /// Names what depends on the listing and, for arms that use them, the shares.
    fn tag(&self, arm: Arm) -> String {
        let shares = self.set.given.shares.as_ref().filter(|_| arm.aware());
        let shares = shares.map_or(String::new(), |s| format!(" {}", s.tag));
        format!("{}{shares}", self.set.given.tag())
    }
    pub fn book(&self, arm: Arm, v: &Variant) -> Option<Book> {
        let shares = self.set.given.shares.clone().filter(|_| arm.aware());
        self.set.merged(v, shares)
    }
    /// What the physics of one part sees at the spots of window `b`, and at its new
    /// cells if they are scored.
    pub fn look(
        &self,
        arm: Arm,
        v: &Variant,
        (book, blocks): (&Book, &[Block]),
        b: usize,
        far: bool,
    ) -> (Seen, Looked) {
        let (x, known) = Seen::exact(v.name, self.days, b, &self.spots);
        let sight = Sight::new(&self.set, book, &blocks[..=b], v, &x);
        let name = |what: &str| {
            let (days, year) = (self.days, first_year(b));
            format!(
                "{what}, {}, {}, {}-{days}-{year}",
                v.name,
                arm.label(),
                self.tag(arm)
            )
        };
        // Published, or learned from what had been listed when the window starts.
        let pace = if arm.taught() {
            let all = numbers(&name("pace"), || sight.learn(b, &self.spots).to_vec());
            all.try_into().expect("a pace")
        } else {
            known
        };
        let near = numbers(&name("seen"), || {
            let found = sight.read(b, &places(&self.spots[b]), &pace);
            let flat = |(c, f): (f64, [f64; F])| std::iter::once(c).chain(f);
            // Forests of ../soon read what its files gave back.
            found.into_iter().flat_map(flat).map(stored).collect()
        });
        let at = if far {
            places(&self.cells[b - TESTED])
        } else {
            vec![]
        };
        let far = if self.set.given.replay {
            let x = Seen::given(v.name, self.days, b, &self.spots).vector();
            let sight = Sight::new(&self.set, book, &blocks[..=b], v, &x);
            let found = sight.read(b, &at, &pace.map(stored)).into_iter();
            found.map(|(c, f)| (stored(c), f.map(stored))).collect()
        } else {
            sight.read(b, &at, &pace)
        };
        let seen = Seen {
            x: x.to_vec(),
            pace: Some(pace),
            count: near.chunks(F + 1).map(|v| v[0]).collect(),
            features: near.chunks(F + 1).map(|v| v[1..].to_vec()).collect(),
        };
        let far = far.into_iter().map(|(c, f)| (c, f.to_vec())).collect();
        (seen, far)
    }
    /// Rows to train on before window `b`. Its own come last and are only read.
    /// An earthquake that was not listed when the window starts taught nothing, and no
    /// more is expected of a forecast than should be listed.
    fn rows(&self, seen: &[Seen], b: usize) -> Vec<Vec<Row>> {
        let start = self.set.starts[b];
        let late = |s: &Spot| {
            let shares = self.set.given.shares.as_ref();
            shares.map_or(0., |all| self.set.waiting(all, s, self.days, start))
        };
        let each = seen.iter().zip(&self.spots[TRAINED..b]);
        each.map(|(v, s)| {
            let all = rows(s, &v.count, &v.features).into_iter().zip(s);
            all.filter(|(_, s)| s.told < start)
                .map(|(row, s)| Row {
                    mass: row.mass * (1. - late(s)),
                    ..row
                })
                .collect()
        })
        .collect()
    }
    /// One set of four forests trained before window `b`.
    fn grove(rows: &[Vec<Row>], columns: usize, b: usize, set: u64) -> Grove {
        let (check, train) = rows.split_last().expect("windows to train on");
        let train: Vec<&Row> = train.iter().flatten().collect();
        let check: Vec<&Row> = check.iter().collect();
        let columns: Vec<usize> = (0..columns).collect();
        let seed = 100 + (b - TRAINED) as u64 + 1000 * set;
        Grove::fit(&train, &check, &columns, seed, 4)
    }
    /// Sets of forests for some windows, the largest fits first so that none is left
    /// running alone.
    fn groves(
        jobs: impl Iterator<Item = Which>,
        grow: impl Fn(Which) -> Grove + Sync,
    ) -> BTreeMap<Which, Grove> {
        let mut jobs: Vec<Which> = jobs.collect();
        jobs.sort_by_key(|j| std::cmp::Reverse(j.1));
        let grown = parallel::map(&jobs, |j| grow(*j));
        jobs.into_iter().zip(grown).collect()
    }
    /// The forests that were published for a part, grown again from the rows that
    /// ../soon or ../next kept.
    fn published(&self, arm: Arm, v: &Variant) -> BTreeMap<Which, Grove> {
        let days = self.days;
        let whole = std::sync::OnceLock::new();
        let read = || -> Vec<Vec<Row>> {
            let ids: Vec<usize> = (TRAINED..self.spots.len()).collect();
            parallel::map(&ids, |&b| {
                let s = Seen::given(v.name, days, b, &self.spots);
                rows(&self.spots[b], &s.count, &s.features)
            })
        };
        Self::groves(self.jobs(&[arm]), |(_, b, set)| {
            let name = format!("published {}-{days}-{}-{set}", v.name, first_year(b));
            Grove::from_numbers(&numbers(&name, || {
                let rows = whole.get_or_init(read);
                Self::grove(&rows[..b - TRAINED], arm.columns(), b, set).numbers()
            }))
        })
    }
    fn jobs<'a>(&self, arms: &'a [Arm]) -> impl Iterator<Item = Which> + 'a {
        let windows = TESTED..self.spots.len();
        arms.iter().flat_map(move |&a| {
            let sets = move |b| (0..a.sets()).map(move |s| (a, b, s));
            windows.clone().flat_map(sets)
        })
    }
    /// One part of some arms that share their physics, before and after forests.
    pub fn part(&self, arms: &[Arm], v: &Variant) -> Vec<Part> {
        let arm = arms[0];
        let windows: Vec<usize> = (TESTED..self.spots.len()).collect();
        let name = |arm: &Arm, b: usize| {
            let (days, year) = (self.days, first_year(b));
            format!(
                "counts, {}, {}, {}-{days}-{year}",
                v.name,
                arm.label(),
                self.tag(*arm)
            )
        };
        // Physics is made at most once, and only if some counts are missing.
        let made = std::cell::OnceCell::new();
        let make = || {
            let other = self.book(arm, v);
            let book = other.as_ref().unwrap_or(&self.set.book);
            let blocks = self
                .set
                .blocks(book, &self.set.maps_for(v), self.days, v.smallest);
            let from = if arm.taught() { TRAINED } else { TESTED };
            let looked = (from..self.spots.len()).map(|b| {
                let clock = std::time::Instant::now();
                let out = self.look(arm, v, (book, &blocks), b, b >= TESTED);
                let seconds = clock.elapsed().as_secs_f64();
                eprintln!(
                    "          {seconds:6.1} s for the physics of {}",
                    name(&arm, b)
                );
                out
            });
            let (seen, mut far): (Vec<Seen>, Vec<Looked>) = looked.unzip();
            far.drain(..TESTED - from);
            let clock = std::time::Instant::now();
            let groves = if arm.taught() {
                let each = parallel::map(&windows, |&b| self.rows(&seen, b));
                Self::groves(self.jobs(arms), |(arm, b, set)| {
                    Self::grove(&each[b - TESTED], arm.columns(), b, set)
                })
            } else {
                self.published(arm, v)
            };
            eprintln!(
                "          {:6.1} s for forests",
                clock.elapsed().as_secs_f64()
            );
            (seen, far, groves)
        };
        let done = |arm: &Arm, b: usize| {
            let (size, more) = (self.spots[b].len(), self.cells[b - TESTED].len());
            let all = numbers(&name(arm, b), || {
                let (seen, far, groves) = made.get_or_init(make);
                let seen = &seen[seen.len() - (self.spots.len() - b)];
                let near = seen.count.iter().zip(&seen.features);
                let far = far[b - TESTED].iter().map(|v| (&v.0, &v.1));
                let all: Vec<(&f64, &Vec<f64>)> = near.chain(far).collect();
                let replay = self.set.given.replay;
                let chunks: Vec<&[(&f64, &Vec<f64>)]> = all.chunks(4096).collect();
                let read = |c: &&[(&f64, &Vec<f64>)]| {
                    let x: Vec<Vec<f64>> = c.iter().map(|v| v.1.clone()).collect();
                    let mut sum = vec![0.; c.len()];
                    for set in 0..arm.sets() {
                        let logs = groves[&(*arm, b, set)].logs(&x);
                        for ((s, l), v) in sum.iter_mut().zip(logs).zip(*c) {
                            let one = v.0 * l.exp();
                            *s += if replay { stored(one) } else { one };
                        }
                    }
                    sum
                };
                let sums = parallel::map(&chunks, read).concat();
                all.iter().map(|v| *v.0).chain(sums).collect()
            });
            assert_eq!(all.len(), 2 * (size + more));
            let (physics, sum) = all.split_at(size + more);
            [physics, sum].map(|v| [v[..size].to_vec(), v[size..].to_vec()])
        };
        let of = |arm: &Arm| {
            let mut out = [(); 2].map(|()| vec![vec![]; 2 * windows.len()]);
            for (i, &b) in windows.iter().enumerate() {
                for (out, [near, far]) in out.iter_mut().zip(done(arm, b)) {
                    (out[i], out[windows.len() + i]) = (near, far);
                }
            }
            let [physics, sum] = out;
            Part { physics, sum }
        };
        arms.iter().map(of).collect()
    }
    /// The counts that ../soon kept for a part on the finished catalog, summed over
    /// its sets of forests.
    pub fn complete(&self, v: &Variant) -> Counts {
        let days = self.days;
        let read = |b: usize, far: bool| -> Vec<f64> {
            let (year, size) = (first_year(b), self.spots[b].len());
            let mut out: Vec<f64> = vec![];
            for set in 0..4 {
                let trees = match set {
                    0 => String::new(),
                    _ => format!(", trees {}", 1000 * set),
                };
                let of = format!(
                    "four forests, 26 features-{}{trees}-{days}-{year}-{size}",
                    v.name
                );
                let of = if far {
                    format!("60 from old, exact, {of}")
                } else {
                    of
                };
                let one: Vec<f64> = needed(&of);
                out.resize(one.len(), 0.);
                out.iter_mut().zip(one).for_each(|(a, b)| *a += b);
            }
            out
        };
        let windows = TESTED..self.spots.len();
        let near = windows.clone().map(|b| read(b, false));
        near.chain(windows.map(|b| read(b, true))).collect()
    }
    /// The spots whose forecasts correct the level of an arm, scored cells first.
    /// `Complete` knows every earthquake at once, as published. New cells take the
    /// level that the scored cells give.
    fn past(&self, arm: Arm) -> Vec<Vec<Spot>> {
        let of = |s: &Spot, scored: bool| Spot {
            mass: if scored { s.mass } else { 0. },
            told: if arm == Arm::Complete { 0. } else { s.told },
            ..s.clone()
        };
        let near = self.spots[TESTED..].iter().map(|w| (w, true));
        let all = near.chain(self.cells.iter().map(|w| (w, false)));
        all.map(|(w, scored)| w.iter().map(|s| of(s, scored)).collect())
            .collect()
    }
    /// Hands over the forecasts that correct the level of an arm, and the share of M5+
    /// still to be listed. Only aware arms know that share.
    pub fn level<R>(&self, arm: Arm, then: impl FnOnce(&[&[Spot]], Option<Waiting>) -> R) -> R {
        let past = self.past(arm);
        let lists: Vec<&[Spot]> = past.iter().map(Vec::as_slice).collect();
        match self.set.given.shares.as_ref().filter(|_| arm.aware()) {
            None => then(&lists, None),
            Some(shares) => {
                let homes = &self.set.grid.latlon;
                let of = |&[lat, lon]: &[f64; 2]| shares.region(lat, lon);
                let homes: Vec<u8> = homes.iter().map(of).collect();
                then(&lists, Some(&|cell, age| shares.waiting(homes[cell], age)))
            }
        }
    }
    pub fn tested(&self) -> Vec<&[Spot]> {
        self.spots[TESTED..].iter().map(Vec::as_slice).collect()
    }
    /// Final counts of some arms, and the mean of their physics where there is any.
    pub fn arms(&self, arms: &[Arm]) -> Result<BTreeMap<Arm, (Counts, Option<Counts>)>> {
        let raw = self.raw(arms)?.into_iter();
        let fixed = |(arm, (counts, physics)): (Arm, (Counts, _))| {
            let last = self.level(arm, |spots, waiting| {
                correct(spots, &counts, self.days, LEVEL, waiting)
            });
            (arm, (last, physics))
        };
        Ok(raw.map(fixed).collect())
    }
    /// The plain average of an arm's parts and forests, before the level.
    pub fn raw(&self, arms: &[Arm]) -> Result<BTreeMap<Arm, (Counts, Option<Counts>)>> {
        let mut out = BTreeMap::new();
        for &arm in arms {
            if out.contains_key(&arm) {
                continue;
            }
            if arm == Arm::Complete {
                let parts = HALVES.each_ref().map(|v| self.complete(v));
                out.insert(arm, (mean(&parts, 4), None));
                continue;
            }
            // Informed reads the physics of retrained.
            let together: Vec<Arm> = match arm {
                Arm::Retrained | Arm::Informed => {
                    let all = [Arm::Retrained, Arm::Informed];
                    all.into_iter().filter(|a| arms.contains(a)).collect()
                }
                _ => vec![arm],
            };
            if arm.aware()
                && self.set.given.shares.is_none()
                && !self.set.given.listing.tag.is_empty()
            {
                return Err(format!("{} needs a table of shares", arm.name()).into());
            }
            let mut found: Vec<Vec<Part>> = together.iter().map(|_| vec![]).collect();
            for v in arm.parts() {
                for (all, part) in found.iter_mut().zip(self.part(&together, v)) {
                    all.push(part);
                }
            }
            for (arm, parts) in together.into_iter().zip(found) {
                let (physics, sums): (Vec<Counts>, Vec<Counts>) =
                    parts.into_iter().map(|p| (p.physics, p.sum)).unzip();
                out.insert(arm, (mean(&sums, arm.sets()), Some(mean(&physics, 1))));
            }
        }
        Ok(out)
    }
    /// Real earthquakes as scored, then the new cells of each window.
    pub fn fresh(&self) -> Vec<Vec<Spot>> {
        let one = |(s, new): (&Vec<Spot>, &Vec<Spot>)| {
            let hits = s.iter().filter(|s| s.event.is_some());
            hits.chain(new).cloned().collect()
        };
        let all = self.spots[TESTED..].iter().zip(&self.cells);
        all.map(one).collect()
    }
    /// Counts in step with `fresh`.
    pub fn moved(&self, c: &Counts) -> Counts {
        let (near, far) = c.split_at(self.cells.len());
        let one = |((s, near), far): ((&Vec<Spot>, &Vec<f64>), &Vec<f64>)| {
            let hits = s.iter().zip(near).filter(|v| v.0.event.is_some());
            hits.map(|v| v.1).chain(far).copied().collect()
        };
        let all = self.spots[TESTED..].iter().zip(near).zip(far);
        all.map(one).collect()
    }
}

/// The plain average of some counts, each a sum over `sets`.
fn mean(parts: &[Counts], sets: u64) -> Counts {
    let n = (parts.len() as u64 * sets) as f64;
    let mut mean = parts[0].clone();
    for (w, window) in mean.iter_mut().enumerate() {
        for (i, v) in window.iter_mut().enumerate() {
            *v = parts.iter().map(|p| p[w][i]).sum::<f64>() / n;
        }
    }
    mean
}
