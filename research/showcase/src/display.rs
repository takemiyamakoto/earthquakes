//! Export local views only after choosing dates on the *global* paired score.
//! The site works from a portable static export, with no access to this crate.
use crate::{
    census::{self, CHUNK},
    data::{root, year, Result},
    evaluate, fit,
    inputs::{self, Record},
    pack::{self, Day},
    reference::{Etas, Params},
    rolling, space,
    study::World,
};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs};

type Date = (usize, usize, f64, usize, f64, usize, usize);
fn selected(days: &[Date], new: bool) -> BTreeMap<usize, &'static str> {
    let mut out = BTreeMap::new();
    let mut idx: Vec<_> = days.iter().collect();
    let score = |d: &Date| if new { d.2 } else { d.4 };
    idx.sort_by(|a, b| score(a).total_cmp(&score(b)).then(a.0.cmp(&b.0)));
    for day in days {
        if crate::data::civil(day.6 as i64, 7, 1) == day.0 as i64 {
            out.insert(day.0, "July");
        }
    }
    for (i, label) in [
        (idx.len() - 1, "Gain"),
        (idx.len() / 2, "Middle"),
        (0, "Loss"),
    ] {
        out.insert(idx[i].0, label);
    }
    out
}

fn path() -> std::path::PathBuf {
    pack::cache("frames.json")
}

pub fn run() -> Result<()> {
    let name = rolling::selection()?;
    let days: Vec<Date> = serde_json::from_slice(&fs::read(pack::result("issues-replay-1.json"))?)?;
    assert_eq!(days.len(), (year(2026) - year(2014)) as usize);
    let samples = [selected(&days, false), selected(&days, true)];
    let w = World::new()?;
    let grid = &w.grid;
    let record = Record::new(grid)?;
    let mut out = json!({"names":{"candidate":inputs::TERMS,"Outlook":space::NAMES},"rules":{},
        "samples":{"candidate":[],"Outlook":[]}});
    for y in (2014..=2024).step_by(2) {
        let q = evaluate::cluster(1, y)?;
        let ledger: Vec<Day> = serde_json::from_slice(&fs::read(pack::ledger(1, y))?)?;
        let rows = pack::read(1, y, false)?;
        let fitted = rolling::fitted(1, y, fit::named(&name));
        let start = year(y as i64);
        let fixed = w.maps(start);
        let dir = root().join(format!(".cache/outlook/windows/{y}"));
        let model: Value = serde_json::from_slice(&fs::read(dir.join("outlook-model.json"))?)?;
        let horizon = &model["horizons"][0];
        let eta = Etas::new(&serde_json::from_value::<Params>(
            horizon["parameters"].clone(),
        )?);
        let prints = space::Footprints::new(&w.book, grid, &eta, start, year(y as i64 + 2));
        let surface = census::parse(horizon["surface"].clone())?;
        out["rules"][y.to_string()] = json!({"candidate":fitted,"Outlook":surface});
        for &(t, n, gain, p, folded, r, yr) in days.iter().filter(|d| d.6 == y || d.6 == y + 1) {
            if !samples.iter().any(|s| s.contains_key(&t)) {
                continue;
            }
            let i = t - start as usize;
            let d = &ledger[i];
            assert_eq!(d.t, t);
            let values = census::load(1, y, i / CHUNK * CHUNK)?.swap_remove(i % CHUNK);
            let a = record.issue(t as f64, 1., false);
            let obs = record.outcomes(&a);
            let lo = rows.partition_point(|u| (u.day as usize) < t);
            let hi = rows.partition_point(|u| (u.day as usize) <= t);
            let here = &rows[lo..hi];
            for (k, model, focus, diff) in [(0, "Outlook", r, folded), (1, "candidate", p, gain)] {
                let Some(kind) = samples[k].get(&t) else {
                    continue;
                };
                let [lat, lon] = grid.latlon[focus];
                let mut cells = vec![];
                grid.near(lat, lon, 1230., |c, _| {
                    let [north, east] = grid.latlon[c];
                    let v = values[c];
                    let (base, log, support, features, linear) = if k == 1 {
                        let base = f64::from(v[4]) * d.level[1];
                        if let Ok(j) = here.binary_search_by_key(&(c as u32), |row| row.cell) {
                            let x = &here[j].x;
                            let log = fitted.log(x);
                            let trace = fitted.terms_for(x).iter().sum::<f64>().clamp(-0.8, 0.8);
                            assert!((trace * fitted.strength - log).abs() < 1e-9);
                            (base, log, x.support, json!(x.v), None)
                        } else {
                            (base, 0., 0., Value::Null, None)
                        }
                    } else {
                        let (mu, x) =
                            space::state(&w.book, &prints, grid, &fixed, &eta, 1., (c, t as f64));
                        let log = surface.log(&x);
                        assert_eq!(v[0], mu as f32);
                        assert_eq!(v[1], (mu * log.exp()) as f32);
                        (
                            f64::from(v[0]),
                            log,
                            1.,
                            json!(x.map(|u| u as f32)),
                            Some(v[2]),
                        )
                    };
                    let after = if k == 0 {
                        f64::from(v[1])
                    } else {
                        base * log.exp()
                    };
                    // ID, lat, lon, count, before/after expectation, support, raw inputs, flat fit.
                    cells.push(json!([
                        c,
                        north as f32,
                        east as f32,
                        obs[c],
                        base,
                        after,
                        support,
                        features,
                        linear
                    ]));
                });
                assert!(cells.iter().any(|v| v[0].as_u64() == Some(focus as u64)));
                out["samples"][model]
                    .as_array_mut()
                    .unwrap()
                    .push(json!({"day":t,"year":yr,"fit":y,
                    "kind":kind,"q":q,"events":n,"delta":diff,"focus":focus,"cells":cells}));
            }
        }
        eprintln!("Explained {y} and {}", y + 1);
    }
    fs::write(path(), serde_json::to_vec(&out)?)?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn date_ranking_uses_global_scores() {
        let mut days = vec![];
        for j in 0..5 {
            days.push((
                11000 + j,
                1,
                ((j + 2) % 5) as f64,
                3,
                (4 - j) as f64,
                1,
                2000,
            ));
        }
        assert_eq!(selected(&days, true)[&11002], "Gain");
        assert_eq!(selected(&days, true)[&11000], "Middle");
        assert_eq!(selected(&days, false)[&11004], "Loss");
    }
}
