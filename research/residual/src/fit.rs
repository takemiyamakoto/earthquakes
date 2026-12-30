use crate::{
    archive::{self, Row},
    data::year,
    grid::Grid,
    learner::Model,
    output, save, Result,
};
use curved_patches::parallel;
use serde_json::json;
use std::{collections::BTreeMap, fs};
pub const METHODS: [&str; 9] = [
    "ridge",
    "cart",
    "tree",
    "geometry",
    "deep",
    "geometry-a",
    "geometry-b",
    "deep-a",
    "deep-b",
];
pub type Change = [f64; 18];
pub fn coarse(g: &Grid) -> Vec<usize> {
    let reg = Grid::new(18);
    g.latlon.iter().map(|p| reg.index(p[0], p[1])).collect()
}
pub fn load(h: usize, y: usize, part: &str) -> Model {
    serde_json::from_slice(&fs::read(output(&format!("models/{h}/{y}/{part}.json"))).unwrap())
        .unwrap()
}
pub fn predict(m: &Model, rows: &[Row], regions: &[usize], active: bool) -> Vec<Change> {
    let mut values: Vec<Change> = rows
        .iter()
        .map(|r| {
            let a = m.predict(r);
            std::array::from_fn(|i| a[i % 9])
        })
        .collect();
    if active {
        let mut start = 0;
        let mut bins = vec![[0.; 10]; Grid::new(18).len()];
        for issue in rows.chunk_by(|r, s| r.day == s.day) {
            bins.fill([0.; 10]);
            let s = &mut values[start..start + issue.len()];
            for (r, v) in issue.iter().zip(s.iter()) {
                let w = &mut bins[regions[r.cell as usize]];
                w[9] += r.mu;
                for j in 0..9 {
                    w[j] += r.mu * v[j].exp();
                }
            }
            for b in &mut bins {
                if b[9] > 0. {
                    for j in 0..9 {
                        b[j] = (b[j] / b[9]).ln();
                    }
                }
            }
            for (r, v) in issue.iter().zip(s.iter_mut()) {
                let w = &bins[regions[r.cell as usize]];
                for j in 0..9 {
                    v[j + 9] -= w[j];
                }
            }
            start += issue.len();
        }
    }
    values
}
pub fn name(i: usize) -> String {
    format!("{}{}", METHODS[i % 9], if i >= 9 { "-local" } else { "" })
}
pub fn years(through: usize) -> std::iter::StepBy<std::ops::RangeInclusive<usize>> {
    let first = match through {
        2012 => 2004,
        2024 => 2014,
        2026 => 2026,
        _ => unreachable!(),
    };
    (first..=through).step_by(2)
}
pub fn run(h: usize, through: usize) -> Result<()> {
    let grid = Grid::new(320);
    let wide = coarse(&grid);
    let mut jobs = vec![];
    for y in years(through) {
        for p in ["active", "background"] {
            let path = output(&format!("models/{h}/{y}/{p}.json"));
            if !path.exists() || std::env::var_os("REFIT").is_some() {
                jobs.push((p, y, path));
            }
        }
    }
    parallel::map(&jobs, |&(p, y, ref path)| {
        let now = std::time::Instant::now();
        let mut all = vec![];
        for b in (2000..y).step_by(2) {
            let a = archive::read(p, h, b);
            assert!(a
                .iter()
                .all(|r| r.day as usize + h <= year(y as i64) as usize));
            all.extend(a);
        }
        let m = Model::train(p, &all);
        save(path.clone(), &m).unwrap();
        eprintln!(
            "fit {p} {h} {y} on {} rows in {:.2} s",
            all.len(),
            now.elapsed().as_secs_f64()
        );
    });
    for y in years(through) {
        let mut gains = BTreeMap::new();
        let mut total = [0.; 18];
        let mut n = 0;
        for p in ["active", "background"] {
            let rows = archive::read(p, h, y);
            let forecast = predict(&load(h, y, p), &rows, &wide, p == "active");
            let mut g = [0.; 18];
            for (r, v) in rows.iter().zip(forecast) {
                n += r.y as usize;
                for j in 0..18 {
                    g[j] += v[j] * r.y as f64 - r.mu * v[j].exp_m1();
                }
            }
            for j in 0..18 {
                gains.insert(format!("{p}-{}", name(j)), g[j]);
                total[j] += g[j];
            }
        }
        for (k, v) in total.into_iter().enumerate() {
            gains.insert(name(k), v);
        }
        let events: usize = archive::ledger(h, y).iter().map(|d| d.n).sum();
        assert_eq!(n, events);
        save(
            output(&format!("gains-{h}-{y}.json")),
            &json!({"events":n,"gains":gains,"days":h,"start":y}),
        )?;
    }
    Ok(())
}
