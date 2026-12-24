//! The design of the first week as a forecast fixed in advance, for the 2027
//! test.
//!
//! `soon freeze <days>` (freeze.rs) fits it to everything through 2026-12-21 and
//! saves it in research/soon/2027. The same steps save the forecast as it stood
//! before 2026 in .cache/soon/2026, for a rehearsal.
//!
//! `soon issue <folder> <days> <start> <end> <events.csv or -> <out>` reads a
//! saved forecast, fits nothing, and writes the expected count of every cell
//! for every issue. It needs the folder and data/, and nothing in .cache/. Later
//! events need no depth, and none is read.
use crate::data::{self, timestamp, Quake, Result};
use crate::engine::{Block, Book, Kernels, Maps, Powers, Theta, Vector, LESS};
use crate::geo::unit;
use crate::grid::Grid;
use crate::learn::{features, view, Links, Moment, Pace, ALONE};
use crate::level::{Ledger, Level};
use crate::mix::variant;
use crate::reference::Span;
use crate::study::World;
use crate::trees::Grove;
use crate::trial::{merged, Setup, Variant, LEVEL};
use curved_patches::parallel;
use serde_json::json;
use std::io::Write;
use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

/// One time window's forecast. The maps and both tables of earthquakes that
/// data/ leaves out are shared and saved beside it.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Frozen {
    pub days: f64,
    /// Data before this time shaped the forecast, in days since 1970.
    pub through: f64,
    /// Starts of the two-year windows before it. Their maps say how earlier
    /// earthquakes were shared out among those that may have triggered them.
    pub windows: Vec<f64>,
    /// Fitted to 1992-1999. The regional maps of those windows follow from it.
    pub early: Vector,
    /// Forecasts that are averaged.
    pub parts: Vec<Part>,
    /// When each forecast of the year before ended, what it recorded and what
    /// it expected. The level correction starts from these.
    pub ledger: Vec<[f64; 3]>,
}
/// A variant of the physics with its fits, what it learned about sequences and
/// its forests.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Part {
    pub variant: String,
    pub x: Vector,
    pub pace: Pace,
    pub forests: Forests,
}
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Forests {
    /// Sets of forests, each of which gives a count. The counts are averaged.
    Own(Vec<Grove>),
    /// Forests trained on this time window's rows, then those trained on the rows
    /// of all three, which read the length of the window last (joint.rs). Their
    /// logs are averaged.
    Joint([Grove; 2]),
}
impl Forests {
    /// What multiplies the physics at some places.
    pub fn factors(&self, x: &[Vec<f64>], days: f64) -> Vec<f64> {
        match self {
            Self::Own(sets) => {
                let logs: Vec<Vec<f64>> = sets.iter().map(|g| g.logs(x)).collect();
                let one =
                    |i: usize| logs.iter().map(|l| l[i].exp()).sum::<f64>() / logs.len() as f64;
                (0..x.len()).map(one).collect()
            }
            Self::Joint([own, shared]) => {
                let long = |x: &Vec<f64>| [&x[..], &[days.ln()]].concat();
                let long: Vec<Vec<f64>> = x.iter().map(long).collect();
                let both = own.logs(x).into_iter().zip(shared.logs(&long));
                both.map(|(a, b)| (0.5 * a + 0.5 * b).exp()).collect()
            }
        }
    }
}

/// Forecasts for every issue, before the level correction.
pub struct Issued {
    pub starts: Vec<f64>,
    /// Counts of the physics and then of the physics with forests, each by issue
    /// and cell. First for the average of all parts, then for each part.
    pub counts: Vec<[Vec<Vec<f32>>; 2]>,
    /// When each ended, what it recorded and what the average with forests
    /// expected.
    pub ledger: Vec<[f64; 3]>,
}

/// The variants of a design. They may differ in what their sequences learn from
/// and in nothing else, so that all read the same earthquakes and maps.
pub fn variants(names: &[&str]) -> Result<Vec<Variant>> {
    let list: Vec<Variant> = names.iter().map(|n| variant(n)).collect();
    let bare = |v: &Variant| Variant {
        name: "",
        form: ALONE,
        like: None,
        alike: false,
        ..v.clone()
    };
    if list.iter().any(|v| !v.learn || bare(v) != bare(&list[0])) {
        return Err("the parts of a design must read the same earthquakes and maps".into());
    }
    Ok(list)
}
impl Frozen {
    fn variants(&self) -> Result<Vec<Variant>> {
        let names: Vec<&str> = self.parts.iter().map(|p| p.variant.as_str()).collect();
        variants(&names)
    }
}

/// What follows from one vector of fits before anything is learned.
struct Fits {
    x: Vector,
    t: Theta,
    k: Kernels,
    links: Links,
    q: Powers,
}

/// Issue a saved forecast every `days` from `start`, leaving out those that
/// end by `after`.
pub fn issue(
    book: &Book,
    grid: &Grid,
    past: &[Arc<Maps>],
    now: &Arc<Maps>,
    f: &Frozen,
    (start, end, after): (f64, f64, f64),
) -> Result<Issued> {
    let list = f.variants()?;
    let v = &list[0];
    let block = |maps: &Arc<Maps>, a: f64, z: f64| {
        let span = Span::new(a, z, f.days);
        Block::new(book, maps.clone(), span, v.smallest, v.read)
    };
    let ids: Vec<usize> = (0..f.windows.len()).collect();
    let mut blocks = parallel::map(&ids, |&i| {
        let next = f.windows.get(i + 1).copied().unwrap_or(start);
        block(&past[i], f.windows[i], next)
    });
    blocks.push(block(now, start, end));
    let every: Vec<&Block> = blocks.iter().collect();
    let b = every[every.len() - 1];
    // Parts that share their fits share all of this.
    let mut fits: Vec<Fits> = vec![];
    for p in &f.parts {
        if !fits.iter().any(|f| f.x == p.x) {
            let t = Theta::new(&p.x);
            let k = Kernels::new(book, &t, 0..b.parents().end);
            let links = Links::new(book, &t, &k, &every, v.honest);
            let q = b.powers(book, &t);
            let x = p.x;
            fits.push(Fits { x, t, k, links, q });
        }
    }
    let of = |p: &Part| {
        fits.iter()
            .find(|f| f.x == p.x)
            .expect("the fits of a part")
    };
    let parts: Vec<(&Part, &Variant, &Fits)> = (f.parts.iter().zip(&list))
        .map(|(p, v)| (p, v, of(p)))
        .collect();
    let n = ((b.span.end - b.span.start) / f.days).round() as usize;
    let starts: Vec<f64> = (0..n)
        .map(|n| b.span.start + n as f64 * f.days)
        .filter(|s| s + f.days > after + 1e-9)
        .collect();
    // A part at the cells of one chunk: its physics, and that with forests.
    let read = |(p, v, f): &(&Part, &Variant, &Fits), m: &Moment, cells: Range<usize>, issue| {
        let one = |cell: usize| {
            let c = view(book, &f.t, &f.k, b, &f.links, m, v.zones, cell);
            let (pace, at) = (Some(&p.pace), (cell, issue));
            let x = features(book, grid, &f.k, b, &f.q, &c, pace, at);
            (c.count(pace), x.to_vec())
        };
        let (physics, x): (Vec<f64>, Vec<Vec<f64>>) = cells.map(one).unzip();
        let up = p.forests.factors(&x, b.span.days);
        let with = physics.iter().zip(up).map(|(c, up)| c * up).collect();
        [physics, with]
    };
    const STEP: usize = 250;
    /// Issues at a time. What every earthquake has shown by each is kept.
    const TOGETHER: usize = 24;
    let blank = || (0..starts.len()).map(|_| Vec::with_capacity(grid.len()));
    let blank = |_| [(); 2].map(|()| blank().collect());
    let mut counts: Vec<[Vec<Vec<f32>>; 2]> = (0..=parts.len()).map(blank).collect();
    let mut due = vec![0.; starts.len()];
    let ids: Vec<usize> = (0..starts.len()).collect();
    for some in ids.chunks(TOGETHER) {
        let shown = parallel::map(some, |&i| -> Vec<Moment> {
            let one = |(_, v, f): &(&Part, &Variant, &Fits)| {
                Moment::new(book, b, &f.q, &f.links, &v.form, starts[i])
            };
            parts.iter().map(one).collect()
        });
        let jobs: Vec<(usize, usize)> = (0..some.len())
            .flat_map(|k| (0..grid.len()).step_by(STEP).map(move |a| (k, a)))
            .collect();
        let found = parallel::map(&jobs, |&(k, a)| -> Vec<[Vec<f64>; 2]> {
            let cells = a..(a + STEP).min(grid.len());
            let each = parts.iter().zip(&shown[k]);
            each.map(|(p, m)| read(p, m, cells.clone(), starts[some[k]]))
                .collect()
        });
        for (&(k, _), chunk) in jobs.iter().zip(&found) {
            let i = some[k];
            for stage in 0..2 {
                for c in 0..chunk[0][stage].len() {
                    let all = chunk.iter().map(|p| p[stage][c]);
                    let mean = all.clone().sum::<f64>() / chunk.len() as f64;
                    due[i] += [0., mean][stage];
                    for (to, v) in counts.iter_mut().zip(std::iter::once(mean).chain(all)) {
                        to[stage][i].push(v as f32);
                    }
                }
            }
        }
    }
    let ledger = starts.iter().zip(due).map(|(&s, due)| {
        let came = |&&i: &&usize| b.span.issue(book.events[i].time) == s;
        let got = b.targets.iter().filter(came).count();
        [s + f.days, got as f64, due]
    });
    Ok(Issued {
        ledger: ledger.collect(),
        starts,
        counts,
    })
}

/// What multiplies each forecast, from those that ended before it was issued.
pub fn factors(before: &[[f64; 3]], issued: &Issued, l: Level) -> Vec<f64> {
    let all = before.iter().chain(&issued.ledger);
    let ledger = Ledger::new(all.map(|v| (v[0], [v[1], v[2]])).collect());
    let level = |&s: &f64| {
        let [got, due] = ledger.between(s - l.days, s);
        (l.prior + got) / (l.prior + due)
    };
    issued.starts.iter().map(level).collect()
}

/// Maps as 32-bit numbers, one after another: four backgrounds, typical depth,
/// clustering and regional productivity.
pub fn pack(m: &Maps) -> Vec<u8> {
    let rest = [&m.depth, &m.cluster, &m.region];
    let all = m.quiet.iter().chain(rest).flatten();
    all.flat_map(|v| (*v as f32).to_le_bytes()).collect()
}
pub fn unpack(bytes: &[u8], cells: usize) -> Result<Maps> {
    if bytes.len() != 7 * 4 * cells {
        return Err("the maps do not match the grid".into());
    }
    let mut all = bytes.chunks_exact(4 * cells).map(|m| -> Vec<f64> {
        let v = m.chunks_exact(4);
        v.map(|b| f64::from(f32::from_le_bytes([b[0], b[1], b[2], b[3]])))
            .collect()
    });
    let mut next = || all.next().unwrap_or_default();
    Ok(Maps {
        quiet: [next(), next(), next(), next()],
        depth: next(),
        cluster: next(),
        region: next(),
    })
}

/// Names in a folder of the maps, of M4.0 to M4.7 since 1990 and of M4.8 and
/// above of 1973-1989.
const MAPS: &str = "maps.bin";
const LITTLE: &str = "small.csv";
const BEFORE: &str = "old.csv";

/// Save one time window's forecast, and beside it the maps and the tables that
/// `from` names, byte for byte. Neither is committed elsewhere.
pub fn save(folder: &Path, f: &Frozen, m: &Maps, from: [&Path; 2]) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    let [little, before] = from.map(std::fs::read);
    for (name, bytes) in [(MAPS, pack(m)), (LITTLE, little?), (BEFORE, before?)] {
        share(&folder.join(name), &bytes)?;
    }
    let text = serde_json::to_string(f)? + "\n";
    std::fs::write(folder.join(format!("{}.json", f.days)), text)?;
    Ok(())
}
/// Write what all time windows read. One saved earlier must have read the same.
fn share(path: &Path, bytes: &[u8]) -> Result<()> {
    match std::fs::read(path) {
        Ok(old) if old != bytes => Err(format!(
            "{} differs from what an earlier freeze saved. Remove the folder and freeze every time window again",
            path.display()
        )
        .into()),
        Ok(_) => Ok(()),
        Err(_) => Ok(std::fs::write(path, bytes)?),
    }
}

/// Later earthquakes: time, place and size. Depth is not a number, so that
/// anything touching it would show.
pub fn later(path: &Path) -> Result<Vec<Quake>> {
    let mut reader = csv::Reader::from_path(path)?;
    let head = reader.headers()?.clone();
    if head.iter().any(|h| h == "depth") {
        return Err("reserved events must not carry depth".into());
    }
    let at = |name: &str| head.iter().position(|h| h == name).ok_or("missing column");
    let [id, time, lat, lon, mag] = [
        at("id")?,
        at("time")?,
        at("latitude")?,
        at("longitude")?,
        at("mag")?,
    ];
    let mut out = vec![];
    for row in reader.records() {
        let row = row?;
        let (lat, lon) = (row[lat].parse()?, row[lon].parse()?);
        out.push(Quake {
            id: row[id].into(),
            time: timestamp(&row[time]).ok_or("bad time")?,
            lat,
            lon,
            depth: f64::NAN,
            mag: row[mag].parse()?,
            unit: unit(lat, lon),
            at: [f64::NAN; 3],
        });
    }
    if !out.windows(2).all(|w| w[0].time <= w[1].time) {
        return Err("reserved events are not in time order".into());
    }
    Ok(out)
}

/// Add later earthquakes to the record since 1990 of M4.8 and above and to that
/// of M4.0 to M4.7, by the rule of scripts/small.py. A magnitude of 4.75 to 4.79
/// is in neither. Returns how many each took.
fn join(all: &mut Vec<Quake>, little: &mut Vec<Quake>, new: Vec<Quake>) -> Result<[usize; 2]> {
    let ends = [&*all, &*little].map(|v| v.last().map_or(0., |e| e.time));
    if new
        .first()
        .is_some_and(|e| ends.iter().any(|t| e.time <= *t))
    {
        return Err("reserved events overlap the catalog".into());
    }
    let before = [all.len(), little.len()];
    for e in new {
        if e.mag >= 4.8 {
            all.push(e);
        } else if (4. ..LESS).contains(&e.mag) {
            little.push(e);
        }
    }
    Ok([all.len() - before[0], little.len() - before[1]])
}

pub fn run(args: &[String]) -> Result<()> {
    let [folder, days, start, end, events, out] = args else {
        return Err("usage: soon issue <folder> <days> <start> <end> <events.csv|-> <out>".into());
    };
    let clock = std::time::Instant::now();
    let note = |s: &str| eprintln!("{:6.1} s  {s}", clock.elapsed().as_secs_f64());
    let folder = data::root().join(folder);
    let f: Frozen = serde_json::from_slice(&std::fs::read(folder.join(format!("{days}.json")))?)?;
    let day = |s: &str| timestamp(&format!("{s}T00:00:00.000Z")).ok_or("bad date");
    let (start, end) = (day(start)?, day(end)?);
    if f.through > start {
        return Err("the forecast has seen part of the window".into());
    }
    let read = |name: &str| data::read(&folder.join(name).to_string_lossy());
    let (mut w, mut little) = (World::new()?, read(LITTLE)?);
    if events != "-" {
        let new = later(&data::root().join(events))?;
        let n = new.len();
        let [large, small] = join(&mut w.all, &mut little, new)?;
        println!("{n} later earthquakes: {large} of M4.8+, {small} of M4.0 to M4.7");
    }
    let v = &f.variants()?[0];
    let set = Setup::given(w, [little, read(BEFORE)?], &f.windows, start, f.early)?;
    let other = merged(&set, v);
    let (book, grid) = (other.as_ref().unwrap_or(&set.book), &set.w.grid);
    let past = set.maps_for(v);
    let now = Arc::new(unpack(&std::fs::read(folder.join(MAPS))?, grid.len())?);
    note("maps");
    let issued = issue(book, grid, &past, &now, &f, (start, end, 0.))?;
    note("issued");
    let level = factors(&f.ledger, &issued, LEVEL);
    let out = data::root().join(out);
    // A year of days fills 760 MB. Many small writes can take minutes.
    let file = std::fs::File::create(out.with_extension("bin"))?;
    let mut stream = std::io::BufWriter::with_capacity(1 << 20, file);
    let [physics, with] = &issued.counts[0];
    for (i, g) in level.iter().enumerate() {
        for v in &with[i] {
            stream.write_all(&((f64::from(*v) * g) as f32).to_le_bytes())?;
        }
        for v in &physics[i] {
            stream.write_all(&v.to_le_bytes())?;
        }
    }
    stream.flush()?;
    let about = json!({"days": f.days, "cells": grid.len(), "through": f.through, "starts": issued.starts, "level": level, "ledger": issued.ledger});
    std::fs::write(out.with_extension("json"), about.to_string() + "\n")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::joint;
    use crate::old::tests::flat;
    use crate::reference::tests::quake;

    const X: Vector = [
        -1., 0.8, 1.6, -3., -1.2, 2.8, 0.8, -0.3, 0., 0., 0.4, 0., -40., -40., 0.2, 0., 0., 0., -1.,
    ];
    /// A pace in which recent records and small offspring play a part.
    const PACE: Pace = [0.3, 0.2, 0.9, -0.1, 0.4, 0.4, 0.8, -0.6];
    const PARTS: [&str; 2] = ["m40 old quiet recent weigh", "m40 old quiet"];

    /// Trees that split the learned growth and add one amount or the other.
    fn grove(low: f64, high: f64) -> Grove {
        let tree = json!([[0, 0, 1, 0.], [0, 0, 0, low], [0, 0, 0, high]]);
        let forest = json!([{"columns": [14], "edges": [[0.05]], "bias": 0.1, "trees": [tree]}]);
        serde_json::from_value(forest).unwrap()
    }
    /// A forecast in two parts.
    fn toy(ledger: Vec<[f64; 3]>) -> Frozen {
        let part = |(name, low): (&str, f64)| Part {
            variant: name.into(),
            x: X,
            pace: PACE,
            forests: Forests::Own(vec![grove(low, 0.2), grove(low, 0.3)]),
        };
        Frozen {
            days: 1.,
            through: 90.,
            windows: vec![50.],
            early: X,
            parts: PARTS.into_iter().zip([-0.1, -0.2]).map(part).collect(),
            ledger,
        }
    }
    /// A mainshock before the window and one on its second day, each with
    /// aftershocks of all sizes.
    fn events() -> Vec<Quake> {
        let mut out = vec![quake(60., 10., 20., 6.5), quake(101.3, 10., 20., 7.)];
        out.extend((0..20).map(|k| quake(60.1 + 0.3 * f64::from(k), 10.1, 20.2, 4.3)));
        out.extend((0..20).map(|k| quake(101.4 + 0.1 * f64::from(k), 10.2, 20.1, 5.2)));
        out.extend((0..40).map(|k| quake(101.35 + 0.05 * f64::from(k), 10.1, 20.3, 4.2)));
        out.sort_by(|a, b| a.time.total_cmp(&b.time));
        out
    }
    fn made(events: Vec<Quake>) -> Issued {
        let grid = Grid::new(60);
        let v = &variants(&PARTS).unwrap()[0];
        let book = Book::small(&grid, events, v.fade, v.delay, v.law);
        let maps = Arc::new(flat(&grid));
        let past = std::slice::from_ref(&maps);
        issue(&book, &grid, past, &maps, &toy(vec![]), (100., 104., 0.)).unwrap()
    }

    #[test]
    fn maps_survive_a_file() {
        let grid = Grid::new(12);
        let mut m = flat(&grid);
        (m.depth[3], m.region[7], m.quiet[3][9]) = (5.25, -0.5, 0.125);
        let back = unpack(&pack(&m), grid.len()).unwrap();
        assert_eq!((back.depth[3], back.region[7]), (5.25, -0.5));
        assert_eq!(back.quiet[3][9], 0.125);
        assert!((back.quiet[2][5] * grid.len() as f64 - 1.).abs() < 1e-6);
        assert!((back.cluster[1] - 0.2).abs() < 1e-7);
        assert!(unpack(&[0; 40], grid.len()).is_err());
    }

    #[test]
    fn a_saved_forecast_needs_no_depth_and_ignores_the_future() {
        let all = made(events());
        assert_eq!(all.starts, [100., 101., 102., 103.]);
        assert_eq!(all.counts.len(), 3);
        // Depth is not a number for any earthquake, small ones included.
        let mut deep = events();
        deep.iter_mut()
            .for_each(|e| (e.depth, e.at) = (f64::NAN, [f64::NAN; 3]));
        assert_eq!(made(deep).counts, all.counts);
        // Forecasts issued by day 102 cannot depend on what follows it. The last
        // one does, on small earthquakes as well as on larger ones.
        let without = |gone: &dyn Fn(&Quake) -> bool| {
            made(events().into_iter().filter(|e| !gone(e)).collect())
        };
        let late = |e: &Quake| e.time >= 102.;
        for early in [
            without(&late),
            without(&|e| late(e) && e.mag < LESS),
            without(&|e| late(e) && e.mag >= LESS),
        ] {
            for (a, b) in early
                .counts
                .iter()
                .flatten()
                .zip(all.counts.iter().flatten())
            {
                assert_eq!(a[..3], b[..3]);
                assert!(a[3] != b[3]);
            }
        }
    }

    #[test]
    fn parts_are_averaged_and_totals_kept() {
        let all = made(events());
        for stage in 0..2 {
            let [mean, a, b] = [0, 1, 2].map(|k| &all.counts[k][stage][3]);
            assert!(a != b);
            for (mean, (a, b)) in mean.iter().zip(a.iter().zip(b)) {
                let half = 0.5 * (f64::from(*a) + f64::from(*b));
                assert!((f64::from(*mean) / half - 1.).abs() < 1e-6);
            }
        }
        let [_, got, due] = all.ledger[1];
        assert_eq!((all.ledger[1][0], got), (102., 7.));
        let sum = |v: &[f32]| v.iter().map(|v| f64::from(*v)).sum::<f64>();
        assert!((sum(&all.counts[0][1][1]) / due - 1.).abs() < 1e-5);
        // Two sets of trees give counts, not logs, to average.
        let up = |low: f64| 0.1_f64.exp() * low.exp();
        let far = 5;
        for (k, low) in [(1, -0.1), (2, -0.2)] {
            let [physics, with] = [0, 1].map(|s| f64::from(all.counts[k][s][0][far]));
            assert!((with / physics / up(low) - 1.).abs() < 1e-6);
        }
        let sets = Forests::Own(vec![grove(0., 0.), grove(1., 1.)]);
        let mean = 0.5 * (0.1_f64.exp() + 1.1_f64.exp());
        assert!((sets.factors(&[vec![0.; 26]], 1.)[0] - mean).abs() < 1e-12);
        // The mainshock lifts the forecast only once an issue follows it.
        assert!(all.ledger[2][2] > 3. * all.ledger[1][2]);
    }

    #[test]
    fn joint_forests_survive_a_file() {
        let horizons = joint::tests::world(5);
        let logs = joint::logs(&horizons, 2);
        let which = 1;
        let trials: Vec<_> = (1..4)
            .map(|o| joint::attempt(&horizons, which, o))
            .collect();
        for o in [3, 4] {
            let pair = joint::groves(&horizons, which, o, &trials[..o - 1]);
            let text = serde_json::to_string(&Forests::Joint(pair)).unwrap();
            let back: Forests = serde_json::from_str(&text).unwrap();
            let h = &horizons[which];
            let x: Vec<Vec<f64>> = h.rows[o].iter().map(|r| r.x.clone()).collect();
            let up = back.factors(&x, h.days);
            for (up, log) in up.iter().zip(&logs[which][o - 2]) {
                assert!((up.ln() - log).abs() < 1e-9, "{up} {log}");
            }
        }
    }

    #[test]
    fn a_folder_holds_one_set_of_maps_and_tables() {
        let folder = std::env::temp_dir().join(format!("soon-saved-{}", std::process::id()));
        let table = folder.with_extension("csv");
        std::fs::write(&table, "id\na\n").unwrap();
        let grid = Grid::new(12);
        let (f, mut m) = (toy(vec![[89., 3., 2.5]]), flat(&grid));
        let from = [table.as_path(); 2];
        save(&folder, &f, &m, from).unwrap();
        save(&folder, &f, &m, from).unwrap();
        assert_eq!(std::fs::read(folder.join(LITTLE)).unwrap(), b"id\na\n");
        let text = std::fs::read(folder.join("1.json")).unwrap();
        let back: Frozen = serde_json::from_slice(&text).unwrap();
        assert_eq!((back.parts[1].x, back.ledger[0]), (X, [89., 3., 2.5]));
        // Another time window that read other maps would change this forecast.
        m.quiet[3][0] = 0.5;
        assert!(save(&folder, &f, &m, from).is_err());
        std::fs::remove_dir_all(folder).unwrap();
        std::fs::remove_file(table).unwrap();
    }

    #[test]
    fn the_level_learns_only_from_forecasts_that_have_ended() {
        let level = Level {
            days: 365.,
            prior: 300.,
            region: None,
        };
        let issued = |got: f64| Issued {
            starts: vec![1000., 1001.],
            counts: vec![],
            ledger: vec![[1001., got, 100.], [1002., 1e9, 1.]],
        };
        let before = [[600., 1e9, 1.], [900., 150., 100.]];
        let a = factors(&before, &issued(100.), level);
        let b = factors(&before, &issued(400.), level);
        // The first knows the year before. The second knows the first as well.
        assert!((a[0] - 450. / 400.).abs() < 1e-12 && a[0] == b[0]);
        assert!((a[1] - 550. / 500.).abs() < 1e-12);
        assert!((b[1] - 850. / 500.).abs() < 1e-12);
    }

    #[test]
    fn reserved_events_must_not_carry_depth() {
        let path = std::env::temp_dir().join(format!("soon-later-{}.csv", std::process::id()));
        let read = |text: &str| {
            std::fs::write(&path, text).unwrap();
            later(&path)
        };
        let good = read("id,time,latitude,longitude,mag\na,2027-01-02T00:00:00.000Z,1,2,5.1\n");
        let good = good.unwrap();
        assert!((good[0].mag, good.len()) == (5.1, 1) && good[0].depth.is_nan());
        assert!(read("id,time,latitude,longitude,depth,mag\n").is_err());
        assert!(read("id,time,latitude,longitude,mag\na,2027-01-02T00:00:00Z,1,2,5\nb,2027-01-01T00:00:00Z,1,2,5\n").is_err());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn later_events_join_the_record_that_holds_their_size() {
        let of = |mags: &[f64], from: f64| -> Vec<Quake> {
            let each = mags.iter().zip(0..);
            each.map(|(m, i)| quake(from + f64::from(i), 0., 0., *m))
                .collect()
        };
        let old = || (of(&[5., 6.], 10.), of(&[4., 4.5], 10.5));
        let (mut all, mut little) = old();
        let new = of(&[4.8, 4.79, 4.75, 4.74, 4., 3.99, 7.], 20.);
        assert_eq!(join(&mut all, &mut little, new).unwrap(), [2, 2]);
        let mags = |v: &[Quake]| v.iter().map(|e| e.mag).collect::<Vec<_>>();
        assert_eq!(mags(&all), [5., 6., 4.8, 7.]);
        assert_eq!(mags(&little), [4., 4.5, 4.74, 4.]);
        // An event that either table already covers, whichever ends later.
        for time in [10.5, 11., 11.2, 11.5] {
            let (mut all, mut little) = old();
            assert!(join(&mut all, &mut little, of(&[5.], time)).is_err());
        }
    }
}
