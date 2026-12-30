//! Fit past-only models before the next block, then read its issues.
//! Selection has its own command which cannot request a later period.
use crate::{
    archive::DAYS,
    data::{year, Result},
    fit::{self, Fit, Spec, SPECS},
    inputs::Row,
    pack::{self, result, years, Day},
};
use curved_patches::parallel;
use serde_json::{json, Value};
use std::fs;
fn file(h: usize, y: usize, s: Spec) -> std::path::PathBuf {
    result(&format!("rules/{h}/{y}/{}.json", s.name))
}
pub fn fitted(h: usize, y: usize, s: Spec) -> Fit {
    let f: Fit =
        serde_json::from_slice(&fs::read(file(h, y, s)).expect("earlier trained model")).unwrap();
    assert_eq!(f.name, s.name);
    f
}
pub fn predict(f: &Fit, rows: &[Row]) -> Vec<f64> {
    let spec = fit::named(&f.name);
    if spec.shift || spec.shuffle != 0 {
        let mut v = rows.to_vec();
        fit::transform(spec, &mut v);
        return v.iter().map(|r| f.log(&r.x)).collect();
    }
    rows.iter().map(|r| f.log(&r.x)).collect()
}
fn train(h: usize, y: usize, s: Spec, all: &[Row], cut: usize) -> Fit {
    let held;
    let rows = if s.shift || s.shuffle != 0 {
        let mut v = all.to_vec();
        fit::transform(s, &mut v);
        held = v;
        &held[..]
    } else {
        all
    };
    let strength = if y >= 2004 {
        let earlier = fitted(h, y - 2, s);
        assert_eq!(earlier.training_cells, cut);
        fit::tune(&earlier, &rows[cut..])
    } else {
        1.
    };
    let mut f = fit::fit(s, rows);
    f.strength = strength;
    f
}
pub fn run(through: usize, check: bool) -> Result<()> {
    if through > 2012 {
        selection()?;
    }
    for h in DAYS {
        let mut all = vec![];
        let mut cut = 0;
        for y in years(through) {
            if y > 2000 {
                assert!(all
                    .iter()
                    .all(|r: &Row| (r.day as usize + h) as f64 <= year(y as i64)));
                let todo = SPECS
                    .iter()
                    .copied()
                    .filter(|s| check || !file(h, y, *s).exists())
                    .collect::<Vec<_>>();
                let timer = std::time::Instant::now();
                for chunk in todo.chunks(3) {
                    let fits = parallel::map(chunk, |&s| train(h, y, s, &all, cut));
                    for (&s, f) in chunk.iter().zip(fits) {
                        pack::write_file(&file(h, y, s), &f)?;
                    }
                }
                if !todo.is_empty() {
                    eprintln!(
                        "fit {h} / {y} in {:.1}s ({} active cell-issues)",
                        timer.elapsed().as_secs_f64(),
                        all.len()
                    );
                }
            }
            if y < through {
                cut = all.len();
                all.extend(pack::read(h, y, false)?);
            }
        }
    }
    Ok(())
}
fn development(h: usize) -> Result<Value> {
    let mut outcomes = 0;
    let mut score = vec![0.; SPECS.len()];
    let mut changed = 0;
    let mut by_year = vec![];
    for y in years(2012).skip(2) {
        let rows = pack::read(h, y, false)?;
        let ledger: Vec<Day> = serde_json::from_slice(&fs::read(pack::ledger(h, y))?)?;
        let n = ledger.iter().map(|d| d.n).sum::<usize>();
        outcomes += n;
        changed += rows.len();
        let mut part = json!({"start":y,"events":n});
        for (s, total) in SPECS.iter().zip(&mut score) {
            let f = fitted(h, y, *s);
            let v = predict(&f, &rows);
            // The offset and all controls coincide everywhere outside rows.
            let gain = rows
                .iter()
                .zip(v)
                .map(|(r, x)| r.y as f64 * x - r.mu * x.exp_m1())
                .sum::<f64>();
            part[s.name] = json!(gain / n as f64);
            *total += gain;
        }
        by_year.push(part);
    }
    let mut pairs = json!({});
    for (s, total) in SPECS.iter().zip(score) {
        pairs[s.name] = json!(total / outcomes as f64);
    }
    Ok(json!({"days":h,"n":outcomes,"eligible":changed,"gains":pairs,"blocks":by_year}))
}
pub fn select() -> Result<()> {
    let mut dev = vec![];
    for h in DAYS {
        dev.push(development(h)?);
    }
    let gains = &dev[0]["gains"];
    let a = gains["physical"].as_f64().unwrap() - gains["history"].as_f64().unwrap();
    let name = if a > 0.001 { "physical" } else { "history" };
    let result = json!({"chosen":name,"physicalIncrement":a,"development":dev});
    pack::write_file(&pack::result("development.json"), &result)?;
    println!("{}", serde_json::to_string(&result)?);
    Ok(())
}
pub fn selection() -> Result<String> {
    let v: Value = serde_json::from_slice(&fs::read(result("choice.json"))?)?;
    let name = v["chosen"].as_str().ok_or("missing choice")?;
    if !matches!(name, "physical" | "history") {
        return Err("bad choice".into());
    }
    let study: Value = serde_json::from_slice(&fs::read(result("development.json"))?)?;
    assert_eq!(study["chosen"], name);
    let check = std::process::Command::new("python3")
        .args(["research/showcase/lock.py", "check"])
        .status()?;
    if !check.success() {
        return Err("analysis lock changed".into());
    }
    Ok(name.to_string())
}

/// Recompute one full forward fit, including nested validation, without the
/// trained result in memory. Only deserialize the saved rule after comparison.
pub fn benchmark() -> Result<()> {
    let name = selection()?;
    let (h, y) = (1, 2024);
    let spec = fit::named(&name);
    let mut rows = vec![];
    let mut cut = 0;
    for earlier in years(y - 2) {
        cut = rows.len();
        rows.extend(pack::read(h, earlier, false)?);
    }
    let timer = std::time::Instant::now();
    let fresh = train(h, y, spec, &rows, cut);
    let seconds = timer.elapsed().as_secs_f64();
    let path = file(h, y, spec);
    assert!(path.is_file());
    let bytes = fs::metadata(&path)?.len();
    pack::write_file(&path, &fresh)?;
    drop(rows);
    let calibrated = fitted(h, y, spec);
    let test = pack::read(h, y, false)?;
    let timer = std::time::Instant::now();
    let predicted = predict(&calibrated, &test);
    std::hint::black_box(&predicted);
    let applied = timer.elapsed().as_secs_f64();
    let score = predicted
        .iter()
        .zip(&test)
        .map(|(v, r)| r.y as f64 * v - r.mu * v.exp_m1())
        .sum::<f64>();
    let ledger: Vec<Day> = serde_json::from_slice(&fs::read(pack::ledger(h, y))?)?;
    println!(
        "{}",
        json!({"fit":y,"days":h,"model":name,"trainingRows":fresh.training_cells,
        "trainingEvents":fresh.training_events,"trainingSeconds":seconds,
        "predictedRows":test.len(),"issues":ledger.len(),"predictSeconds":applied,
        "scoreDelta":score,"ruleBytes":bytes,"byteIdentical":true})
    );
    Ok(())
}
