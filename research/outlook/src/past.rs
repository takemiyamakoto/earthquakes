//! The forecast as it stood before every window since 2000, and the flat
//! surface that the 2027 test compares with the folded one.
//!
//! Models go to .cache/outlook/windows, where scripts/score_outlook.mjs reads
//! them. The live model is rebuilt there too and must equal the published
//! files byte for byte. Only then is the flat surface, fitted to the same
//! rows, written to research/outlook-flat-2027.json. Nothing published changes.
use crate::data::{root, year, Result};
use crate::publish::publish;
use crate::study::{block, last, train, Block, World, HORIZONS};
use curved_patches::parallel;
use serde_json::json;

const FLAT: usize = 0;
const FOLDED: usize = 1;
/// The horizon that compares the two surfaces.
const DAILY: f64 = HORIZONS[0];
const LIVE: &str = "2026-12-22T00:00:00.000Z";

pub fn past() -> Result<()> {
    let clock = std::time::Instant::now();
    let note = |s: &str| eprintln!("{:6.1} s  {s}", clock.elapsed().as_secs_f64());
    let w = World::new()?;
    let years: Vec<i64> = (1996..=2026).step_by(2).collect();
    // Every window start, then the end of the data for the live model.
    let when: Vec<f64> = years.iter().map(|&y| year(y)).chain([last()]).collect();
    let maps = parallel::map(&when, |&s| w.maps(s));
    note("maps");
    let (mut folded, mut flat) = (vec![vec![]; when.len()], vec![]);
    for days in HORIZONS {
        let params = parallel::map(&when, |&s| w.etas(s, days));
        let ids: Vec<usize> = (0..years.len()).collect();
        let blocks: Vec<Block> =
            parallel::map(&ids, |&i| block(&w, &maps[i], when[i], when[i + 1], days));
        // The first two windows only train. Largest fits start first.
        let jobs: Vec<(usize, usize)> = (2..when.len())
            .rev()
            .flat_map(|b| [(b, FOLDED), (b, FLAT)])
            .filter(|&(_, k)| k == FOLDED || days == DAILY)
            .collect();
        let fits = parallel::map(&jobs, |&(b, k)| {
            train(&blocks[..b], k, &|b: &Block| b.rows.iter().collect())
        });
        for (&(b, k), s) in jobs.iter().zip(fits) {
            if k == FOLDED {
                folded[b].push((params[b], Some(s)));
            } else {
                flat.push((b, s));
            }
        }
        note(&format!("{days} day surfaces"));
    }
    let home = root().join(".cache/outlook/windows");
    let events = &w.book.events;
    for b in 2..when.len() {
        let live = b == years.len();
        let (name, through) = match years.get(b) {
            Some(y) => (y.to_string(), format!("{y}-01-01T00:00:00.000Z")),
            None => ("live".into(), LIVE.into()),
        };
        let folder = home.join(name);
        let seen = &events[..events.partition_point(|e| e.time < when[b])];
        publish(&folder, &through, seen, &maps[b], &folded[b])?;
        let surface = &flat.iter().find(|f| f.0 == b).ok_or("no flat surface")?.1;
        let text = serde_json::to_string(
            &json!({"trained_through": through, "events": seen.len(), "days": DAILY, "surface": surface}),
        )? + "\n";
        std::fs::write(folder.join("flat.json"), &text)?;
        if live {
            for file in ["outlook-model.json", "outlook-maps.bin"] {
                let public = std::fs::read(root().join("public/data").join(file))?;
                if std::fs::read(folder.join(file))? != public {
                    return Err(format!("{file} differs from the published one").into());
                }
            }
            std::fs::write(root().join("research/outlook-flat-2027.json"), text)?;
            println!("live model reproduced exactly, flat surface written");
        }
    }
    Ok(())
}
