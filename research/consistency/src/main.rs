//! Scores the Replication models year by year, for real and shuffled depths.
//! Its modules are read by path and never edited. `shared.in` repeats the
//! types of its main.rs, which modules reached by path cannot import.
#[allow(dead_code)]
#[path = "../../robust/src/activity.rs"]
mod activity;
#[allow(dead_code)]
#[path = "../../partition/src/contrast.rs"]
mod contrast;
#[allow(dead_code)]
#[path = "../../atlas/src/data.rs"]
mod data;
#[allow(dead_code)]
#[path = "../../transfer/src/features.rs"]
mod features;
#[allow(dead_code)]
#[path = "../../atlas/src/geo.rs"]
mod geo;
#[allow(dead_code)]
#[path = "../../partition/src/geometry.rs"]
mod geometry;
#[allow(dead_code)]
#[path = "../../atlas/src/grid.rs"]
mod grid;
#[allow(dead_code)]
#[path = "../../transfer/src/hierarchy.rs"]
mod hierarchy;
#[allow(dead_code)]
#[path = "../../partition/src/inputs.rs"]
mod inputs;
#[allow(dead_code)]
#[path = "../../transfer/src/kernel.rs"]
mod kernel;
#[allow(dead_code)]
#[path = "../../transfer/src/inputs.rs"]
mod legacy;
#[allow(dead_code)]
#[path = "../../conditional/src/learner.rs"]
mod previous;
#[allow(dead_code)]
#[path = "../../transfer/src/sequences.rs"]
mod sequences;
#[allow(dead_code)]
#[path = "../../conditional/src/shape.rs"]
mod shape;
#[allow(dead_code)]
#[path = "../../transfer/src/small.rs"]
mod small;
#[path = "../../replication/src"]
mod frozen {
    use super::*;
    #[allow(dead_code)]
    pub mod active;
    #[allow(dead_code)]
    pub mod maps;
    #[allow(dead_code)]
    pub mod priors;
    #[allow(dead_code)]
    pub mod spatial;
    #[allow(dead_code)]
    pub mod stable;
    #[allow(dead_code)]
    pub mod train;
}
mod walk;

use curved_patches::parallel;
use data::{root, Result};
use frozen::{active, maps, priors, spatial, stable, train};
use grid::Grid;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;

const BANDS: usize = 240;
const ISSUE: i64 = 2024;
const SECOND: i64 = 2004;
const VALIDATE: i64 = 2016;
include!("shared.in");

fn results() -> std::path::PathBuf {
    root().join("research/replication/results")
}

fn main() -> Result<()> {
    walk::run()
}

#[cfg(test)]
mod tests {
    #[test]
    fn shared_types_are_those_of_the_frozen_study() {
        let frozen = include_str!("../../replication/src/main.rs");
        for part in include_str!("shared.in").split("\n\n") {
            assert!(frozen.contains(part.trim()), "{part}");
        }
    }
}
