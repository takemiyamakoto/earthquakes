//! Offline experiment. No interaction with the live forecast.
mod archive;
#[allow(dead_code)]
#[path = "../../atlas/src/data.rs"]
mod data;
mod fit;
#[allow(dead_code)]
#[path = "../../atlas/src/geo.rs"]
mod geo;
#[allow(dead_code)]
#[path = "../../atlas/src/grid.rs"]
mod grid;
mod learner;
#[allow(dead_code)]
#[path = "../../showcase/src/metrics.rs"]
mod metrics;
mod score;
mod search;
mod trigger;
use data::Result;
use serde::Serialize;
use std::{fs, path::PathBuf};
fn source(s: &str) -> PathBuf {
    data::root().join(".cache/showcase/v1").join(s)
}
fn cache(s: &str) -> PathBuf {
    data::root().join(".cache/residual/v1").join(s)
}
fn output(s: &str) -> PathBuf {
    data::root().join("research/residual/results").join(s)
}
fn save(p: PathBuf, value: &impl Serialize) -> Result<()> {
    let mut b = serde_json::to_vec(value)?;
    b.push(b'\n');
    fs::create_dir_all(p.parent().unwrap())?;
    if p.exists() {
        assert!(fs::read(&p)? == b, "different result {}", p.display());
    } else {
        let tmp = p.with_extension("pending");
        fs::write(&tmp, b)?;
        fs::rename(tmp, p)?;
    }
    Ok(())
}
fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let h: usize = args[2].parse()?;
    let through: usize = args[3].parse()?;
    assert!([1, 7, 30].contains(&h) && [2012, 2024, 2026].contains(&through));
    if through > 2012 {
        assert!(std::process::Command::new("python3")
            .args(["research/residual/study.py", "check"])
            .status()?
            .success());
    }
    match args[1].as_str() {
        "build" => archive::build(h, through),
        "fit" => fit::run(h, through),
        "score" => score::run(h, through),
        _ => Err("expected build, fit or score".into()),
    }
}
