//! Reproducible experiments. Run `atlas <name>`; see docs/methods.md.
mod antarctica;
mod choice;
mod confirm;
#[allow(dead_code)]
mod data;
mod depths;
mod etas;
#[allow(dead_code)]
mod features;
#[allow(dead_code)]
mod geo;
#[allow(dead_code)]
#[path = "../../../model/src/geometry.rs"]
mod geometry;
#[allow(dead_code)]
mod grid;
mod places;
mod score;
mod sequences;
mod structures;
#[allow(dead_code)]
#[path = "../../../model/src/surface.rs"]
mod surface;
mod synthetic;
mod world;

/// The row type expected by the original hierarchy code in model/src.
#[derive(Clone)]
pub struct Event {
    pub point: [f64; 3],
    #[allow(dead_code)]
    pub depth: f64,
}

fn save(name: &str, value: &serde_json::Value) -> data::Result<()> {
    let path = data::root().join("public/data").join(name);
    std::fs::write(&path, serde_json::to_string(value)? + "\n")?;
    println!("wrote {}", path.display());
    Ok(())
}

fn main() -> data::Result<()> {
    let clock = std::time::Instant::now();
    let name = std::env::args().nth(1).unwrap_or_default();
    match name.as_str() {
        "depths" => {
            let (_, report) = depths::development(&data::catalog()?)?;
            save("depths.json", &report)?;
            println!("{}", serde_json::to_string_pretty(&report)?);
        }
        "places" => save("places.json", &places::study(&data::full()?, 60)?)?,
        "antarctica" => save("antarctica.json", &antarctica::study()?)?,
        "confirm" => {
            let file = std::env::args().nth(2).ok_or("confirm needs the reserved file")?;
            let end = std::env::args().nth(3).and_then(|t| data::timestamp(&t)).ok_or("confirm needs an end time")?;
            save("confirmation.json", &confirm::study(&data::full()?, &file, end)?)?;
        }
        "sequences" => save("sequences.json", &sequences::study(&data::full()?)?)?,
        "structures" => save("structures.json", &structures::study(&data::full()?)?)?,
        "synthetic" => save("synthetic.json", &synthetic::study(60))?,
        _ => return Err("usage: atlas depths | structures | synthetic | places | sequences | antarctica | confirm".into()),
    }
    println!("{:.1} s", clock.elapsed().as_secs_f64());
    Ok(())
}
