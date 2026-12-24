//! AUDIT: checks of `m40 early` on real data.
//!
//!   audit-cut <days> <yyyy-mm-dd>...   delete the future and compare
//!   audit-spots <days>                 draw the scored cells again
//!   audit-fresh <days> <controls>      score with new control cells
//!   audit-draws <days>                 score with ten sets like the scored one
//!   audit-designs <days>               the same for choices between designs
//!   audit-exact <days> <stride> [year] sum over every cell of some issues
use crate::data::{civil, set_cut, threshold, year, Quake, Result};
use crate::engine::{count, left, offspring, Block, Book, Kernels, Maps, Theta, Vector};
use crate::fold::Row;
use crate::learn::{features, view, Links, F};
use crate::level::correct;
use crate::trial::{
    first_year, gain, look, old, rows, set_tag, surfaces, variants, Fitted, Seen, Setup, Spot, Variant,
    Way, LEVEL, TESTED, TRAINED, WAYS,
};
use curved_patches::{parallel, rng::Rng};
use std::sync::Arc;

const END: f64 = 16071.;

pub fn chosen(name: &str) -> Variant {
    variants().into_iter().find(|v| v.name == name).unwrap()
}
fn way(n: usize) -> (&'static str, Way) {
    WAYS.into_iter().find(|w| w.1 == Way::Trees(n, 4)).unwrap()
}
fn day(s: &str) -> f64 {
    let n: Vec<i64> = s.split('-').map(|v| v.parse().unwrap()).collect();
    civil(n[0], n[1], n[2]) as f64
}
fn window(t: f64) -> usize {
    (0..11).rev().find(|&b| year(first_year(b)) <= t).unwrap()
}

/// Everything one version of the world gives for one issue.
struct Stages {
    /// Name, values. Compared entry by entry.
    parts: Vec<(String, Vec<f64>)>,
}

struct Run {
    set: Setup,
    book: Book,
    merged: Vec<Quake>,
    maps: Vec<Arc<Maps>>,
    blocks: Vec<Block>,
}
impl Run {
    fn new(v: &Variant, days: f64, until: i64) -> Result<Self> {
        // Twice, so that every number has been written to a file and read back in
        // both versions. The JSON reader can be off by one unit in the last place,
        // which is enough to move a feature across the edge of a bin.
        Setup::new(until, false)?.maps_for(v.sharp);
        let set = Setup::new(until, false)?;
        let merged = set.merged(v.least);
        let book = Book::small(&set.w.grid, merged.clone(), v.fade, v.delay, v.law);
        let maps = set.maps_for(v.sharp);
        let blocks = set.blocks(&book, &maps, days, v.smallest, v.read);
        Ok(Self {
            set,
            book,
            merged,
            maps,
            blocks,
        })
    }
}

fn table(spots: &[Vec<Spot>], seen: &[Seen]) -> Vec<Vec<Row>> {
    let each = seen.iter().enumerate();
    each.map(|(i, s)| rows(&spots[i + TRAINED], &s.count, &s.features))
        .collect()
}

/// The forecast for every cell of the globe at issue `t`, with each step that
/// leads to it. `raw` holds counts after forests for the scored windows.
#[allow(clippy::too_many_arguments)]
fn stages(
    r: &Run,
    v: &Variant,
    days: f64,
    b: usize,
    t0: f64,
    spots: &[Vec<Spot>],
    seen: &Seen,
    raw: &[Vec<f64>],
    grove: &Fitted,
) -> Stages {
    let mut parts: Vec<(String, Vec<f64>)> = vec![];
    let start = r.set.starts[b];
    let bit = |v: Vec<bool>| -> Vec<f64> { v.into_iter().map(|x| f64::from(u8::from(x))).collect() };
    // Declustering.
    let n = r.set.w.all.partition_point(|e| e.time < t0);
    parts.push(("proximity M4.8+".into(), r.set.w.near[1..n].to_vec()));
    let all: Vec<Quake> = {
        let mut a = r.merged.clone();
        a.retain(|e| e.time < t0.min(*r.set.starts.last().unwrap()));
        a
    };
    let near = {
        let mut v = crate::sharp::isolation(&all);
        v[0] = f64::MAX;
        v
    };
    parts.push(("proximity M4.0+".into(), near[1..].to_vec()));
    let m = r.set.w.all.partition_point(|e| e.time < start);
    let cut = threshold(&r.set.w.near[..m]);
    parts.push((
        "lone M4.8+".into(),
        bit(r.set.w.near[..m].iter().map(|x| *x > cut).collect()),
    ));
    let m = all.partition_point(|e| e.time < start);
    let cut = threshold(&near[1..m]);
    parts.push((
        "lone M4.0+".into(),
        bit(near[..m].iter().map(|x| *x > cut).collect()),
    ));
    let map = &r.maps[b];
    for (k, name) in ["first", "second", "third", "fourth"].iter().enumerate() {
        parts.push((format!("map {name}"), map.quiet[k].clone()));
    }
    parts.push(("map depth".into(), map.depth.clone()));
    parts.push(("map clustering".into(), map.cluster.clone()));
    parts.push(("map regional".into(), map.region.clone()));
    parts.push(("early fit".into(), r.set.early.to_vec()));
    parts.push(("fit".into(), seen.x.clone()));
    parts.push(("pace".into(), seen.pace.unwrap().to_vec()));
    // The book and what sequences have learned.
    let known = r.book.before(t0);
    let of = |k: usize| -> Vec<f64> {
        let list = r.book.record[..known].iter();
        list.map(|v| f64::from(v[k])).collect()
    };
    parts.push(("small per larger, events".into(), of(0)));
    parts.push(("gap, events".into(), of(1)));
    let x: Vector = std::array::from_fn(|i| seen.x[i]);
    let t = Theta::new(&x);
    let every: Vec<&Block> = r.blocks[..=b].iter().collect();
    let k = Kernels::new(&r.book, &t, 0..r.blocks[b].parents().end);
    let links = Links::new(&r.book, &t, &k, &every, v.honest);
    let q = r.blocks[b].powers(&r.book, &t);
    let ids: Vec<usize> = (0..known).collect();
    parts.push((
        "offspring seen, events".into(),
        ids.iter().map(|&i| links.born(i, t0)).collect(),
    ));
    parts.push((
        "offspring due, events".into(),
        parallel::map(&ids, |&i| {
            let e = &r.book.events[i];
            let d = t.decay(e.mag);
            let age = t0 - e.time;
            links.owed(i, q.own(i), crate::engine::left(d, age), age, |s| {
                crate::engine::left(d, s)
            })
        }),
    ));
    // Every cell.
    let grid = &r.set.w.grid;
    let cells: Vec<usize> = (0..grid.len()).step_by(500).collect();
    let found: Vec<(f64, f64, [f64; F], f64)> = parallel::map(&cells, |&a| {
        let mut out = vec![];
        for cell in a..(a + 500).min(grid.len()) {
            let at = (cell, t0);
            let c = view(&r.book, &t, &k, &r.blocks[b], &q, &links, v.zones, at);
            let p = seen.pace.as_ref();
            let f = features(&r.book, grid, &k, &r.blocks[b], &q, &c, p, at);
            out.push((c.count(None), c.count(p), f, grove.log(&f)));
        }
        out
    })
    .into_iter()
    .flatten()
    .collect();
    parts.push(("count, no learning".into(), found.iter().map(|f| f.0).collect()));
    parts.push(("count, physics".into(), found.iter().map(|f| f.1).collect()));
    for i in 0..F {
        let name = format!("feature {i} {}", crate::learn::FEATURES[i]);
        parts.push((name, found.iter().map(|f| f.2[i]).collect()));
    }
    parts.push(("forests, log".into(), found.iter().map(|f| f.3).collect()));
    let after: Vec<f64> = found.iter().map(|f| f.1 * f.3.exp()).collect();
    parts.push(("count, forests".into(), after.clone()));
    // The code that levels scored cells, given one more list: this issue.
    let now: Vec<Spot> = (0..grid.len())
        .map(|cell| Spot {
            cell,
            issue: t0,
            event: None,
            mass: 0.,
            live: 0.,
            folded: 0.,
        })
        .collect();
    let mut lists: Vec<&[Spot]> = spots[TESTED..].iter().map(Vec::as_slice).collect();
    lists.push(&now);
    let mut counts = raw.to_vec();
    counts.push(after.clone());
    let level = correct(grid, &lists, &counts, days, LEVEL).pop().unwrap();
    parts.push(("level".into(), vec![level[0] / after[0]]));
    parts.push(("FORECAST".into(), level));
    Stages { parts }
}

/// Largest differences: absolute, relative, and how many entries differ by
/// more than one part in a million.
fn compare(a: &Stages, b: &Stages) {
    println!("    {:34} {:>9} {:>10} {:>10} {:>8}", "stage", "entries", "abs", "rel", ">1e-6");
    for ((name, x), (_, y)) in a.parts.iter().zip(&b.parts) {
        if x.len() != y.len() {
            println!("    {name:34} LENGTHS DIFFER {} {}", x.len(), y.len());
        }
        let (mut most, mut rel, mut n) = (0_f64, 0_f64, 0);
        for (x, y) in x.iter().zip(y) {
            let d = (x - y).abs();
            let r = d / x.abs().max(y.abs()).max(1e-300);
            most = most.max(d);
            rel = rel.max(r);
            n += usize::from(d > 1e-6 && r > 1e-6 || r > 1e-6 && x.abs() < 1e-3);
        }
        println!("    {name:34} {:>9} {most:>10.2e} {rel:>10.2e} {n:>8}", x.len());
    }
    let sum = |s: &Stages| s.parts.last().unwrap().1.iter().sum::<f64>();
    println!("    expected worldwide {:.6} and {:.6}", sum(a), sum(b));
}

fn cuts(args: &[String]) -> Result<()> {
    let days: f64 = args[1].parse()?;
    let v = chosen("m40 early");
    let clock = std::time::Instant::now();
    let note = |s: &str| eprintln!("{:6.1} s  {s}", clock.elapsed().as_secs_f64());
    set_cut(END);
    set_tag("");
    let whole = Run::new(&v, days, 2012)?;
    let spots: Vec<Vec<Spot>> = old(&format!("spots-{days}-2012")).ok_or("no spots")?;
    let seen = look(&whole.set, &spots, &v, days, TRAINED);
    let wide = way(F);
    let raw = surfaces((v.name, 0), days, &spots, &seen, &[wide]).remove(0);
    let all = table(&spots, &seen);
    note("whole");
    for date in &args[2..] {
        let t = day(date);
        let b = window(t);
        assert!(((t - year(first_year(b))) / days).fract() == 0., "{date} is no issue");
        // As the program ran, with everything through 2013 in memory.
        let grove = Fitted::new(wide.1, &all, b - TRAINED, 0);
        let same = all[b - TRAINED].iter().zip(&seen[b - TRAINED].count);
        let off = same
            .zip(&raw[b - TESTED])
            .map(|((r, c), old)| (c * grove.log(&r.x).exp() / old - 1.).abs())
            .fold(0., f64::max);
        let a = stages(&whole, &v, days, b, t, &spots, &seen[b - TRAINED], &raw, &grove);
        note("forecast from everything");
        // The same with nothing at or after the issue in any file.
        set_cut(t);
        set_tag(&format!("cut-{date}-{days}"));
        let run = Run::new(&v, days, first_year(b))?;
        assert!(run.merged.iter().all(|e| e.time < t));
        assert!(run.set.w.all.iter().all(|e| e.time < t));
        let mut past: Vec<Vec<Spot>> = spots[..=b].to_vec();
        past[b].retain(|s| s.issue + days <= t);
        look(&run.set, &past, &v, days, TRAINED);
        let early = look(&run.set, &past, &v, days, TRAINED);
        note("fits");
        surfaces((v.name, 0), days, &past, &early, &[wide]);
        let some = surfaces((v.name, 0), days, &past, &early, &[wide]).remove(0);
        let rows = table(&past, &early);
        let trees = Fitted::new(wide.1, &rows, b - TRAINED, 0);
        let c = stages(&run, &v, days, b, t, &past, &early[b - TRAINED], &some, &trees);
        note("forecast from the past");
        let large = |r: &Run| r.set.w.all.len();
        println!(
            "\n{date}, {days} days, window {}: events whole {} + {}, cut {} + {}; forests regrown match the kept counts to {off:.1e}",
            first_year(b),
            large(&whole),
            whole.set.little.len(),
            large(&run),
            run.set.little.len(),
        );
        compare(&a, &c);
        // Control: leave out the last day before the issue as well. This has to show.
        let mut less = run.merged.clone();
        less.retain(|e| e.time < t - 1.);
        let gone = run.merged.len() - less.len();
        let book = Book::small(&run.set.w.grid, less, v.fade, v.delay, v.law);
        let blocks = run.set.blocks(&book, &run.maps, days, v.smallest, v.read);
        let poor = Run {
            book,
            blocks,
            merged: run.merged.clone(),
            maps: run.maps.clone(),
            set: run.set,
        };
        let d = stages(&poor, &v, days, b, t, &past, &early[b - TRAINED], &some, &trees);
        let last = |s: &Stages| s.parts.last().unwrap().1.clone();
        let far = last(&c)
            .iter()
            .zip(last(&d))
            .map(|(x, y)| (x / y).ln().abs())
            .fold(0., f64::max);
        println!("    control: without the {gone} earthquakes of the last day before the issue, some cell changes by a factor of {:.2}, and the total from {:.4} to {:.4}",
            far.exp(), last(&c).iter().sum::<f64>(), last(&d).iter().sum::<f64>());
        set_cut(END);
        set_tag("");
        note(date);
    }
    Ok(())
}

/// Draw the evaluation cells again, from nothing, and compare.
fn redraw(args: &[String]) -> Result<()> {
    let days: f64 = args[1].parse()?;
    let set = Setup::new(2012, false)?;
    let new = set.spots(days, 6)?;
    let kept: Vec<Vec<Spot>> = old(&format!("spots-{days}-2012")).ok_or("no spots")?;
    for (b, (x, y)) in new.iter().zip(&kept).enumerate() {
        let pairs = || x.iter().zip(y);
        let far = |f: &dyn Fn(&Spot) -> f64| {
            pairs().map(|(a, b)| (f(a) - f(b)).abs() / f(b).abs().max(1e-300)).fold(0., f64::max)
        };
        let place = pairs().filter(|(a, b)| a.cell != b.cell || a.issue != b.issue || a.event != b.event);
        println!("  {} spots {} {} other place, time or event {}, largest relative change: mass {:.1e} live {:.1e} folded {:.1e}",
            first_year(b), x.len(), y.len(), place.count(), far(&|s| s.mass), far(&|s| s.live), far(&|s| s.folded));
        // Every hit is an M5+ of the window, in its own cell and at its own issue.
        let start = set.starts[b];
        let hits: Vec<&Spot> = y.iter().filter(|s| s.event.is_some()).collect();
        let wrong = hits.iter().filter(|s| {
            let e = &set.w.all[s.event.unwrap()];
            e.mag < 5. || set.w.grid.index(e.lat, e.lon) != s.cell
                || start + ((e.time - start) / days).floor() * days != s.issue
                || !(s.issue <= e.time && e.time < s.issue + days)
        });
        let end = start + ((set.ends[b] - start) / days).floor() * days;
        let due = set.w.all.iter().filter(|e| e.mag >= 5. && e.time >= start && e.time < end).count();
        println!("       hits {} of {due} M5+ in the window, wrongly placed {}", hits.len(), wrong.count());
    }
    Ok(())
}

/// Forecast counts for any cells of one window: physics, then forests.
#[allow(clippy::too_many_arguments)]
fn at_spots(
    set: &Setup,
    book: &Book,
    blocks: &[Block],
    v: &Variant,
    b: usize,
    seen: &Seen,
    grove: &Fitted,
    spots: &[Spot],
) -> Vec<[f64; 2]> {
    let x: Vector = std::array::from_fn(|i| seen.x.get(i).copied().unwrap_or([0., -40.][i / 18]));
    let t = Theta::new(&x);
    let every: Vec<&Block> = blocks[..=b].iter().collect();
    let k = Kernels::new(book, &t, 0..blocks[b].parents().end);
    let links = Links::new(book, &t, &k, &every, v.honest);
    let q = blocks[b].powers(book, &t);
    let parts: Vec<&[Spot]> = spots.chunks(500).collect();
    parallel::map(&parts, |part| {
        part.iter()
            .map(|s| {
                let at = (s.cell, s.issue);
                let c = view(book, &t, &k, &blocks[b], &q, &links, v.zones, at);
                let p = seen.pace.as_ref();
                let f = features(book, &set.w.grid, &k, &blocks[b], &q, &c, p, at);
                let n = c.count(p);
                [n, n * grove.log(&f).exp()]
            })
            .collect::<Vec<_>>()
    })
    .into_iter()
    .flatten()
    .collect()
}

/// Score both designs with new control cells, drawn from where `m40 early`
/// itself expects earthquakes, and many more of them.
fn fresh(args: &[String]) -> Result<()> {
    let days: f64 = args[1].parse()?;
    let controls: usize = args[2].parse()?;
    let clock = std::time::Instant::now();
    let note = |s: &str| eprintln!("{:6.1} s  {s}", clock.elapsed().as_secs_f64());
    let v = chosen("m40 early");
    let lean = chosen("lean");
    let run = Run::new(&v, days, 2012)?;
    let spots: Vec<Vec<Spot>> = old(&format!("spots-{days}-2012")).ok_or("no spots")?;
    let seen = look(&run.set, &spots, &v, days, TRAINED);
    let plain = look(&run.set, &spots, &lean, days, TRAINED);
    let new = surfaces((v.name, 0), days, &spots, &seen, &[way(F)]).remove(0);
    let goal = surfaces((lean.name, 0), days, &spots, &plain, &[way(20)]).remove(0);
    let few = run.set.blocks(&run.set.book, &run.set.maps, days, lean.smallest, lean.read);
    let (rows_new, rows_goal) = (table(&spots, &seen), table(&spots, &plain));
    note("ready");
    let mut lists: Vec<Vec<Spot>> = vec![];
    // Physics and forests of each design at the new cells.
    let mut found: Vec<Vec<[f64; 4]>> = vec![];
    for b in TESTED..spots.len() {
        let block = &run.blocks[b];
        let s = &seen[b - TRAINED];
        let t = Theta::new(&std::array::from_fn(|i| s.x[i]));
        let k = Kernels::new(&run.book, &t, block.parents());
        let hits = block.targets.len();
        let n = controls * hits;
        let ids: Vec<usize> = block.parents().collect();
        let running = |v: &mut dyn Iterator<Item = f64>| -> Vec<f64> {
            let mut s = 0.;
            v.map(|x| {
                s += x;
                s
            })
            .collect()
        };
        let pick = |sums: &[f64], u: f64| {
            sums.partition_point(|&s| s <= u * sums[sums.len() - 1]).min(sums.len() - 1)
        };
        let cells = run.set.w.grid.len();
        let due = running(&mut ids.iter().map(|&i| offspring(&run.book, &t, block, i)));
        let quiet = running(&mut (0..cells).map(|c| t.quiet(&block.maps, c)));
        let wide = running(&mut (0..cells).map(|c| run.set.wide(b, c)));
        let span = &block.span;
        let length = span.end - span.start;
        let total = t.mu * length + due[due.len() - 1];
        let issues = (length / days).round();
        let mut rng = Rng::new(9001 + b as u64);
        const NARROW: f64 = 0.8;
        let mut out: Vec<Spot> = (0..n)
            .map(|_| {
                let broad = rng.unit() >= NARROW;
                let (cell, issue) = if broad || rng.unit() * total < t.mu * length {
                    let cell = pick(if broad { &wide } else { &quiet }, rng.unit());
                    (cell, span.issue(span.start + rng.unit() * (length - 1e-6)))
                } else {
                    let i = ids[pick(&due, rng.unit())];
                    let e = &run.book.events[i];
                    let slots = run.book.slots(i);
                    let parts = running(&mut slots.clone().map(|s| k.part(s)));
                    let cell = run.book.cell(slots.start + pick(&parts, rng.unit()) as u32);
                    let d = t.decay(e.mag);
                    let [from, to] = block.ages(&run.book, i);
                    let (a, z) = (left(d, from), left(d, to));
                    let u = z + rng.unit() * (a - z);
                    let age = d[0] * ((-u.ln() / d[1]).exp() - 1.);
                    let time = (e.time + age).clamp(e.time + from, e.time + to - 1e-6);
                    (cell, span.issue(time))
                };
                Spot { cell, issue, event: None, mass: 0., live: 0., folded: 0. }
            })
            .collect();
        let parts: Vec<&[Spot]> = out.chunks(500).collect();
        let mass: Vec<f64> = parallel::map(&parts, |p| {
            p.iter()
                .map(|s| {
                    let c = count(&run.book, &t, &k, block, s.cell, s.issue);
                    let w = run.set.wide(b, s.cell) / issues;
                    1. / (n as f64 * (NARROW * c / total + (1. - NARROW) * w))
                })
                .collect::<Vec<_>>()
        })
        .into_iter()
        .flatten()
        .collect();
        out.iter_mut().zip(mass).for_each(|(s, m)| s.mass = m);
        let g = Fitted::new(way(F).1, &rows_new, b - TRAINED, 0);
        let h = Fitted::new(way(20).1, &rows_goal, b - TRAINED, 0);
        let x = at_spots(&run.set, &run.book, &run.blocks, &v, b, s, &g, &out);
        let y = at_spots(&run.set, &run.set.book, &few, &lean, b, &plain[b - TRAINED], &h, &out);
        let sum = |k: usize, v: &[[f64; 2]]| -> [f64; 2] {
            let each: Vec<f64> = out.iter().zip(v).map(|(s, c)| s.mass * c[k]).collect();
            let (n, all) = (each.len() as f64, each.iter().sum::<f64>());
            [all, each.iter().map(|e| (e - all / n).powi(2)).sum::<f64>().sqrt()]
        };
        let before: Vec<f64> = out.iter().map(|s| s.mass * count(&run.book, &t, &k, block, s.cell, s.issue)).collect();
        let was = |c: &[f64]| -> f64 { spots[b].iter().zip(c).map(|(s, c)| s.mass * c).sum() };
        println!("  {} recorded {hits}. No learning: exact {total:.1}, new cells {:.1}", first_year(b), before.iter().sum::<f64>());
        println!("       m40 early physics {:.0} +- {:.0}, was {:.0}; forests {:.0} +- {:.0}, was {:.0}", sum(0, &x)[0], sum(0, &x)[1], was(&s.count), sum(1, &x)[0], sum(1, &x)[1], was(&new[b - TESTED]));
        println!("       lean physics {:.0} +- {:.0}, was {:.0}; forests {:.0} +- {:.0}, was {:.0}", sum(0, &y)[0], sum(0, &y)[1], was(&plain[b - TRAINED].count), sum(1, &y)[0], sum(1, &y)[1], was(&goal[b - TESTED]));
        found.push(x.iter().zip(&y).map(|(x, y)| [x[0], x[1], y[0], y[1]]).collect());
        lists.push(out);
        note(&first_year(b).to_string());
    }
    let grid = &run.set.w.grid;
    let tested = &spots[TESTED..];
    // Real earthquakes as before, then the new cells.
    let joined: Vec<Vec<Spot>> = tested.iter().zip(&lists).map(|(a, b)| {
        a.iter().filter(|s| s.event.is_some()).chain(b).cloned().collect()
    }).collect();
    let join = |at: &dyn Fn(usize) -> Vec<f64>, k: usize| -> Vec<Vec<f64>> {
        (0..tested.len()).map(|w| {
            let hits = tested[w].iter().zip(at(w)).filter(|(s, _)| s.event.is_some()).map(|v| v.1);
            hits.chain(found[w].iter().map(|f| f[k])).collect()
        }).collect()
    };
    let counts = [
        join(&|w| seen[w + TESTED - TRAINED].count.clone(), 0),
        join(&|w| new[w].clone(), 1),
        join(&|w| plain[w + TESTED - TRAINED].count.clone(), 2),
        join(&|w| goal[w].clone(), 3),
    ];
    let slices: Vec<&[Spot]> = joined.iter().map(Vec::as_slice).collect();
    let score = |name: &str, s: &[&[Spot]], a: &[Vec<f64>], b: &[Vec<f64>]| {
        let a: Vec<&[f64]> = a.iter().map(Vec::as_slice).collect();
        let b: Vec<&[f64]> = b.iter().map(Vec::as_slice).collect();
        crate::trial::show(name, gain(grid, s, &a, &b));
    };
    println!("{days} days, {controls} new cells for each earthquake");
    score("physics over lean", &slices, &counts[0], &counts[2]);
    score("forests, no level", &slices, &counts[1], &counts[3]);
    // The level each forecast really had, from the old cells.
    let level = |raw: &[Vec<f64>], more: &[Vec<f64>]| -> Vec<Vec<f64>> {
        let still: Vec<Vec<Spot>> = joined.iter().map(|l| l.iter().map(|s| Spot { mass: 0., event: None, ..s.clone() }).collect()).collect();
        let mut all: Vec<&[Spot]> = tested.iter().map(Vec::as_slice).collect();
        all.extend(still.iter().map(Vec::as_slice));
        let counts: Vec<Vec<f64>> = raw.iter().chain(more).cloned().collect();
        correct(grid, &all, &counts, days, LEVEL).split_off(tested.len())
    };
    let (a, b) = (level(&new, &counts[1]), level(&goal, &counts[3]));
    score("full, level as it was", &slices, &a, &b);
    let (c, d) = (correct(grid, &slices, &counts[1], days, LEVEL), correct(grid, &slices, &counts[3], days, LEVEL));
    score("full, level from the new cells", &slices, &c, &d);
    let shift = |x: &[Vec<f64>], y: &[Vec<f64>]| -> f64 {
        x.iter().flatten().zip(y.iter().flatten()).map(|(x, y)| (x / y).ln().abs()).fold(0., f64::max)
    };
    println!("  the level moves by at most {:.4} in the log for m40 early, {:.4} for lean", shift(&a, &c), shift(&b, &d));
    Ok(())
}

/// Sum both forecasts over every cell of the globe, at every `stride`th issue,
/// and compare with what the scored control cells give at those issues.
fn exact(args: &[String]) -> Result<()> {
    let days: f64 = args[1].parse()?;
    let stride: usize = args[2].parse()?;
    let clock = std::time::Instant::now();
    let note = |s: &str| eprintln!("{:6.1} s  {s}", clock.elapsed().as_secs_f64());
    let (v, lean) = (chosen("m40 early"), chosen("lean"));
    let run = Run::new(&v, days, 2012)?;
    let spots: Vec<Vec<Spot>> = old(&format!("spots-{days}-2012")).ok_or("no spots")?;
    let seen = look(&run.set, &spots, &v, days, TRAINED);
    let plain = look(&run.set, &spots, &lean, days, TRAINED);
    let new = surfaces((v.name, 0), days, &spots, &seen, &[way(F)]).remove(0);
    let goal = surfaces((lean.name, 0), days, &spots, &plain, &[way(20)]).remove(0);
    let few = run.set.blocks(&run.set.book, &run.set.maps, days, lean.smallest, lean.read);
    let (rows_new, rows_goal) = (table(&spots, &seen), table(&spots, &plain));
    let cells = run.set.w.grid.len();
    let mut all = [[0.; 2]; 4];
    let mut kept: Vec<String> = vec!["window,issue,physics,forests,lean physics,lean forests".into()];
    // One window only, if its first year is given.
    let one: Option<i64> = args.get(3).and_then(|v| v.parse().ok());
    for b in (TESTED..spots.len()).filter(|&b| one.is_none_or(|y| y == first_year(b))) {
        let g = Fitted::new(way(F).1, &rows_new, b - TRAINED, 0);
        let h = Fitted::new(way(20).1, &rows_goal, b - TRAINED, 0);
        let span = run.blocks[b].span;
        let issues = ((span.end - span.start) / days).round() as usize;
        let when: Vec<f64> = (0..issues).step_by(stride).map(|n| span.start + n as f64 * days).collect();
        assert!(when.len() * cells < 200_000_000);
        let list: Vec<Spot> = when
            .iter()
            .flat_map(|&issue| {
                (0..cells).map(move |cell| Spot { cell, issue, event: None, mass: 0., live: 0., folded: 0. })
            })
            .collect();
        let x = at_spots(&run.set, &run.book, &run.blocks, &v, b, &seen[b - TRAINED], &g, &list);
        let y = at_spots(&run.set, &run.set.book, &few, &lean, b, &plain[b - TRAINED], &h, &list);
        let mut sums = [[0.; 2]; 4];
        for (n, t) in when.iter().enumerate() {
            let part = |v: &[[f64; 2]], k: usize| v[n * cells..(n + 1) * cells].iter().map(|c| c[k]).sum::<f64>();
            let four = [part(&x, 0), part(&x, 1), part(&y, 0), part(&y, 1)];
            kept.push(format!("{},{t},{},{},{},{}", first_year(b), four[0], four[1], four[2], four[3]));
            (0..4).for_each(|k| sums[k][0] += four[k]);
        }
        let at: std::collections::HashSet<u64> = when.iter().map(|t| t.to_bits()).collect();
        let was = [&seen[b - TRAINED].count, &new[b - TESTED], &plain[b - TRAINED].count, &goal[b - TESTED]];
        for (k, c) in was.iter().enumerate() {
            let here = spots[b].iter().zip(*c).filter(|(s, _)| at.contains(&s.issue.to_bits()));
            sums[k][1] = here.map(|(s, c)| s.mass * c).sum();
            all[k][0] += sums[k][0];
            all[k][1] += sums[k][1];
        }
        println!("  {} {} issues, every cell / scored cells: {}", first_year(b), when.len(),
            sums.map(|s| format!("{:.1} / {:.1}", s[0], s[1])).join("   "));
        note(&first_year(b).to_string());
    }
    println!("  all: m40 early physics, forests, lean physics, forests: {}",
        all.map(|s| format!("{:.1} / {:.1}", s[0], s[1])).join("   "));
    let path = crate::data::root().join(format!(".cache/soon-audit/exact-{days}-{stride}{}.csv", one.map_or(String::new(), |y| format!("-{y}"))));
    std::fs::write(path, kept.join("\n") + "\n")?;
    Ok(())
}

/// Score with ten independent sets of control cells drawn exactly as the
/// scored ones were (the first set is the scored one), to see how much the
/// reported gain owes to the draw.
fn draws(args: &[String]) -> Result<()> {
    let days: f64 = args[1].parse()?;
    const SETS: usize = 10;
    let (v, lean) = (chosen("m40 early"), chosen("lean"));
    let run = Run::new(&v, days, 2012)?;
    let spots: Vec<Vec<Spot>> = old(&format!("spots-{days}-2012")).ok_or("no spots")?;
    let seen = look(&run.set, &spots, &v, days, TRAINED);
    let plain = look(&run.set, &spots, &lean, days, TRAINED);
    let new = surfaces((v.name, 0), days, &spots, &seen, &[way(F)]).remove(0);
    let goal = surfaces((lean.name, 0), days, &spots, &plain, &[way(20)]).remove(0);
    let few = run.set.blocks(&run.set.book, &run.set.maps, days, lean.smallest, lean.read);
    let (rows_new, rows_goal) = (table(&spots, &seen), table(&spots, &plain));
    let many = run.set.spots(days, 6 * SETS)?;
    let grid = &run.set.w.grid;
    let tested: Vec<&[Spot]> = spots[TESTED..].iter().map(Vec::as_slice).collect();
    let mut hits = [0.; 3];
    let mut n = 0.;
    let mut due = [[0.; 3]; SETS];
    for b in TESTED..spots.len() {
        let real = spots[b].iter().filter(|s| s.event.is_some()).count();
        let list = &many[b][real..];
        assert_eq!(list.len(), 6 * SETS * real);
        assert!(list.iter().zip(&spots[b][real..]).all(|(a, b)| a.cell == b.cell && a.issue == b.issue));
        let g = Fitted::new(way(F).1, &rows_new, b - TRAINED, 0);
        let h = Fitted::new(way(20).1, &rows_goal, b - TRAINED, 0);
        let x = at_spots(&run.set, &run.book, &run.blocks, &v, b, &seen[b - TRAINED], &g, list);
        let y = at_spots(&run.set, &run.set.book, &few, &lean, b, &plain[b - TRAINED], &h, list);
        // The level each forecast had at each issue, from the scored cells.
        let still: Vec<Spot> = list.iter().map(|s| Spot { mass: 0., event: None, ..s.clone() }).collect();
        let level = |raw: &[Vec<f64>]| -> Vec<Vec<f64>> {
            let mut lists = tested.clone();
            lists.push(&still);
            let mut c = raw.to_vec();
            c.push(vec![1.; still.len()]);
            correct(grid, &lists, &c, days, LEVEL)
        };
        let (a, z) = (level(&new), level(&goal));
        let (up, down) = (a.last().unwrap(), z.last().unwrap());
        for (i, s) in list.iter().enumerate() {
            let m = s.mass * SETS as f64;
            let d = &mut due[i / (6 * real)];
            d[0] += m * (x[i][0] - y[i][0]);
            d[1] += m * (x[i][1] - y[i][1]);
            d[2] += m * (x[i][1] * up[i] - y[i][1] * down[i]);
        }
        let w = b - TESTED;
        for i in 0..real {
            hits[0] += (seen[b - TRAINED].count[i] / plain[b - TRAINED].count[i]).ln();
            hits[1] += (new[w][i] / goal[w][i]).ln();
            hits[2] += (a[w][i] / z[w][i]).ln();
            n += 1.;
        }
        eprintln!("{}", first_year(b));
    }
    println!("{days} days: gain over the finished design with each set of six cells per earthquake");
    for (k, name) in ["physics over lean", "forests, no level", "full"].iter().enumerate() {
        let each: Vec<f64> = due.iter().map(|d| (hits[k] - d[k]) / n).collect();
        let mean = each.iter().sum::<f64>() / SETS as f64;
        let sd = (each.iter().map(|e| (e - mean).powi(2)).sum::<f64>() / (SETS as f64 - 1.)).sqrt();
        let text: Vec<String> = each.iter().map(|e| format!("{e:+.4}")).collect();
        println!("  {name:20} {}   mean {mean:+.4}, spread {sd:.4}", text.join(" "));
    }
    Ok(())
}

/// The choices between designs that the notes report, again with ten sets of
/// control cells: the full pipeline of each, level as it was.
fn designs(args: &[String]) -> Result<()> {
    let days: f64 = args[1].parse()?;
    const SETS: usize = 10;
    let list = [("m40 early", F), ("m40 early", 20), ("m45 early", F), ("lean", 20)];
    let spots: Vec<Vec<Spot>> = old(&format!("spots-{days}-2012")).ok_or("no spots")?;
    let tested: Vec<&[Spot]> = spots[TESTED..].iter().map(Vec::as_slice).collect();
    let many = Setup::new(2012, false)?.spots(days, 6 * SETS)?;
    // For each design and window: log counts of real earthquakes, then
    // expected totals of each set.
    let mut logs: Vec<Vec<f64>> = vec![];
    let mut dues: Vec<[f64; SETS]> = vec![];
    for (name, columns) in list {
        let v = chosen(name);
        let run = Run::new(&v, days, 2012)?;
        let seen = look(&run.set, &spots, &v, days, TRAINED);
        let raw = surfaces((v.name, 0), days, &spots, &seen, &[way(columns)]).remove(0);
        let rows = table(&spots, &seen);
        let level = correct(&run.set.w.grid, &tested, &raw, days, LEVEL);
        let (mut log, mut due) = (vec![], [0.; SETS]);
        for b in TESTED..spots.len() {
            let real = spots[b].iter().filter(|s| s.event.is_some()).count();
            let cells = &many[b][real..];
            let g = Fitted::new(way(columns).1, &rows, b - TRAINED, 0);
            let x = at_spots(&run.set, &run.book, &run.blocks, &v, b, &seen[b - TRAINED], &g, cells);
            let still: Vec<Spot> = cells.iter().map(|s| Spot { mass: 0., event: None, ..s.clone() }).collect();
            let mut lists = tested.clone();
            lists.push(&still);
            let mut c = raw.clone();
            c.push(vec![1.; still.len()]);
            let up = correct(&run.set.w.grid, &lists, &c, days, LEVEL).pop().unwrap();
            for (i, s) in cells.iter().enumerate() {
                due[i / (6 * real)] += s.mass * SETS as f64 * x[i][1] * up[i];
            }
            log.extend(level[b - TESTED][..real].iter().map(|c| c.ln()));
        }
        eprintln!("{name} {columns}");
        logs.push(log);
        dues.push(due);
    }
    for (i, j) in [(0, 3), (0, 1), (0, 2), (2, 3)] {
        let n = logs[i].len() as f64;
        let hit = logs[i].iter().zip(&logs[j]).map(|(a, b)| a - b).sum::<f64>();
        let each: Vec<f64> = (0..SETS).map(|k| (hit - dues[i][k] + dues[j][k]) / n).collect();
        let mean = each.iter().sum::<f64>() / SETS as f64;
        let sd = (each.iter().map(|e| (e - mean).powi(2)).sum::<f64>() / (SETS as f64 - 1.)).sqrt();
        let text: Vec<String> = each.iter().map(|e| format!("{e:+.4}")).collect();
        println!("  {:?} over {:?}: {}   mean {mean:+.4}, spread {sd:.4}", list[i], list[j], text.join(" "));
    }
    Ok(())
}

pub fn run(args: &[String]) -> Result<()> {
    match args[0].as_str() {
        "audit-designs" => designs(args),
        "audit-draws" => draws(args),
        "audit-exact" => exact(args),
        "audit-spots" => redraw(args),
        "audit-fresh" => fresh(args),
        "audit-cut" => cuts(args),
        _ => Err("no such check".into()),
    }
}
