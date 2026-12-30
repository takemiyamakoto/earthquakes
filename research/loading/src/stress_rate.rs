//! Local stress components and derivatives for the existing eleven locations.
//! This file writes an intermediate for the ignored cache only.
use crate::coupled::{shift, FRICTION, STEPS};
use crate::elastic::phases;
use crate::hankel::Waves;
use crate::receiver::Fault;
use crate::subduction::{Model, RATIO};
use crate::{ocean, state, Error};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::Path;

fn pairs(v: Waves) -> [[f64; 2]; 4] {
    v.map(|z| [z.re, z.im])
}

/// Derivative per hour at one absolute UTC time. The calendar control grid
/// is not a time integrator. The derivative can straddle a year boundary.
fn derivative(t: f64, minutes: f64) -> Waves {
    let before = phases(t - minutes / 1440.);
    let after = phases(t + minutes / 1440.);
    std::array::from_fn(|j| (after[j] - before[j]) * (30. / minutes))
}

pub fn export(root: &Path, archive: &[u8]) -> Result<(), Error> {
    let bytes = std::fs::read(root.join(".cache/loading/opposition.json"))?;
    let panel: Value = serde_json::from_slice(&bytes)?;
    let events = ocean::history(root, archive)?;
    let model = Model::read(root, &events)?;
    let mut targets = Vec::new();
    for (index, row) in panel["targets"]
        .as_array()
        .ok_or("missing targets")?
        .iter()
        .enumerate()
    {
        if row["year"].as_i64().ok_or("missing year")? < 1986 {
            continue;
        }
        let (e, year) = state::receiver(&events, row);
        let (host, slab, _, _) = model.history_with_pressure(e, []);
        let fault = Fault::new(e, None);
        let [shear, unclamp, _] = fault.state_waves(&host, slab, RATIO);
        let [_, solid_normal, _] = fault.solid_waves(&host, slab, RATIO);
        let transverse = fault.transverse(&host, slab, RATIO).map(pairs);
        let mut rate = Vec::with_capacity(STEPS);
        let mut check = 0_f64;
        for i in 0..STEPS {
            let t = shift(e.time, year, i);
            let slope = derivative(t, 1.);
            let coarse = derivative(t, 5.);
            let delta = (0..4)
                .map(|j| ((shear[j] + FRICTION * unclamp[j]) * (slope[j] - coarse[j])).re)
                .sum::<f64>();
            check = check.max(delta.abs());
            rate.push(pairs(slope));
        }
        targets.push(
            json!({"index":index,"time":e.time,"shear":pairs(shear),"unclamp":pairs(unclamp),
            "solid_normal":pairs(solid_normal),"transverse":transverse,
            "per_hour":rate,"max_step_difference_pa_h":check}),
        );
    }
    serde_json::to_writer(
        std::io::stdout().lock(),
        &json!({"panel_sha256":format!("{:x}",Sha256::digest(bytes)),
                "friction":FRICTION,"minutes":1,"targets":targets}),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hankel::Transfer;
    use crate::tests::example;
    use num_complex::Complex64 as C;
    use std::f64::consts::PI;

    #[test]
    fn derivative_per_hour_across_calendar_boundary() {
        let t = crate::dates::civil(2000, 1, 1) as f64;
        let midnight = derivative(t, 1.);
        let falling = derivative(t + 3. / 24., 1.);
        assert!((midnight[1] - C::new(0., PI / 6.)).norm() < 1e-5);
        assert!((falling[1] - C::new(-PI / 6., 0.)).norm() < 1e-5);
        assert!(derivative(t - 3. / 24., 1.)[1].re > 0.52);
    }

    #[test]
    fn transverse_shear_respects_both_planes_and_isotropic_pressure() {
        let mut e = example(0., 0.);
        let mut h = Transfer::default();
        h.stress[0] = [C::new(2., 1.); 6];
        h.stress[0][4] = C::new(-3., 1.);
        let project = |e: &crate::Event, h: &Transfer| Fault::new(e, None).transverse(h, None, 1.);
        let first = project(&e, &h);
        assert_eq!(first[0][0], C::new(-2000., -1000.));
        assert_eq!(first[1][0], C::new(-3000., 1000.));
        for i in 0..3 {
            h.stress[0][i] += C::new(290., -1.);
        }
        assert_eq!(project(&e, &h), first);
        e.planes.swap(0, 1);
        assert_eq!(project(&e, &h), [first[1], first[0]]);
        e.planes = e.planes.map(|v| v.map(|x| -x));
        let reversed = project(&e, &h);
        assert_eq!(reversed[0][0], -first[1][0]);
        assert_eq!(reversed[1][0], -first[0][0]);
    }
}
