//! Do bent sheets describe where hypocenters fall better than flat ones?
use crate::data::{pinned, proximity, threshold, year, Quake, Result};
use crate::score::{self, bootstrap, column, floored, mean, nearby, Kernels, Local};
use crate::world;
use curved_patches::{parallel, Mixture, V3};
use serde_json::{json, Value};

/// Hyperparameters of the nonparametric references, chosen on training data.
pub struct Reference {
    pub local: Local,
    pub kernels: (usize, f64),
}

pub fn tune(train: &[Quake]) -> Reference {
    let split = train.len() * 4 / 5;
    let (a, b) = train.split_at(split);
    let sample: Vec<&Quake> = b.iter().step_by((b.len() / 800).max(1)).collect();
    let profile = score::profile(a);
    let mut grid = vec![];
    for neighbors in [8, 15, 30, 60] {
        for blur in [4., 7., 12.] {
            grid.push(Local { neighbors, blur });
        }
    }
    let costs = grid.iter().map(|&k| {
        mean(&parallel::map(&sample, |e| {
            score::depth(&nearby(a, e, k), &profile, e.depth).log
        }))
    });
    let local = best(&grid, costs.collect());
    let points: Vec<V3> = a.iter().map(|e| e.at).collect();
    let mut grid = vec![];
    for k in [2, 4, 7, 12] {
        for min in [4., 8., 14.] {
            grid.push((k, min));
        }
    }
    let costs = grid.iter().map(|&(k, min)| {
        let m = Kernels::new(points.clone(), k, min);
        mean(&parallel::map(&sample, |e| floored(m.density(e.at))))
    });
    Reference {
        local,
        kernels: best(&grid, costs.collect()),
    }
}

fn best<T: Copy>(grid: &[T], scores: Vec<f64>) -> T {
    let i = (0..grid.len())
        .max_by(|&a, &b| scores[a].total_cmp(&scores[b]))
        .unwrap();
    grid[i]
}

pub struct Scored {
    pub name: &'static str,
    pub place: Vec<f64>,
    pub depth: Vec<score::Depth>,
}

pub fn evaluate(
    train: &[Quake],
    test: &[Quake],
    worlds: &world::Worlds,
    reference: &Reference,
) -> Vec<Scored> {
    let profile = score::profile(train);
    let run = |name, m: &Mixture| Scored {
        name,
        place: parallel::map(test, |e| floored(m.log_density(e.at, None).exp())),
        depth: parallel::map(test, |e| score::depth(&column(m, e), &profile, e.depth)),
    };
    let kernels = Kernels::new(
        train.iter().map(|e| e.at).collect(),
        reference.kernels.0,
        reference.kernels.1,
    );
    let mut out = vec![
        run("blob", &worlds.blob),
        run("flat", &worlds.flat),
        run("curved", &worlds.curved),
        run("guided", &worlds.guided),
        Scored {
            name: "history",
            place: parallel::map(test, |e| floored(kernels.density(e.at))),
            depth: parallel::map(test, |e| {
                score::depth(&nearby(train, e, reference.local), &profile, e.depth)
            }),
        },
    ];
    // Equal-weight average of the curved sheets and local history.
    out.push(Scored {
        name: "curved+history",
        place: parallel::map(test, |e| {
            floored(0.5 * worlds.curved.log_density(e.at, None).exp() + 0.5 * kernels.density(e.at))
        }),
        depth: parallel::map(test, |e| {
            let unit = |w: Vec<f64>| {
                let s: f64 = w.iter().sum();
                w.into_iter().map(move |x| x / s.max(1e-300))
            };
            let mix: Vec<f64> = unit(column(&worlds.curved, e))
                .zip(unit(nearby(train, e, reference.local)))
                .map(|(a, b)| a + b)
                .collect();
            score::depth(&mix, &profile, e.depth)
        }),
    });
    out
}

/// Mean difference with a 95% interval from resampled blocks.
pub fn contrast(a: &[f64], b: &[f64], keep: &[bool], blocks: &[usize]) -> Value {
    let (mut d, mut g) = (vec![], vec![]);
    for i in 0..a.len() {
        if keep[i] {
            d.push(a[i] - b[i]);
            g.push(blocks[i]);
        }
    }
    let ci = bootstrap(&d, &g, 2000, 11);
    json!({"gain": mean(&d), "interval": ci, "n": d.len()})
}

/// Five-degree longitude and latitude cell by quarter year.
pub fn blocks(events: &[Quake]) -> Vec<usize> {
    events
        .iter()
        .map(|e| {
            let cell = ((e.lat + 90.) / 5.) as usize * 72 + ((e.lon + 180.) / 5.) as usize;
            cell * 200 + (e.time / 91.3125) as usize % 200
        })
        .collect()
}

pub fn study(all: &[Quake], cut: f64, end: f64) -> Result<(world::Worlds, Value)> {
    let near = proximity(all);
    let cutoff = threshold(&near.iter().map(|p| p.1).collect::<Vec<_>>());
    let free = |a: f64, b: f64| -> (Vec<Quake>, Vec<bool>) {
        all.iter()
            .zip(&near)
            .filter(|(e, _)| e.time >= a && e.time < b && !pinned(e.depth))
            .map(|(e, p)| (e.clone(), p.1 > cutoff))
            .unzip()
    };
    let (train, _) = free(f64::NEG_INFINITY, cut);
    let (test, lone) = free(cut, end);
    let worlds = world::build(&train);
    let reference = tune(&train);
    let scored = evaluate(&train, &test, &worlds, &reference);
    let get = |n: &str| scored.iter().find(|s| s.name == n).unwrap();
    let all_rows = vec![true; test.len()];
    let block = blocks(&test);
    let logs = |s: &Scored| s.depth.iter().map(|d| d.log).collect::<Vec<_>>();
    let crps = |s: &Scored| s.depth.iter().map(|d| -d.crps).collect::<Vec<_>>();
    let mut contrasts = vec![];
    for (a, b) in [
        ("flat", "blob"),
        ("curved", "flat"),
        ("guided", "curved"),
        ("curved", "history"),
        ("curved+history", "history"),
    ] {
        let (x, y) = (get(a), get(b));
        for (label, keep) in [("all", &all_rows), ("declustered", &lone)] {
            contrasts.push(json!({
                "added": a, "reference": b, "events": label,
                "place": contrast(&x.place, &y.place, keep, &block),
                "depth_log": contrast(&logs(x), &logs(y), keep, &block),
                "depth_crps": contrast(&crps(x), &crps(y), keep, &block),
            }));
        }
    }
    let table: Vec<Value> = scored
        .iter()
        .map(|s| {
            let mut ranks = [0; 10];
            for d in &s.depth {
                ranks[((d.rank * 10.) as usize).min(9)] += 1;
            }
            json!({
                "model": s.name,
                "place": mean(&s.place),
                "depth_log": mean(&logs(s)),
                "depth_crps": -mean(&crps(s)),
                "depth_mae": mean(&s.depth.iter().map(|d| d.error).collect::<Vec<_>>()),
                "calibration": ranks,
            })
        })
        .collect();
    let report = json!({
        "train": train.len(), "test": test.len(),
        "declustered_test": lone.iter().filter(|x| **x).count(),
        "pinned": {
            "train": all.iter().filter(|e| e.time < cut && pinned(e.depth)).count(),
            "test": all.iter().filter(|e| e.time >= cut && e.time < end && pinned(e.depth)).count(),
        },
        "period": {"cut_day": cut, "end_day": end},
        "patches": {"blob": worlds.blob.patches.len(), "flat": worlds.flat.patches.len(), "curved": worlds.curved.patches.len(), "guided": worlds.guided.patches.len(), "regional": worlds.regional.patches.len()},
        "reference": {"depth_neighbors": reference.local.neighbors, "depth_blur_km": reference.local.blur, "kernel_neighbor": reference.kernels.0, "kernel_min_km": reference.kernels.1},
        "cluster_threshold": cutoff,
        "scores": table,
        "contrasts": contrasts,
    });
    Ok((worlds, report))
}

pub fn development(all: &[Quake]) -> Result<(world::Worlds, Value)> {
    study(all, year(2024), year(2026))
}
