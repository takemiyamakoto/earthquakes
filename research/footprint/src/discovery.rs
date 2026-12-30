//! Choose the support of a Makoto 3D fit by its ability to locate later events.
//! The only files read here end in 2023. The 2024 issue has no outcome rows.
use super::*;
use crate::geo::{ecef, geodetic};
use crate::layers::{Epicenter, History};
use curved_patches::{
    dot,
    linalg::{eigen, moments},
    parallel,
    patch::Limits,
    Patch, Shape, V3,
};
use serde::Serialize;
use serde_json::Value;

#[path = "direct.rs"]
pub mod direct;

const VALIDATE: i64 = 2016;
const FEATURES: [&str; 5] = [
    "projected density",
    "contrast with 45 km smoothing of the same epicenters",
    "share deeper than 70 km",
    "dip",
    "curvature",
];

#[derive(Copy, Clone, Debug, Serialize, serde::Deserialize)]
struct Design {
    capacity: usize,
    along: f64,
}

// Bisect in the longest principal direction. The narrowest groups retain
// at least half the specified capacity except for a very small full input.
fn split<'a>(points: &'a mut [V3], capacity: usize, out: &mut Vec<&'a [V3]>) {
    if points.len() <= capacity {
        out.push(points);
        return;
    }
    let (_, _, covariance) = moments(points, &vec![1.; points.len()]).unwrap();
    let axis = eigen(covariance).1[0];
    let mid = points.len() / 2;
    points.select_nth_unstable_by(mid, |&a, &b| {
        dot(a, axis)
            .total_cmp(&dot(b, axis))
            .then_with(|| a.partial_cmp(&b).unwrap())
    });
    let (a, b) = points.split_at_mut(mid);
    split(a, capacity, out);
    split(b, capacity, out);
}

fn fit_volume(mut points: Vec<V3>, design: Design) -> Vec<Patch> {
    let n = points.len();
    let mut groups = vec![];
    split(&mut points, design.capacity, &mut groups);
    let limits = Limits {
        sigma: 3.,
        spread: 6.,
        ridge: 10.,
        rows: 512,
    };
    parallel::map(&groups, |g| {
        // Patch::fit asks makoto-learn for the five normalized coefficients
        // of height in the local frame, retaining a bend only if it helps.
        let mut p = Patch::fit(Shape::Curved, g, &vec![1.; g.len()], None, limits, None)?;
        // A compact density should not bridge ocean basins or cut into the core.
        if p.spread[0] > 600. {
            return None;
        }
        p.spread[0] *= design.along;
        p.weight = p.n / n as f64;
        Some(p)
    })
    .into_iter()
    .flatten()
    .collect()
}

fn measured(e: &Epicenter) -> bool {
    e.year() >= 1973
        && e.depth
            .is_some_and(|z| !pinned(z) && (0. ..=700.).contains(&z))
}

fn positions(inputs: &[Epicenter], level: bool) -> Vec<V3> {
    inputs
        .iter()
        .filter_map(|e| {
            let z = e.depth?;
            if !measured(e) {
                return None;
            }
            // Matched control retains the exact same sample and removes depth variation.
            Some(ecef(e.latitude, e.longitude, if level { 30. } else { z }))
        })
        .collect()
}

fn project(grid: &Grid, patches: &[Patch], control: &[f64]) -> Vec<Vec<f64>> {
    let mut sums = vec![[0.; 4]; grid.len()];
    let parts = parallel::map(patches, |p| {
        layers::project(grid, p, 256 + (1_048_576. * p.weight).round() as usize)
    });
    for points in parts {
        for (cell, v) in points {
            for k in 0..4 {
                sums[cell][k] += v[k];
            }
        }
    }
    let n = grid.len() as f64;
    sums.into_iter()
        .zip(control)
        .map(|([m, deep_mass, dip, bend], &q)| {
            let density = (n * m).ln_1p();
            let support = m + 1. / n;
            vec![
                density,
                density - (n * q).ln_1p(),
                deep_mass / support,
                dip / support,
                bend / support,
            ]
        })
        .collect()
}

struct Window<'a> {
    issue: i64,
    before: &'a [Epicenter],
    targets: &'a [Quake],
    smooth: Vec<f64>,
    history: Map,
}

fn windows<'a>(
    grid: &Grid,
    catalog: &'a [Quake],
    inputs: &'a [Epicenter],
) -> Result<Vec<Window<'a>>> {
    let mut history = History::new(grid)?;
    let mut output = vec![];
    let mut seen = 0;
    let mut smooth = vec![0.; grid.len()];
    let mut measure = 0;
    for issue in (1996..=ISSUE).step_by(2) {
        let end = inputs.partition_point(|e| e.year() < issue);
        history.advance(grid, &inputs[seen..end], issue);
        for e in &inputs[seen..end] {
            if measured(e) {
                grid::deposit(grid, &mut smooth, e.latitude, e.longitude, 45., 1.);
                measure += 1;
            }
        }
        let start = catalog.partition_point(|e| e.time < year(issue));
        let stop = catalog.partition_point(|e| e.time < year(issue + 2));
        let history = layers::map(&history, &vec![[0.; 4]; grid.len()]);
        output.push(Window {
            issue,
            before: &inputs[..end],
            targets: &catalog[start..stop],
            smooth: smooth.iter().map(|s| s / measure as f64).collect(),
            history,
        });
        seen = end;
    }
    assert!(output.last().unwrap().targets.is_empty());
    Ok(output)
}

// Identical fitting procedure in development and the final refit. The last
// two/three pairs choose nonlinear terms before refitting all coefficients.
fn learn(
    grid: &Grid,
    periods: &[Window],
    maps: impl Iterator<Item = Map>,
    columns: usize,
    stop: i64,
) -> Surface {
    let (mut train, mut check) = (vec![], vec![]);
    let cut = if stop == ISSUE { 2018 } else { 2012 };
    for (period, map) in periods.iter().zip(maps).take_while(|(w, _)| w.issue < stop) {
        assert!(!period.targets.is_empty());
        rows(
            grid,
            map,
            period.targets,
            if period.issue < cut {
                &mut train
            } else {
                &mut check
            },
        );
    }
    fold::fit(
        &train.iter().collect::<Vec<_>>(),
        Some(&check.iter().collect::<Vec<_>>()),
        &(0..columns).collect::<Vec<_>>(),
        SEED,
    )
}

fn reference(grid: &Grid, periods: &[Window], stop: i64) -> (Surface, Vec<Vec<f64>>) {
    let model = learn(
        grid,
        periods,
        periods.iter().map(|w| Map {
            x: w.history.x.clone(),
            prior: w.history.prior.clone(),
        }),
        BASE,
        stop,
    );
    let maps = periods
        .iter()
        .map(|w| forecast(&w.history, &model))
        .collect();
    (model, maps)
}

struct Fields {
    x: Vec<Vec<f64>>,
    count: usize,
    patches: Vec<Patch>,
}
fn fields(grid: &Grid, w: &Window, design: Design, level: bool) -> Fields {
    let points = positions(w.before, level);
    let count = points.len();
    let patches = fit_volume(points, design);
    let x = project(grid, &patches, &w.smooth);
    Fields { x, count, patches }
}
fn residual(
    grid: &Grid,
    periods: &[Window],
    base: &[Vec<f64>],
    shapes: &[Fields],
    stop: i64,
) -> Surface {
    learn(
        grid,
        periods,
        shapes.iter().zip(base).map(|(f, p)| Map {
            x: f.x.clone(),
            prior: p.clone(),
        }),
        FEATURES.len(),
        stop,
    )
}

fn adjust(q: &[f64], x: &[Vec<f64>], s: &Surface, strength: f64) -> Vec<f64> {
    let mut p: Vec<_> = q
        .iter()
        .zip(x)
        .map(|(q, x)| q * (strength * s.log(x)).exp())
        .collect();
    let total = p.iter().sum::<f64>();
    p.iter_mut().for_each(|v| *v /= total);
    p
}

fn top(p: &[f64]) -> Vec<bool> {
    let mut ix: Vec<_> = (0..p.len()).collect();
    ix.sort_unstable_by(|&i, &j| (p[j] as f32).total_cmp(&(p[i] as f32)).then(i.cmp(&j)));
    let mut mask = vec![false; p.len()];
    for &i in ix.iter().take((AREA * p.len() as f64).ceil() as usize) {
        mask[i] = true
    }
    mask
}

#[derive(Serialize)]
struct Candidate {
    design: Design,
    strength: f64,
    events: usize,
    hits: usize,
    history: usize,
    gain: f64,
    windows: Vec<Value>,
}

fn evaluate(grid: &Grid, periods: &[Window], base: &[Vec<f64>], design: Design) -> Vec<Candidate> {
    let shapes: Vec<_> = periods
        .iter()
        .map(|w| fields(grid, w, design, false))
        .collect();
    let s = residual(grid, periods, base, &shapes, VALIDATE);
    let score = |strength| {
        let mut cand = Candidate {
            design,
            strength,
            events: 0,
            hits: 0,
            history: 0,
            gain: 0.,
            windows: vec![],
        };
        for (i, w) in periods
            .iter()
            .enumerate()
            .filter(|(_, w)| w.issue >= VALIDATE && w.issue < ISSUE)
        {
            let q = &base[i];
            let p = adjust(q, &shapes[i].x, &s, strength);
            let (a, b) = (top(&p), top(q));
            let (mut hits, mut history, mut gain) = (0, 0, 0.);
            for e in w.targets {
                let k = grid.index(e.lat, e.lon);
                hits += usize::from(a[k]);
                history += usize::from(b[k]);
                gain += (p[k] / q[k]).ln();
            }
            let events = w.targets.len();
            cand.events += events;
            cand.hits += hits;
            cand.history += history;
            cand.gain += gain;
            cand.windows.push(json!({"issue":w.issue,"hits":hits,"history":history,"events":events,"gain":gain/events as f64}));
        }
        cand.gain /= cand.events as f64;
        cand
    };
    [0.25, 0.5, 0.75, 1.].into_iter().map(score).collect()
}

fn volume(f: &Fields) -> Value {
    let patches: Vec<_> = f
        .patches
        .iter()
        .map(|p| {
            let mut export = p.clone();
            export.origin = geodetic(p.origin);
            export
        })
        .collect();
    json!({"fit":{"events":f.count,"years":[1973,2023]},"patches":patches})
}

pub fn run(grid: &Grid, catalog: &[Quake], inputs: &[Epicenter]) -> Result<()> {
    let clock = std::time::Instant::now();
    let periods = windows(grid, catalog, inputs)?;
    let past = &periods[..periods.len() - 1];
    let (_, base) = reference(grid, past, VALIDATE);
    let mut candidates = vec![];
    for capacity in [96, 288, 864] {
        for along in [1., 1.5] {
            let d = Design { capacity, along };
            let trials = evaluate(grid, past, &base, d);
            for c in &trials {
                eprintln!(
                    "{} s · {d:?} × {} · {}/{} vs {} · {:+.5}",
                    clock.elapsed().as_secs(),
                    c.strength,
                    c.hits,
                    c.events,
                    c.history,
                    c.gain
                );
            }
            candidates.extend(trials);
        }
    }
    let selected = candidates
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.hits.cmp(&b.hits).then(a.gain.total_cmp(&b.gain)))
        .unwrap()
        .0;
    let best = &candidates[selected];
    eprintln!("Selected {}. Refitting through 2023.", selected);
    let (history, base) = reference(grid, &periods, ISSUE);
    let last = periods.len() - 1;
    let fit = |level: bool| {
        let shapes: Vec<_> = periods
            .iter()
            .map(|w| fields(grid, w, best.design, level))
            .collect();
        let s = residual(grid, &periods, &base, &shapes, ISSUE);
        let p = adjust(&base[last], &shapes[last].x, &s, best.strength);
        let windows:Vec<_>=periods.iter().zip(&shapes).map(|(w,f)|json!({
            "issue":w.issue,"locations":w.before.len(),"depths":f.count,"components":f.patches.len(),
            "trainingTargets":w.targets.len()
        })).collect();
        (p, s, windows, volume(&shapes[last]))
    };
    let (p, model, windows, shape) = fit(false);
    let (level, control, _, _) = fit(true);
    let folder = root().join("public/data");
    let maps: Vec<u8> = [&p, &base[last], &level]
        .into_iter()
        .flatten()
        .flat_map(|&v| (v as f32).to_le_bytes())
        .collect();
    fs::write(folder.join("discovery.bin"), maps)?;
    let note = json!({
        "issue":ISSUE,"through":2025,"minimum":4.8,"km":grid.km(),"area":AREA,"bands":BANDS,
        "trainingThrough":VALIDATE-1,"validationThrough":ISSUE-1,
        "columns":FEATURES,"reference":history,"geometry":model,"constantDepth":control,
        "selected":selected,"candidates":candidates,"windows":windows
    });
    fs::write(
        folder.join("discovery-model.json"),
        serde_json::to_vec_pretty(&note)?,
    )?;
    fs::write(
        folder.join("discovery-volume.json"),
        serde_json::to_vec(&shape)?,
    )?;
    eprintln!("{} s · done", clock.elapsed().as_secs());
    Ok(())
}

// Reconstruct just the selected issue's inputs, independently of the held-out
// catalog. The website uses these to explain the learned correction in a cell.
pub fn explain(grid: &Grid, inputs: &[Epicenter]) -> Result<()> {
    let folder = root().join("public/data");
    let model: Value = serde_json::from_slice(&fs::read(folder.join("discovery-model.json"))?)?;
    let i = model["selected"].as_u64().ok_or("missing selection")? as usize;
    let design = serde_json::from_value(model["candidates"][i]["design"].clone())?;
    let mut smooth = vec![0.; grid.len()];
    let mut n = 0;
    for e in inputs.iter().filter(|e| measured(e)) {
        grid::deposit(grid, &mut smooth, e.latitude, e.longitude, 45., 1.);
        n += 1;
    }
    smooth.iter_mut().for_each(|v| *v /= n as f64);
    let points = positions(inputs, false);
    assert_eq!(points.len(), n);
    let patches = fit_volume(points, design);
    let x = project(grid, &patches, &smooth);
    let f = Fields {
        x,
        patches,
        count: n,
    };
    if serde_json::to_vec(&volume(&f))? != fs::read(folder.join("discovery-volume.json"))? {
        return Err("selected volume does not match the forecast".into());
    }
    let bytes: Vec<_> =
        f.x.iter()
            .flatten()
            .flat_map(|&v| (v as f32).to_le_bytes())
            .collect();
    fs::write(folder.join("discovery-features.bin"), bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn depth_control_changes_only_the_coordinates_of_eligible_reports() {
        let mut csv = csv::Reader::from_reader("time,latitude,longitude,depth,mag\n1972,0,179,18,5\n1973,1,179,10,5\n1990,2,179,,5\n1991,3,179,700.1,5\n2015,4,179,49,5\n2023,5,-179,450.5,4\n".as_bytes());
        let data: Vec<Epicenter> = csv.deserialize().map(|e| e.unwrap()).collect();
        let full = positions(&data, false);
        let flat = positions(&data, true);
        assert_eq!(full.len(), 2);
        assert_eq!(flat.len(), 2);
        assert_eq!(full[0], ecef(4., 179., 49.));
        assert_eq!(flat[0], ecef(4., 179., 30.));
        assert_eq!(full[1], ecef(5., -179., 450.5));
        assert_eq!(flat[1], ecef(5., -179., 30.));
    }

    #[test]
    fn shape_search_changes_extent_without_changing_mass_or_rotating_the_fit() {
        let points: Vec<_> = (0..128)
            .map(|i| {
                let x = (i % 16) as f64 - 7.5;
                let y = (i / 16) as f64 - 3.5;
                ecef(0.1 * y, 180. + 0.15 * x, 100. + 0.8 * x * x)
            })
            .collect();
        let a = fit_volume(
            points.clone(),
            Design {
                capacity: 96,
                along: 1.,
            },
        );
        let b = fit_volume(
            points,
            Design {
                capacity: 96,
                along: 1.5,
            },
        );
        assert_eq!(a.len(), 2);
        assert_eq!(b.len(), 2);
        for (p, q) in a.iter().zip(&b) {
            assert_eq!(p.n, 64.);
            assert_eq!(p.weight, 0.5);
            assert_eq!(p.coef, q.coef);
            assert!(p.coef[3..].iter().any(|b| *b != 0.));
            assert_eq!(p.axes, q.axes);
            assert_eq!(p.spread[0] * 1.5, q.spread[0]);
            assert_eq!(p.sigma, q.sigma);
            assert!(geodetic(p.origin)[1].abs() > 178.);
        }
        assert!(fit_volume(
            vec![],
            Design {
                capacity: 96,
                along: 1.
            }
        )
        .is_empty());
    }

    #[test]
    fn rank_ties_use_saved_precision_and_index() {
        let mut p = vec![1.; 40];
        p[7] += 1e-9;
        p[9] += 0.01;
        let best = top(&p);
        assert!(best[0] && !best[7] && best[9]);
        assert_eq!(best.into_iter().filter(|x| *x).count(), 2);
    }
}
