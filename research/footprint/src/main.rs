//! Location forecasts trained without opening the 2024–2025 scoring file.
#[allow(dead_code)]
#[path = "../../atlas/src/data.rs"]
mod data;
mod discovery;
#[path = "../../outlook/src/fold.rs"]
mod fold;
#[allow(dead_code)]
#[path = "../../atlas/src/geo.rs"]
mod geo;
#[allow(dead_code)]
#[path = "../../../model/src/geometry.rs"]
mod geometry;
#[allow(dead_code)]
#[path = "../../atlas/src/grid.rs"]
mod grid;
mod layers;
#[allow(dead_code)]
#[path = "../../atlas/src/world.rs"]
mod world;
use data::{pinned, root, year, Quake, Result};
use fold::{Row, Surface};
use grid::Grid;
use layers::{Map, BASE, COLUMNS};
use serde_json::json;
use std::fs;

#[derive(Clone)]
pub struct Event {
    pub point: [f64; 3],
    pub depth: f64,
}

const BANDS: usize = 240;
const ISSUE: i64 = 2024;
const SEED: u64 = 314159;
const AREA: f64 = 0.05;

fn sample(catalog: &[Quake], issue: i64) -> Vec<Quake> {
    catalog
        .iter()
        .take_while(|e| e.time < year(issue))
        .filter(|e| !pinned(e.depth))
        .cloned()
        .collect()
}

// Separate event rows and exposure rows. This makes the Makoto classifier
// contrast observed epicenters with draws from a history reference. Every
// cell participates in the likelihood, including all the empty ones.
fn rows(grid: &Grid, map: Map, later: &[Quake], output: &mut Vec<Row>) {
    let mut hits = vec![0.; grid.len()];
    for e in later {
        hits[grid.index(e.lat, e.lon)] += 1.;
    }
    for (i, x) in map.x.into_iter().enumerate() {
        if hits[i] > 0. {
            output.push(Row {
                x: x.clone(),
                hit: hits[i],
                mass: 0.,
            });
        }
        output.push(Row {
            x,
            hit: 0.,
            mass: map.prior[i] * later.len() as f64,
        });
    }
}

// Conditional probability of a cell given a catalog event somewhere on Earth.
fn forecast(map: &Map, surface: &Surface) -> Vec<f64> {
    let mut values: Vec<_> = map
        .x
        .iter()
        .zip(&map.prior)
        .map(|(x, q)| q * surface.log(x).exp())
        .collect();
    let sum: f64 = values.iter().sum();
    for v in &mut values {
        *v /= sum;
        assert!(v.is_finite() && *v > 0.);
    }
    values
}

// Reproduce the original 2024 inputs for post-hoc feature attribution.
// The audit script checks that these rebuild the published probability bytes.
fn audit(grid: &Grid, catalog: &[Quake], inputs: &[layers::Epicenter]) -> Result<()> {
    let mut history = layers::History::new(grid)?;
    history.advance(grid, inputs, ISSUE);
    let (fit, _) = world::pair(&sample(catalog, ISSUE));
    let shape = layers::geometry(grid, &fit);
    let map = layers::map(&history, &shape);
    let mut bytes = vec![];
    for (q, row) in map.prior.iter().zip(&map.x) {
        for v in std::iter::once(q).chain(row) {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
    }
    fs::write(root().join(".cache/footprint/original-x.bin"), bytes)?;
    Ok(())
}

fn main() -> Result<()> {
    let clock = std::time::Instant::now();
    let grid = Grid::new(BANDS);
    let catalog = data::read(".cache/footprint/geometry.csv")?;
    if catalog.len() != 97910
        || !catalog.iter().all(|e| {
            e.time >= year(1990)
                && e.time < year(ISSUE)
                && (0. ..=700.).contains(&e.depth)
                && e.mag >= 4.8
        })
    {
        return Err("Expected only the atlas training snapshot through 2023".into());
    }
    let inputs = layers::locations()?;
    match std::env::args().nth(1).as_deref() {
        Some("network") => return discovery::direct::trust::network::run(&grid, &inputs, true),
        Some("network-dev") => {
            return discovery::direct::trust::network::run(&grid, &inputs, false)
        }
        Some("trust") => return discovery::direct::trust::run(&grid, &inputs, true),
        Some("trust-dev") => return discovery::direct::trust::run(&grid, &inputs, false),
        Some("prepare-trust") => return discovery::direct::trust::prepare(&grid),
        Some("direct") => return discovery::direct::run(&grid, true),
        Some("direct-audit") => return discovery::direct::audit(&grid),
        Some("direct-dev") => return discovery::direct::run(&grid, false),
        Some("prepare-direct") => return discovery::direct::prepare(&grid, &catalog, &inputs),
        Some("discover") => return discovery::run(&grid, &catalog, &inputs),
        Some("explain") => return discovery::explain(&grid, &inputs),
        Some("audit") => return audit(&grid, &catalog, &inputs),
        None => {}
        _ => {
            return Err(concat!(
                "expected discover, explain, audit, prepare-direct, direct-dev, direct-audit, ",
                "direct, prepare-trust, trust-dev, trust, network-dev, network or no argument"
            )
            .into())
        }
    }
    let mut history = layers::History::new(&grid)?;
    let (mut train, mut check, mut windows) = (vec![], vec![], vec![]);
    let mut seen = 0;
    let mut output = None;
    for issue in (1996..=ISSUE).step_by(2) {
        let end = inputs.partition_point(|e| e.year() < issue);
        history.advance(&grid, &inputs[seen..end], issue);
        seen = end;
        let before = sample(&catalog, issue);
        eprintln!(
            "{issue} · {} measured depths · {} historical epicenters",
            before.len(),
            end
        );
        let (fit, _) = world::pair(&before);
        let shape = layers::geometry(&grid, &fit);
        let map = layers::map(&history, &shape);
        let start = catalog.partition_point(|e| e.time < year(issue));
        let stop = catalog.partition_point(|e| e.time < year(issue + 2));
        let target = &catalog[start..stop];
        windows.push(json!({"issue":issue,"locations":end,"depths":before.len(),"components":fit.patches.len(),"trainingTargets":target.len()}));
        if issue == ISSUE {
            assert_eq!(
                (target.len(), before.len(), fit.patches.len()),
                (0, 53096, 355)
            );
            output = Some(map);
        } else {
            rows(
                &grid,
                map,
                target,
                if issue < 2018 { &mut train } else { &mut check },
            );
        }
    }
    let map = output.unwrap();
    let train: Vec<_> = train.iter().collect();
    let check: Vec<_> = check.iter().collect();
    let fit = |size: usize| {
        eprintln!("{} s · fitting {size} columns", clock.elapsed().as_secs());
        fold::fit(&train, Some(&check), &(0..size).collect::<Vec<_>>(), SEED)
    };
    let geometry = fit(COLUMNS.len());
    let reference = fit(BASE);
    let mut bytes = Vec::new();
    for model in [&geometry, &reference] {
        for v in forecast(&map, model) {
            bytes.extend_from_slice(&(v as f32).to_le_bytes());
        }
    }
    let note = json!({"bands": BANDS,"area":AREA,"km":grid.km(),"issue":ISSUE,"through":2025,"minimum":4.8,
        "locations":seen, "ancient":history.ancient,"windows":windows,
        "columns":COLUMNS,"geometry":geometry,"reference":reference});
    let folder = root().join("public/data");
    fs::write(folder.join("footprint.bin"), bytes)?;
    fs::write(
        folder.join("footprint-model.json"),
        serde_json::to_vec_pretty(&note)?,
    )?;
    eprintln!(
        "{} s · {} cells, {} creases with geometry, {} without",
        clock.elapsed().as_secs(),
        grid.len(),
        geometry.creases.len(),
        reference.creases.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn event(y: i64, z: f64) -> Quake {
        Quake {
            id: String::new(),
            time: year(y),
            lat: 0.,
            lon: 180.,
            depth: z,
            mag: 5.,
            unit: geo::unit(0., 180.),
            at: geo::ecef(0., 180., z),
        }
    }
    #[test]
    fn fit_obeys_issue_boundary_and_pinned_rule() {
        let prior = sample(
            &[
                event(1999, 10.),
                event(2000, 5.),
                event(2001, 24.),
                event(2002, 70.),
            ],
            2002,
        );
        assert_eq!(prior.len(), 1);
        assert_eq!(prior[0].depth, 24.);
    }
    #[test]
    fn held_out_depth_never_routes_an_epicenter_and_empty_cells_have_mass() {
        let g = Grid::new(12);
        let n = g.len();
        let map = Map {
            x: vec![vec![0.]; n],
            prior: vec![1. / n as f64; n],
        };
        let mut train = vec![];
        rows(&g, map, &[event(2010, 6.), event(2010, 450.)], &mut train);
        assert_eq!(train.len(), n + 1);
        assert_eq!(train.iter().filter(|r| r.hit == 2.).count(), 1);
        assert!((train.iter().map(|r| r.mass).sum::<f64>() - 2.).abs() < 1e-10);
    }
    #[test]
    fn a_learned_geometry_term_modifies_a_normalized_forecast() {
        let surface = Surface {
            columns: vec![BASE],
            mean: vec![0.],
            deviation: vec![1.],
            tilt: vec![1.],
            bias: 0.,
            creases: vec![],
        };
        let mut x = vec![vec![0.; COLUMNS.len()]; 2];
        x[0][BASE] = 1.;
        let p = forecast(
            &Map {
                x,
                prior: vec![0.5, 0.5],
            },
            &surface,
        );
        assert!((p[0] + p[1] - 1.).abs() < 1e-12);
        assert!((p[0] / p[1] - 1_f64.exp()).abs() < 1e-12);
    }
}
