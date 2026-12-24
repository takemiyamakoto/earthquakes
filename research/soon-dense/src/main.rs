//! Experiments toward a better forecast for the first week. See docs/soon.md.
//!
//! This crate began as a copy of ../soon-mix, which scores whole designs against
//! each other (mix.rs). It lets the last stage learn from many more control
//! cells, drawn from the design's own physics (thick.rs).
//!
//! The 2027 tests froze ../atlas and the live model in ../outlook. Their
//! modules are read from there and must not be edited for this crate's sake.
#[allow(dead_code)]
#[path = "../../atlas/src/choice.rs"]
mod choice;
#[allow(dead_code)]
#[path = "../../atlas/src/data.rs"]
mod data;
mod dense;
mod engine;
#[allow(dead_code)]
#[path = "../../atlas/src/etas.rs"]
mod etas;
#[allow(dead_code)]
#[path = "../../atlas/src/features.rs"]
mod features;
#[allow(dead_code)]
#[path = "../../outlook/src/fold.rs"]
mod fold;
mod gap;
#[allow(dead_code)]
#[path = "../../atlas/src/geo.rs"]
mod geo;
#[allow(dead_code)]
#[path = "../../../model/src/geometry.rs"]
mod geometry;
#[allow(dead_code)]
#[path = "../../atlas/src/grid.rs"]
mod grid;

mod learn;
mod level;
mod mix;
#[allow(dead_code)]
#[path = "../../atlas/src/places.rs"]
mod places;
#[allow(dead_code)]
#[path = "../../outlook/src/publish.rs"]
mod publish;
#[allow(dead_code)]
#[path = "../../outlook/src/reference.rs"]
mod reference;
#[allow(dead_code)]
#[path = "../../atlas/src/score.rs"]
mod score;
#[allow(dead_code)]
#[path = "../../atlas/src/sequences.rs"]
mod sequences;
mod sharp;
#[allow(dead_code)]
#[path = "../../outlook/src/space.rs"]
mod space;
#[allow(dead_code)]
#[path = "../../outlook/src/study.rs"]
mod study;
mod thick;
mod trees;
mod trial;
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    trial::run(&args)?;
    println!("{:.1} s", clock.elapsed().as_secs_f64());
    Ok(())
}
