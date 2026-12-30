//! Rolling exposure ledger. Cache the optimization inputs separately from
//! the complete grids so candidate fitting never needs to load future rows.
use crate::{
    archive,
    census::{self, CELLS, CHUNK, WIDTH},
    data::{root, year, Result},
    forcing,
    grid::Grid,
    inputs::{Record, Row, X},
    study::last,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{BufWriter, Write},
    path::PathBuf,
};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Day {
    pub t: usize,
    pub ends: usize,
    pub n: usize,
    pub due: [f64; 2],
    pub level: [f64; 2],
    pub occupied: usize,
    pub modeled: usize,
    pub delayed: usize,
}
pub fn cache(name: &str) -> PathBuf {
    root().join(".cache/showcase/v1").join(name)
}
/// For a clean replay, resolve only derived rows and ledgers under a
/// separate, initially empty directory. Never redirect the archived grids.
fn derived(name: &str) -> PathBuf {
    if let Some(tag) = std::env::var_os("SHOWCASE_RECHECK") {
        let tag = tag.to_str().unwrap();
        assert!(!tag.is_empty() && tag.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
        cache("verify").join(tag).join(name)
    } else {
        cache(name)
    }
}
pub fn result(name: &str) -> PathBuf {
    root().join("research/showcase/results").join(name)
}
pub fn write_file(path: &std::path::Path, v: &impl Serialize) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let bytes = serde_json::to_string_pretty(v)? + "\n";
    if path.exists() {
        if fs::read(path)? != bytes.as_bytes() {
            return Err(format!("replay mismatch at {}", path.display()).into());
        }
    } else {
        let temp = path.with_extension("partial");
        fs::write(&temp, bytes)?;
        fs::rename(temp, path)?;
    }
    Ok(())
}
pub fn years(through: usize) -> std::iter::StepBy<std::ops::RangeInclusive<usize>> {
    assert!((2000..=2026).contains(&through) && through.is_multiple_of(2));
    (2000..=through).step_by(2)
}
pub fn schedule(h: usize, y: usize) -> Vec<usize> {
    assert!(archive::DAYS.contains(&h));
    let t = year(y as i64) as usize;
    let end = last().min(year(y as i64 + 2)) as usize;
    (t..=end - h).step_by(h).collect()
}
fn path(h: usize, y: usize, late: bool) -> PathBuf {
    derived(&format!("cells-{h}-{y}-{}.bin", u8::from(late)))
}
fn save_row(w: &mut impl Write, r: &Row) -> Result<()> {
    w.write_all(&r.day.to_le_bytes())?;
    w.write_all(&r.cell.to_le_bytes())?;
    w.write_all(&r.y.to_le_bytes())?;
    w.write_all(&r.mu.to_le_bytes())?;
    for v in r.x.v.iter().chain(&r.x.shifted).chain([&r.x.support]) {
        assert!(v.is_finite());
        w.write_all(&v.to_le_bytes())?;
    }
    Ok(())
}
pub fn read(h: usize, y: usize, late: bool) -> Result<Vec<Row>> {
    let data = fs::read(path(h, y, late))?;
    let mut rows = Vec::with_capacity(data.len() / 100);
    assert!(data.len().is_multiple_of(100));
    for v in data.chunks_exact(100) {
        let day = u16::from_le_bytes(v[..2].try_into()?);
        let cell = u32::from_le_bytes(v[2..6].try_into()?);
        let count = u16::from_le_bytes(v[6..8].try_into()?);
        let mu = f64::from_le_bytes(v[8..16].try_into()?);
        let f = |i: usize| f32::from_le_bytes(v[16 + 4 * i..20 + 4 * i].try_into().unwrap());
        let x = X {
            v: std::array::from_fn(f),
            shifted: std::array::from_fn(|i| f(i + 16)),
            support: f(20),
        };
        assert!(
            day as f64 >= year(y as i64)
                && (day as usize + h) as f64 <= year(y as i64 + 2).min(last())
        );
        assert!(mu > 0. && mu.is_finite() && (cell as usize) < CELLS);
        rows.push(Row {
            day,
            cell,
            y: count,
            mu,
            x,
        });
    }
    Ok(rows)
}
pub fn ledger(h: usize, y: usize) -> PathBuf {
    derived(&format!("ledger-{h}-{y}.json"))
}
fn level(past: &[Day], t: usize) -> [f64; 2] {
    let mut seen = 300.;
    let mut due = [300.; 2];
    for d in past.iter().rev().take_while(|d| d.ends > t - 365) {
        assert!(d.ends <= t);
        seen += d.n as f64;
        for j in 0..2 {
            due[j] += d.due[j];
        }
    }
    due.map(|v| seen / v)
}
pub fn generate(through: usize) -> Result<()> {
    if through > 2012 {
        crate::rolling::selection()?;
    }
    let grid = Grid::new(crate::places::BANDS);
    let events = Record::new(&grid)?;
    let priors = forcing::receivers()?;
    let mut diaries: [Vec<Day>; 3] = Default::default();
    for y in years(through) {
        let t = year(y as i64);
        let mut sites = None;
        for (diary, h) in diaries.iter_mut().zip(archive::DAYS) {
            if ledger(h, y).exists() {
                let block: Vec<Day> = serde_json::from_slice(&fs::read(ledger(h, y))?)?;
                diary.extend(block);
                continue;
            }
            let times = schedule(h, y);
            if !(0..times.len())
                .step_by(CHUNK)
                .all(|i| census::file(h, y, i).is_file())
            {
                return Err(format!("needs full grid {y} / {h}").into());
            }
            if sites.is_none() {
                sites = Some(forcing::sites(&grid, &priors, t)?);
            }
            let sites = sites.as_ref().unwrap();
            let start = diary.len();
            let mut audit = crate::compare::Audit::new(h, y)?;
            let files = [false, true].map(|v| path(h, y, v));
            let mut out: Vec<_> = files
                .iter()
                .map(|p| fs::File::create(p.with_extension("partial")).map(BufWriter::new))
                .collect::<std::io::Result<_>>()?;
            for i in (0..times.len()).step_by(CHUNK) {
                let chunk = census::load(h, y, i)?;
                assert_eq!(chunk.len(), CHUNK.min(times.len() - i));
                for (&issue, values) in times[i..].iter().zip(chunk) {
                    let factors = level(diary, issue);
                    let mut day = Day {
                        t: issue,
                        ends: issue + h,
                        level: factors,
                        ..Day::default()
                    };
                    for v in &values {
                        for j in 0..2 {
                            day.due[j] += v[WIDTH - 2 + j] as f64;
                        }
                    }
                    let mut y = vec![];
                    for (late, w) in out.iter_mut().enumerate() {
                        let a = events.issue(issue as f64, h as f64, late == 1);
                        if late == 0 {
                            y = events.outcomes(&a);
                            audit.issue(issue, &values, &y);
                            day.n = y.iter().map(|v| *v as usize).sum();
                            day.occupied = y.iter().filter(|v| **v > 0).count();
                            day.modeled = a.recent.len();
                        } else {
                            day.delayed = a.recent.len();
                        }
                        for &c in &a.recent {
                            let mu = values[c][4] as f64 * factors[1];
                            let next = values[c][3] as f64 * factors[0];
                            let x = a.features(sites[c], c, mu, next);
                            save_row(
                                w,
                                &Row {
                                    x,
                                    day: issue as u16,
                                    cell: c as u32,
                                    mu,
                                    y: y[c],
                                },
                            )?;
                        }
                    }
                    diary.push(day);
                }
            }
            for (mut w, path) in out.into_iter().zip(files) {
                w.flush()?;
                drop(w);
                fs::rename(path.with_extension("partial"), path)?;
            }
            let block = &diary[start..];
            let observed = block.iter().map(|d| d.n).sum::<usize>();
            audit.finish(h, y)?;
            eprintln!("packed {h} days from {y}: {observed} events");
            write_file(&ledger(h, y), &block)?;
            // Always cross a window boundary via identical JSON decoding.
            diary.truncate(start);
            diary.extend(serde_json::from_slice::<Vec<Day>>(&fs::read(ledger(
                h, y,
            ))?)?);
        }
    }
    Ok(())
}

// A smoke test uses only January 2000, when every correction falls back.
// It leaves no rows, scores or rule files.
pub fn smoke() -> Result<()> {
    let grid = Grid::new(crate::places::BANDS);
    let events = Record::new(&grid)?;
    let priors = forcing::receivers()?;
    let sites = forcing::sites(&grid, &priors, year(2000))?;
    let mut audit = crate::compare::Audit::new(1, 2000)?;
    let mut diary = vec![];
    let mut counts = [0usize; 3];
    for (t, values) in schedule(1, 2000).into_iter().zip(census::load(1, 2000, 0)?) {
        let factors = level(&diary, t);
        let a = events.issue(t as f64, 1., false);
        let y = events.outcomes(&a);
        let n = y.iter().map(|n| *n as usize).sum();
        audit.issue(t, &values, &y);
        let due = std::array::from_fn(|j| values.iter().map(|v| v[3 + j] as f64).sum());
        for &c in &a.recent {
            let x = a.features(
                sites[c],
                c,
                values[c][4] as f64 * factors[1],
                values[c][3] as f64 * factors[0],
            );
            assert!(x.v.iter().all(|v| v.is_finite()));
            assert!(x.support > 0. && x.support <= 1.);
        }
        diary.push(Day {
            t,
            ends: t + 1,
            n,
            due,
            ..Day::default()
        });
        counts[0] += n;
        counts[1] += a.recent.len();
        counts[2] += events.issue(t as f64, 1., true).recent.len();
    }
    assert_eq!(diary.len(), CHUNK);
    println!("First {CHUNK} days. Catalog, supported and perturbed rows {counts:?}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn horizon_purge_and_level() {
        for h in archive::DAYS {
            let mut past = vec![];
            for y in years(2026) {
                for t in schedule(h, y) {
                    assert!(t + h <= year(y as i64 + 2).min(last()) as usize);
                    let f = level(&past, t);
                    assert!((1.0..=2.0).contains(&f[0]));
                    past.push(Day {
                        t,
                        ends: t + h,
                        n: 2,
                        due: [1., 3.],
                        ..Day::default()
                    });
                }
            }
        }
    }
}
