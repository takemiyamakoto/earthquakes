//! Write the frozen first-week forecast (docs/soon.md) in the form that the
//! website reads. It fits nothing.
//!
//! `first-week <folder> <cut> <out> [<end> <issues>]`
//!
//! `folder` holds a forecast saved by `soon freeze`. src/first-week.ts issues it
//! from recent earthquakes, which it needs from `cut` on. What every earlier one
//! had shown by then is worked out here, because that takes decades of history.
//! With `end`, the frozen code also issues forecasts of its own into the folder
//! `issues`, for scripts/check-first-week.mjs to compare.
//!
//! The 2027 tests froze ../soon, ../atlas and ../outlook. Their modules are read
//! from there and must not be edited for this crate's sake.
#[allow(dead_code)]
#[path = "../../atlas/src/choice.rs"]
mod choice;
#[allow(dead_code)]
#[path = "../../atlas/src/data.rs"]
mod data;
#[allow(dead_code)]
#[path = "../../soon/src/dense.rs"]
mod dense;
#[allow(dead_code)]
#[path = "../../soon/src/engine.rs"]
mod engine;
#[allow(dead_code)]
#[path = "../../atlas/src/etas.rs"]
mod etas;
mod export;
#[allow(dead_code)]
#[path = "../../atlas/src/features.rs"]
mod features;
#[allow(dead_code)]
#[path = "../../outlook/src/fold.rs"]
mod fold;
#[allow(dead_code)]
#[path = "../../soon/src/freeze.rs"]
mod freeze;
#[allow(dead_code)]
#[path = "../../soon/src/frozen.rs"]
mod frozen;
#[allow(dead_code)]
#[path = "../../soon/src/gap.rs"]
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
#[allow(dead_code)]
#[path = "../../soon/src/held.rs"]
mod held;
#[allow(dead_code)]
#[path = "../../soon/src/joint.rs"]
mod joint;
#[allow(dead_code)]
#[path = "../../soon/src/learn.rs"]
mod learn;
#[allow(dead_code)]
#[path = "../../soon/src/level.rs"]
mod level;
#[allow(dead_code)]
#[path = "../../soon/src/mix.rs"]
mod mix;
#[allow(dead_code)]
#[path = "../../soon/src/old.rs"]
mod old;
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
#[allow(dead_code)]
#[path = "../../soon/src/sharp.rs"]
mod sharp;
#[allow(dead_code)]
#[path = "../../outlook/src/space.rs"]
mod space;
#[allow(dead_code)]
#[path = "../../outlook/src/study.rs"]
mod study;
#[allow(dead_code)]
#[path = "../../soon/src/trees.rs"]
mod trees;
#[allow(dead_code)]
#[path = "../../soon/src/trial.rs"]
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
    let args: Vec<String> = std::env::args().skip(1).collect();
    export::run(&args)
}
