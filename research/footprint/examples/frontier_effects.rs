//! Descriptive contribution of the 16 fitted-volume terms with all other
//! inputs and coefficients held fixed. Verify the issued intermediate maps
//! before exporting anything. This does not refit or read the outcome file.
#[allow(dead_code)]
#[path = "../../atlas/src/data.rs"]
mod data;
#[allow(dead_code)]
#[path = "../../atlas/src/geo.rs"]
mod geo;
#[allow(dead_code)]
#[path = "../../atlas/src/grid.rs"]
mod grid;
#[allow(dead_code)]
#[path = "../src/bin/frontier/inputs.rs"]
mod inputs;
use data::{root, Result};
use grid::Grid;
use serde::Deserialize;
use std::fs;
const ISSUE: i64 = 2024;
const BLOCKS: usize = 3;
const D: usize = 16;
type Row = [f64; D];
type Terms = [Row; BLOCKS];
#[derive(PartialEq, Clone, Copy)]
enum Arm {
    Measured,
    Fixed,
    Summary,
}
fn normalize(mut p: Vec<f64>) -> Vec<f64> {
    let s = p.iter().sum::<f64>();
    for v in &mut p {
        *v /= s;
    }
    p
}
#[derive(Deserialize)]
struct Fit {
    months: Terms,
    repeats: Terms,
    boundary: Terms,
    intercept: f64,
}
#[derive(Deserialize)]
struct Model {
    issue: i64,
    models: Vec<Fit>,
    strength: f64,
}

fn contribution(x: [Row; BLOCKS], fit: &Fit, strength: f64, keep: usize) -> [f64; 3] {
    let dot = |w: &Terms| {
        x.iter()
            .zip(w)
            .take(keep)
            .map(|(row, c)| row.iter().zip(c).map(|(a, b)| a * b).sum::<f64>())
            .sum::<f64>()
    };
    let share = 1. / (1. + (-(fit.intercept + dot(&fit.repeats)).clamp(-4., 2.)).exp());
    [
        dot(&fit.months).clamp(-1.5, 1.5),
        -(1. - share).ln(),
        strength * dot(&fit.boundary).clamp(-1.5, 1.5),
    ]
}
fn main() -> Result<()> {
    let out = root().join("public/data");
    let model: Model = serde_json::from_slice(&fs::read(out.join("frontier-model.json"))?)?;
    assert_eq!(model.issue, ISSUE);
    let g = Grid::new(240);
    let past = inputs::archive(&g, "history.csv")?;
    let w = inputs::load(&g, &past, &[], ISSUE, Arm::Measured)?;
    let mut parts = vec![];
    let mut bytes = vec![];
    for i in 0..g.len() {
        let x = std::array::from_fn(|b| w.x[b][i]);
        let with = contribution(x, &model.models[0], model.strength, BLOCKS);
        let muted = contribution(x, &model.models[0], model.strength, BLOCKS - 1);
        for (a, b) in with.into_iter().zip(muted) {
            bytes.extend_from_slice(&((a - b) as f32).to_le_bytes());
        }
        parts.push(with);
    }
    let adjusted = |base: &[f64], k: usize| {
        normalize(
            base.iter()
                .zip(&parts)
                .map(|(q, t)| q * t[k].exp())
                .collect(),
        )
    };
    let active = adjusted(&w.base, 0);
    let intensity = adjusted(&active, 1);
    let rank = adjusted(&w.network, 2);
    let issued = fs::read(out.join("frontier-details.bin"))?;
    let mut rebuilt = Vec::with_capacity(issued.len());
    for v in [&w.network, &active, &intensity, &rank] {
        for &p in v {
            rebuilt.extend_from_slice(&(p as f32).to_le_bytes());
        }
    }
    if rebuilt != issued {
        return Err("the contributions did not reproduce the issued maps".into());
    }
    fs::write(out.join("frontier-effects.bin"), bytes)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_positive_repeat_logit_increases_multiplicity() {
        let mut model = Fit {
            months: [[0.; D]; BLOCKS],
            repeats: [[0.; D]; BLOCKS],
            boundary: [[0.; D]; BLOCKS],
            intercept: 0.,
        };
        let mut x = [[0.; D]; BLOCKS];
        x[2][0] = 1.;
        model.repeats[2][0] = 2_f64.ln();
        let all = contribution(x, &model, 1., 3);
        let none = contribution(x, &model, 1., 2);
        assert!((all[1].exp() - 3.).abs() < 1e-10);
        assert!((none[1].exp() - 2.).abs() < 1e-10);
        assert_eq!(all[0], 0.);
        assert_eq!(all[2], 0.);
    }
}
