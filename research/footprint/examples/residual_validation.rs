//! Descriptive ablations at the frozen scales. No selection.
//! This reads only earlier windows and the frozen model, never the replay.
//! Keep the module interface identical to the locked residual executable.
#![allow(dead_code)]
#[path = "../../atlas/src/data.rs"]
mod data;
#[path = "../src/bin/residual/features.rs"]
mod features;
#[path = "../src/bin/residual/fit.rs"]
mod fit;
#[path = "../../atlas/src/geo.rs"]
mod geo;
#[path = "../../atlas/src/grid.rs"]
mod grid;
#[path = "../src/bin/frontier/inputs.rs"]
mod inputs;
#[path = "../src/bin/frontier/learn.rs"]
mod learn;
#[path = "../src/bin/residual/time.rs"]
mod time;
#[path = "../src/bin/residual/volume.rs"]
mod volume;

use curved_patches::{parallel, regress};
use data::{root, Result};
use grid::Grid;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;

const ISSUE: i64 = 2024;
const TRAIN: usize = 6;
const D: usize = 16;
const BLOCKS: usize = 3;
const AREA: f64 = 0.05;
type Row = [f64; D];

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

#[derive(Default, Clone, Copy)]
struct Score {
    hits: usize,
    first: usize,
    nats: f64,
}
impl Score {
    fn add(&mut self, w: &inputs::Window, p: &[f64]) {
        assert!(w.issue >= 2016 && w.issue + 2 <= ISSUE);
        for (i, selected) in top(p).into_iter().enumerate() {
            self.hits += usize::from(selected) * w.y[i];
            self.first += usize::from(selected) * w.months[i];
            self.nats += w.y[i] as f64 * ((p[i] as f32 as f64) / (w.base[i] as f32 as f64)).ln();
        }
    }
}
fn without(w: &mut inputs::Window, fits: &[fit::Fit], scale: fit::Scale, block: usize) -> Vec<f64> {
    // Zero the centered terms at inference, holding the rest fixed.
    let mut empty = vec![[0.; D]; w.y.len()];
    std::mem::swap(&mut w.x[block], &mut empty);
    let p = fit::predict(fits, w, false).map(w, scale);
    std::mem::swap(&mut w.x[block], &mut empty);
    p
}
fn export(windows: &mut [inputs::Window], scale: fit::Scale) -> Result<()> {
    // Reproduce BOTH published endpoints before muting one block at a
    // time. Write diagnostics only in the ignored cache, never to the site.
    let (w, train) = windows.split_last_mut().unwrap();
    assert_eq!(w.issue, ISSUE);
    assert!(w.y.iter().all(|&n| n == 0));
    let full = fit::train(train, true);
    let bytes = |p: Vec<f64>| {
        p.into_iter()
            .flat_map(|v| (v as f32).to_le_bytes())
            .collect::<Vec<_>>()
    };
    let saved = fs::read(root().join("public/data/residual.bin"))?;
    let width = w.y.len() * 4;
    for (j, mute) in [(0, false), (3, true)] {
        let recomputed = bytes(fit::predict(&full, w, mute).map(w, scale));
        assert!(
            saved[width * j..width * (j + 1)] == recomputed,
            "frozen endpoint mismatch"
        );
    }
    let a = bytes(without(w, &full, scale, 1));
    let b = bytes(without(w, &full, scale, 2));
    fs::write(
        root().join(".cache/footprint/residual-ablations.bin"),
        [a, b].concat(),
    )?;
    Ok(())
}
fn main() -> Result<()> {
    let m: Value =
        serde_json::from_slice(&fs::read(root().join("public/data/residual-model.json"))?)?;
    assert_eq!(m["features"], serde_json::to_value(features::LABELS)?);
    let scale = fit::Scale {
        intensity: m["scale"]["intensity"].as_f64().unwrap(),
        rank: m["scale"]["rank"].as_f64().unwrap(),
    };
    let mut windows = features::windows(&Grid::new(240), false, true)?;
    export(&mut windows, scale)?;
    windows.pop();
    let (training, validation) = windows.split_at_mut(TRAIN);
    let full = fit::train(training, true);
    let activity = fit::train(training, false);
    let mut totals = [Score::default(); 6];
    let mut n = 0;
    for (j, w) in validation.iter_mut().enumerate() {
        let predicted = |fits: &[fit::Fit], w: &inputs::Window, muted| {
            fit::predict(fits, w, muted).map(w, scale)
        };
        let p = predicted(&full, w, false);
        let trial = &m["validation"]["trials"]
            [m["validation"]["selected"].as_u64().unwrap() as usize]["pairs"][j];
        let mut check = Score::default();
        check.add(w, &p);
        assert_eq!(trial["hits"], check.hits);
        assert_eq!(trial["activeHits"], check.first);
        assert!((trial["netLog"].as_f64().unwrap() - check.nats).abs() < 1e-9);
        n += w.y.iter().sum::<usize>();
        totals[0].add(w, &w.base);
        totals[1].add(w, &p);
        totals[2].add(w, &predicted(&activity, w, false));
        totals[3].add(w, &predicted(&full, w, true));
        for block in [1, 2] {
            let p = without(w, &full, scale, block);
            totals[block + 3].add(w, &p);
        }
    }
    assert_eq!(m["validationEvents"], n);
    println!("2016–23, {n} events. Hits, first-per-month hits, log gain over Combined");
    for (label, s) in [
        "Combined",
        "Residual 3D",
        "Activity refit",
        "Both 3D blocks muted",
        "Transport muted",
        "Direct terms muted",
    ]
    .into_iter()
    .zip(totals)
    {
        println!(
            "{label:<23} {} {} {:+.8}",
            s.hits,
            s.first,
            s.nats / n as f64
        );
    }
    Ok(())
}
