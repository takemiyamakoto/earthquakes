//! `exact <listed.csv> <regions> <out> <dates>`: what the unmodified code of ../soon
//! says at an issue when it is given only the reports listed before it.
//!
//! This binary holds no modeling of its own. Every module below is the frozen one,
//! read by path. It draws the maps of each window from the reports listed before the
//! window starts, and compares the regional map with the one in `regions`, which it
//! then reads. `late rebuilt` compares the counts and features written to `out`.
#![allow(dead_code)]
#[path = "../../atlas/src/choice.rs"]
mod choice;
#[path = "../../atlas/src/data.rs"]
mod data;
#[path = "../../soon/src/dense.rs"]
mod dense;
#[path = "../../soon/src/engine.rs"]
mod engine;
#[path = "../../atlas/src/etas.rs"]
mod etas;
#[path = "../../atlas/src/features.rs"]
mod features;
#[path = "../../outlook/src/fold.rs"]
mod fold;
#[path = "../../soon/src/freeze.rs"]
mod freeze;
#[path = "../../soon/src/frozen.rs"]
mod frozen;
#[path = "../../soon/src/gap.rs"]
mod gap;
#[path = "../../atlas/src/geo.rs"]
mod geo;
#[path = "../../../model/src/geometry.rs"]
mod geometry;
#[path = "../../atlas/src/grid.rs"]
mod grid;
#[path = "../../soon/src/held.rs"]
mod held;
#[path = "../../soon/src/joint.rs"]
mod joint;
#[path = "../../soon/src/learn.rs"]
mod learn;
#[path = "../../soon/src/level.rs"]
mod level;
#[path = "../../soon/src/mix.rs"]
mod mix;
#[path = "../../soon/src/old.rs"]
mod old;
#[path = "../../atlas/src/places.rs"]
mod places;
#[path = "../../outlook/src/publish.rs"]
mod publish;
#[path = "../../outlook/src/reference.rs"]
mod reference;
#[path = "../../atlas/src/score.rs"]
mod score;
#[path = "../../atlas/src/sequences.rs"]
mod sequences;
#[path = "../../soon/src/sharp.rs"]
mod sharp;
#[path = "../../outlook/src/space.rs"]
mod space;
#[path = "../../outlook/src/study.rs"]
mod study;
#[path = "../../soon/src/trees.rs"]
mod trees;
#[path = "../../soon/src/trial.rs"]
mod trial;
#[path = "../../atlas/src/world.rs"]
mod world;

use data::{timestamp, year, Quake, Result};
use engine::{Book, Maps};
use std::collections::HashMap;
use std::sync::Arc;
use trial::{Seen, Setup, Sight};

/// The row type expected by the original hierarchy code in model/src.
#[derive(Clone)]
pub struct Event {
    pub point: [f64; 3],
    pub depth: f64,
}

const PARTS: [&str; 2] = ["m40 old quiet recent weigh", "m40 old quiet"];

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [listed, regions, out, dates @ ..] = &args[..] else {
        return Err("usage: exact <listed.csv> <regions> <out> <dates>".into());
    };
    let mut told: HashMap<String, f64> = HashMap::new();
    for row in csv::Reader::from_path(listed)?.records() {
        let row = row?;
        told.insert(row[0].to_string(), timestamp(&row[1]).ok_or("bad time")?);
    }
    let known = |all: &[Quake], time: f64| -> Vec<Quake> {
        let some = |e: &&Quake| told.get(&e.id).map_or(e.time, |t| t.max(e.time)) < time;
        all.iter().filter(some).cloned().collect()
    };
    let issues: Vec<f64> = dates
        .iter()
        .map(|d| timestamp(&format!("{d}T00:00:00Z")).ok_or("a date"))
        .collect::<std::result::Result<_, _>>()?;
    if issues.iter().any(|t| *t >= year(2014)) {
        return Err("no issue of 2014 or later".into());
    }
    let starts: Vec<f64> = (1992..=2014).step_by(2).map(year).collect();
    let little = data::read(".cache/soon/small.csv")?;
    let before = data::read(old::FILE)?;
    let (x, _): (Vec<f64>, Vec<Vec<f64>>) = trial::old("regions-2012-false").ok_or("early fit")?;
    let early = std::array::from_fn(|i| x[i]);
    let regions: Vec<Vec<f64>> = serde_json::from_slice(&std::fs::read(regions)?)?;
    let variants = PARTS.map(mix::variant);

    // The maps of each window from the catalog of the day it starts.
    let latest = issues.iter().copied().fold(0., f64::max);
    let windows = starts.partition_point(|s| *s < latest);
    let mut maps: [Vec<Arc<Maps>>; 2] = [vec![], vec![]];
    let mut last = None;
    std::fs::create_dir_all(out)?;
    let save = |name: String, all: Vec<f64>| {
        let bytes: Vec<u8> = all.iter().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(std::path::Path::new(out).join(name), bytes)
    };
    for p in 0..windows {
        let mut w = study::World::new()?;
        w.all = known(&w.all, starts[p]);
        w.near = sharp::isolation(&w.all);
        let tables = [known(&little, starts[p]), before.clone()];
        let set = Setup::given(w, tables, &starts[..=p], starts[p + 1], early)?;
        for (v, maps) in variants.iter().zip(&mut maps) {
            let mut one = Maps::clone(&set.maps_for(v)[p]);
            let off = one.region.iter().zip(&regions[p]);
            let off = off.map(|(a, b)| (a - b).abs()).fold(0., f64::max);
            println!(
                "{}: regional map off by at most {off:.1e} in the log",
                1992 + 2 * p
            );
            save(format!("region-{p}"), one.region)?;
            one.region = regions[p].clone();
            maps.push(Arc::new(one));
        }
        last = Some(set);
    }
    let set = last.ok_or("an issue after 1992")?;
    for (k, maps) in maps.iter().enumerate() {
        for (p, m) in maps.iter().enumerate() {
            let rest = [&m.depth, &m.cluster, &m.region];
            let all = m.quiet.iter().chain(rest).flatten().copied().collect();
            save(format!("maps-{k}-{p}"), all)?;
        }
    }
    let whole = {
        let mut all = study::World::new()?.all;
        all.extend(little);
        all.sort_by(|a, b| a.time.total_cmp(&b.time));
        all
    };
    for (date, &time) in dates.iter().zip(&issues) {
        let b = starts.partition_point(|s| *s < time) - 1;
        let events = known(&whole, time);
        for (k, v) in variants.iter().enumerate() {
            let some: Vec<Quake> = (events.iter())
                .filter(|e| e.mag >= v.least)
                .cloned()
                .collect();
            let book = Book::small(&set.w.grid, some, v.fade, v.delay, v.law);
            let blocks = set.blocks(&book, &maps[k], 1., v.smallest, v.read);
            // Fits and pace as published for this window.
            let seen: Seen = published(v.name, b)?;
            let sight = Sight::new(&set, &book, &blocks[..=b], v, &seen.vector());
            let at: Vec<(usize, f64)> = (0..set.w.grid.len()).map(|c| (c, time)).collect();
            let found = sight.read(b, &at, seen.pace.as_ref());
            let flat = found
                .into_iter()
                .flat_map(|(c, f)| std::iter::once(c).chain(f));
            save(format!("{k}-{date}"), flat.collect())?;
        }
        println!("{date}: {} reports known", events.len());
    }
    Ok(())
}

/// What ../soon kept for a window, whose name ends in the number of its cells.
fn published(name: &str, b: usize) -> Result<Seen> {
    let start = format!("{name}-1-{}-", 1992 + 2 * b);
    for file in std::fs::read_dir(data::root().join(".cache/soon"))? {
        let path = file?.path();
        let of = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if of.starts_with(&start) {
            return Ok(serde_json::from_slice(&std::fs::read(&path)?)?);
        }
    }
    Err(format!("{start} is missing").into())
}
