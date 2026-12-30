// A test module inside a private copy of archive.rs. It does not fit or score.
use super::*;
use crate::{fit, forcing::Site, inputs::Record, metrics::probability, score};
use serde_json::json;

const Y: usize = 2014;

// Recompute the earlier background exposure independently from the prior
// census grids, using only a truncated catalog to form masks and labels.
fn prior(grid: &Grid, prefix: &[Quake], h: usize) -> Vec<[f64; 2]> {
    let mut prior = vec![[0.; 2]; N];
    let mut mask = vec![false; N];
    for b in (2000..Y).step_by(2) {
        let mut block = vec![[0.; 2]; N];
        let days = ledger(h, b);
        census(h, b, &days, |d, mu| {
            assert!(d.t + h <= year(Y as i64) as usize);
            let truth = labels(grid, prefix, d.t, h);
            mask.fill(false);
            let stop = prefix.partition_point(|e| e.time < d.t as f64);
            for e in prefix[..stop].iter().rev() {
                if e.time < (d.t - 7) as f64 {
                    break;
                }
                if e.mag >= 4. {
                    grid.near(e.lat, e.lon, 100., |i, _| mask[i] = true);
                }
            }
            assert_eq!(mask.iter().filter(|v| **v).count(), d.modeled);
            for i in 0..N {
                if !mask[i] {
                    block[i][0] += truth[i] as f64;
                    block[i][1] += mu[i];
                }
            }
        });
        let saved = read("background", h, b);
        assert_eq!(saved.len(), N);
        for i in 0..N {
            assert_eq!(saved[i].cell as usize, i);
            assert_eq!(block[i][0], saved[i].y as f64);
            assert_eq!(block[i][1].to_bits(), saved[i].mu.to_bits());
            prior[i][0] += block[i][0];
            prior[i][1] += block[i][1];
        }
    }
    prior
}

// In the first day's frame, differencing starts from zero. Recover both
// baseline counts, with the same earlier ledger in the original and prefix.
fn offsets(h: usize, first: &Day) -> Vec<[f64; 2]> {
    let path = source(&format!("world-{h}-{Y}-000.zst"));
    let v = Command::new("zstd")
        .args(["-dcq"])
        .arg(path)
        .output()
        .unwrap();
    assert!(v.status.success());
    let n = v.stdout.len() / (N * 5 * 4);
    assert_eq!(n, 24.min(ledger(h, Y).len()));
    (0..N)
        .map(|i| {
            std::array::from_fn(|j| {
                let at = ((j + 3) * N + i) * n * 4;
                let raw = f32::from_le_bytes(v.stdout[at..at + 4].try_into().unwrap());
                raw as f64 * first.level[j]
            })
        })
        .collect()
}

struct Data {
    trigger: Past,
    record: Record,
}
impl Data {
    fn current(&self, t: usize, h: usize, delay: bool, rates: &[[f64; 2]]) -> Vec<Row> {
        let issue = self.record.issue(t as f64, h as f64, delay);
        let truth = self.record.outcomes(&issue);
        let mut rows = Vec::new();
        let mut cells = issue.recent.iter().copied().peekable();
        for i in 0..N {
            let features = self.trigger.features(i, t, h, delay);
            if cells.next_if_eq(&i).is_none() {
                assert_eq!(features, [0.; 10]);
                continue;
            }
            assert!(features[2] > 0.);
            let [next, mu] = rates[i];
            // The unused four tidal fields have no path to these six terms.
            let early = issue.features(Site::default(), i, mu, next);
            let mut x = [0.; 16];
            x[..6].copy_from_slice(&[0, 1, 2, 3, 4, 6].map(|j| early.v[j]));
            x[6..].copy_from_slice(&features);
            rows.push(Row {
                day: t as u32,
                cell: i as u32,
                mu,
                y: truth[i] as u32,
                x,
            });
        }
        assert!(cells.next().is_none());
        rows
    }
}

fn match_inputs(a: &[Row], b: &[Row]) {
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(b) {
        assert_eq!((x.cell, x.day), (y.cell, y.day));
        assert_eq!(x.x.map(f32::to_bits), y.x.map(f32::to_bits));
    }
}

#[test]
fn delete_future() -> Result<()> {
    let t = year(Y as i64) as usize;
    let grid = Grid::new(320);
    let regions = fit::coarse(&grid);
    let mut all = catalog()?;
    all.extend(data::read(".cache/soon/old.csv")?);
    all.extend(data::read(".cache/soon/small.csv")?);
    all.sort_by(|a, b| a.time.total_cmp(&b.time));
    let prefix = &all[..all.partition_point(|p| p.time < t as f64)];
    let recent = &prefix[prefix.partition_point(|e| e.time < year(1990))..];
    let a = Data {
        trigger: Past::new(&grid)?,
        record: Record::new(&grid)?,
    };
    let b = Data {
        trigger: Past::prefix(&grid, recent),
        record: Record::prefix(&grid, recent),
    };
    let mut cases = vec![];
    let mut priors = vec![];
    let methods = (0..18).map(fit::name).collect::<Vec<_>>();
    for h in [1, 7, 30] {
        eprintln!("Rebuilding prior history for {h} day issues");
        let first = ledger(h, Y).remove(0);
        let rates = offsets(h, &first);
        let q = score::conversion(h, Y);
        let truth = labels(&grid, &all, t, h);
        let removed = truth.iter().map(|v| *v as usize).sum::<usize>();
        assert_eq!(removed, first.n);
        assert!(labels(&grid, prefix, t, h).iter().all(|v| *v == 0));
        let earlier = prior(&grid, prefix, h);
        let mut saved = vec![[0.; 2]; N];
        for y in (2000..Y).step_by(2) {
            for (p, r) in saved.iter_mut().zip(read("background", h, y)) {
                p[0] += r.y as f64;
                p[1] += r.mu;
            }
        }
        assert_eq!(earlier, saved);
        let days: usize = (2000..Y).step_by(2).map(|y| ledger(h, y).len()).sum();
        priors.push(json!({
            "days":h,"earlierIssues":days,"earlierCellIssues":days*N,
            "backgroundCellBlocksChecked":N*((Y-2000)/2),"differences":0
        }));
        let bg_full = read("background", h, Y);
        let bg_prefix = background(&grid, prefix, Y, &earlier)?;
        match_inputs(&bg_full, &background(&grid, &all, Y, &saved)?);
        match_inputs(&bg_full, &bg_prefix);
        // Even the completed block's label and exposure fields in the
        // archived table are erased. Neither may change a prediction.
        assert!(bg_full.iter().any(|r| r.y > 0));
        assert!(bg_prefix.iter().all(|r| r.y == 0 && r.mu == 0.));
        let bg = fit::load(h, Y, "background");
        let stable = fit::predict(&bg, &bg_full, &regions, false);
        let original = fit::predict(&bg, &bg_prefix, &regions, false);
        let model = fit::load(h, Y, "active");
        for delayed in [false, true] {
            let full = a.current(t, h, delayed, &rates);
            let cut = b.current(t, h, delayed, &rates);
            let archive = read(if delayed { "delayed" } else { "active" }, h, Y);
            let actual = slice(&archive, t);
            assert_eq!(
                actual.len(),
                if delayed {
                    first.delayed
                } else {
                    first.modeled
                }
            );
            match_inputs(actual, &full);
            match_inputs(&full, &cut);
            assert!(cut.iter().all(|r| r.y == 0));
            for (r, f) in actual.iter().zip(&full) {
                assert_eq!(r.y, f.y);
                assert_eq!(r.mu.to_bits(), f.mu.to_bits());
            }
            let active = fit::predict(&model, actual, &regions, true);
            let reduced = fit::predict(&model, &cut, &regions, true);
            let mut changed = 0;
            let mut j = 0;
            for i in 0..N {
                let (v, w) = if j < actual.len() && actual[j].cell as usize == i {
                    j += 1;
                    (&active[j - 1], &reduced[j - 1])
                } else {
                    (&stable[i], &original[i])
                };
                for k in 0..methods.len() {
                    assert_eq!(v[k].to_bits(), w[k].to_bits());
                    let left = rates[i][1] * v[k].exp();
                    let right = rates[i][1] * w[k].exp();
                    assert_eq!(left.to_bits(), right.to_bits());
                    assert_eq!(
                        probability(left, q).to_bits(),
                        probability(right, q).to_bits()
                    );
                    changed += usize::from(left != rates[i][1]);
                }
            }
            assert!(changed > 0);
            assert_eq!(j, actual.len());
            cases.push(json!({
                "days":h,"delayed":delayed,"removedLabels":removed,
                "active":j,"background":N-j,"gateCells":N,
                "forecastPairs":N*methods.len(),"differentFromSoon":changed,"differences":0
            }));
        }
    }
    let report = json!({
        "issue":format!("{Y}-01-01T00:00:00Z"),
        "scope":"Delete origins at or after issue. Keep archived baseline grids, levels, steady map, prior probability conversion and fitted corrections fixed. Rebuild earlier exposure and both gate variants.",
        "removedOrigins":all.len()-prefix.len(),"methods":methods,
        "featuresPerRow":D,"backgroundVectorsCompared":N*3,
        "prior":priors,"cases":cases
    });
    fs::write(std::env::var("PREFIX_AUDIT")?, serde_json::to_vec(&report)?)?;
    Ok(())
}
