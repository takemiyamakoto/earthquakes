//! The prior-only design matrices and the exposure census. No upstream writes.
use crate::{
    cache,
    data::{self, year, Quake},
    grid::Grid,
    source,
    trigger::Past,
    Result,
};
use serde::Deserialize;
use std::{fs, path::PathBuf, process::Command};
pub const N: usize = 130392;
pub const D: usize = 16;
pub type Vector = [f64; D];
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub day: u32,
    pub cell: u32,
    pub y: u32,
    pub mu: f64,
    pub x: [f32; D],
}
#[derive(Deserialize)]
pub struct Day {
    pub t: usize,
    pub n: usize,
    pub modeled: usize,
    pub delayed: usize,
    pub level: [f64; 2],
    pub occupied: usize,
}
pub fn ledger(h: usize, y: usize) -> Vec<Day> {
    let v: Vec<Day> =
        serde_json::from_slice(&fs::read(source(&format!("ledger-{h}-{y}.json"))).unwrap())
            .unwrap();
    let start = year(y as i64) as usize;
    let end = (year(y as i64 + 2) as usize).min(data::civil(2026, 12, 22) as usize);
    assert_eq!((end - start) / h, v.len());
    assert!(v.iter().enumerate().all(|(i, d)| d.t == start + i * h));
    v
}
pub fn catalog() -> Result<Vec<Quake>> {
    let mut events = data::full()?;
    events.extend(data::read("data/confirm-2026.csv")?);
    assert!(events.windows(2).all(|p| p[0].time <= p[1].time));
    assert!(events.last().unwrap().time < data::civil(2026, 12, 22) as f64);
    Ok(events)
}
pub fn labels(grid: &Grid, events: &[Quake], t: usize, h: usize) -> Vec<u16> {
    let mut v = vec![0; grid.len()];
    let before = |end: usize| events.partition_point(|q| q.time < end as f64);
    for e in &events[before(t)..before(t + h)] {
        if e.mag >= 5. {
            v[grid.index(e.lat, e.lon)] += 1;
        }
    }
    v
}
pub fn census(h: usize, y: usize, days: &[Day], mut issue: impl FnMut(&Day, &[f64])) {
    for (k, chunk) in days.chunks(24).enumerate() {
        let p = source(&format!("world-{h}-{y}-{:03}.zst", 24 * k));
        let v = Command::new("zstd").args(["-dcq"]).arg(p).output().unwrap();
        let m = chunk.len();
        assert!(v.status.success());
        assert_eq!(v.stdout.len(), m * 20 * N);
        let mut rows = vec![vec![0.; N]; m];
        for (i, c) in v.stdout[16 * m * N..].chunks_exact(m * 4).enumerate() {
            let mut bits = 0;
            for (j, b) in c.chunks_exact(4).enumerate() {
                bits ^= u32::from_le_bytes(b.try_into().unwrap());
                let mu = f32::from_bits(bits) as f64 * chunk[j].level[1];
                assert!(mu.is_finite() && mu > 0.);
                rows[j][i] = mu;
            }
        }
        for (d, r) in chunk.iter().zip(rows) {
            issue(d, &r);
        }
    }
}
pub fn file(part: &str, h: usize, y: usize) -> PathBuf {
    cache(&format!("{part}-{h}-{y}.bin"))
}
fn write(path: PathBuf, rows: &[Row]) -> Result<()> {
    let mut b = Vec::with_capacity(84 * rows.len());
    for r in rows {
        for i in [r.day, r.cell, r.y] {
            b.extend(i.to_le_bytes());
        }
        b.extend(r.mu.to_le_bytes());
        for u in r.x {
            assert!(u.is_finite());
            b.extend(u.to_le_bytes());
        }
    }
    if path.exists() {
        assert!(fs::read(&path)? == b, "changed data at {}", path.display());
    } else {
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, b)?;
        fs::rename(tmp, path)?;
    }
    Ok(())
}
pub fn read(part: &str, h: usize, y: usize) -> Vec<Row> {
    let bytes = fs::read(file(part, h, y)).unwrap();
    assert!(bytes.len().is_multiple_of(84));
    bytes
        .chunks_exact(84)
        .map(|r| {
            let u = |a: usize| u32::from_le_bytes(r[a..a + 4].try_into().unwrap());
            Row {
                day: u(0),
                cell: u(4),
                y: u(8),
                mu: f64::from_le_bytes(r[12..20].try_into().unwrap()),
                x: std::array::from_fn(|k| f32::from_bits(u(20 + 4 * k))),
            }
        })
        .collect()
}
fn active(h: usize, y: usize, past: &Past, late: bool) -> Result<Vec<Row>> {
    let b = fs::read(source(&format!("cells-{h}-{y}-{}.bin", usize::from(late))))?;
    assert!(b.len().is_multiple_of(100));
    Ok(b.chunks_exact(100)
        .map(|r| {
            let day = u16::from_le_bytes(r[..2].try_into().unwrap()) as u32;
            let cell = u32::from_le_bytes(r[2..6].try_into().unwrap());
            let a = past.features(cell as usize, day as usize, h, late);
            assert!(a[2] > 0. && a[2] <= 1.);
            let mut x = [0.; 16];
            for (i, j) in [0, 1, 2, 3, 4, 6].into_iter().enumerate() {
                x[i] = f32::from_le_bytes(r[16 + 4 * j..20 + 4 * j].try_into().unwrap());
            }
            x[6..].copy_from_slice(&a);
            let mu = f64::from_le_bytes(r[8..16].try_into().unwrap());
            assert!(((mu / h as f64).ln() - x[0] as f64).abs() < 1e-5);
            Row {
                day,
                cell,
                y: u16::from_le_bytes(r[6..8].try_into().unwrap()) as u32,
                mu,
                x,
            }
        })
        .collect())
}
pub fn slice(rows: &[Row], t: usize) -> &[Row] {
    &rows[rows.partition_point(|r| r.day < t as u32)..rows.partition_point(|r| r.day <= t as u32)]
}
#[derive(Default, Clone, Copy)]
struct History {
    old: f64,
    small: f64,
    big: f64,
    deep: f64,
    free: f64,
    quarter: f64,
    last: i64,
    recent: f64,
    large: f64,
}
fn history(grid: &Grid, events: &[Quake], start: f64) -> Vec<History> {
    let mut hist = vec![History::default(); grid.len()];
    for q in events.iter().take_while(|q| q.time < start) {
        let a = &mut hist[grid.index(q.lat, q.lon)];
        if q.time < year(1990) {
            a.old += 1.;
            continue;
        }
        if q.mag < 4. {
            continue;
        }
        if q.mag >= 5. {
            a.big += 1.;
        } else {
            a.small += 1.;
        }
        if !data::pinned(q.depth) {
            a.free += 1.;
            if q.depth >= 70. {
                a.deep += 1.;
            }
        }
        if q.mag >= 6. {
            a.large += 1.;
        }
        let season = (q.time / 91.3125) as i64;
        if a.last != season {
            a.last = season;
            a.quarter += 1.;
        }
        if q.time >= start - 3. * 365.25 {
            a.recent += 1.;
        }
    }
    hist
}
fn ln_ratio(x: f64, y: f64, k: f64) -> f64 {
    ((k + x) / (k + y)).ln()
}
fn background(grid: &Grid, events: &[Quake], y: usize, prior: &[[f64; 2]]) -> Result<Vec<Row>> {
    let time = year(y as i64);
    let stats = history(grid, events, time);
    let steady: Vec<f64> = serde_json::from_slice(&fs::read(source(&format!("steady-{y}.json")))?)?;
    let years = (time - year(1990)) / 365.25;
    let mut rows = vec![];
    for (i, &[lat, lon]) in grid.latlon.iter().enumerate() {
        let a = stats[i];
        let mut near = [0.; 6];
        let mut region = [0.; 2];
        grid.near(lat, lon, 320., |j, d| {
            let w = (-0.5 * (d / 175.).powi(2)).exp();
            for k in 0..2 {
                region[k] += prior[j][k] * w;
            }
            if d <= 130. && j != i {
                let b = stats[j];
                near[0] += b.small + b.big;
                near[1] += b.quarter;
                near[2] += b.big;
                near[3] += steady[j];
                near[4] += 1.;
                near[5] += b.small;
            }
        });
        let n = a.small + a.big;
        let e = steady[i] * 365.25 * years;
        let m = near[4].max(1.);
        let x = [
            steady[i].ln(),
            ln_ratio(steady[i], near[3] / m, 1e-6),
            (a.old / 17.).ln_1p(),
            (n / years).ln_1p(),
            (a.big / years).ln_1p(),
            (a.quarter / years).ln_1p(),
            ln_ratio(a.quarter, n, 3.),
            ln_ratio(a.small, a.big * 6., 6.),
            ln_ratio(near[5], near[2] * 6., 20.),
            ln_ratio(a.recent, n * 3. / years, 5.),
            (a.deep + 1.) / (a.free + 4.),
            ln_ratio(a.large, 0.1 * a.big, 2.),
            ln_ratio(n, near[0] / m, 1.),
            ln_ratio(a.quarter, e * 4., 2.),
            ln_ratio(prior[i][0], prior[i][1], 3.),
            ln_ratio(region[0], region[1], 15.),
        ];
        rows.push(Row {
            day: time as u32,
            cell: i as u32,
            y: 0,
            mu: 0.,
            x: x.map(|v| v as f32),
        });
    }
    Ok(rows)
}
pub fn build(h: usize, through: usize) -> Result<()> {
    let grid = Grid::new(320);
    let events = catalog()?;
    let mut all = events.clone();
    all.extend(data::read(".cache/soon/old.csv")?);
    all.extend(data::read(".cache/soon/small.csv")?);
    all.sort_by(|a, b| a.time.total_cmp(&b.time));
    let past = Past::new(&grid)?;
    let mut prior = vec![[0.; 2]; N];
    fs::create_dir_all(cache(""))?;
    let years: Vec<_> = (2000..=through).step_by(2).collect();
    let aggregates = curved_patches::parallel::map(&years, |&y| {
        if file("background", h, y).exists() && std::env::var_os("REBUILD_INPUTS").is_none() {
            None
        } else {
            let days = ledger(h, y);
            let a = active(h, y, &past, false).unwrap();
            let l = active(h, y, &past, true).unwrap();
            let mut mass = vec![(0u32, 0.); N];
            census(h, y, &days, |d, mu| {
                let truth = labels(&grid, &events, d.t, h);
                assert_eq!(d.n, truth.iter().map(|n| *n as usize).sum::<usize>());
                let subset = slice(&a, d.t);
                assert_eq!(subset.len(), d.modeled);
                assert_eq!(slice(&l, d.t).len(), d.delayed);
                for v in [subset, slice(&l, d.t)] {
                    assert!(v.windows(2).all(|p| p[0].cell < p[1].cell));
                    for r in v {
                        let i = r.cell as usize;
                        assert_eq!(r.y, truth[i] as u32);
                        assert!((mu[i] / r.mu - 1.).abs() < 1e-12);
                    }
                }
                let mut iter = subset.iter().peekable();
                for (i, r) in mass.iter_mut().enumerate() {
                    if iter.next_if(|a| a.cell == i as u32).is_none() {
                        r.0 += truth[i] as u32;
                        r.1 += mu[i];
                    }
                }
                assert!(iter.next().is_none());
            });

            let total = mass.iter().map(|p| p.0 as usize).sum::<usize>()
                + a.iter().map(|r| r.y as usize).sum::<usize>();
            assert_eq!(total, days.iter().map(|d| d.n).sum::<usize>());
            write(file("active", h, y), &a).unwrap();
            write(file("delayed", h, y), &l).unwrap();
            eprintln!("census {h} {y} with {} active rows", a.len());
            Some(mass)
        }
    });
    for (&y, cells) in years.iter().zip(aggregates) {
        let base = if let Some(mass) = cells {
            let mut rows = background(&grid, &all, y, &prior)?;
            for (r, (count, mu)) in rows.iter_mut().zip(mass) {
                r.y = count;
                r.mu = mu;
            }
            write(file("background", h, y), &rows)?;
            eprintln!("prepared {h} {y}");
            rows
        } else {
            read("background", h, y)
        };
        for (p, r) in prior.iter_mut().zip(&base) {
            p[0] += r.y as f64;
            p[1] += r.mu;
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn block_history_cannot_see_its_targets() {
        let g = Grid::new(16);
        let v = catalog().unwrap();
        let t = year(2004);
        let a = history(&g, &v, t);
        let b = history(&g, &v[..v.partition_point(|e| e.time < t)], t);
        assert_eq!(
            a.iter().map(|x| x.big).collect::<Vec<_>>(),
            b.iter().map(|x| x.big).collect::<Vec<_>>()
        );
        assert_eq!(ln_ratio(0., 0., 1.), 0.);
        assert!(ln_ratio(4., 1., 4.) > 0.);
    }
}
