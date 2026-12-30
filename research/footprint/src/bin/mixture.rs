//! Long-term conditional epicenter forecasts. Inputs end in 2023. Evaluation
//! lives in a separate command, which requires a previously frozen map.
#[path = "mixture/context.rs"]
mod context;
#[allow(dead_code)]
#[path = "../../../atlas/src/data.rs"]
mod data;
#[allow(dead_code)]
#[path = "density/fields.rs"]
mod fields;
#[path = "mixture/gate.rs"]
mod gate;
#[allow(dead_code)]
#[path = "../../../atlas/src/geo.rs"]
mod geo;
#[allow(dead_code)]
#[path = "../../../atlas/src/grid.rs"]
mod grid;
#[path = "mixture/rolling.rs"]
mod rolling;
#[path = "mixture/study.rs"]
mod study;

use curved_patches::parallel;
use data::{root, Result};
use grid::Grid;
use serde::{Deserialize, Serialize};
use std::fs;

const N: usize = 16;
type Block = [f64; N];
const ISSUE: i64 = 2024;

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
    shape: [[Vec<Block>; 2]; 4],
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
    // Also refit the summary-only arm on the same constant-depth events.
    let [real, flat, stats] = shape;
    let flat_stats = [
        vec![[0.; N]; grid.len()],
        flat[1]
            .iter()
            .map(|&x| {
                let mut row = x;
                row[11..].fill(0.);
                row
            })
            .collect(),
    ];
    let shape = [real, flat, stats, flat_stats];
    Ok(Pair {
        issue,
        h: s.history.into_iter().map(f64::from).collect(),
        y: s.counts,
        activity,
        shape,
    })
}

// The three actual experts, then the flat shape and flat summary controls.
#[derive(Serialize, Deserialize)]
struct Packet {
    issue: i64,
    pairs: usize,
    through: i64,
    maps: [Vec<f32>; 5],
    activity: Vec<[f32; 6]>,
    context: [Vec<[f32; 8]>; 2],
    counts: Vec<usize>,
}
fn path(issue: i64) -> std::path::PathBuf {
    root().join(format!(".cache/footprint/mixture-v1/{issue}.json"))
}
fn cutoff(p: &[f64]) -> f64 {
    let mut values = p.to_vec();
    let k = (p.len() as f64 * AREA).ceil() as usize;
    *values
        .select_nth_unstable_by(k - 1, |a, b| b.total_cmp(a))
        .1
}
fn main() -> Result<()> {
    let grid = Grid::new(240);
    match std::env::args().nth(1).as_deref() {
        Some("prepare") => rolling::prepare(&grid),
        Some("dev") => study::run(&grid, false),
        Some("fit") => study::run(&grid, true),
        _ => Err("expected prepare, dev or fit".into()),
    }
}
