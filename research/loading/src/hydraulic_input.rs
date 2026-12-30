//! Separate mechanical stress and pressure in the fixed eleven-cell panel.
//! Write only to the ignored local cache. Tension is positive in the solid.
//! Pressure is positive in compression. The time convention is exp(+iωt).
use crate::coupled::{B, FRICTION};
use crate::diffusion::{DIFFUSIVITIES, PERIOD_HOURS};
use crate::hankel::Waves;
use crate::receiver::Fault;
use crate::subduction::{Model, RATIO};
use crate::{ocean, state, Error};
use serde_json::json;
use std::path::Path;

const LOWER: [f64; 2] = [0.001, 0.01];

fn pairs(v: Waves) -> [[f64; 2]; 4] {
    v.map(|z| [z.re, z.im])
}

pub fn export(root: &Path, archive: &[u8]) -> Result<(), Error> {
    let (input, hash) = state::inputs(root)?;
    let events = ocean::history(root, archive)?;
    let model = Model::read(root, &events)?;
    let d: Vec<_> = LOWER.into_iter().chain(DIFFUSIVITIES).collect();
    let mut targets = Vec::new();
    for r in input["targets"].as_array().unwrap() {
        let (e, year) = state::receiver(&events, r);
        let (host, slab, solid, lower) = model.history_with_pressure(e, LOWER);
        let fault = Fault::new(e, None);
        let [shear, normal, mean] = fault.solid_waves(&host, slab, RATIO);
        let correction: Vec<_> = lower
            .into_iter()
            .chain(host.extra.map(|wave| wave.map(|c| c / FRICTION)))
            .map(|wave| wave.map(|c| 1000. * c))
            .collect();
        // Independent replay of the prior D=1 model, in both quadratures.
        let [old_shear, old_unclamp, _] = fault.state_waves(&host, slab, RATIO);
        for i in 0..4 {
            let cfs =
                shear[i] + FRICTION * (normal[i] - B * mean[i] + correction[LOWER.len() + 1][i]);
            assert!((cfs - (old_shear[i] + FRICTION * old_unclamp[i])).norm() < 1e-7);
        }
        targets.push(json!({"time":e.time,"year":year,"solid_km":solid,
            "shear_pa":pairs(shear),"normal_pa":pairs(normal),"mean_pa":pairs(mean),
            "correction_pa":correction.into_iter().map(pairs).collect::<Vec<_>>()}));
    }
    serde_json::to_writer(
        std::io::stdout().lock(),
        &json!({
            "state_sha256":hash,"periods_h":PERIOD_HOURS,"diffusivities_m2_s":d,
            "skempton":B,"friction":FRICTION,"targets":targets
        }),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diffusion::{correction_for, skin_km};
    use num_complex::Complex64 as C;

    #[test]
    fn low_d_column_matches_skin_depth_for_each_frequency() {
        for d in LOWER {
            for (i, h) in PERIOD_HOURS.iter().enumerate() {
                let depth = skin_km(d, *h);
                let p = correction_for(0., depth, 0., &[], LOWER);
                let k = usize::from(d == LOWER[1]);
                let expected = C::from_polar((-1_f64).exp(), -1.);
                assert!((p[k][i] - expected).norm() < 1e-12);
                assert!(p[k][i].im < 0.);
                assert_eq!(pairs(p[k])[i], [p[k][i].re, p[k][i].im]);
            }
        }
    }
}
