//! Each residual model is fitted independently on its own depth assignment.
//! Earlier modules are read-only. The shared history, fixed and summary stages
//! keep their original two-year issue dates.
mod active;
#[allow(dead_code)]
#[path = "../../robust/src/activity.rs"]
mod activity;
#[allow(dead_code)]
#[path = "../../partition/src/contrast.rs"]
mod contrast;
#[allow(dead_code)]
#[path = "../../atlas/src/data.rs"]
mod data;
mod evaluate;
#[allow(dead_code)]
#[path = "../../transfer/src/features.rs"]
mod features;
#[allow(dead_code)]
#[path = "../../atlas/src/geo.rs"]
mod geo;
#[allow(dead_code)]
#[path = "../../partition/src/geometry.rs"]
mod geometry;
#[allow(dead_code)]
#[path = "../../atlas/src/grid.rs"]
mod grid;
#[allow(dead_code)]
#[path = "../../transfer/src/hierarchy.rs"]
mod hierarchy;
#[allow(dead_code)]
#[path = "../../partition/src/inputs.rs"]
mod inputs;
#[allow(dead_code)]
#[path = "../../transfer/src/kernel.rs"]
mod kernel;
#[allow(dead_code)]
#[path = "../../transfer/src/inputs.rs"]
mod legacy;

mod maps;
#[allow(dead_code)]
#[path = "../../conditional/src/learner.rs"]
mod previous;
mod priors;
#[allow(dead_code)]
#[path = "../../directional/src/report.rs"]
mod report;
#[allow(dead_code)]
#[path = "../../transfer/src/sequences.rs"]
mod sequences;
#[allow(dead_code)]
#[path = "../../conditional/src/shape.rs"]
mod shape;
#[allow(dead_code)]
#[path = "../../transfer/src/small.rs"]
mod small;
mod spatial;
mod stable;
mod train;

use curved_patches::parallel;
use data::{root, Result};
use grid::Grid;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::Path;

const BANDS: usize = 240;
const ISSUE: i64 = 2024;

const SECOND: i64 = 2004;
const VALIDATE: i64 = 2016;
#[derive(Clone)]
pub struct Event {
    pub year: i64,
    pub time: f64,
    pub lat: f64,
    pub lon: f64,
    pub depth: Option<f64>,
    pub mag: f64,
    pub independent: bool,
}

// A causal proximity screen. Every earlier M4.8+ event can contribute,
// including those itself preceded by another one. Simultaneous events
// cannot affect one another, and Jan 1 never resets the 30-day window.
fn screen(rows: &mut [Event]) {
    let mut earlier = std::collections::VecDeque::new();
    for e in rows {
        if e.mag < 4.8 {
            continue;
        }
        let here = geo::unit(e.lat, e.lon);
        while earlier.front().is_some_and(|&(t, _)| t < e.time - 30.) {
            earlier.pop_front();
        }
        e.independent = !earlier
            .iter()
            .rev()
            .any(|&(t, p)| t < e.time && geo::arc(p, here) <= 100.);
        earlier.push_back((e.time, here));
    }
}

const PERMUTATIONS: usize = 999;
const FIRST_SEED: u64 = 800001;
fn names() -> Vec<String> {
    ["real", "history", "fixed", "summary"]
        .map(str::to_owned)
        .into_iter()
        .chain((1..=PERMUTATIONS).map(|i| format!("shuffle{i:03}")))
        .collect()
}
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn map_bytes(p: &[f64]) -> Vec<u8> {
    assert!(
        p.iter().all(|v| *v > 0. && v.is_finite()) && (p.iter().sum::<f64>() - 1.).abs() < 1e-6
    );
    p.iter().flat_map(|v| (*v as f32).to_le_bytes()).collect()
}

#[derive(Clone, Copy, Debug)]
pub struct Start {
    pub cell: usize,
    pub mag: f64,
    pub sector: usize,
    pub origin: [f32; 2],
    pub offsets: [[f32; 2]; 100],
    pub label: usize,
    pub lag: f64,
    /// Historical rapid share conditional on a matched follow-up.
    pub competition: f64,
    /// Rapid share of the underlying rates for lag-conditioned training.
    pub intensity_share: f64,
    /// Observed distance (km), withheld from predictions like label and lag.
    pub radius: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Obs {
    pub cell: usize,
    pub month: usize,
    pub quiet: bool,
    pub cluster: usize,
    pub weight: f64,
}
impl Start {
    fn new(c: &sequences::Case, events: &[Event], competition: &priors::Competition) -> Self {
        let source = &events[c.source];
        let target = &events[c.target];
        let (competition, intensity_share) = competition.shares(source);
        Self {
            cell: c.cell,
            mag: source.mag,
            sector: c.sector,
            origin: c.origin,
            offsets: c.offsets.as_slice().try_into().unwrap(),
            label: c.label,
            lag: target.time - source.time,
            competition,
            intensity_share,
            radius: geo::arc(
                geo::unit(source.lat, source.lon),
                geo::unit(target.lat, target.lon),
            ),
        }
    }
    fn blind(&self) -> Self {
        Self {
            label: usize::MAX,
            lag: f64::NAN,
            radius: f64::NAN,
            intensity_share: f64::NAN,
            ..*self
        }
    }
}
fn results() -> std::path::PathBuf {
    root().join("research/replication/results")
}
fn main() -> Result<()> {
    let args = std::env::args().collect::<Vec<_>>();
    match args.get(1).map(String::as_str) {
        Some("fit") => train::fit(0),
        Some("benchmark") => train::fit(32),
        Some("score") => evaluate::run(Path::new(args.get(2).ok_or("project path")?)),
        _ => Err("Expected fit, benchmark or score".into()),
    }
}
