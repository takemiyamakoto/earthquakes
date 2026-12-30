//! Long-term conditional epicenter forecasts. Inputs end in 2023. Evaluation
//! lives in a separate command, which requires a previously frozen map.
#[allow(dead_code)]
#[path = "../../../atlas/src/data.rs"]
mod data;
#[path = "density/fields.rs"]
mod fields;
#[allow(dead_code)]
#[path = "../../../atlas/src/geo.rs"]
mod geo;
#[allow(dead_code)]
#[path = "../../../atlas/src/grid.rs"]
mod grid;
#[path = "density/learn.rs"]
mod learn;

use curved_patches::parallel;
use data::{root, Result};
use grid::Grid;
use serde::Deserialize;
use std::fs;

const N: usize = 16;
type Block = [f64; N];
const ISSUE: i64 = 2024;
const TRAIN: usize = 7;
const AREA: f64 = 0.05;

#[derive(Deserialize)]
struct Snapshot {
    issue: i64,
    fitted_through: i64,
    fixed: bool,
    updates: usize,
    history: Vec<f32>,
    geometry: Vec<f32>,
    initial: Vec<f32>,
    context: Vec<[f32; 10]>,
    counts: Vec<usize>,
}

fn snapshot(issue: i64, fixed: bool, n: usize) -> Result<Snapshot> {
    let kind = if fixed { "flat" } else { "3d" };
    let path = root().join(format!(".cache/footprint/trust/{issue}-{kind}.json"));
    let s: Snapshot = serde_json::from_slice(&fs::read(path)?)?;
    assert_eq!(
        (s.issue, s.fitted_through, s.fixed),
        (issue, issue - 1, fixed)
    );
    assert_eq!(s.updates, if fixed { 6 } else { 5 });
    assert_eq!(s.context.len(), n);
    assert_eq!(s.counts.len(), n);
    assert_eq!(s.counts.iter().sum::<usize>() == 0, issue == ISSUE);
    for p in [&s.history, &s.geometry, &s.initial] {
        assert_eq!(p.len(), n);
        assert!(p.iter().all(|v| v.is_finite() && *v > 0.));
        assert!((p.iter().map(|&v| v as f64).sum::<f64>() - 1.).abs() < 1e-6);
    }
    Ok(s)
}

struct Pair {
    issue: i64,
    h: Vec<f64>,
    y: Vec<usize>,
    activity: [Vec<Block>; 2],
    shape: [[Vec<Block>; 2]; 3],
}

fn read(grid: &Grid, events: &[fields::Event], issue: i64) -> Result<Pair> {
    let s = snapshot(issue, false, grid.len())?;
    let f = snapshot(issue, true, grid.len())?;
    assert_eq!(s.counts, f.counts);
    assert_eq!(s.history, f.history);
    let before = &events[..events.partition_point(|e| e.year < issue)];
    let (activity, shape) = fields::build(grid, before, issue, [&s, &f]);
    eprintln!(
        "issue {issue} · {} input events since 1973 · {} targets",
        before.len(),
        s.counts.iter().sum::<usize>()
    );
    Ok(Pair {
        issue,
        h: s.history.into_iter().map(f64::from).collect(),
        y: s.counts,
        activity,
        shape,
    })
}

fn main() -> Result<()> {
    let final_fit = match std::env::args().nth(1).as_deref() {
        Some("dev") => false,
        Some("fit") => true,
        _ => return Err("expected dev or fit".into()),
    };
    let grid = Grid::new(240);
    let events = fields::load()?;
    let end = if final_fit { ISSUE } else { ISSUE - 2 };
    let windows: Vec<_> = (2002..=end).step_by(2).collect();
    let pairs = parallel::map(&windows, |&issue| read(&grid, &events, issue).unwrap());
    assert_eq!(pairs.len(), 11 + usize::from(final_fit));
    learn::run(&pairs, final_fit)
}
