//! Change the receiver while keeping the two local ocean harmonics fixed.
//! Only the ignored event panel needs these complex responses.
use crate::background::transport;
use crate::coupled::Resolved;
use crate::hankel::{Transfer, Waves};
use crate::receiver::{Fault, Inclusion, Projection};
use crate::subduction::RATIO;
use crate::Event;
use num_complex::Complex64 as C;
use serde_json::{json, Value};

/// The existing catalog projection works in kPa. Export M2 and S2 in Pa.
fn pairs(w: Waves) -> [[f64; 2]; 2] {
    std::array::from_fn(|i| [1000. * w[i].re, 1000. * w[i].im])
}

pub(crate) fn responses<'a>(
    e: &Event,
    host: &Transfer,
    slab: Option<Inclusion>,
    donors: impl IntoIterator<Item = (usize, &'a Event)>,
) -> Value {
    let fault = Fault::new(e, None);
    let mean = fault.waves(host, slab, RATIO, Projection::Catalog);
    // The two planes share signed shear and isotropic pore pressure.
    // Resolve just the difference in normal traction about their mean.
    let offset = |s| {
        let t = slab.map_or(s, |body| body.adjust(s, RATIO));
        Resolved::new(t, e.planes).offset
    };
    let delta = host
        .stress
        .map(|w| C::new(offset(w.map(|v| v.re)), offset(w.map(|v| v.im))));
    let planes = [1., -1.].map(|sign| pairs(std::array::from_fn(|i| mean[i] + sign * delta[i])));
    // Use the full target tensor even outside the slab. The cached scalar
    // shear and layered tracks already encode the target's own orientation.
    let swaps: Vec<_> = donors
        .into_iter()
        .map(|(index, source)| {
            let planes = source.planes.map(|v| transport(v, source.site, e.site));
            let other = Fault::new(&Event { planes, ..*e }, None);
            let w = other.waves(host, slab, RATIO, Projection::Catalog);
            json!({"index":index,"mean":pairs(w)})
        })
        .collect();
    let no_slab = fault.waves(host, None, RATIO, Projection::Catalog);
    json!({"mean":pairs(mean),"planes":planes,"host":pairs(no_slab),"swaps":swaps})
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        coupled::{B, FRICTION},
        crust::Layer,
        slab::Frame,
        tests::example,
    };

    #[test]
    fn plane_offsets_average_out_with_the_same_pressure_in_both_quadratures() {
        let mut e = example(0., 0.);
        e.planes = [[1., 0., 0.], [0., 1., 0.]];
        let mut host = Transfer::default();
        let stress = C::new(-1., 2.);
        let shear = C::new(0.3, -0.9);
        let extra = C::new(0.2, 0.45);
        host.stress[1][0] = stress;
        host.stress[1][3] = shear;
        host.extra[1][1] = extra;
        let surface = Frame {
            id: "test".into(),
            normal: e.planes[0],
            depth_km: 10.,
            rms_km: 0.,
            overlap: false,
        };
        let layers = [Layer {
            shear_gpa: 45.,
            nu: 0.25,
            thickness_km: 100.,
        }];
        for slab in [None, Inclusion::new(Some(&surface), &layers, 15., 0.)] {
            let result = responses(&e, &host, slab, []);
            let transverse = if slab.is_some() {
                -(RATIO - 1.) / 3.
            } else {
                0.
            };
            let shared = shear + extra - FRICTION * B * stress * (1. + 2. * transverse) / 3.;
            let expect = |normal: f64| 1000. * (shared + FRICTION * stress * normal);
            let read = |v: &Value| C::new(v[1][0].as_f64().unwrap(), v[1][1].as_f64().unwrap());
            let a = read(&result["planes"][0]);
            let b = read(&result["planes"][1]);
            assert!((a - expect(1.)).norm() < 1e-9);
            assert!((b - expect(transverse)).norm() < 1e-9);
            assert!(((a + b) * 0.5 - read(&result["mean"])).norm() < 1e-9);
            assert_eq!(result["host"], responses(&e, &host, None, [])["mean"]);
        }
    }

    #[test]
    fn swapping_across_dateline_changes_the_signed_shear_at_the_target() {
        let e = example(0., 179.8);
        let mut donor = example(10., -179.9);
        donor.planes[0] = [0., -1., 0.];
        let mut host = Transfer::default();
        host.stress[0][3] = C::new(2., -1.);
        let result = responses(&e, &host, None, [(37, &donor)]);
        assert_eq!(result["mean"][0], json!([2000., -1000.]));
        assert_eq!(result["swaps"][0]["index"], 37);
        assert_eq!(result["swaps"][0]["mean"][0], json!([-2000., 1000.]));
    }
}
