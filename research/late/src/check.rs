//! Checks on the real catalog, all on issues before 2014.
//!
//! `late same <days>` gives every report a time of listing equal to its origin and
//! every share the value one. Then all that can equal ../soon must do so to the last
//! digit. `late cut <days> <dates>` deletes from every table each report listed at
//! an issue or later, works out maps, pace, counts and features anew, and compares
//! them with those of the whole table. `late level <days> <dates>` does the same for
//! the level correction. `late rebuilt <days> from=<folder> <dates>`
//! compares with what the frozen code says when given only what was listed.
use crate::arms::{Arm, Bench, ARMS};
use crate::data::{timestamp, year, Result};
use crate::engine::{Block, Book};
use crate::known::{Listing, Shares};
use crate::learn::{Pace, F, KEPT, STEADY};
use crate::level::Factors;
use crate::sheet::HELD;
use crate::trial::{
    first_year, needed, places, Given, Seen, Setup, Sight, Spot, Variant, HALVES, LEAN, LEVEL,
    TESTED, TRAINED,
};
use std::sync::Arc;

/// Largest relative difference between two lists.
fn off(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len());
    let far = |(a, b): (&f64, &f64)| {
        if a.to_bits() == b.to_bits() {
            return 0.;
        }
        (a - b).abs() / a.abs().max(b.abs()).max(1e-9)
    };
    a.iter().zip(b).map(far).fold(0., f64::max)
}

/// `Setup` with every report listed as it strikes.
pub fn prompt() -> Given {
    Given {
        listing: Arc::new(Listing::prompt()),
        shares: Some(Arc::new(Shares::prompt())),
        finished: false,
        replay: true,
    }
}

pub fn same(bench: &Bench) -> Result<()> {
    println!(
        "{} days, largest relative difference from ../soon",
        bench.days
    );
    for v in &HALVES {
        let whole = bench.complete(v);
        for arm in [Arm::Unchanged, Arm::Aware, Arm::Retrained] {
            let part = bench.part(&[arm], v).swap_remove(0);
            let sums = part.sum.iter().zip(&whole).map(|(a, b)| off(a, b));
            let physics = (TESTED..bench.spots.len())
                .zip(&part.physics)
                .map(|(b, p)| {
                    let was = Seen::given(v.name, bench.days, b, &bench.spots);
                    off(p, &was.count)
                });
            println!(
                "  {}, {}: physics {:.1e}, after forests {:.1e} at {} cells",
                v.name,
                arm.name(),
                physics.fold(0., f64::max),
                sums.fold(0., f64::max),
                whole.iter().map(Vec::len).sum::<usize>()
            );
        }
    }
    let part = bench.part(&[Arm::Large], &LEAN).swap_remove(0);
    let days = bench.days;
    let windows = TESTED..bench.spots.len();
    let of = |b: usize| {
        let (year, size) = (first_year(b), bench.spots[b].len());
        format!("four forests, 20 features-lean-{days}-{year}-{size}")
    };
    let near = windows.clone().map(|b| needed::<Vec<f64>>(&of(b)));
    let far = windows.map(|b| needed::<Vec<f64>>(&format!("60 from old, exact, {}", of(b))));
    let sums = part.sum.iter().zip(near.chain(far));
    let sums: Vec<f64> = sums.map(|(a, b)| off(a, &b)).collect();
    // The older code of ../next worked out the scored cells, and ../soon the new ones.
    let [old, new] = [&sums[..sums.len() / 2], &sums[sums.len() / 2..]]
        .map(|v| v.iter().copied().fold(0., f64::max));
    println!("  lean, large: new cells {new:.1e}, scored cells of ../next {old:.1e}");
    let last = bench.arms(&[Arm::Complete, Arm::Unchanged, Arm::Aware, Arm::Retrained])?;
    for (arm, (counts, _)) in &last {
        let each = counts.iter().zip(&last[&Arm::Complete].0);
        let most = each.map(|(a, b)| off(a, b)).fold(0., f64::max);
        println!("  {}, with its level: {most:.1e}", arm.name());
    }
    Ok(())
}

/// Cells near an issue, from both draws, and how often they are asked for.
fn some(bench: &Bench, b: usize, time: f64) -> Vec<(usize, f64)> {
    let near = |s: &&Spot| (time - 3.5..time + 0.5).contains(&s.issue);
    let all = bench.spots[b].iter().chain(&bench.cells[b - TESTED]);
    let mut out: Vec<Spot> = all.filter(near).cloned().collect();
    // All of the cells of the other issues too, now for the issue itself.
    out.iter_mut().for_each(|s| s.issue = time);
    places(&out)
}

/// `whole` compares every row of the earlier windows as well, from which the
/// forests are grown.
pub fn cut(bench: &Bench, dates: &[&str], whole: bool) -> Result<()> {
    println!("{} days, listing {}", bench.days, bench.set.given.tag());
    println!("largest relative difference in the pace, the counts and the features");
    for date in dates {
        let time = timestamp(&format!("{date}T00:00:00Z")).ok_or("a date like 2004-12-27")?;
        if time >= year(HELD) {
            return Err(format!("no issue of {HELD} or later").into());
        }
        let b = bench.set.starts.partition_point(|s| *s < time) - 1;
        let less = bench.set.cut(time, false)?;
        compare(bench, &less, (Arm::Large, &LEAN), (date, time, b), whole);
        for v in &HALVES {
            for arm in [Arm::Unchanged, Arm::Retrained] {
                compare(bench, &less, (arm, v), (date, time, b), whole);
            }
        }
    }
    Ok(())
}
fn compare(
    bench: &Bench,
    less: &Setup,
    (arm, v): (Arm, &Variant),
    (date, time, b): (&str, f64, usize),
    whole: bool,
) {
    struct Side<'a> {
        set: &'a Setup,
        book: Option<Book>,
        blocks: Vec<Block>,
    }
    let shares = bench
        .set
        .given
        .shares
        .clone()
        .filter(|_| arm == Arm::Retrained);
    let sides = [&bench.set, less].map(|set| {
        let book = set.merged(v, shares.clone());
        let read = book.as_ref().unwrap_or(&set.book);
        let blocks = set.blocks(read, &set.maps_for(v), bench.days, v.smallest);
        Side { set, book, blocks }
    });
    let [all, known] = sides
        .each_ref()
        .map(|s| s.book.as_ref().unwrap_or(&s.set.book));
    let struck = all.before(time);
    let from = if whole { TRAINED } else { b };
    let mut most = [0.; 3];
    // Which features differ at all.
    let mut moved = std::collections::BTreeSet::new();
    let mut n = 0;
    // Aware reads the published pace, and retrained learns its own.
    for p in from..=b {
        let was = Seen::given(v.name, bench.days, p, &bench.spots);
        let mut at: Vec<(usize, f64)> = places(&bench.spots[p]);
        at.retain(|a| a.1 <= time);
        if p == b {
            at.extend(some(bench, b, time));
        }
        n += at.len();
        let found = sides.each_ref().map(|s| {
            let book = s.book.as_ref().unwrap_or(&s.set.book);
            let sight = Sight::new(s.set, book, &s.blocks[..=p], v, &was.vector());
            let known = was.pace.unwrap_or(STEADY);
            let paces: Vec<Pace> = match arm {
                Arm::Retrained => vec![known, sight.learn(p, &bench.spots)],
                _ => vec![known],
            };
            let read = paces.iter().flat_map(|x| sight.read(p, &at, x));
            let (counts, features): (Vec<f64>, Vec<[f64; F]>) = read.unzip();
            [paces.concat(), counts, features.concat()]
        });
        for (k, most) in most.iter_mut().enumerate() {
            *most = f64::max(*most, off(&found[0][k], &found[1][k]));
        }
        let each = found[0][2].iter().zip(&found[1][2]).enumerate();
        moved.extend(each.filter(|v| v.1 .0 != v.1 .1).map(|v| v.0 % F));
    }
    let name = match arm {
        Arm::Retrained => "aware and retrained".to_string(),
        a => a.name(),
    };
    let [x, count, feature] = most;
    println!(
        "  {date}, {}, {name}: {x:.1e} {count:.1e} {feature:.1e} at {n} cells and issues",
        v.name
    );
    println!(
        "      without {} reports, {} of which had struck. Features that differ: {moved:?}",
        all.events.len() - known.events.len(),
        struck - known.events.len()
    );
}

/// The level correction of every arm at some issues, from every report and without
/// those listed at an issue or later. The two must be the same.
pub fn level(bench: &Bench, dates: &[&str]) -> Result<()> {
    println!("{} days, listing {}", bench.days, bench.set.given.tag());
    println!("level at an issue, off by how much without later reports, earthquakes hidden,");
    println!("and the level if every earthquake counted at once");
    for (arm, (counts, _)) in bench.raw(&ARMS[1..])? {
        for date in dates {
            let time = timestamp(&format!("{date}T00:00:00Z")).ok_or("a date like 2004-12-27")?;
            if time >= year(HELD) {
                return Err(format!("no issue of {HELD} or later").into());
            }
            bench.level(arm, |spots, waiting| {
                let at = |spots: &[&[Spot]], counts: &[Vec<f64>]| {
                    Factors::new(spots, counts, bench.days, LEVEL, waiting).at(time)
                };
                // The latest forecasts still run at the issue, or end just then.
                let keep = |s: &Spot, told: f64| s.issue < time && told < time;
                let (mut left, mut some, mut early, mut hidden) = (vec![], vec![], vec![], 0);
                for (s, c) in spots.iter().zip(&counts) {
                    let told = |s: &Spot| if s.event.is_some() { s.told } else { 0. };
                    let all = s.iter().zip(c).filter(|v| keep(v.0, told(v.0)));
                    let (a, b): (Vec<Spot>, Vec<f64>) = all.map(|(s, c)| (s.clone(), *c)).unzip();
                    let gone = |s: &&Spot| keep(s, 0.) && !keep(s, told(s));
                    hidden += s.iter().filter(gone).count();
                    left.push(a);
                    some.push(b);
                    let now = |s: &Spot| Spot {
                        told: 0.,
                        ..s.clone()
                    };
                    early.push(s.iter().map(now).collect::<Vec<_>>());
                }
                let [left, early] =
                    [&left, &early].map(|v| v.iter().map(Vec::as_slice).collect::<Vec<_>>());
                let whole = at(spots, &counts);
                println!(
                    "  {date}, {}: {whole:.4}, {:.1e}, {hidden}, {:.4}",
                    arm.name(),
                    off(&[whole], &[at(&left, &some)]),
                    Factors::new(&early, &counts, bench.days, LEVEL, None).at(time)
                );
            });
        }
    }
    Ok(())
}

/// Compare *unchanged* with what the frozen code said when it was given only the
/// reports listed by an issue (exact.rs), at every cell of the Earth.
pub fn rebuilt(bench: &Bench, folder: &std::path::Path, dates: &[&str]) -> Result<()> {
    let read = |name: String| -> Result<Vec<f64>> {
        let bytes = std::fs::read(folder.join(&name)).map_err(|e| format!("{name}: {e}"))?;
        let each = bytes.chunks_exact(8);
        Ok(each
            .map(|b| f64::from_le_bytes(b.try_into().unwrap()))
            .collect())
    };
    let n = bench.set.grid.len();
    println!("largest relative differences from the frozen code");
    // It draws the regional map of a window with every earlier map drawn anew. Here
    // earlier maps stay as they were. Drawn its way, the two should be the same.
    for (p, start) in bench.set.starts.iter().enumerate() {
        let Ok(own) = read(format!("region-{p}")) else {
            break;
        };
        let anew = bench.set.cut(start + 1e-6, true)?.regions();
        let far = |v: &[f64]| {
            own.iter()
                .zip(v)
                .map(|(a, b)| (a - b).abs())
                .fold(0., f64::max)
        };
        println!(
            "  regional map of {}: {:.1e} in the log, {:.1e} when drawn its way",
            first_year(p),
            far(&bench.set.maps[p].region),
            far(&anew[p])
        );
    }
    for (k, v) in HALVES.iter().enumerate() {
        let book = bench.set.merged(v, None).ok_or("a book")?;
        let maps = bench.set.maps_for(v);
        let blocks = bench.set.blocks(&book, &maps, bench.days, v.smallest);
        for (p, m) in maps.iter().enumerate() {
            let Ok(all) = read(format!("maps-{k}-{p}")) else {
                break;
            };
            let mine = m.quiet.iter().chain([&m.depth, &m.cluster, &m.region]);
            let each = mine.zip(all.chunks(n)).map(|(a, b)| off(a, b));
            println!(
                "  maps of {}: {:.1e}",
                first_year(p),
                each.fold(0., f64::max)
            );
        }
        for date in dates {
            let time = timestamp(&format!("{date}T00:00:00Z")).ok_or("a date like 2004-12-27")?;
            if time >= year(HELD) {
                return Err(format!("no issue of {HELD} or later").into());
            }
            let b = bench.set.starts.partition_point(|s| *s < time) - 1;
            let was = Seen::given(v.name, bench.days, b, &bench.spots);
            let sight = Sight::new(&bench.set, &book, &blocks[..=b], v, &was.vector());
            let at: Vec<(usize, f64)> = (0..n).map(|c| (c, time)).collect();
            let mine = sight.read(b, &at, &was.pace.unwrap_or(STEADY));
            // Forests read the features that ../soon has.
            let old = KEPT + 1;
            let flat: Vec<f64> = mine
                .iter()
                .flat_map(|(c, f)| std::iter::once(*c).chain(f[..KEPT].iter().copied()))
                .collect();
            let exact = read(format!("{k}-{date}"))?;
            let [x, y] = [&flat, &exact].map(|v| v.chunks(old).map(|r| r[0]).collect::<Vec<_>>());
            let all = &bench.set.all.all;
            let hits: Vec<usize> = (all.iter())
                .filter(|e| e.mag >= 4.95 && (time..time + bench.days).contains(&e.time))
                .map(|e| bench.set.grid.index(e.lat, e.lon))
                .collect();
            let ln = |c: &usize| (x[*c] / y[*c]).ln().abs();
            println!(
                "  {date}, {}: total {:.6} of the frozen {:.3}, cells {:.1e}, features {:.1e}, {} cells with M5+ {:.1e}",
                v.name,
                x.iter().sum::<f64>() / y.iter().sum::<f64>(),
                y.iter().sum::<f64>(),
                off(&x, &y),
                off(&flat, &exact),
                hits.len(),
                hits.iter().map(ln).fold(0., f64::max)
            );
        }
    }
    Ok(())
}
