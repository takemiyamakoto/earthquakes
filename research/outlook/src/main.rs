//! Where, when and how large: forecasts issued ahead of time.
//!
//! `outlook study` runs the rolling test, then writes the model the website
//! applies to live earthquakes. `outlook past` rebuilds the models that stood
//! before every window, for the 2027 test. See docs/outlook.md.
//!
//! The 2027 test froze the modules under ../atlas. They are read from there
//! and must not be edited for this crate's sake.
#[allow(dead_code)]
#[path = "../../atlas/src/choice.rs"]
mod choice;
#[allow(dead_code)]
#[path = "../../atlas/src/data.rs"]
mod data;
#[allow(dead_code)]
#[path = "../../atlas/src/etas.rs"]
mod etas;
#[allow(dead_code)]
#[path = "../../atlas/src/features.rs"]
mod features;
mod fold;
#[allow(dead_code)]
#[path = "../../atlas/src/geo.rs"]
mod geo;
#[allow(dead_code)]
#[path = "../../../model/src/geometry.rs"]
mod geometry;
#[allow(dead_code)]
#[path = "../../atlas/src/grid.rs"]
mod grid;
mod past;
#[allow(dead_code)]
#[path = "../../atlas/src/places.rs"]
mod places;
mod publish;
mod reference;
#[allow(dead_code)]
#[path = "../../atlas/src/score.rs"]
mod score;
#[allow(dead_code)]
#[path = "../../atlas/src/sequences.rs"]
mod sequences;
mod space;
mod study;
#[allow(dead_code)]
#[path = "../../atlas/src/world.rs"]
mod world;

/// The row type expected by the original hierarchy code in model/src.
#[derive(Clone)]
pub struct Event {
    pub point: [f64; 3],
    #[allow(dead_code)]
    pub depth: f64,
}

fn main() -> data::Result<()> {
    let clock = std::time::Instant::now();
    match std::env::args().nth(1).as_deref() {
        Some("study") => {
            let only: Vec<f64> = std::env::args()
                .skip(2)
                .filter_map(|a| a.parse().ok())
                .collect();
            study::study(&only)?;
        }
        Some("past") => past::past()?,
        _ => return Err("usage: outlook study [days ...] | outlook past".into()),
    }
    println!("{:.1} s", clock.elapsed().as_secs_f64());
    Ok(())
}
