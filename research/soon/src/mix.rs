//! Whole designs against each other: physics, forests, then the level.
//!
//! `soon mix <days> [dense] [designs]` scores designs on 2000-2013 against
//! the best single ideas and the design in docs/next.md. With no design it scores
//! the one that held.rs names for the horizon. A design is one or more
//! parts joined by " + ", whose forecasts are averaged. Each part is a variant
//! with sixteen forests trained on the horizon's own rows, or "joint" and a
//! variant, where half of the sixteen train on the rows of all horizons
//! (joint.rs), or "physics" and a variant, without forests. A part that ends in
//! ", 20" reads the first 20 features only.
//!
//! Forest seeds alone move a score by up to 0.0014, so both sides of every
//! comparison hold as many forests, from the same seeds as far as they go. The
//! draw of control cells moves a small step at 1 day by more than that. With
//! `dense`, every step is scored on ten times as many new cells too (dense.rs).
use crate::data::Result;
use crate::dense::{self, Far};
use crate::fold::Row;
use crate::joint::Horizon;
use crate::learn::{F, OLD};
use crate::level::correct;
use crate::trial::{
    first_year, gain, kept, look, rows, show, variants, Fitted, Seen, Setup, Spot, Variant, Way,
    LEVEL, TESTED, TRAINED,
};
use curved_patches::parallel;

/// What designs are compared with, given as many forests as they have: the best
/// single idea, the one before it, and the design in docs/next.md.
const RIVALS: [&str; 3] = ["m40 old quiet", "m40 early", OLDEST];
/// The physics of the design in docs/next.md, and what its forests read.
const OLDEST: &str = "lean, 20";
/// Sets of four forests in each part.
pub const SETS: usize = 4;
/// An earthquake this large that strikes after an issue sends hundreds of
/// aftershocks into cells that no forecast could single out. One such week
/// moves the score of its window by up to 0.02.
const GREAT: f64 = 8.45;

/// Counts for the spots of each window from 2000, then, with dense cells, for
/// the new cells of each.
pub type Counts = Vec<Vec<f64>>;

pub fn variant(name: &str) -> Variant {
    let all = variants();
    let found = all.into_iter().find(|v| v.name == name);
    found.unwrap_or_else(|| panic!("no variant {name}"))
}
/// The physics of a variant, after that of the one whose fits it takes.
pub fn physics(set: &Setup, spots: &[Vec<Spot>], v: &Variant, days: f64) -> Vec<Seen> {
    if let Some(w) = v.like {
        look(set, spots, &variant(w), days, TRAINED);
    }
    look(set, spots, v, days, TRAINED)
}

/// Everything a design is scored with at one horizon.
pub struct Bench {
    pub set: Setup,
    /// First year of the last window.
    pub until: i64,
    pub days: f64,
    pub spots: Vec<Vec<Spot>>,
    /// New cells of each window from 2000, or none, and the same without mass,
    /// so that they take the level that the scored cells give.
    pub cells: Vec<Vec<Spot>>,
    still: Vec<Vec<Spot>>,
}

impl Bench {
    pub fn new(set: Setup, spots: Vec<Vec<Spot>>, days: f64, until: i64, thick: bool) -> Self {
        let (cells, still) = (vec![], vec![]);
        let mut out = Self {
            set,
            until,
            days,
            spots,
            cells,
            still,
        };
        if thick {
            let v = variant(dense::DRAWN);
            out.cells = dense::cells(&out.set, &v, &out.seen(&v), days);
            let still = |s: &Spot| Spot {
                mass: 0.,
                ..s.clone()
            };
            let all = out.cells.iter();
            out.still = all.map(|w| w.iter().map(still).collect()).collect();
        }
        out
    }
    pub fn seen(&self, v: &Variant) -> Vec<Seen> {
        physics(&self.set, &self.spots, v, self.days)
    }
    fn far(&self, v: &Variant, seen: &[Seen]) -> Vec<Far> {
        if self.cells.is_empty() {
            return vec![];
        }
        let at = (&self.spots[..], &self.cells[..]);
        dense::read(&self.set, v, seen, at, self.days)
    }
    fn rows(&self, seen: &[Seen]) -> Vec<Vec<Row>> {
        let each = seen.iter().zip(&self.spots[TRAINED..]);
        each.map(|(v, s)| rows(s, &v.count, &v.features)).collect()
    }
    /// Counts after each of `sets` sets of four forests.
    fn own(&self, part: &str, sets: usize) -> Vec<Counts> {
        let (name, n) = part.strip_suffix(", 20").map_or((part, F), |p| (p, OLD));
        let v = variant(name);
        let seen = self.seen(&v);
        let far = self.far(&v, &seen);
        let rows = self.rows(&seen);
        // The largest fits start first so that none is left running alone.
        let first = TESTED - TRAINED;
        let jobs: Vec<(usize, u64)> = (first..rows.len())
            .rev()
            .flat_map(|b| (0..sets as u64).map(move |s| (b, 1000 * s)))
            .collect();
        let found = parallel::map(&jobs, |&(b, seed)| -> [Vec<f64>; 2] {
            let other = match seed {
                0 => String::new(),
                _ => format!(", trees {seed}"),
            };
            let (year, size) = (first_year(b + TRAINED), rows[b].len());
            let of = format!(
                "four forests, {n} features-{name}{other}-{}-{year}-{size}",
                self.days
            );
            let grove = || Fitted::new(Way::Trees(n, 4), &rows, b, seed);
            let read = |s: &Fitted| -> Vec<f64> {
                let counts = rows[b].iter().zip(&seen[b].count);
                counts.map(|(r, c)| c * s.log(&r.x).exp()).collect()
            };
            let near = kept(&of, || read(&grove()));
            let Some(far) = far.get(b - first) else {
                return [near, vec![]];
            };
            let far = kept(&format!("{}, {of}", dense::READ), || {
                let s = grove();
                // The same forests as before, or the two scores do not belong
                // together. A row on the edge of a bin may move a tree.
                let again = read(&s);
                let off = again.iter().zip(&near).map(|(a, c)| (a / c).ln().abs());
                let off = off.sum::<f64>() / near.len() as f64;
                assert!(off < 1e-3, "{of} differs by {off} in the log");
                let one = |(i, c): (usize, &f64)| *c * s.log(&far.row(i)).exp();
                far.count.iter().enumerate().map(one).collect()
            });
            [near, far]
        });
        let mut out = vec![[vec![], vec![]]; sets];
        for (k, [near, far]) in found.into_iter().enumerate().rev() {
            out[k % sets][0].push(near);
            if !far.is_empty() {
                out[k % sets][1].push(far);
            }
        }
        out.into_iter().map(|v| v.concat()).collect()
    }
    /// Counts before any forest.
    pub fn physics(&self, name: &str) -> Counts {
        let v = variant(name);
        let seen = self.seen(&v);
        let far = self.far(&v, &seen).into_iter();
        let far = far.map(|f| f.count);
        let near = seen.into_iter().skip(TESTED - TRAINED).map(|s| s.count);
        near.chain(far).collect()
    }
    /// Counts after sixteen forests that horizons share in part. Needs the
    /// physics of all three.
    fn joint(&self, name: &str) -> Result<Counts> {
        let v = variant(name);
        let mine = self.seen(&v);
        let far = self.far(&v, &mine);
        let all = [1., 7., 30.];
        let which = all.iter().position(|d| *d == self.days);
        let which = which.ok_or("1, 7 or 30 days")?;
        let first = TESTED - TRAINED;
        let name = match far.len() {
            0 => format!("joint, 16 forests-{name}-{}", self.until),
            _ => format!(
                "{} at {}, joint, 16 forests-{name}-{}",
                dense::READ,
                self.days,
                self.until
            ),
        };
        let logs: Vec<Vec<Vec<f64>>> = kept(&name, || {
            let horizon = |(i, &days): (usize, &f64)| {
                let spots = kept(&format!("spots-{days}-{}", self.until), || {
                    self.set.spots(days, 6).expect("live models")
                });
                let seen = physics(&self.set, &spots, &v, days);
                let each = seen.iter().zip(&spots[TRAINED..]);
                let row = |f: &Far| (0..f.count.len()).map(|i| f.row(i)).collect();
                Horizon {
                    days,
                    rows: each.map(|(v, s)| rows(s, &v.count, &v.features)).collect(),
                    also: if i == which {
                        far.iter().map(row).collect()
                    } else {
                        vec![]
                    },
                }
            };
            let horizons: Vec<Horizon> = all.iter().enumerate().map(horizon).collect();
            crate::joint::logs(&horizons, first)
        });
        let before = |b: usize| {
            let far = far.get(b).map_or(&[][..], |f| &f.count);
            let near = mine[first + b].count.iter().copied();
            near.chain(far.iter().copied())
        };
        let (mut near, mut thick) = (vec![], vec![]);
        for (b, l) in logs[which].iter().enumerate() {
            let mut all: Vec<f64> = before(b).zip(l).map(|(c, l)| c * l.exp()).collect();
            let rest = all.split_off(mine[first + b].count.len());
            near.push(all);
            if !rest.is_empty() {
                thick.push(rest);
            }
        }
        near.extend(thick);
        Ok(near)
    }
    pub fn tested(&self) -> Vec<&[Spot]> {
        self.spots[TESTED..].iter().map(Vec::as_slice).collect()
    }
    /// The plain average of some forecasts, with its level corrected from the
    /// scored cells.
    fn level(&self, parts: &[Counts]) -> Counts {
        let mut lists = self.tested();
        lists.extend(self.still.iter().map(Vec::as_slice));
        correct(&self.set.w.grid, &lists, &mean(parts), self.days, LEVEL)
    }
    /// The design in docs/next.md as it stands, with its own four forests.
    pub fn published(&self) -> Counts {
        self.level(&self.own(OLDEST, 1))
    }
    /// A design's forecast and how many parts it has.
    pub fn design(&self, name: &str) -> Result<(Counts, usize)> {
        let mut parts = vec![];
        for part in name.split(" + ") {
            // The first two weigh as much as four sets of four.
            if let Some(v) = part.strip_prefix("joint ") {
                parts.extend(vec![self.joint(v)?; SETS]);
            } else if let Some(v) = part.strip_prefix("physics ") {
                parts.extend(vec![self.physics(v); SETS]);
            } else {
                parts.extend(self.own(part, SETS));
            }
        }
        Ok((self.level(&parts), parts.len() / SETS))
    }
    /// Print the gain of one forecast over another, whole and by window.
    fn versus(&self, name: &str, a: &Counts, b: &Counts) {
        let tested = self.tested();
        let n = tested.len();
        println!("    {name}");
        self.score("six cells, as scored", &tested, &a[..n], &b[..n]);
        // The same without the few forecasts that a great earthquake upset.
        let great: Vec<f64> = (self.set.book.events.iter())
            .filter(|e| e.mag >= GREAT)
            .map(|e| e.time)
            .collect();
        let calm = |s: &Spot| {
            let hit = |t: &f64| (s.issue..s.issue + self.days).contains(t);
            !great.iter().any(hit)
        };
        let some = |c: &Counts| -> Counts {
            let each = tested.iter().zip(c);
            let keep = |(s, c): (&&[Spot], &Vec<f64>)| {
                let both = s.iter().zip(c).filter(|v| calm(v.0));
                both.map(|v| *v.1).collect()
            };
            each.map(keep).collect()
        };
        let spots: Vec<Vec<Spot>> = (tested.iter())
            .map(|s| s.iter().filter(|s| calm(s)).cloned().collect())
            .collect();
        let spots: Vec<&[Spot]> = spots.iter().map(Vec::as_slice).collect();
        self.score("but for issues before M8.5+", &spots, &some(a), &some(b));
        if self.cells.is_empty() {
            return;
        }
        let name = format!("{} new cells", dense::MANY);
        let spots = self.fresh();
        let spots: Vec<&[Spot]> = spots.iter().map(Vec::as_slice).collect();
        self.score(&name, &spots, &self.moved(a), &self.moved(b));
    }
    /// Real earthquakes as scored, then the new cells of each window.
    pub fn fresh(&self) -> Vec<Vec<Spot>> {
        let one = |(s, new): (&Vec<Spot>, &Vec<Spot>)| {
            let hits = s.iter().filter(|s| s.event.is_some());
            hits.chain(new).cloned().collect()
        };
        self.spots[TESTED..]
            .iter()
            .zip(&self.cells)
            .map(one)
            .collect()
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
    fn score(&self, name: &str, spots: &[&[Spot]], a: &[Vec<f64>], b: &[Vec<f64>]) {
        let grid = &self.set.w.grid;
        let [a, b] = [a, b].map(|c| c.iter().map(Vec::as_slice).collect::<Vec<_>>());
        let of = |r: std::ops::Range<usize>| gain(grid, &spots[r.clone()], &a[r.clone()], &b[r]);
        show(&format!("      {name}"), of(0..spots.len()));
        let each: Vec<String> = (0..spots.len())
            .map(|i| format!("{} {:+.4}", 2000 + 2 * i, of(i..i + 1).1))
            .collect();
        println!("          by window: {}", each.join("  "));
        let half = |name: &str, r: std::ops::Range<usize>| {
            let (_, g, [low, high]) = of(r);
            format!("{name} {g:+.4} [{low:+.4}, {high:+.4}]")
        };
        println!(
            "          {}, {}",
            half("to 2007", 0..4),
            half("from 2008", 4..spots.len())
        );
    }
}

/// The plain average of some forecasts.
pub fn mean(parts: &[Counts]) -> Counts {
    let n = parts.len() as f64;
    let mut mean = parts[0].clone();
    for (w, window) in mean.iter_mut().enumerate() {
        for (i, v) in window.iter_mut().enumerate() {
            *v = parts.iter().map(|p| p[w][i]).sum::<f64>() / n;
        }
    }
    mean
}

pub fn run(bench: &Bench, names: &[&str]) -> Result<()> {
    println!(
        "{} days, sixteen forests for each part of a design",
        bench.days
    );
    // Those to beat, with as many forests as a design has.
    let mut rivals: Vec<Vec<Counts>> = vec![];
    let published = bench.published();
    let mut done: Vec<(&str, usize, Counts)> = vec![];
    for name in names {
        let (new, parts) = bench.design(name)?;
        while rivals.len() < parts {
            let sets = SETS * (rivals.len() + 1);
            let of = |v: &&str| bench.level(&bench.own(v, sets));
            rivals.push(RIVALS.iter().map(of).collect());
        }
        println!("  {name}");
        for (rival, c) in RIVALS.iter().zip(&rivals[parts - 1]) {
            if rival != name {
                bench.versus(&format!("over {rival}"), &new, c);
            }
        }
        bench.versus("over the design in next.md, four forests", &new, &published);
        for (other, n, c) in &done {
            if *n == parts {
                bench.versus(&format!("over {other}"), &new, c);
            }
        }
        done.push((name, parts, new));
    }
    Ok(())
}
