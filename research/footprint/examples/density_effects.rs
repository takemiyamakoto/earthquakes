//! Recover the terms in log(p_3D / p_30km). No fitting or scoring data.
//! Refuse to export if the terms fail to reconstruct either issued map.
#[allow(dead_code)]
#[path = "../../atlas/src/data.rs"]
mod data;
#[allow(dead_code)]
#[path = "../src/bin/density/fields.rs"]
mod fields;
#[allow(dead_code)]
#[path = "../../atlas/src/geo.rs"]
mod geo;
#[allow(dead_code)]
#[path = "../../atlas/src/grid.rs"]
mod grid;
use data::{root, Result};
use grid::Grid;
use serde::Deserialize;
use std::fs;
const ISSUE: i64 = 2024;
const N: usize = 16;
type Block = [f64; N];

#[derive(Deserialize)]
struct Snapshot {
    issue: i64,
    fixed: bool,
    history: Vec<f32>,
    geometry: Vec<f32>,
    initial: Vec<f32>,
    context: Vec<[f32; 10]>,
    counts: Vec<usize>,
}
#[derive(Deserialize)]
struct Fit {
    beta: [Block; 2],
}
#[derive(Deserialize)]
struct Model {
    activity: Fit,
    shape: [Fit; 2],
}

fn main() -> Result<()> {
    let input = root().join(".cache/footprint/trust");
    let output = root().join("public/data");
    let grid = Grid::new(240);
    let events = fields::load()?;
    let read = |name: &str| -> Result<Snapshot> {
        let s: Snapshot = serde_json::from_slice(&fs::read(input.join(name))?)?;
        assert_eq!(s.issue, ISSUE);
        assert!(s.counts.iter().all(|&n| n == 0));
        Ok(s)
    };
    let s = read("2024-3d.json")?;
    let f = read("2024-flat.json")?;
    assert!(!s.fixed && f.fixed && s.history == f.history);
    let (activity, arms) = fields::build(&grid, &events, ISSUE, [&s, &f]);
    let model: Model = serde_json::from_slice(&fs::read(output.join("density-model.json"))?)?;
    let maps = fs::read(output.join("density.bin"))?;
    let predict = |base: &[f64], x: &[Vec<Block>; 2], fit: &Fit, map: usize| {
        let mut p = base.to_vec();
        for (i, v) in p.iter_mut().enumerate() {
            let mut d = 0.;
            for t in 0..2 {
                for j in 0..N {
                    d += x[t][i][j] * fit.beta[t][j];
                }
            }
            *v *= d.clamp(-2.5, 2.5).exp();
        }
        let z = p.iter().sum::<f64>();
        for v in &mut p {
            *v /= z;
        }
        let start = map * grid.len() * 4;
        assert!(p
            .iter()
            .flat_map(|&v| (v as f32).to_le_bytes())
            .eq(maps[start..start + grid.len() * 4].iter().copied()));
        (p, z.ln())
    };
    let h: Vec<_> = s.history.iter().map(|&v| v as f64).collect();
    let (base, _) = predict(&h, &activity, &model.activity, 2);
    let mut terms = vec![[0.; 5]; grid.len()];
    for arm in 0..2 {
        let fit = &model.shape[arm];
        let (p, offset) = predict(&base, &arms[arm], fit, arm);
        let sign = if arm == 0 { 1. } else { -1. };
        for (i, row) in terms.iter_mut().enumerate() {
            // Projection, component geometry, component activity, local
            // depth statistics, clipping and global normalization.
            let mut raw = 0.;
            for t in 0..2 {
                for j in 0..N {
                    let k = match (t, j) {
                        (0, 0..=1 | 12..=15) | (1, 13..=15) => 0,
                        (0, 2..=7) | (1, 11..=12) => 1,
                        (0, 8..=11) => 2,
                        (1, 0..=10) => 3,
                        _ => unreachable!(),
                    };
                    let contribution = arms[arm][t][i][j] * fit.beta[t][j];
                    row[k] += sign * contribution;
                    raw += contribution;
                }
            }
            let adjust = raw.clamp(-2.5, 2.5) - raw - offset;
            row[4] += sign * adjust;
            assert!((raw + adjust - (p[i] / base[i]).ln()).abs() < 1e-10);
        }
    }
    let bytes: Vec<_> = terms
        .into_iter()
        .flatten()
        .flat_map(|v| (v as f32).to_le_bytes())
        .collect();
    fs::write(output.join("density-effects.bin"), bytes)?;
    Ok(())
}
