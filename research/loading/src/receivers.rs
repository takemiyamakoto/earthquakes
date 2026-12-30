//! Separate spatial response from the astronomical arguments at each
//! target time. Save per-event values only in the ignored study cache.
use crate::background::mechanism;
use crate::coupled::{shift, FRICTION, STEPS};
use crate::elastic::phases;
use crate::recurrence::similarity;
use crate::{distance, ocean, state, subduction::Model, Error, Event};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::path::Path;

// Cell and depth-band membership are imposed separately by the scorer.
// Use the same transport, signs and thresholds as the recurrence study.
fn similar(a: &Event, b: &Event) -> bool {
    distance(a, b) <= 50.
        && (a.depth - b.depth).abs() <= 25.
        && similarity(mechanism(a, a.site), mechanism(b, a.site)) >= 0.7
}

pub fn export(root: &Path, archive: &[u8]) -> Result<(), Error> {
    let (input, hash) = state::inputs(root)?;
    let events = ocean::history(root, archive)?;
    let model = Model::read(root, &events)?;
    let targets: Vec<_> = input["targets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| state::receiver(&events, r))
        .collect();
    let mut raw = Vec::new();
    for &(e, y) in &targets {
        // The dot product of these two vectors is Re(response × phase)
        // in Pa, including the loading and hydraulic corrections once.
        let [shear, normal, _] = model.state_waves(e);
        let response: Vec<_> = shear
            .into_iter()
            .zip(normal)
            .flat_map(|(s, n)| {
                let c = s + FRICTION * n;
                [c.re, -c.im]
            })
            .collect();
        let times: Vec<Vec<_>> = (0..STEPS)
            .map(|i| {
                phases(shift(e.time, y, i))
                    .into_iter()
                    .flat_map(|v| [v.re, v.im])
                    .collect()
            })
            .collect();
        let matches: Vec<_> = targets
            .iter()
            .enumerate()
            .filter_map(|(i, (other, _))| similar(e, other).then_some(i))
            .collect();
        raw.push(json!({"time":e.time,"response":response,"times":times,"matches":matches}));
    }
    let plan = format!(
        "{:x}",
        Sha256::digest(include_bytes!("../receivers-plan.md"))
    );
    serde_json::to_writer(
        std::io::stdout().lock(),
        &json!({"state_sha256":hash,
        "plan_sha256":plan,"targets":raw}),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::example;

    #[test]
    fn similar_is_local_in_space_and_signed_in_orientation() {
        let a = example(0., 179.9);
        let mut b = example(1., -179.9);
        b.planes.swap(0, 1);
        b.depth = a.depth + 25.;
        assert!(similar(&a, &b) && similar(&b, &a));
        b.depth += 0.01;
        assert!(!similar(&a, &b));
        b.depth = a.depth;
        b.planes[0] = b.planes[0].map(|x| -x);
        assert!(!similar(&a, &b));
        assert!(!similar(&a, &example(1., -179.5)));
    }
}
