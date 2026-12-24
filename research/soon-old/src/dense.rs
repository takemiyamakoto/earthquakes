//! Scores on many more control cells than the usual six per earthquake.
//!
//! An audit (../soon-audit) found that six cells per earthquake leave noise in
//! 1-day scores that the printed ranges miss, because a few rare cells stand
//! for very many others. Here cells are drawn from two designs under
//! comparison, so that places either one favors are well covered.
use crate::data::Result;
use crate::engine::{count, left, offspring, Block, Book, Kernels, Theta, Vector};
use crate::fold::Row;
use crate::learn::{features, view, Links, F};
use crate::level::correct;
use crate::trial::{
    first_year, gain, kept, look, rows, show, surfaces, variants, Fitted, Seen, Setup, Spot,
    Variant, Way, LEVEL, TESTED, TRAINED, WAYS,
};
use curved_patches::{parallel, rng::Rng};

/// Cells come from these two designs, before learning, and from everywhere.
const DRAWN: [&str; 2] = ["m40 early", "m40 old quiet"];
const SHARE: [f64; 3] = [0.4, 0.4, 0.2];
/// First of the scored windows that starts in 2008 or later.
pub const LATE: usize = 4;
/// Seeds of the three sets of four forests, as in `trees`.
const SEEDS: [u64; 3] = [0, 1000, 2000];

/// A variant with its catalog, windows and earlier results.
struct Design {
    v: Variant,
    book: Book,
    blocks: Vec<Block>,
    seen: Vec<Seen>,
}
impl Design {
    fn new(set: &Setup, spots: &[Vec<Spot>], name: &str, days: f64) -> Result<Self> {
        let v = (variants().into_iter())
            .find(|v| v.name == name)
            .ok_or_else(|| format!("no variant called {name}"))?;
        let seen = look(set, spots, &v, days, TRAINED);
        let book = Book::small(&set.w.grid, set.merged(v.least), v.fade, v.delay, v.law);
        let blocks = set.blocks(&book, &set.maps_for(&v), days, v.smallest, v.read);
        Ok(Self {
            v,
            book,
            blocks,
            seen,
        })
    }
    fn theta(&self, b: usize) -> Theta {
        let x: Vector = std::array::from_fn(|i| self.seen[b - TRAINED].x[i]);
        Theta::new(&x)
    }
}

/// Running sums, and a draw in proportion to what they add up.
fn running(v: impl Iterator<Item = f64>) -> Vec<f64> {
    let mut s = 0.;
    v.map(|x| {
        s += x;
        s
    })
    .collect()
}
fn pick(sums: &[f64], u: f64) -> usize {
    let last = sums.len() - 1;
    sums.partition_point(|&s| s <= u * sums[last]).min(last)
}

/// One design's expected earthquakes in a window before learning, to draw from.
struct Source<'a> {
    book: &'a Book,
    block: &'a Block,
    t: Theta,
    k: Kernels,
    due: Vec<f64>,
    quiet: Vec<f64>,
    total: f64,
}
impl<'a> Source<'a> {
    fn new(d: &'a Design, b: usize) -> Self {
        let (t, block) = (d.theta(b), &d.blocks[b]);
        let due = running(block.parents().map(|i| offspring(&d.book, &t, block, i)));
        let cells = block.maps.quiet[0].len();
        let quiet = running((0..cells).map(|c| t.quiet(&block.maps, c)));
        let days = block.span.end - block.span.start;
        Self {
            k: Kernels::new(&d.book, &t, block.parents()),
            total: t.mu * days + due[due.len() - 1],
            book: &d.book,
            block,
            t,
            due,
            quiet,
        }
    }
    /// A cell and an issue, as likely as the earthquakes expected there.
    fn draw(&self, rng: &mut Rng) -> (usize, f64) {
        let span = &self.block.span;
        let days = span.end - span.start;
        if rng.unit() * self.total < self.t.mu * days {
            let cell = pick(&self.quiet, rng.unit());
            return (cell, span.issue(span.start + rng.unit() * (days - 1e-6)));
        }
        let i = self.block.parents().start + pick(&self.due, rng.unit());
        let e = &self.book.events[i];
        let slots = self.book.slots(i);
        let parts = running(slots.clone().map(|s| self.k.part(s)));
        let cell = self
            .book
            .cell(slots.start + pick(&parts, rng.unit()) as u32);
        let d = self.t.decay(e.mag);
        let [from, to] = self.block.ages(self.book, i);
        let (a, z) = (left(d, from), left(d, to));
        let u = z + rng.unit() * (a - z);
        let age = d[0] * ((-u.ln() / d[1]).exp() - 1.);
        let time = (e.time + age).clamp(e.time + from, e.time + to - 1e-6);
        (cell, span.issue(time))
    }
    /// The chance of drawing a cell and an issue.
    fn chance(&self, s: &Spot) -> f64 {
        count(self.book, &self.t, &self.k, self.block, s.cell, s.issue) / self.total
    }
}

/// `controls` cells for each earthquake of a window.
fn cells(set: &Setup, from: &[Design], b: usize, controls: usize) -> Vec<Spot> {
    let sources: Vec<Source> = from.iter().map(|d| Source::new(d, b)).collect();
    let block = sources[0].block;
    let span = &block.span;
    let days = span.end - span.start;
    let issues = (days / span.days).round();
    let n = controls * block.targets.len();
    let wide = running((0..set.w.grid.len()).map(|c| set.wide(b, c)));
    let mut rng = Rng::new(7001 + b as u64 * 13 + span.days as u64);
    let mut out: Vec<Spot> = (0..n)
        .map(|_| {
            let u = rng.unit();
            let (cell, issue) = if u < SHARE[0] {
                sources[0].draw(&mut rng)
            } else if u < SHARE[0] + SHARE[1] {
                sources[1].draw(&mut rng)
            } else {
                let cell = pick(&wide, rng.unit());
                (cell, span.issue(span.start + rng.unit() * (days - 1e-6)))
            };
            Spot {
                cell,
                issue,
                event: None,
                mass: 0.,
                live: 0.,
                folded: 0.,
            }
        })
        .collect();
    let parts: Vec<&[Spot]> = out.chunks(500).collect();
    let mass = parallel::map(&parts, |p| -> Vec<f64> {
        let one = |s: &Spot| {
            let even = set.wide(b, s.cell) / issues;
            let near = SHARE[0] * sources[0].chance(s) + SHARE[1] * sources[1].chance(s);
            1. / (n as f64 * (near + SHARE[2] * even))
        };
        p.iter().map(one).collect()
    });
    let mass = mass.concat();
    out.iter_mut().zip(mass).for_each(|(s, m)| s.mass = m);
    // A check of the draw: it must give back each design's exact total.
    for (d, s) in from.iter().zip(&sources) {
        let each = parallel::map(&out.chunks(500).collect::<Vec<_>>(), |p| -> Vec<f64> {
            p.iter().map(|x| x.mass * s.chance(x) * s.total).collect()
        });
        let each = each.concat();
        let (n, sum) = (each.len() as f64, each.iter().sum::<f64>());
        let error = each
            .iter()
            .map(|e| (e - sum / n).powi(2))
            .sum::<f64>()
            .sqrt();
        println!(
            "  {} {}: before learning, exact {:.1}, drawn {sum:.1} +- {error:.1}",
            first_year(b),
            d.v.name,
            s.total
        );
    }
    out
}

/// A design's counts at new cells: physics, four forests, and twelve.
fn counts(set: &Setup, d: &Design, groves: &[&Fitted], b: usize, spots: &[Spot]) -> Vec<[f64; 3]> {
    let t = d.theta(b);
    let every: Vec<&Block> = d.blocks[..=b].iter().collect();
    let k = Kernels::new(&d.book, &t, 0..d.blocks[b].parents().end);
    let links = Links::new(&d.book, &t, &k, &every, d.v.honest);
    let q = d.blocks[b].powers(&d.book, &t);
    let pace = d.seen[b - TRAINED].pace.as_ref();
    let grid = &set.w.grid;
    let parts: Vec<&[Spot]> = spots.chunks(500).collect();
    let found = parallel::map(&parts, |part| -> Vec<[f64; 3]> {
        (part.iter())
            .map(|s| {
                let at = (s.cell, s.issue);
                let block = &d.blocks[b];
                let c = view(&d.book, &t, &k, block, &q, &links, d.v.zones, at);
                let x = features(&d.book, grid, &k, block, &q, &c, pace, at);
                let n = c.count(pace);
                let up: Vec<f64> = groves.iter().map(|g| g.log(&x).exp()).collect();
                [n, n * up[0], n * up.iter().sum::<f64>() / up.len() as f64]
            })
            .collect()
    });
    found.concat()
}

/// Compare variants on `controls` new cells per earthquake. The forests are
/// grown again as they were, on the usual cells.
pub fn run(
    set: &Setup,
    spots: &[Vec<Spot>],
    days: f64,
    controls: usize,
    names: &[&str],
) -> Result<()> {
    let clock = std::time::Instant::now();
    let note = |s: &str| eprintln!("{:6.1} s  {s}", clock.elapsed().as_secs_f64());
    let windows: Vec<usize> = (TESTED..spots.len()).collect();
    let title = format!("dense {controls}");
    let have = |name: &str, b: usize| {
        crate::trial::old::<Vec<[f64; 3]>>(&format!("{title}-{name}-{days}-{}", first_year(b)))
    };
    let place = |b: usize| format!("{title}-spots-{days}-{}", first_year(b));
    let new: Vec<Vec<Spot>> = {
        let missing = |b: &usize| crate::trial::old::<Vec<Spot>>(&place(*b)).is_none();
        let from: Vec<Design> = if windows.iter().any(missing) {
            (DRAWN.iter())
                .map(|n| Design::new(set, spots, n, days))
                .collect::<Result<_>>()?
        } else {
            vec![]
        };
        (windows.iter())
            .map(|&b| kept(&place(b), || cells(set, &from, b, controls)))
            .collect()
    };
    note("cells");
    let grid = &set.w.grid;
    // Real earthquakes as before, then the new cells.
    let hits = |b: usize| spots[b].iter().filter(|s| s.event.is_some());
    let joined: Vec<Vec<Spot>> = (windows.iter().zip(&new))
        .map(|(&b, n)| hits(b).chain(n).cloned().collect())
        .collect();
    let slices: Vec<&[Spot]> = joined.iter().map(Vec::as_slice).collect();
    let way = WAYS
        .into_iter()
        .find(|w| w.1 == Way::Trees(F, 4))
        .ok_or("no such forests")?;
    let kinds = ["physics", "full, four forests", "full, twelve forests"];
    let mut done: Vec<(&str, Vec<Vec<Vec<f64>>>)> = vec![];
    for name in names {
        let v = (variants().into_iter())
            .find(|v| v.name == *name)
            .ok_or("no such variant")?;
        let seen = look(set, spots, &v, days, TRAINED);
        let sets: Vec<Vec<Vec<f64>>> = SEEDS
            .iter()
            .map(|&s| surfaces((v.name, s), days, spots, &seen, &[way]).remove(0))
            .collect();
        let found: Vec<Vec<[f64; 3]>> = if windows.iter().all(|&b| have(name, b).is_some()) {
            windows.iter().filter_map(|&b| have(name, b)).collect()
        } else {
            let rows: Vec<Vec<Row>> = (seen.iter().enumerate())
                .map(|(i, s)| rows(&spots[i + TRAINED], &s.count, &s.features))
                .collect();
            let jobs: Vec<(usize, u64)> = (windows.iter().rev())
                .flat_map(|&b| SEEDS.iter().map(move |&s| (b, s)))
                .collect();
            let grown = parallel::map(&jobs, |&(b, s)| Fitted::new(way.1, &rows, b - TRAINED, s));
            note(&format!("{name}: forests"));
            let d = Design::new(set, spots, name, days)?;
            (windows.iter().zip(&new))
                .map(|(&b, cells)| {
                    let groves: Vec<&Fitted> = (jobs.iter().zip(&grown))
                        .filter(|(j, _)| j.0 == b)
                        .map(|(_, g)| g)
                        .collect();
                    let year = first_year(b);
                    kept(&format!("{title}-{name}-{days}-{year}"), || {
                        // The same trees must give the counts kept before, but
                        // for the last bits lost in writing features to a file.
                        let w = b - TRAINED;
                        let far = groves.iter().zip(&sets).flat_map(|(g, s)| {
                            let was = &s[b - TESTED];
                            let row = |i: usize| seen[w].count[i] * g.log(&rows[w][i].x).exp();
                            (0..was.len()).step_by(97).map(move |i| (row(i) / was[i]).ln().abs())
                        });
                        let far: Vec<f64> = far.collect();
                        let mean = far.iter().sum::<f64>() / far.len() as f64;
                        let most = far.iter().fold(0., |a: f64, b| a.max(*b));
                        eprintln!("    {year}: forests differ by {mean:.1e} on average, {most:.1e} at most");
                        assert!(mean < 1e-4, "{name} {year}: other forests");
                        counts(set, &d, &groves, b, cells)
                    })
                })
                .collect()
        };
        note(name);
        let join = |real: &dyn Fn(usize, usize) -> f64, k: usize| -> Vec<Vec<f64>> {
            (windows.iter().zip(&found))
                .map(|(&b, f)| {
                    let n = hits(b).count();
                    (0..n)
                        .map(|i| real(b, i))
                        .chain(f.iter().map(|c| c[k]))
                        .collect()
                })
                .collect()
        };
        // Real earthquakes come first among the usual cells.
        let mean = |b: usize, i: usize| sets.iter().map(|s| s[b - TESTED][i]).sum::<f64>() / 3.;
        let raw = [
            join(&|b, i| seen[b - TRAINED].count[i], 0),
            join(&|b, i| sets[0][b - TESTED][i], 1),
            join(&mean, 2),
        ];
        let lists: Vec<Vec<Vec<f64>>> = (raw.into_iter().enumerate())
            .map(|(k, c)| match k {
                0 => c,
                _ => correct(grid, &slices, &c, days, LEVEL),
            })
            .collect();
        for (other, c) in &done {
            println!("{days} days, {controls} new cells per earthquake: {name} over {other}");
            for k in 0..3 {
                let [a, b]: [Vec<&[f64]>; 2] =
                    [&lists[k], &c[k]].map(|v| v.iter().map(Vec::as_slice).collect());
                show(kinds[k], gain(grid, &slices, &a, &b));
                let one = |i: usize| gain(grid, &slices[i..=i], &a[i..=i], &b[i..=i]).1;
                let each: Vec<String> = (0..slices.len())
                    .map(|i| format!("{} {:+.4}", first_year(windows[i]), one(i)))
                    .collect();
                println!("        by window: {}", each.join("  "));
                // The later windows say most about years still to come.
                show(
                    "  from 2008",
                    gain(grid, &slices[LATE..], &a[LATE..], &b[LATE..]),
                );
            }
        }
        done.push((name, lists));
    }
    Ok(())
}
