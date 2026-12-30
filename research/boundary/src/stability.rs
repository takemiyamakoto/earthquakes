//! Replay earlier selection windows for the real assignment only. This
//! diagnostic has no input from the evaluation catalog or effect on fitting.
use super::{Model, Roll, Trial, ISSUE};
use crate::{
    contrast::Contrast,
    cutoff::Cutoff,
    data::{root, Result},
    displacement::Law,
    geometry::Mode,
    Fold,
};
use serde_json::{json, Value};
use std::fs;

#[derive(Default)]
struct Window {
    roll: Roll,
    selected: Option<Model>,
    next: Option<Trial>,
}

impl Window {
    fn step(
        &mut self,
        first: i64,
        issue: i64,
        space: &crate::Space,
        x: &crate::inputs::Matrix,
        groups: &crate::clusters::Groups,
    ) {
        if issue < first + 8 {
            self.roll.advance_from(issue, &space.c, x, groups, first);
            if issue + 2 == first + 8 {
                self.selected = Some(self.roll.calibrated(false));
            }
        } else if issue == first + 8 {
            // The multipliers are already fixed. Take the next forecast
            // from the earlier opposite-half slopes before the online update.
            let m = self.selected.as_ref().unwrap();
            let index = m.parent.selected * 5 + m.local.selected;
            let mut next = m.clone();
            next.trials = vec![Trial::default(); 25];
            self.roll.advance_from(issue, &space.c, x, groups, issue);
            self.roll.held.last().unwrap().evaluate(&mut next, true);
            self.next = Some(next.trials.swap_remove(index));
        }
    }
    fn summary(&self) -> Value {
        let m = self.selected.as_ref().unwrap();
        let i = m.parent.selected * 5 + m.local.selected;
        json!({"original":m.original.index,"clustered":m.clustered.index,
            "joint":m.joint.index,"distance":m.distance.index,"bearing":m.bearing.index,
            "selected":i,"parent":m.parent.factor,"local":m.local.factor,
            "training":m.trials[i],"following":self.next})
    }
}

pub fn run(folds: &[Fold]) -> Result<()> {
    const START: [i64; 4] = [2010, 2012, 2014, 2016];
    let mut windows: [[Window; 2]; 4] = Default::default();
    let mut law = Law::default();
    let mut contrast: [Contrast; 2] = Default::default();
    let mut cutoff: [Cutoff; 2] = Default::default();
    for w in folds {
        assert!(w.issue < ISSUE);
        let (fields, _) = w.prep.evaluate(Mode::Real);
        let (g, a) = w.inputs(&fields, &law);
        for (j, (mut x, space)) in [(g, &w.globe), (a, &w.active)].into_iter().enumerate() {
            let last = x.last_mut().unwrap();
            let previous = contrast[j].clone();
            contrast[j].advance(w.issue, &space.pairs, last);
            previous.transform(w.issue, &space.c, last);
            x.push(cutoff[j].advance(w.issue, &space.c, &x));
            for (pair, first) in windows.iter_mut().zip(START) {
                pair[j].step(first, w.issue, space, &x, &w.groups[j]);
            }
        }
        w.transport.learn(&fields, &mut law);
    }
    let summary:Vec<_>=windows.iter().zip(START).map(|(pair,first)|json!({
        "first":first,"through":first+7,"static":pair[0].summary(),"active":pair[1].summary()
    })).collect();
    let dir = root().join("research/boundary/results");
    fs::create_dir_all(&dir)?;
    let path = dir.join("stability.json");
    let mut bytes = serde_json::to_vec_pretty(&summary)?;
    bytes.push(b'\n');
    if dir.join("freeze.json").exists() {
        if fs::read(path)? != bytes {
            return Err("Earlier selection records differ from freeze".into());
        }
    } else {
        fs::write(path, bytes)?;
    }
    Ok(())
}
