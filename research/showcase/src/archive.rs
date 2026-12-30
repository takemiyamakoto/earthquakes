//! Recover archived draws without calling any command which can change an earlier study.
use crate::{
    data::{root, Result},
    frozen::Forests,
    joint::{self, Horizon},
    level::Ledger,
    trial::{self, Seen, Spot},
};
use curved_patches::parallel;
use serde_json::{json, Value};
use std::fs;
pub const PARTS: [&str; 3] = ["lean", "m40 old quiet recent weigh", "m40 old quiet"];
pub const DAYS: [usize; 3] = [1, 7, 30];
pub fn stored<T: serde::de::DeserializeOwned>(name: &str) -> T {
    trial::old(name).unwrap_or_else(|| panic!("Missing archived input {name}"))
}
pub fn spots(h: usize) -> Vec<Vec<Spot>> {
    stored(&format!("spots-{h}-2026"))
}
pub fn seen(name: &str, h: usize, y: usize, n: usize) -> Seen {
    stored(&format!("{name}-{h}-{y}-{n}"))
}
pub fn basefile(h: usize, y: usize) -> std::path::PathBuf {
    root().join(format!(".cache/showcase/v1/trees-{h}-{y}.json"))
}
fn archived(h: usize, y: usize, name: &str, n: usize, far: bool) -> Vec<f64> {
    let (sets, d) = if name == "lean" { (1, 20) } else { (4, 26) };
    let mut sum = vec![];
    for k in 0..sets {
        let extra = if k == 0 {
            String::new()
        } else {
            format!(", trees {}", k * 1000)
        };
        let prefix = if far { "60 from old, exact, " } else { "" };
        let a: Vec<f64> = stored(&format!(
            "{prefix}four forests, {d} features-{name}{extra}-{h}-{y}-{n}"
        ));
        sum.resize(a.len(), 0.);
        for (s, a) in sum.iter_mut().zip(a) {
            *s += a / sets as f64
        }
    }
    sum
}
pub fn reproduce(h: usize) -> Result<()> {
    let published: Value = serde_json::from_slice(&fs::read(
        root().join(format!("research/soon/results/{h}.json")),
    )?)?;
    let draw = spots(h);
    let mut reports = vec![];
    let logs: Vec<Vec<Vec<Vec<f64>>>> = if h == 30 {
        PARTS[1..]
            .iter()
            .map(|name| {
                stored(&format!(
                    "60 from old, exact at 30, joint, 16 forests-{name}-2026"
                ))
            })
            .collect()
    } else {
        vec![]
    };
    let mut prior: [Vec<(f64, [f64; 2])>; 2] = Default::default();
    for (period, range) in [
        ("2000-2013", 4..11),
        ("2014-2025", 11..17),
        ("2026", 17..18),
    ] {
        let mut sums = [[[0.; 2]; 4]; 2];
        let mut hits = 0;
        for b in range {
            let s = &draw[b];
            let y = 1992 + b * 2;
            let n = s.len();
            let more: Vec<(usize, f64, f64)> = stored(&format!("60 from old, cells-{h}-{y}"));
            let live: Vec<[f64; 2]> = stored(&format!("60 from old, live-{h}-{y}"));
            let pred: Vec<_> = parallel::map(&[0, 1, 2], |&p| {
                let name = PARTS[p];
                if h == 30 && p > 0 {
                    let mut a = seen(name, h, y, n).count;
                    let far: crate::dense::Far =
                        stored(&format!("60 from old, exact-{name}-{h}-{y}"));
                    a.extend(far.count);
                    let log = &logs[p - 1][2][b - 4];
                    assert_eq!(log.len(), a.len());
                    a.iter()
                        .zip(log)
                        .map(|(v, l)| v * l.exp())
                        .collect::<Vec<f64>>()
                } else {
                    [
                        archived(h, y, name, n, false),
                        archived(h, y, name, n, true),
                    ]
                    .concat()
                }
            });
            let rate = |i: usize| [pred[0][i], 0.5 * (pred[1][i] + pred[2][i])];
            let ledgers: [Ledger; 2] = std::array::from_fn(|k| {
                prior[k].extend(s.iter().enumerate().map(|(i, u)| {
                    (
                        u.issue + h as f64,
                        [u.event.is_some() as u8 as f64, u.mass * rate(i)[k]],
                    )
                }));
                Ledger::new(prior[k].clone())
            });
            for i in 0..n + more.len() {
                let (t, w, hit, live) = if i < n {
                    let u = &s[i];
                    (u.issue, u.mass, u.event.is_some(), [u.live, u.folded])
                } else {
                    (more[i - n].1, more[i - n].2, false, live[i - n])
                };
                let mut r = rate(i);
                for k in 0..2 {
                    let [got, due] = ledgers[k].between(t - 365., t);
                    r[k] *= (300. + got) / (300. + due);
                }
                hits += usize::from(hit);
                for (k, c) in [live[0], live[1], r[0], r[1]].into_iter().enumerate() {
                    if hit {
                        for both in &mut sums {
                            both[k][0] += c.ln()
                        }
                    } else {
                        sums[usize::from(i >= n)][k][1] += w * c
                    }
                }
            }
        }
        for (draw, scores) in ["scored cells", "new cells"].iter().zip(sums) {
            let doc = &published[draw][period];
            assert_eq!(hits as u64, doc["recorded"].as_u64().unwrap());
            let mut report = json!({"period":period,"draw":draw,"recorded":hits});
            for (k, name) in ["live etas", "live folded", "next.md", "design"]
                .iter()
                .enumerate()
            {
                let [log, due] = scores[k];
                let gain = (log - due - scores[0][0] + scores[0][1]) / hits as f64;
                assert!((doc["expected"][name].as_f64().unwrap() - due).abs() < 1e-5);
                if k > 0 {
                    assert!(
                        (doc[format!("{name} over live etas")]["gain"]
                            .as_f64()
                            .unwrap()
                            - gain)
                            .abs()
                            < 1e-8
                    );
                }
                report[name] = json!({"score":log-due,"expected":due,"vsEtas":gain});
            }
            println!(
                "{h} {period} {draw} {hits} Soon - Next {:.7}",
                (scores[3][0] - scores[3][1] - scores[2][0] + scores[2][1]) / hits as f64
            );
            reports.push(report);
        }
    }
    fs::write(
        root().join(format!("research/showcase/results/archive-{h}.json")),
        serde_json::to_string_pretty(&reports)? + "\n",
    )?;
    Ok(())
}

// Fit exactly the trees used for each past forecast. No parameter is estimated
// from the window the trees are intended to predict.
pub fn trees(through: usize) -> Result<()> {
    let draws = DAYS.map(spots);
    let years: Vec<_> = (1996..=through).step_by(2).collect();
    let rows: Vec<Vec<Horizon>> = PARTS
        .iter()
        .map(|&name| {
            DAYS.into_iter()
                .zip(&draws)
                .map(|(days, ss)| {
                    let rows = parallel::map(&years[..years.len() - 1], |&y| {
                        let s = &ss[(y - 1992) / 2];
                        let v = seen(name, days, y, s.len());
                        trial::rows(s, &v.count, &v.features)
                    });
                    Horizon {
                        days: days as f64,
                        rows,
                        also: vec![],
                    }
                })
                .collect()
        })
        .collect();
    for &year in &years[2..] {
        let o = (year - 1996) / 2;
        for (which, h) in DAYS.into_iter().enumerate() {
            let path = basefile(h, year);
            if path.is_file() {
                continue;
            }
            let t = std::time::Instant::now();
            let jobs: Vec<_> = (0..9).filter(|&k| h != 30 || k == 0).collect();
            let plain = parallel::map(&jobs, |&k| {
                let (p, n, seed) = if k == 0 {
                    (0, 20, 0)
                } else {
                    (1 + (k - 1) / 4, 26, 1000 * ((k - 1) % 4) as u64)
                };
                let f = trial::Fitted::new(trial::Way::Trees(n, 4), &rows[p][which].rows, o, seed);
                let trial::Fitted::Trees(g) = f else {
                    unreachable!()
                };
                g
            });
            let mut it = plain.into_iter();
            let mut sets = vec![Forests::Own(vec![it.next().unwrap()])];
            for p in 1..3 {
                sets.push(if h == 30 {
                    let trials: Vec<joint::Trial> = years[1..o]
                        .iter()
                        .map(|y| stored(&format!("joint trials-{}-30-{y}-2026", PARTS[p])))
                        .collect();
                    Forests::Joint(joint::groves(&rows[p], 2, o, &trials))
                } else {
                    Forests::Own(it.by_ref().take(4).collect())
                });
            }
            let tmp = path.with_extension("tmp");
            fs::write(&tmp, serde_json::to_vec(&sets)?)?;
            fs::rename(tmp, path)?;
            eprintln!("Trees {year} {h} days {:.1}s", t.elapsed().as_secs_f64());
        }
    }
    Ok(())
}
pub fn expected(h: usize, y: usize, n: usize) -> Vec<[f64; 2]> {
    let pred = PARTS.map(|name| {
        if h != 30 || name == "lean" {
            return archived(h, y, name, n, false);
        }
        let logs: Vec<Vec<Vec<f64>>> = stored(&format!(
            "60 from old, exact at 30, joint, 16 forests-{name}-2026"
        ));
        let c = seen(name, h, y, n).count;
        c.iter()
            .zip(&logs[2][(y - 2000) / 2])
            .map(|(v, l)| v * l.exp())
            .collect()
    });
    (0..n)
        .map(|i| [pred[0][i], (pred[1][i] + pred[2][i]) / 2.])
        .collect()
}
