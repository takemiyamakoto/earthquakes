//! Read previous experiments by path, without changing their sources.
#![allow(dead_code)]

#[path = "../../atlas/src/choice.rs"]
mod choice;
#[allow(dead_code)]
#[path = "../../atlas/src/data.rs"]
mod data;
#[path = "../../soon/src/dense.rs"]
mod dense;
#[path = "../../soon/src/engine.rs"]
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
#[path = "../../soon/src/freeze.rs"]
mod freeze;
#[path = "../../soon/src/frozen.rs"]
mod frozen;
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
#[path = "../../soon/src/held.rs"]
mod held;
#[path = "../../soon/src/joint.rs"]
mod joint;
#[path = "../../soon/src/learn.rs"]
mod learn;
#[path = "../../soon/src/level.rs"]
mod level;
#[path = "../../soon/src/mix.rs"]
mod mix;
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
#[path = "../../soon/src/sharp.rs"]
mod sharp;
#[allow(dead_code)]
#[path = "../../outlook/src/space.rs"]
mod space;
#[allow(dead_code)]
#[path = "../../outlook/src/study.rs"]
mod study;
#[path = "../../soon/src/trees.rs"]
mod trees;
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

mod archive;
mod census;
mod compare;
mod display;
mod evaluate;
mod fit;
mod forcing;
mod inputs;
mod metrics;
mod pack;
mod rolling;
fn main() -> data::Result<()> {
    let a: Vec<_> = std::env::args().collect();
    match a[1].as_str() {
        "reproduce" => archive::reproduce(a[2].parse()?),
        "trees" => archive::trees(a[2].parse()?),
        "smoke-scores" => evaluate::smoke(),
        "smoke" => pack::smoke(),
        "pack" => pack::generate(a[2].parse()?),
        "evaluate" => evaluate::run(&a[2]),
        "train" => rolling::run(a[2].parse()?, a.get(3).is_some_and(|k| k == "check")),
        "benchmark" => rolling::benchmark(),
        "display" => display::run(),
        "select" => rolling::select(),
        "census" => census::run(a[2].parse()?, a[3].parse()?, a[4].parse()?),
        _ => Err("unknown command".into()),
    }
}
