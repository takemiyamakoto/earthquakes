//! Does sheet geometry say where later earthquakes fall, beyond history?
use crate::choice::{fit, Period};
use crate::data::{proximity, threshold, year, Quake, Result};
use crate::features::{self, boundaries, distance, geometry, history, measured, Null, BASE, NAMES};
use crate::grid::Grid;
use crate::score::{bootstrap, mean};
use crate::world;
use curved_patches::{parallel, Mixture};
use serde_json::{json, Value};

pub const BANDS: usize = 320;
/// Windows of two years. Before 2015 no earlier version had looked.
pub const STARTS: std::ops::RangeInclusive<i64> = 1996..=2024;

pub struct Window {
    pub start: f64,
    pub end: f64,
    pub curved: Mixture,
    pub regional: Mixture,
    pub period: Period,
}

pub fn ladder() -> Vec<(&'static str, Vec<usize>)> {
    let base: Vec<usize> = BASE.collect();
    let with = |extra: &[usize]| {
        base.iter()
            .copied()
            .chain(extra.iter().copied())
            .collect::<Vec<_>>()
    };
    vec![
        ("uniform", vec![]),
        ("boundary", vec![0]),
        ("history", base.clone()),
        ("support", with(&[5])),
        ("curvature", with(&[5, 6])),
        ("crossing", with(&[5, 7])),
        ("both", with(&[5, 6, 7])),
        ("all", with(&(5..NAMES.len()).collect::<Vec<_>>())),
    ]
}

pub fn fill(grid: &Grid, base: &[Vec<f64>; 5], shape: &[Vec<f64>; 8], events: &[&Quake]) -> Period {
    let width = NAMES.len();
    let mut x = vec![0.; grid.len() * width];
    for (c, column) in base.iter().chain(shape).enumerate() {
        for (i, v) in column.iter().enumerate() {
            x[i * width + c] = *v;
        }
    }
    let mut n = vec![0.; grid.len()];
    for e in events {
        n[grid.index(e.lat, e.lon)] += 1.;
    }
    Period {
        x,
        width,
        n,
        active: None,
    }
}

pub fn window(grid: &Grid, edge: &[f64], all: &[Quake], start: f64, end: f64) -> Window {
    let past: Vec<Quake> = all.iter().filter(|e| e.time < start).cloned().collect();
    let usable = measured(&past);
    let (curved, regional) = world::pair(&usable);
    let base = history(grid, &past, start, edge);
    let shape = geometry(grid, &curved, &regional, Null::None);
    let later: Vec<&Quake> = all
        .iter()
        .filter(|e| e.time >= start && e.time < end)
        .collect();
    let period = fill(grid, &base, &shape, &later);
    Window {
        start,
        end,
        curved,
        regional,
        period,
    }
}

pub struct Outcome {
    pub event: usize,
    pub window: usize,
    pub cell: usize,
    /// Log probability under each rung of the ladder.
    pub logs: Vec<f64>,
}

/// Score each window with coefficients from strictly earlier windows.
pub fn roll(
    grid: &Grid,
    all: &[Quake],
    windows: &[Window],
    warmup: usize,
) -> (Vec<Outcome>, Vec<Value>) {
    let rungs = ladder();
    let ids: Vec<usize> = (warmup..windows.len()).collect();
    let parts = parallel::map(&ids, |&w| {
        let mut out = vec![];
        let before: Vec<&Period> = windows[..w].iter().map(|x| &x.period).collect();
        let betas: Vec<Vec<f64>> = rungs.iter().map(|(_, c)| fit(&before, c)).collect();
        let logs: Vec<Vec<f64>> = rungs
            .iter()
            .zip(&betas)
            .map(|((_, c), b)| windows[w].period.log_probability(b, c))
            .collect();
        for (i, e) in all.iter().enumerate() {
            if e.time >= windows[w].start && e.time < windows[w].end {
                let cell = grid.index(e.lat, e.lon);
                out.push(Outcome {
                    event: i,
                    window: w,
                    cell,
                    logs: logs.iter().map(|l| l[cell]).collect(),
                });
            }
        }
        let note = json!({
            "start_day": windows[w].start,
            "sheets": windows[w].curved.patches.iter().filter(|p| world::sheetlike(p)).count(),
            "crossings": features::crossings(&windows[w].curved).len(),
            "coefficients": rungs.iter().zip(&betas).map(|((n, c), b)| (n.to_string(), json!(c.iter().zip(b).map(|(c, b)| (NAMES[*c], b)).collect::<std::collections::BTreeMap<_, _>>()))).collect::<serde_json::Map<_, _>>(),
        });
        (out, note)
    });
    let (rows, notes): (Vec<_>, Vec<_>) = parts.into_iter().unzip();
    (rows.into_iter().flatten().collect(), notes)
}

fn rung(name: &str) -> usize {
    ladder().iter().position(|r| r.0 == name).unwrap()
}

pub const PAIRS: [(&str, &str); 7] = [
    ("history", "boundary"),
    ("support", "history"),
    ("curvature", "support"),
    ("crossing", "support"),
    ("both", "support"),
    ("all", "support"),
    ("all", "history"),
];

/// Gains with intervals under several ways of counting.
pub fn summarize(all: &[Quake], rows: &[&Outcome], lone: &[bool]) -> Value {
    let block = |r: &Outcome| r.cell / 40 * 1000 + (all[r.event].time / 91.3125) as usize % 1000;
    let blocks: Vec<usize> = rows.iter().map(|r| block(r)).collect();
    let mut out = serde_json::Map::new();
    for (a, b) in PAIRS {
        let (x, y) = (rung(a), rung(b));
        let gains: Vec<f64> = rows.iter().map(|r| r.logs[x] - r.logs[y]).collect();
        let pick = |keep: &dyn Fn(usize) -> bool| {
            let ids: Vec<usize> = (0..rows.len()).filter(|&i| keep(i)).collect();
            let g: Vec<f64> = ids.iter().map(|&i| gains[i]).collect();
            let k: Vec<usize> = ids.iter().map(|&i| blocks[i]).collect();
            if g.is_empty() {
                return Value::Null;
            }
            json!({"n": g.len(), "gain": mean(&g), "interval": bootstrap(&g, &k, 2000, 5)})
        };
        let mut seen = std::collections::HashSet::new();
        let first: Vec<bool> = rows
            .iter()
            .map(|r| seen.insert((r.cell, (all[r.event].time / 30.4375) as usize)))
            .collect();
        out.insert(
            format!("{a} over {b}"),
            json!({
                "every event": pick(&|_| true),
                "declustered": pick(&|i| lone[rows[i].event]),
                "one per cell-month": pick(&|i| first[i]),
                "M5.0+": pick(&|i| all[rows[i].event].mag >= 5.),
                "M5.5+": pick(&|i| all[rows[i].event].mag >= 5.5),
                "M6.0+": pick(&|i| all[rows[i].event].mag >= 6.),
            }),
        );
    }
    Value::Object(out)
}

/// Coefficients from other regions, tested inside the one left out.
fn transfer(grid: &Grid, all: &[Quake], windows: &[Window], warmup: usize, lone: &[bool]) -> Value {
    let rungs = ladder();
    let [broad, ..] = world::hierarchy(all);
    let centers: Vec<[f64; 3]> = broad
        .iter()
        .map(|g| {
            let mut c = [0.; 3];
            for &i in g {
                for k in 0..3 {
                    c[k] += all[i].unit[k];
                }
            }
            let n = curved_patches::norm(c);
            c.map(|x| x / n)
        })
        .collect();
    let region: Vec<usize> = grid
        .centers
        .iter()
        .map(|p| crate::geometry::nearest(&centers, *p))
        .collect();
    let ids: Vec<usize> = (0..centers.len()).collect();
    let (s, c, h) = (rung("support"), rung("crossing"), rung("history"));
    let both = rung("both");
    let rows = parallel::map(&ids, |&r| {
        let mut logs: Vec<(usize, [f64; 4])> = vec![];
        for w in warmup..windows.len() {
            let mask = |inside: bool, p: &Period| Period {
                x: p.x.clone(),
                width: p.width,
                n: p.n.clone(),
                active: Some(region.iter().map(|&q| (q == r) == inside).collect()),
            };
            let before: Vec<Period> = windows[..w]
                .iter()
                .map(|x| mask(false, &x.period))
                .collect();
            let refs: Vec<&Period> = before.iter().collect();
            let inside = mask(true, &windows[w].period);
            let l = [h, s, c, both]
                .map(|k| inside.log_probability(&fit(&refs, &rungs[k].1), &rungs[k].1));
            for (i, e) in all.iter().enumerate() {
                let cell = grid.index(e.lat, e.lon);
                if e.time >= windows[w].start && e.time < windows[w].end && region[cell] == r {
                    logs.push((i, [0, 1, 2, 3].map(|k| l[k][cell])));
                }
            }
        }
        logs
    });
    let detail: Vec<Value> = rows.iter().enumerate().map(|(r, l)| {
        let p = centers[r];
        let g = |a: usize, b: usize| mean(&l.iter().map(|x| x.1[a] - x.1[b]).collect::<Vec<_>>());
        json!({"center": [p[2].asin().to_degrees(), p[1].atan2(p[0]).to_degrees()], "n": l.len(),
               "support": g(1, 0), "crossing": g(2, 1), "both": g(3, 1)})
    }).collect();
    let flat: Vec<(usize, usize, [f64; 4])> = rows
        .into_iter()
        .enumerate()
        .flat_map(|(r, l)| l.into_iter().map(move |(i, x)| (r, i, x)))
        .collect();
    let total = |a: usize, b: usize, only: bool| {
        let v: Vec<_> = flat.iter().filter(|x| !only || lone[x.1]).collect();
        let g: Vec<f64> = v.iter().map(|x| x.2[a] - x.2[b]).collect();
        json!({"n": g.len(), "gain": mean(&g), "interval": bootstrap(&g, &v.iter().map(|x| x.0).collect::<Vec<_>>(), 2000, 9)})
    };
    json!({"regions": detail,
        "support": total(1, 0, false), "crossing": total(2, 1, false), "both": total(3, 1, false),
        "declustered": {"support": total(1, 0, true), "crossing": total(2, 1, true), "both": total(3, 1, true)}})
}

/// Repeat the crossing and curvature tests with scrambled geometry.
fn scrambled(grid: &Grid, windows: &[Window], warmup: usize, draws: u64) -> Value {
    let rungs = ladder();
    let names = ["curvature", "crossing", "both"];
    let score = |periods: &[Period]| -> [f64; 3] {
        let mut sum = [0.; 3];
        let mut total = 0.;
        for w in warmup..periods.len() {
            let before: Vec<&Period> = periods[..w].iter().collect();
            let run = |n: &str| {
                let c = &rungs[rung(n)].1;
                let l = periods[w].log_probability(&fit(&before, c), c);
                periods[w]
                    .n
                    .iter()
                    .zip(l)
                    .filter(|(n, _)| **n > 0.)
                    .map(|(n, l)| n * l)
                    .sum::<f64>()
            };
            let base = run("support");
            for (s, n) in sum.iter_mut().zip(names) {
                *s += run(n) - base;
            }
            total += periods[w].n.iter().sum::<f64>();
        }
        sum.map(|s| s / total)
    };
    // Neighboring windows share most sheets, so every second one will do.
    let subset: Vec<usize> = (0..windows.len()).step_by(2).collect();
    let seams = parallel::map(windows, |w| features::crossings(&w.curved));
    let make = |null: Option<u64>| -> Vec<Period> {
        subset
            .iter()
            .map(|&i| {
                let w = &windows[i];
                let shape = null.map(|s| {
                    features::features(
                        grid,
                        &w.curved,
                        &w.regional,
                        &seams[i],
                        Null::Shuffle(s * 1000 + i as u64),
                    )
                });
                let mut x = w.period.x.clone();
                if let Some(shape) = shape {
                    for (c, column) in shape.iter().enumerate().take(3).skip(1) {
                        for (k, v) in column.iter().enumerate() {
                            x[k * w.period.width + 5 + c] = *v;
                        }
                    }
                }
                Period {
                    x,
                    width: w.period.width,
                    n: w.period.n.clone(),
                    active: None,
                }
            })
            .collect()
    };
    let actual = score(&make(None));
    let ids: Vec<u64> = (1..=draws).collect();
    let draws_out: Vec<[f64; 3]> = parallel::map(&ids, |&d| score(&make(Some(d))));
    json!(names.iter().enumerate().map(|(k, n)| {
        let mut v: Vec<f64> = draws_out.iter().map(|d| d[k]).collect();
        v.sort_by(f64::total_cmp);
        let above = v.iter().filter(|x| **x >= actual[k]).count();
        (n.to_string(), json!({"actual": actual[k], "null": v, "p": (above + 1) as f64 / (v.len() + 1) as f64}))
    }).collect::<serde_json::Map<_, _>>())
}

pub fn study(all: &[Quake], draws: u64) -> Result<Value> {
    let grid = Grid::new(BANDS);
    let edge = distance(&grid, &boundaries()?, 1500.);
    let starts: Vec<i64> = STARTS.step_by(2).collect();
    let mut windows = vec![];
    for &y in &starts {
        let t = std::time::Instant::now();
        windows.push(window(&grid, &edge, all, year(y), year(y + 2)));
        eprintln!(
            "window {y}: {} patches, {:.1} s",
            windows.last().unwrap().curved.patches.len(),
            t.elapsed().as_secs_f64()
        );
    }
    let near = proximity(all);
    let cut = threshold(&near.iter().map(|p| p.1).collect::<Vec<_>>());
    let lone: Vec<bool> = near.iter().map(|p| p.1 > cut).collect();
    let warmup = 2;
    let (rows, notes) = roll(&grid, all, &windows, warmup);
    eprintln!("rolled");
    let split = year(2014);
    let era = |a: f64, b: f64| -> Vec<&Outcome> {
        rows.iter()
            .filter(|r| all[r.event].time >= a && all[r.event].time < b)
            .collect()
    };
    let by_window: Vec<Value> = (warmup..windows.len()).map(|w| {
        let r: Vec<&Outcome> = rows.iter().filter(|r| r.window == w).collect();
        let g = |a: &str, b: &str| mean(&r.iter().map(|x| x.logs[rung(a)] - x.logs[rung(b)]).collect::<Vec<_>>());
        json!({"start": starts[w], "n": r.len(), "support": g("support", "history"), "curvature": g("curvature", "support"), "crossing": g("crossing", "support"), "both": g("both", "support"), "all": g("all", "history")})
    }).collect();
    let levels: Vec<Value> = ladder().iter().enumerate().map(|(k, (n, _))| json!({"model": n, "log": mean(&rows.iter().map(|r| r.logs[k]).collect::<Vec<_>>())})).collect();
    let region = transfer(&grid, all, &windows, warmup, &lone);
    eprintln!("transferred");
    let scramble = scrambled(&grid, &windows, warmup, draws);
    Ok(json!({
        "cells": grid.len(), "cell_km": grid.km(), "features": NAMES,
        "events": rows.len(), "declustered": rows.iter().filter(|r| lone[r.event]).count(),
        "cluster_threshold": cut,
        "levels": levels,
        "retrospective": summarize(all, &era(0., split), &lone),
        "inspected": summarize(all, &era(split, f64::INFINITY), &lone),
        "pooled": summarize(all, &rows.iter().collect::<Vec<_>>(), &lone),
        "windows": by_window, "fits": notes, "regions": region, "scrambled": scramble,
    }))
}
