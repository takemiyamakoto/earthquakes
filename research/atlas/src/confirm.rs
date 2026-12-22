//! One run of the frozen protocol on earthquakes no earlier step has read.
//! scripts/confirm.py checks the freeze, fetches the data and calls this.
use crate::data::{proximity, read, threshold, year, Quake, Result};
use crate::features::{boundaries, distance};
use crate::grid::Grid;
use crate::{depths, places, sequences};
use serde_json::{json, Value};

pub fn study(all: &[Quake], file: &str, end: f64) -> Result<Value> {
    let start = year(2026);
    let fresh = read(file)?;
    if fresh.is_empty()
        || fresh
            .iter()
            .any(|e| e.time < start || e.time >= end || e.mag < 4.8)
    {
        return Err("reserved events fall outside the protocol's window or magnitude".into());
    }
    if all.iter().any(|e| e.time >= start) {
        return Err("the working catalogs already contain reserved events".into());
    }
    let recent: Vec<Quake> = all
        .iter()
        .filter(|e| e.time >= year(2015))
        .chain(&fresh)
        .cloned()
        .collect();
    let everything: Vec<Quake> = all.iter().chain(&fresh).cloned().collect();
    let (_, shape) = depths::study(&recent, start, end)?;
    eprintln!("depth and location scored");

    let near = proximity(&everything);
    let cut = threshold(&near.iter().map(|p| p.1).collect::<Vec<_>>());
    let lone: Vec<bool> = near.iter().map(|p| p.1 > cut).collect();
    let grid = Grid::new(places::BANDS);
    let edge = distance(&grid, &boundaries()?, 1500.);
    let mut windows: Vec<places::Window> = places::STARTS
        .step_by(2)
        .map(|y| places::window(&grid, &edge, &everything, year(y), year(y + 2)))
        .collect();
    windows.push(places::window(&grid, &edge, &everything, start, end));
    let (rows, notes) = places::roll(&grid, &everything, &windows, windows.len() - 1);
    let where_ = places::summarize(&everything, &rows.iter().collect::<Vec<_>>(), &lone);
    eprintln!("cells scored");

    let set = sequences::setting(&everything);
    let run = sequences::run(&everything, &set, &lone, start, end);
    let when = json!({
        "n": run.logs.len(), "expected": run.expected,
        "etas over poisson": sequences::gain(&set, &[&run], 1, 0),
        "background over etas": sequences::gain(&set, &[&run], 2, 1),
        "triggering over etas": sequences::gain(&set, &[&run], 3, 1),
        "both over etas": sequences::gain(&set, &[&run], 4, 1),
        "fits": run.fits,
    });
    Ok(
        json!({"events": fresh.len(), "start_day": start, "end_day": end, "depths": shape, "places": where_, "place_fit": notes, "sequences": when}),
    )
}
