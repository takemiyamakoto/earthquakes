//! Does sheet geometry add anything once aftershock triggering is modelled?
use crate::data::{proximity, threshold, year, Quake, Result};
use crate::etas::{initial, Problem, BASE, M0};
use crate::features::{geometry, measured, smooth, spacing, Null};
use crate::grid::Grid;
use crate::places::BANDS;
use crate::score::{bootstrap, mean};
use crate::world;
use serde_json::{json, Value};

/// Background share per cell from declustered epicenters before `start`.
pub fn share(grid: &Grid, past: &[Quake], lone: &[bool]) -> Vec<f64> {
    let quiet: Vec<Quake> = past
        .iter()
        .zip(lone)
        .filter(|(_, l)| **l)
        .map(|(e, _)| e.clone())
        .collect();
    let widths = spacing(&quiet, 3, 18., 120.);
    let f = smooth(grid, &quiet, |i| widths[i], |_| 1.);
    let total: f64 = f.iter().sum();
    f.iter()
        .map(|v| 0.95 * v / total + 0.05 / grid.len() as f64)
        .collect()
}

const VARIANTS: [(&str, &[usize]); 4] = [
    ("etas", &[]),
    ("background", &[0, 1, BASE, BASE + 1, BASE + 2]),
    ("triggering", &[0, 1, BASE + 3, BASE + 4]),
    (
        "both",
        &[0, 1, BASE, BASE + 1, BASE + 2, BASE + 3, BASE + 4],
    ),
];

pub struct Run {
    pub start: f64,
    /// Per event: log rate under Poisson, then each variant.
    pub logs: Vec<[f64; 5]>,
    pub expected: [f64; 5],
    pub events: Vec<usize>,
    pub fits: Vec<Vec<f64>>,
}

pub struct Setting {
    pub grid: Grid,
    pub cells: Vec<usize>,
    pub events: Vec<Quake>,
}

/// Fit on the four years before `start`, then score up to `end`.
pub fn run(all: &[Quake], set: &Setting, lone: &[bool], start: f64, end: f64) -> Run {
    let area = 4. * std::f64::consts::PI * crate::geo::R.powi(2) / set.grid.len() as f64;
    let early = start - (year(2004) - year(2000));
    let problem = |from: f64, to: f64| {
        let n = all.partition_point(|e| e.time < from);
        let (curved, regional) = world::pair(&measured(&all[..n]));
        let [support, bend, cross, ..] = geometry(&set.grid, &curved, &regional, Null::None);
        Problem::new(
            &set.events,
            &set.cells,
            from,
            to,
            share(&set.grid, &all[..n], &lone[..n]),
            [support, bend, cross],
            area,
        )
    };
    let (train, test) = (problem(early, start), problem(start, end));
    let free: Vec<usize> = (0..BASE).collect();
    let base = train.fit(&initial(train.len() as f64 / (start - early)), &free);
    let mut fits = vec![];
    let mut logs = vec![[0.; 5]; test.len()];
    let mut expected = [0.; 5];
    // A Poisson process with the same background and no triggering.
    let mut flat = base.clone();
    flat[0] = (train.len() as f64 / (start - early)).ln();
    flat[1] = -60.;
    for (k, x) in std::iter::once(flat)
        .chain(VARIANTS.iter().map(|(_, f)| {
            if f.is_empty() {
                base.clone()
            } else {
                train.fit(&base, f)
            }
        }))
        .enumerate()
    {
        let (l, e) = test.rates(&x);
        logs.iter_mut().zip(l).for_each(|(a, b)| a[k] = b);
        expected[k] = e;
        fits.push(x);
    }
    let first = set.events.partition_point(|e| e.time < start);
    eprintln!(
        "sequences from {:.0}: {} targets, {} pairs",
        start,
        test.len(),
        test.pairs()
    );
    Run {
        start,
        logs,
        expected,
        events: (first..first + test.len()).collect(),
        fits,
    }
}

pub fn setting(all: &[Quake]) -> Setting {
    let grid = Grid::new(BANDS);
    let events: Vec<Quake> = all.iter().filter(|e| e.mag >= M0).cloned().collect();
    let cells = events.iter().map(|e| grid.index(e.lat, e.lon)).collect();
    Setting {
        grid,
        cells,
        events,
    }
}

/// Information gain per event of column `a` over column `b`.
pub fn gain(set: &Setting, runs: &[&Run], a: usize, b: usize) -> Value {
    let (mut g, mut blocks) = (vec![], vec![]);
    for r in runs {
        let shift = (r.expected[a] - r.expected[b]) / r.logs.len() as f64;
        for (l, &i) in r.logs.iter().zip(&r.events) {
            g.push(l[a] - l[b] - shift);
            blocks.push(set.cells[i] / 40 * 1000 + (set.events[i].time / 91.3125) as usize % 1000);
        }
    }
    json!({"n": g.len(), "gain": mean(&g), "interval": bootstrap(&g, &blocks, 2000, 3)})
}

pub fn study(all: &[Quake]) -> Result<Value> {
    let set = setting(all);
    let near = proximity(all);
    let cut = threshold(&near.iter().map(|p| p.1).collect::<Vec<_>>());
    let lone: Vec<bool> = near.iter().map(|p| p.1 > cut).collect();
    let runs: Vec<Run> = (2000..=2024)
        .step_by(2)
        .map(|y| run(all, &set, &lone, year(y), year(y + 2)))
        .collect();
    let names = ["poisson", "etas", "background", "triggering", "both"];
    let table = |r: Vec<&Run>| {
        json!({
            "etas over poisson": gain(&set, &r, 1, 0),
            "background over etas": gain(&set, &r, 2, 1),
            "triggering over etas": gain(&set, &r, 3, 1),
            "both over etas": gain(&set, &r, 4, 1),
        })
    };
    Ok(json!({
        "minimum_magnitude": M0, "models": names,
        "parameters": ["ln background per day", "ln productivity", "magnitude exponent", "ln c days", "ln (p-1)", "ln d km", "distance exponent", "ln (q-1)", "background support", "background curvature", "background crossing", "triggering curvature", "triggering crossing"],
        "retrospective": table(runs.iter().filter(|r| r.start < year(2014)).collect()),
        "inspected": table(runs.iter().filter(|r| r.start >= year(2014)).collect()),
        "windows": runs.iter().zip((2000..).step_by(2)).map(|(r, y): (_, i64)| json!({
            "start": y, "n": r.logs.len(), "expected": r.expected, "fits": r.fits,
            "gains": (1..5).map(|k| gain(&set, &[r], k, usize::from(k > 1))).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    }))
}
