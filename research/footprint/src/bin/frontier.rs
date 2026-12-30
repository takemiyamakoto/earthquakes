//! Factor the spatial rate into occupied cell-months and their multiplicity.
//! All model inputs end in 2023. The replay is a separate Node command.
#[allow(dead_code)]
#[path = "../../../atlas/src/data.rs"]
mod data;
#[allow(dead_code)]
#[path = "../../../atlas/src/geo.rs"]
mod geo;
#[allow(dead_code)]
#[path = "../../../atlas/src/grid.rs"]
mod grid;
#[path = "frontier/inputs.rs"]
mod inputs;
#[path = "frontier/learn.rs"]
mod learn;
#[path = "frontier/study.rs"]
mod study;

use curved_patches::{parallel, regress};
use data::{root, Result};
use grid::Grid;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;

const ISSUE: i64 = 2024;
const TRAIN: usize = 6;
const D: usize = 16;
const BLOCKS: usize = 3;
const AREA: f64 = 0.05;
type Row = [f64; D];
const ORDER: [&str; 4] = ["frontier", "fixed", "noGeometry", "initial"];

#[derive(Clone, Copy, PartialEq)]
enum Arm {
    Measured,
    Fixed,
    Summary,
}

fn normalize(mut p: Vec<f64>) -> Vec<f64> {
    let sum = p.iter().sum::<f64>();
    for v in &mut p {
        *v /= sum;
        assert!(v.is_finite() && *v > 0.);
    }
    p
}
fn selected(n: usize) -> usize {
    (n as f64 * AREA).ceil() as usize
}
fn top(p: &[f64]) -> Vec<bool> {
    let k = selected(p.len());
    let mut ids: Vec<usize> = (0..p.len()).collect();
    ids.select_nth_unstable_by(k - 1, |&i, &j| {
        (p[j] as f32).total_cmp(&(p[i] as f32)).then(i.cmp(&j))
    });
    let mut chosen = vec![false; p.len()];
    for &i in &ids[..k] {
        chosen[i] = true;
    }
    chosen
}
fn main() -> Result<()> {
    let final_fit = match std::env::args().nth(1).as_deref() {
        Some("dev") => false,
        Some("fit") => true,
        _ => return Err("expected dev or fit".into()),
    };
    study::run(&Grid::new(240), final_fit)
}
