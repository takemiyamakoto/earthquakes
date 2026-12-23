//! The chosen design as a forecast fixed in advance, for the 2027 test.
//!
//! `next freeze <days>` fits it to everything through 2026-12-21 and saves it
//! in research/next/2027. The same steps save the forecast as it stood before
//! 2026 in .cache/next/2026, for a rehearsal.
//!
//! `next issue <folder> <days> <start> <end> <events.csv or -> <out>` reads a
//! saved forecast, fits nothing, and writes the expected count of every cell
//! for every issue. Later events need no depth, and none is read.
use crate::data::{self, timestamp, Quake, Result};
use crate::engine::{Block, Book, Kernels, Maps, Theta, Vector};
use crate::geo::unit;
use crate::learn::{features, view, Links, Pace};
use crate::level::{Ledger, Level};
use crate::reference::Span;
use crate::study::World;
use crate::trees::Grove;
use crate::trial::{maps, variants, Variant, CHOSEN, LEVEL};
use curved_patches::parallel;
use serde_json::json;
use std::io::Write;
use std::path::Path;
use std::sync::Arc;

/// One time window's forecast. The maps are shared and saved beside it.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Frozen {
    pub days: f64,
    /// Data before this time shaped the forecast, in days since 1970.
    pub through: f64,
    /// Starts of the two-year windows before it. Their maps say how earlier
    /// earthquakes were shared out among those that may have triggered them.
    pub windows: Vec<f64>,
    pub x: Vector,
    pub pace: Pace,
    pub grove: Grove,
    /// When each forecast of the year before ended, what it recorded and what
    /// it expected. The level correction starts from these.
    pub ledger: Vec<[f64; 3]>,
}

/// Forecasts for every issue: the physics alone, then with trees. Neither has
/// its level corrected.
pub struct Issued {
    pub starts: Vec<f64>,
    pub counts: [Vec<Vec<f32>>; 2],
    /// When each ended, what it recorded and what it expected with trees.
    pub ledger: Vec<[f64; 3]>,
}

fn design() -> Variant {
    let mut all = variants().into_iter();
    all.find(|v| v.name == CHOSEN.0).expect("the chosen design")
}

/// Issue a saved forecast every `days` from `start`, leaving out those that
/// end by `after`.
pub fn issue(
    book: &Book,
    grid: &crate::grid::Grid,
    past: &[Arc<Maps>],
    now: Arc<Maps>,
    f: &Frozen,
    (start, end, after): (f64, f64, f64),
) -> Issued {
    let v = design();
    let block = |maps: &Arc<Maps>, a: f64, z: f64| {
        let span = Span::new(a, z, f.days);
        Block::new(book, maps.clone(), span, v.smallest, v.read)
    };
    let ids: Vec<usize> = (0..f.windows.len()).collect();
    let mut blocks = parallel::map(&ids, |&i| {
        let next = f.windows.get(i + 1).copied().unwrap_or(start);
        block(&past[i], f.windows[i], next)
    });
    blocks.push(block(&now, start, end));
    let every: Vec<&Block> = blocks.iter().collect();
    let b = every[every.len() - 1];
    let t = Theta::new(&f.x);
    let k = Kernels::new(book, &t, 0..b.parents().end);
    let links = Links::new(book, &t, &k, &every);
    let q = b.powers(book, &t);
    let n = ((b.span.end - b.span.start) / f.days).round() as usize;
    let starts: Vec<f64> = (0..n)
        .map(|n| b.span.start + n as f64 * f.days)
        .filter(|s| s + f.days > after + 1e-9)
        .collect();
    const STEP: usize = 250;
    let chunks: Vec<usize> = (0..grid.len()).step_by(STEP).collect();
    let found = parallel::map(&chunks, |&a| {
        let cells = a..(a + STEP).min(grid.len());
        let mut out = Vec::with_capacity(cells.len() * starts.len());
        for cell in cells {
            for &s in &starts {
                let (at, pace) = ((cell, s), Some(&f.pace));
                let c = view(book, &t, &k, b, &q, &links, v.zones, at);
                let x = features(book, grid, &k, b, &q, &c, pace, at);
                let rate = c.count(pace);
                out.push([rate, rate * f.grove.log(&x).exp()]);
            }
        }
        out
    });
    let mut counts = [(); 2].map(|()| vec![Vec::with_capacity(grid.len()); starts.len()]);
    let mut due = vec![0.; starts.len()];
    for chunk in found {
        for row in chunk.chunks(starts.len().max(1)) {
            for (i, v) in row.iter().enumerate() {
                counts[0][i].push(v[0] as f32);
                counts[1][i].push(v[1] as f32);
                due[i] += v[1];
            }
        }
    }
    let ledger = starts.iter().zip(due).map(|(&s, due)| {
        let came = |&&i: &&usize| b.span.issue(book.events[i].time) == s;
        let got = b.targets.iter().filter(came).count();
        [s + f.days, got as f64, due]
    });
    Issued {
        ledger: ledger.collect(),
        starts,
        counts,
    }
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

/// Maps as 32-bit numbers, one after another: three backgrounds, typical
/// depth, clustering and regional productivity.
pub fn pack(m: &Maps) -> Vec<u8> {
    let [a, b, c] = &m.quiet;
    let all = [a, b, c, &m.depth, &m.cluster, &m.region];
    all.into_iter()
        .flatten()
        .flat_map(|v| (*v as f32).to_le_bytes())
        .collect()
}
pub fn unpack(bytes: &[u8], cells: usize) -> Result<Maps> {
    if bytes.len() != 6 * 4 * cells {
        return Err("the maps do not match the grid".into());
    }
    let mut all = bytes.chunks_exact(4 * cells).map(|m| -> Vec<f64> {
        let v = m.chunks_exact(4);
        v.map(|b| f64::from(f32::from_le_bytes([b[0], b[1], b[2], b[3]])))
            .collect()
    });
    let mut next = || all.next().unwrap_or_default();
    Ok(Maps {
        quiet: [next(), next(), next()],
        depth: next(),
        cluster: next(),
        region: next(),
    })
}

pub fn save(folder: &Path, f: &Frozen, m: &Maps) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    let text = serde_json::to_string(f)? + "\n";
    std::fs::write(folder.join(format!("{}.json", f.days)), text)?;
    std::fs::write(folder.join("maps.bin"), pack(m))?;
    Ok(())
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

pub fn run(args: &[String]) -> Result<()> {
    let [folder, days, start, end, events, out] = args else {
        return Err("usage: next issue <folder> <days> <start> <end> <events.csv|-> <out>".into());
    };
    let folder = data::root().join(folder);
    let f: Frozen = serde_json::from_slice(&std::fs::read(folder.join(format!("{days}.json")))?)?;
    let day = |s: &str| timestamp(&format!("{s}T00:00:00.000Z")).ok_or("bad date");
    let (start, end) = (day(start)?, day(end)?);
    if f.through > start {
        return Err("the forecast has seen part of the window".into());
    }
    let w = World::new()?;
    let mut all = w.all.clone();
    if events != "-" {
        let new = later(&data::root().join(events))?;
        let last = all.last().map_or(0., |e| e.time);
        if new.first().is_some_and(|e| e.time < last) {
            return Err("reserved events overlap the catalog".into());
        }
        all.extend(new);
    }
    let book = Book::new(&w.grid, all);
    let past = parallel::map(&f.windows, |&s| Arc::new(maps(&w, &book, s)));
    let now = Arc::new(unpack(
        &std::fs::read(folder.join("maps.bin"))?,
        w.grid.len(),
    )?);
    let issued = issue(&book, &w.grid, &past, now, &f, (start, end, 0.));
    let level = factors(&f.ledger, &issued, LEVEL);
    let out = data::root().join(out);
    let mut stream = std::io::BufWriter::new(std::fs::File::create(out.with_extension("bin"))?);
    for (i, g) in level.iter().enumerate() {
        for v in &issued.counts[1][i] {
            stream.write_all(&((f64::from(*v) * g) as f32).to_le_bytes())?;
        }
        for v in &issued.counts[0][i] {
            stream.write_all(&v.to_le_bytes())?;
        }
    }
    stream.flush()?;
    let about = json!({"days": f.days, "cells": w.grid.len(), "through": f.through, "starts": issued.starts, "level": level, "ledger": issued.ledger});
    std::fs::write(out.with_extension("json"), about.to_string() + "\n")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::Grid;
    use crate::reference::tests::quake;

    const X: Vector = [
        -1., 0.8, 1.6, -3., -1.2, 2.8, 0.8, -0.3, 0., 0., 0.4, 0., -40., -40.,
    ];

    fn flat(grid: &Grid) -> Maps {
        let n = grid.len();
        let even = || vec![1. / n as f64; n];
        Maps {
            quiet: [even(), even(), even()],
            depth: vec![3.7; n],
            cluster: vec![0.2; n],
            region: vec![0.1; n],
        }
    }
    /// A forecast whose trees add a tenth everywhere.
    fn toy(ledger: Vec<[f64; 3]>) -> Frozen {
        let forest = json!([{"columns": [6], "edges": [[0.5]], "bias": 0.1_f64, "trees": [[[0, 0, 1, 0.], [0, 0, 0, 0.], [0, 0, 0, 0.]]]}]);
        Frozen {
            days: 1.,
            through: 90.,
            windows: vec![50.],
            x: X,
            pace: crate::learn::STEADY,
            grove: serde_json::from_value(forest).unwrap(),
            ledger,
        }
    }
    fn events() -> Vec<Quake> {
        let mut out = vec![quake(60., 10., 20., 6.5), quake(101.3, 10., 20., 7.)];
        out.extend((0..20).map(|k| quake(101.4 + 0.1 * k as f64, 10.2, 20.1, 5.2)));
        out
    }

    #[test]
    fn maps_survive_a_file() {
        let grid = Grid::new(12);
        let mut m = flat(&grid);
        m.depth[3] = 5.25;
        m.region[7] = -0.5;
        let back = unpack(&pack(&m), grid.len()).unwrap();
        assert_eq!((back.depth[3], back.region[7]), (5.25, -0.5));
        assert!((back.quiet[2][5] * grid.len() as f64 - 1.).abs() < 1e-6);
        assert!(unpack(&[0; 40], grid.len()).is_err());
    }

    #[test]
    fn a_saved_forecast_needs_no_depth_and_ignores_the_future() {
        let grid = Grid::new(60);
        let f = toy(vec![]);
        let run = |events: Vec<Quake>| {
            let book = Book::new(&grid, events);
            let maps = Arc::new(flat(&grid));
            let past = std::slice::from_ref(&maps);
            issue(&book, &grid, past, maps.clone(), &f, (100., 104., 0.))
        };
        let all = run(events());
        assert_eq!(all.starts, [100., 101., 102., 103.]);
        // Depth is not a number for events of the test year.
        let mut deep = events();
        deep.iter_mut()
            .for_each(|e| (e.depth, e.at) = (f64::NAN, [f64::NAN; 3]));
        assert_eq!(run(deep).counts, all.counts);
        // Forecasts issued by day 102 cannot depend on what follows it.
        let early = run(events().into_iter().filter(|e| e.time < 102.).collect());
        for k in 0..2 {
            assert_eq!(early.counts[k][..3], all.counts[k][..3]);
            assert!(early.counts[k][3] != all.counts[k][3]);
        }
        // Totals, records and the trees' tenth.
        let [_, got, due] = all.ledger[1];
        assert_eq!((all.ledger[1][0], got), (102., 7.));
        let sum = |v: &[f32]| v.iter().map(|v| f64::from(*v)).sum::<f64>();
        assert!((sum(&all.counts[1][1]) / due - 1.).abs() < 1e-5);
        assert!((due / sum(&all.counts[0][1]) - 0.1_f64.exp()).abs() < 1e-5);
        // The mainshock lifts the forecast only once an issue follows it.
        assert!(all.ledger[2][2] > 3. * all.ledger[1][2]);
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
            counts: [vec![], vec![]],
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
        let path = std::env::temp_dir().join(format!("next-later-{}.csv", std::process::id()));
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
}
