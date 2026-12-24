//! Whole designs against each other: physics, forests, then the level.
//!
//! `soon-dense mix <days> [dense] [designs]` scores designs on 2000-2013. A
//! design is one or more parts joined by " + ", whose forecasts are averaged.
//! Each part is a variant with sixteen forests:
//!
//! - "m40 early": pace and forests learn from the scored cells, six for each
//!   earthquake, as in ../soon-mix.
//! - "m40 early paced own60": the pace learns from the cells of a training
//!   draw (thick.rs).
//! - "... on own60": the forests do. "... on own60 deep" grows deeper trees.
//! - ", 20" at the end reads the first 20 features only.
//!
//! Every design is compared with itself as it is trained now, the same parts
//! without "paced" and "on". "A // B" compares A with B instead. "next" adds
//! the design in docs/next.md as an opponent.
//!
//! Forest seeds alone move a score by up to 0.0014, so both sides of every
//! comparison hold as many forests, from the same seeds as far as they go. The
//! draw of control cells moves a small step at 1 day by more than that. With
//! `dense`, every step is scored on ten times as many new cells too (dense.rs).
use crate::data::Result;
use crate::dense;
use crate::fold::Row;
use crate::learn::{F, OLD};
use crate::level::correct;
use crate::thick::{self, alike, before, lessons, source, tell, Draw, Far, Lesson, Reader, SOURCE};
use crate::trees::{Grove, Shape, DEEP, PLAIN};
use crate::trial::{
    first_year, flat, gain, held, kept, look, rows, show, variants, Seen, Setup, Spot, Variant,
    LEVEL, TESTED, TRAINED,
};
use curved_patches::parallel;
use std::collections::BTreeMap;

/// The design that was put to the test. It gains at 1 day, loses at 7 and does
/// not pass. The present design, trained on the scored cells, stays.
const CHOSEN: &str = "m40 recent weigh paced own20 on own20 + m40 early paced own20 on own20";
/// The physics of the design in docs/next.md, and what its forests read.
const OLDEST: &str = "lean, 20";
/// Sets of four forests in each part.
const SETS: usize = 4;
/// An earthquake this large that strikes after an issue sends hundreds of
/// aftershocks into cells that no forecast could single out. One such week
/// moves the score of its window by up to 0.02.
const GREAT: f64 = 8.45;

/// Counts for the spots of each window from 2000, then, with dense cells, for
/// the new cells of each.
type Counts = Vec<Vec<f64>>;

fn variant(name: &str) -> Variant {
    let (base, paced) = match name.split_once(" paced ") {
        Some((base, d)) => (base, Some(draw(d))),
        None => (name, None),
    };
    let all = variants();
    let found = all.into_iter().find(|v| v.name == base);
    let found = found.unwrap_or_else(|| panic!("no variant {base}"));
    if paced.is_none() {
        return found;
    }
    Variant {
        name: name.to_string().leak(),
        like: found.like.or(Some(found.name)),
        paced,
        ..found
    }
}
fn draw(name: &str) -> Draw {
    Draw::parse(name).unwrap_or_else(|| panic!("no draw {name}"))
}

/// One part of a design.
struct Part {
    variant: Variant,
    columns: usize,
    /// Cells that the forests learn from, if not the scored ones.
    draw: Option<Draw>,
    shape: Shape,
}
impl Part {
    fn parse(text: &str) -> Self {
        let (text, columns) = text.strip_suffix(", 20").map_or((text, F), |t| (t, OLD));
        let (text, shape) = (text.strip_suffix(" deep")).map_or((text, PLAIN), |t| (t, DEEP));
        let (name, on) = match text.split_once(" on ") {
            Some((name, d)) => (name, Some(draw(d))),
            None => (text, None),
        };
        Self {
            variant: variant(name),
            columns,
            draw: on,
            shape,
        }
    }
    /// Whether ../soon-mix has grown the same forests.
    fn given(&self) -> bool {
        self.variant.paced.is_none() && self.draw.is_none() && self.shape == PLAIN
    }
    /// A row as its forests know it. Those of ../soon-mix saw every digit.
    fn round(&self, x: &[f64]) -> Vec<f64> {
        if self.given() {
            x.to_vec()
        } else {
            alike(x)
        }
    }
}
/// The same design, trained on the scored cells.
fn plain(name: &str) -> String {
    let one = |part: &str| -> String {
        let (part, end) = part
            .strip_suffix(", 20")
            .map_or((part, ""), |t| (t, ", 20"));
        let part = part.split(" on ").next().unwrap_or(part);
        let part = part.split(" paced ").next().unwrap_or(part);
        format!("{part}{end}")
    };
    name.split(" + ").map(one).collect::<Vec<_>>().join(" + ")
}
fn size(name: &str) -> usize {
    name.split(" + ").count()
}

struct Bench {
    set: Setup,
    days: f64,
    spots: Vec<Vec<Spot>>,
    /// New cells of each window from 2000, or none, and the same without mass,
    /// so that they take the level that the scored cells give.
    cells: Vec<Vec<Spot>>,
    still: Vec<Vec<Spot>>,
}
/// A finished design: its forecast with the level that the scored cells give,
/// and, for earthquakes and new cells, with the level that the new cells give.
struct Design {
    counts: Counts,
    fresh: Counts,
}

impl Bench {
    fn new(set: Setup, spots: Vec<Vec<Spot>>, days: f64, until: i64, thick: bool) -> Self {
        let (cells, still) = (vec![], vec![]);
        let mut out = Self {
            set,
            days,
            spots,
            cells,
            still,
        };
        if thick {
            let v = variant(SOURCE);
            out.cells = dense::cells(&out.set, &v, &out.seen(&v), days, until);
            let still = |s: &Spot| Spot {
                mass: 0.,
                ..s.clone()
            };
            let all = out.cells.iter();
            out.still = all.map(|w| w.iter().map(still).collect()).collect();
        }
        out
    }
    /// The physics of a variant, after that of the one whose fits it takes.
    fn seen(&self, v: &Variant) -> Vec<Seen> {
        if let Some(w) = v.like {
            look(&self.set, &self.spots, &variant(w), self.days, TRAINED);
        }
        look(&self.set, &self.spots, v, self.days, TRAINED)
    }
    /// A variant at the new cells of each window from 2000.
    fn far(&self, v: &Variant, seen: &[Seen]) -> Vec<Far> {
        let source = source();
        let base = self.seen(&source);
        let of = |v| Reader::new(&self.set, v, self.days);
        let read = (&of(&source), &of(v));
        let one = |(w, cells): (usize, &Vec<Spot>)| {
            let b = w + TESTED;
            let window = (b, &self.spots[b][..]);
            let word = format!("new{}", dense::MANY);
            tell(read, (&base, seen), window, &word, (cells, 0..cells.len()))
        };
        self.cells.iter().enumerate().map(one).collect()
    }
    /// What the forests of a part learn from, by window from 1996.
    fn taught(&self, part: &Part, seen: &[Seen]) -> Vec<Lesson> {
        if let Some(d) = part.draw {
            let of = (&part.variant, seen);
            return lessons(&self.set, &self.spots, of, self.days, d);
        }
        let one = |(v, spots): (&Seen, &Vec<Spot>)| {
            let mut rows = rows(spots, &v.count, &v.features);
            rows.iter_mut().for_each(|r| r.x = part.round(&r.x));
            let end = spots.iter().map(|s| s.issue).fold(0., f64::max) + self.days;
            Lesson { end, rows }
        };
        seen.iter().zip(&self.spots[TRAINED..]).map(one).collect()
    }
    /// Four forests for one window, counted from 1996, from every window that
    /// had ended before it.
    fn grove(&self, part: &Part, taught: &[Lesson], b: usize, seed: u64) -> Grove {
        let (train, check) = before(taught, self.set.starts[b + TRAINED]);
        assert_eq!(train.len() + 1, b, "every earlier window and no other");
        let train: Vec<&Row> = train.iter().flat_map(|l| &l.rows).collect();
        let check: Vec<&Row> = check.rows.iter().collect();
        let columns: Vec<usize> = (0..part.columns).collect();
        let seed = 100 + b as u64 + seed;
        Grove::fit(&train, &check, &columns, &part.shape, seed, 4)
    }
    /// Counts after each of `sets` sets of four forests.
    fn part(&self, text: &str, sets: usize) -> Vec<Counts> {
        let part = Part::parse(text);
        let v = &part.variant;
        let seen = self.seen(v);
        let first = TESTED - TRAINED;
        // The largest fits start first so that none is left running alone.
        let jobs: Vec<(usize, u64)> = (first..seen.len())
            .rev()
            .flat_map(|b| (0..sets as u64).map(move |s| (b, 1000 * s)))
            .collect();
        let found = if part.given() {
            self.given(&part, &seen, &jobs)
        } else {
            self.trained(text, &part, &seen, &jobs)
        };
        let mut out = vec![[vec![], vec![]]; sets];
        for (k, [near, far]) in found.into_iter().enumerate().rev() {
            out[k % sets][0].push(near);
            if !far.is_empty() {
                out[k % sets][1].push(far);
            }
        }
        out.into_iter().map(|v| v.concat()).collect()
    }
    /// Forests trained on the scored cells, as ../soon-mix keeps them.
    /// Those learned from every digit of each feature, so the new cells are read
    /// for them in full.
    fn given(&self, part: &Part, seen: &[Seen], jobs: &[(usize, u64)]) -> Vec<[Vec<f64>; 2]> {
        let (n, name) = (part.columns, part.variant.name);
        let taught = self.taught(part, seen);
        let of = |b: usize, seed: u64| {
            let other = match seed {
                0 => String::new(),
                _ => format!(", trees {seed}"),
            };
            let (year, size) = (first_year(b + TRAINED), seen[b].count.len());
            format!(
                "four forests, {n} features-{name}{other}-{}-{year}-{size}",
                self.days
            )
        };
        let whole = |b: usize, seed: u64| format!("whole new{}, {}", dense::MANY, of(b, seed));
        let missing = jobs.iter().any(|&(b, seed)| !held(&whole(b, seed)));
        let far: Vec<Far> = if missing {
            let read = Reader::new(&self.set, &part.variant, self.days);
            let one = |(w, cells): (usize, &Vec<Spot>)| {
                let b = w + TESTED;
                read.exact(b, &seen[b - TRAINED], &self.spots[b], cells)
            };
            self.cells.iter().enumerate().map(one).collect()
        } else {
            vec![]
        };
        parallel::map(jobs, |&(b, seed)| {
            let of = of(b, seed);
            let grove = || self.grove(part, &taught, b, seed);
            let read = |s: &Grove| -> Vec<f64> {
                let counts = seen[b].features.iter().zip(&seen[b].count);
                counts.map(|(x, c)| c * s.log(x).exp()).collect()
            };
            let near = kept(&of, || read(&grove()));
            if self.cells.is_empty() {
                return [near, vec![]];
            }
            let far: Vec<f32> = flat(&whole(b, seed), || {
                let far = &far[b + TRAINED - TESTED];
                let s = grove();
                // The same forests as before, or the two scores do not belong
                // together. A row on the edge of a bin may move a tree.
                let again = read(&s);
                let off = again.iter().zip(&near).map(|(a, c)| (a / c).ln().abs());
                let off = off.sum::<f64>() / near.len() as f64;
                assert!(off < 1e-3, "{of} differs by {off} in the log");
                let each = far.count.iter().zip(&far.features);
                each.map(|(c, x)| (c * s.log(x).exp()) as f32).collect()
            });
            [near, far.into_iter().map(f64::from).collect()]
        })
    }
    /// Forests trained on a draw of cells, or with another pace or shape.
    fn trained(
        &self,
        text: &str,
        part: &Part,
        seen: &[Seen],
        jobs: &[(usize, u64)],
    ) -> Vec<[Vec<f64>; 2]> {
        let thick = if self.cells.is_empty() {
            ""
        } else {
            " and new cells"
        };
        let name = |b: usize, seed: u64| {
            let year = first_year(b + TRAINED);
            format!("grown-{text}{thick}-{}-{year}-{seed}", self.days)
        };
        let missing = jobs.iter().any(|&(b, seed)| !held(&name(b, seed)));
        let far = if missing {
            self.far(&part.variant, seen)
        } else {
            vec![]
        };
        let taught = if missing {
            self.taught(part, seen)
        } else {
            vec![]
        };
        if missing {
            let year = |i: usize| first_year(i + TRAINED);
            let all: Vec<(i64, &[Row])> = (taught.iter().enumerate())
                .map(|(i, l)| (year(i), &l.rows[..]))
                .collect();
            thick::weigh(text, &all[..all.len().min(seen.len() - 1)]);
        }
        let clock = std::time::Instant::now();
        let found = parallel::map(jobs, |&(b, seed)| {
            let near = &seen[b];
            let all: Vec<f32> = flat(&name(b, seed), || {
                let grove = self.grove(part, &taught, b, seed);
                eprintln!(
                    "{:6.0} s  {}, trees {:?}",
                    clock.elapsed().as_secs_f64(),
                    name(b, seed),
                    grove.sizes()
                );
                let read = |c: &[f64], x: &[Vec<f64>]| -> Vec<f32> {
                    let each = c.iter().zip(x);
                    each.map(|(c, x)| (c * grove.log(&part.round(x)).exp()) as f32)
                        .collect()
                };
                let mut out = read(&near.count, &near.features);
                if let Some(far) = far.get(b + TRAINED - TESTED) {
                    out.extend(read(&far.count, &far.features));
                }
                out
            });
            let mut all: Vec<f64> = all.into_iter().map(f64::from).collect();
            let rest = all.split_off(near.count.len());
            [all, rest]
        });
        if missing {
            eprintln!("{:6.0} s  forests of {text}", clock.elapsed().as_secs_f64());
        }
        found
    }
    fn tested(&self) -> Vec<&[Spot]> {
        self.spots[TESTED..].iter().map(Vec::as_slice).collect()
    }
    /// A forecast before its level, with its level corrected.
    fn level(&self, mean: &Counts) -> Design {
        let grid = &self.set.w.grid;
        let mut lists = self.tested();
        lists.extend(self.still.iter().map(Vec::as_slice));
        let counts = correct(grid, &lists, mean, self.days, LEVEL);
        let fresh = if self.cells.is_empty() {
            vec![]
        } else {
            let spots = self.joined();
            let spots: Vec<&[Spot]> = spots.iter().map(Vec::as_slice).collect();
            correct(grid, &spots, &self.join(mean), self.days, LEVEL)
        };
        Design { counts, fresh }
    }
    fn design(&self, name: &str) -> Design {
        self.with(name, SETS)
    }
    fn with(&self, name: &str, sets: usize) -> Design {
        self.level(&self.mean(name, sets))
    }
    /// The plain average of a design's parts and sets of forests.
    fn mean(&self, name: &str, sets: usize) -> Counts {
        let of = |part| match self.part_physics(part) {
            Some(c) => vec![c; sets],
            None => self.part(part, sets),
        };
        let parts: Vec<Counts> = name.split(" + ").flat_map(of).collect();
        let n = parts.len() as f64;
        let mut mean = parts[0].clone();
        for (w, window) in mean.iter_mut().enumerate() {
            for (i, v) in window.iter_mut().enumerate() {
                *v = parts.iter().map(|p| p[w][i]).sum::<f64>() / n;
            }
        }
        mean
    }
    /// Expected totals of a design before its level, for every `stride`th issue
    /// of one window: from every cell of the globe, then from the scored and
    /// the new cells at the same issues.
    fn globe(&self, name: &str, b: usize, stride: usize) -> [f64; 3] {
        let start = self.set.starts[b];
        let n = ((self.set.ends[b] - start) / self.days).floor() as usize;
        let when: Vec<f64> = (0..n)
            .step_by(stride)
            .map(|i| start + i as f64 * self.days)
            .collect();
        let at: Vec<Spot> = (when.iter())
            .flat_map(|&issue| {
                let of = move |cell| {
                    dense::Drawn {
                        cell,
                        issue,
                        mass: 1.,
                    }
                    .spot()
                };
                (0..self.set.w.grid.len()).map(of)
            })
            .collect();
        let mut sums = [0.; 3];
        let texts: Vec<&str> = name.split(" + ").collect();
        for text in &texts {
            let part = Part::parse(text);
            let seen = self.seen(&part.variant);
            let read = Reader::new(&self.set, &part.variant, self.days);
            let far = read.exact(b, &seen[b - TRAINED], &self.spots[b], &at);
            let taught = self.taught(&part, &seen);
            let ids: Vec<u64> = (0..SETS as u64).collect();
            let groves = parallel::map(&ids, |s| self.grove(&part, &taught, b - TRAINED, 1000 * s));
            let ids: Vec<usize> = (0..at.len()).collect();
            let ids: Vec<&[usize]> = ids.chunks(5000).collect();
            let some = parallel::map(&ids, |ids| {
                let one = |&i: &usize| {
                    let x = part.round(&far.features[i]);
                    let up: f64 = groves.iter().map(|g| g.log(&x).exp()).sum();
                    far.count[i] * up / groves.len() as f64
                };
                ids.iter().map(one).sum::<f64>()
            });
            sums[0] += some.iter().sum::<f64>() / texts.len() as f64;
        }
        let (w, all) = (b - TESTED, self.tested().len());
        let mean = self.mean(name, SETS);
        for (k, spots, c) in [
            (1, &self.spots[b], &mean[w]),
            (2, &self.cells[w], &mean[all + w]),
        ] {
            let here = spots.iter().zip(c).filter(|v| when.contains(&v.0.issue));
            sums[k] = here.map(|(s, c)| s.mass * c).sum();
        }
        sums
    }
    /// "physics" and a variant: counts before any forest.
    fn part_physics(&self, part: &str) -> Option<Counts> {
        let v = variant(part.strip_prefix("physics ")?);
        let seen = self.seen(&v);
        // The count of `m40 early` was first read by older code, the same but for
        // a few cells minutes after a mainshock.
        let far = self.far(&v, &seen).into_iter().map(|f| f.count);
        let near = seen.into_iter().skip(TESTED - TRAINED).map(|s| s.count);
        Some(near.chain(far).collect())
    }
    /// Real earthquakes of each window, then its new cells.
    fn joined(&self) -> Vec<Vec<Spot>> {
        (self.tested().iter().zip(&self.cells))
            .map(|(s, new)| {
                let hits = s.iter().filter(|s| s.event.is_some());
                hits.chain(new).cloned().collect()
            })
            .collect()
    }
    fn join(&self, c: &Counts) -> Counts {
        let tested = self.tested();
        let one = |w: usize| {
            let hits = tested[w].iter().zip(&c[w]);
            let hits = hits.filter(|v| v.0.event.is_some()).map(|v| *v.1);
            hits.chain(c[tested.len() + w].iter().copied()).collect()
        };
        (0..tested.len()).map(one).collect()
    }
    /// Expected totals of a design against what was recorded.
    fn totals(&self, name: &str, d: &Design) {
        let sum = |spots: &[Spot], c: &[f64]| -> f64 {
            let each = spots.iter().zip(c).filter(|v| v.0.event.is_none());
            each.map(|(s, c)| s.mass * c).sum()
        };
        let hits = |s: &[Spot]| s.iter().filter(|s| s.event.is_some()).count() as f64;
        let tested = self.tested();
        let mut lines = vec![(
            "recorded",
            tested.iter().map(|s| hits(s)).collect::<Vec<f64>>(),
        )];
        let six = tested.iter().zip(&d.counts).map(|(s, c)| sum(s, c));
        lines.push(("six cells", six.collect()));
        if !self.cells.is_empty() {
            let far = &d.counts[tested.len()..];
            let new = self.cells.iter().zip(far).map(|(s, c)| sum(s, c));
            lines.push(("new cells", new.collect()));
        }
        println!("  expected by {name}");
        for (name, v) in lines {
            let each: Vec<String> = v.iter().map(|v| format!("{v:.0}")).collect();
            let all: f64 = v.iter().sum();
            println!("      {name:10} {all:.0}   by window: {}", each.join("  "));
        }
    }
    /// Print the gain of one forecast over another, whole and by window.
    fn versus(&self, name: &str, a: &Design, b: &Design) {
        let tested = self.tested();
        let n = tested.len();
        println!("  {name}");
        let (x, y) = (&a.counts, &b.counts);
        self.score("six cells, as scored", &tested, &x[..n], &y[..n]);
        // The same without the few forecasts that a great earthquake upset.
        let great: Vec<f64> = (self.set.book.events.iter())
            .filter(|e| e.mag >= GREAT)
            .map(|e| e.time)
            .collect();
        let calm = |s: &Spot| {
            let hit = |t: &f64| (s.issue..s.issue + self.days).contains(t);
            !great.iter().any(hit)
        };
        let calmly = |name: &str, spots: &[&[Spot]], a: &[Vec<f64>], b: &[Vec<f64>]| {
            let some = |c: &[Vec<f64>]| -> Counts {
                let keep = |(s, c): (&&[Spot], &Vec<f64>)| {
                    let both = s.iter().zip(c).filter(|v| calm(v.0));
                    both.map(|v| *v.1).collect()
                };
                spots.iter().zip(c).map(keep).collect()
            };
            let few: Vec<Vec<Spot>> = (spots.iter())
                .map(|s| s.iter().filter(|s| calm(s)).cloned().collect())
                .collect();
            let few: Vec<&[Spot]> = few.iter().map(Vec::as_slice).collect();
            self.score(name, &few, &some(a), &some(b));
        };
        if self.cells.is_empty() {
            return calmly("but for issues before M8.5+", &tested, &x[..n], &y[..n]);
        }
        let spots = self.joined();
        let spots: Vec<&[Spot]> = spots.iter().map(Vec::as_slice).collect();
        let (x, y) = (self.join(x), self.join(y));
        self.score(&format!("{} new cells", dense::MANY), &spots, &x, &y);
        self.score("the same, level from them", &spots, &a.fresh, &b.fresh);
        calmly("new cells, no M8.5+ issues", &spots, &x, &y);
    }
    fn score(&self, name: &str, spots: &[&[Spot]], a: &[Vec<f64>], b: &[Vec<f64>]) {
        let grid = &self.set.w.grid;
        let [a, b] = [a, b].map(|c| c.iter().map(Vec::as_slice).collect::<Vec<_>>());
        let of = |r: std::ops::Range<usize>| gain(grid, &spots[r.clone()], &a[r.clone()], &b[r]).1;
        show(&format!("  {name}"), gain(grid, spots, &a, &b));
        let year = |i: usize| 2000 + 2 * i;
        let each: Vec<String> = (0..spots.len())
            .map(|i| format!("{} {:+.4}", year(i), of(i..i + 1)))
            .collect();
        let half = spots.len().min(4);
        println!(
            "        by window: {}   to 2007 {:+.4}, after {:+.4}",
            each.join("  "),
            of(0..half),
            of(half..spots.len())
        );
    }
}

/// Expected totals over the whole globe for some issues of one window. Takes
/// the window's first year, the number of issues from one to the next, and
/// designs.
pub fn globe(
    set: Setup,
    spots: Vec<Vec<Spot>>,
    days: f64,
    until: i64,
    names: &[&str],
) -> Result<()> {
    let bench = Bench::new(set, spots, days, until, true);
    let [year, stride, designs @ ..] = names else {
        return Err("globe <days> <year> <stride> <designs>".into());
    };
    let (year, stride): (i64, usize) = (year.parse()?, stride.parse()?);
    let b = (TESTED..bench.spots.len()).find(|&b| first_year(b) == year);
    let b = b.ok_or("no such window")?;
    for name in designs {
        let [all, six, new] = bench.globe(name, b, stride);
        println!("{name}\n    {days} days, {year}, every {stride}th issue: every cell {all:.1}, six cells {six:.1}, new cells {new:.1}");
    }
    Ok(())
}

/// Draw the new cells again and compare them with those that were scored.
pub fn redraw(set: Setup, spots: Vec<Vec<Spot>>, days: f64, until: i64) -> Result<()> {
    let bench = Bench::new(set, spots, days, until, false);
    let v = variant(SOURCE);
    dense::again(&bench.set, &v, &bench.seen(&v), days, until);
    Ok(())
}

pub fn run(set: Setup, spots: Vec<Vec<Spot>>, days: f64, until: i64, names: &[&str]) -> Result<()> {
    let bench = Bench::new(set, spots, days, until, names.contains(&"dense"));
    println!("{days} days, sixteen forests for each part of a design");
    let flags = ["dense", "next"];
    let mut wanted: Vec<&str> = names
        .iter()
        .copied()
        .filter(|n| !flags.contains(n))
        .collect();
    let next = names.contains(&"next") || wanted.is_empty();
    if wanted.is_empty() {
        wanted.push(CHOSEN);
    }
    let mut done: BTreeMap<String, Design> = BTreeMap::new();
    for pair in wanted {
        let (a, b) = match pair.split_once(" // ") {
            Some((a, b)) => (a.to_string(), b.to_string()),
            None => (pair.to_string(), plain(pair)),
        };
        if size(&a) != size(&b) {
            return Err("both sides need as many forests".into());
        }
        for name in [&a, &b] {
            if !done.contains_key(name) {
                let found = bench.design(name);
                bench.totals(name, &found);
                done.insert(name.clone(), found);
            }
        }
        bench.versus(&format!("{a}\n      over {b}"), &done[&a], &done[&b]);
        if next {
            let name = format!("{OLDEST} x {}", size(&a));
            let make = || bench.with(OLDEST, SETS * size(&a));
            let oldest = done.entry(name).or_insert_with(make);
            let oldest = std::mem::replace(
                oldest,
                Design {
                    counts: vec![],
                    fresh: vec![],
                },
            );
            bench.versus(
                &format!("{a}\n      over the design in next.md"),
                &done[&a],
                &oldest,
            );
            done.insert(format!("{OLDEST} x {}", size(&a)), oldest);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_say_what_a_part_learns_from() {
        let p = Part::parse("m40 recent weigh paced own20 on live60 deep, 20");
        assert_eq!(p.variant.name, "m40 recent weigh paced own20");
        assert_eq!(p.variant.like, Some("m40 early"));
        assert_eq!(p.variant.paced, Draw::parse("own20"));
        assert_eq!(p.draw, Draw::parse("live60"));
        assert_eq!((p.columns, p.shape), (OLD, DEEP));
        assert!(!p.given());
        // A pace of its own still takes the fits of the plain variant.
        let p = Part::parse("m40 early paced own60");
        assert_eq!((p.variant.like, p.draw), (Some("m40 early"), None));
        assert!(!p.given() && !p.variant.alike);
        assert!(Part::parse("m40 early").given());
        assert_eq!(
            plain("m40 recent weigh paced own20 on own20 deep + m40 early on own60, 20"),
            "m40 recent weigh + m40 early, 20"
        );
        assert_eq!(size(CHOSEN), 2);
    }

    #[test]
    fn only_the_forests_of_soon_mix_see_every_digit() {
        let x = [1.6_f64, 6.1 - 4.5];
        assert_ne!(x[0], x[1]);
        assert_eq!(Part::parse("m40 early").round(&x), x);
        let short = Part::parse("m40 early on own20").round(&x);
        assert_eq!(short[0], short[1]);
        assert_eq!(short, alike(&short));
    }
}
