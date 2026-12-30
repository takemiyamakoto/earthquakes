//! Local-only receiver geometry for the seven-case comparison. Join every
//! possible control first. No phase, target depth or mechanism selects a slab.
use crate::{
    dates, ocean, seven_tides,
    slab::{Frame, Slabs},
    state,
    subduction::Model,
    Error, Event,
};
use curved_patches::{add, dot, scale, sub, V3};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{f64::consts::FRAC_1_SQRT_2, path::Path};

fn acute(a: V3, b: V3) -> f64 {
    dot(a, b).abs().min(1.).acos().to_degrees()
}

/// Up-facing unit normal in the local up, south, east basis. Horizontal
/// planes have no unique strike. Use the right-hand rule elsewhere.
fn attitude([u, s, e]: V3) -> (Option<f64>, f64) {
    let h = s.hypot(e);
    let strike = (h > 1e-12).then(|| s.atan2(e).to_degrees().rem_euclid(360.));
    (strike, h.atan2(u).to_degrees())
}

fn directions(strike: f64, dip: f64) -> (V3, V3) {
    let (s, c) = strike.to_radians().sin_cos();
    let (sd, cd) = dip.to_radians().sin_cos();
    ([0., -c, s], [-sd, cd * s, cd * c])
}

/// Strike, dip and rake in degrees (positive rake towards updip).
/// The second signed plane normal supplies the slip on the first.
fn sdr(normal: V3, slip: V3) -> Option<V3> {
    let sign = if normal[0] < 0. { -1. } else { 1. };
    let (strike, dip) = attitude(scale(normal, sign));
    let strike = strike?;
    let (along, down) = directions(strike, dip);
    let v = scale(slip, sign);
    let rake = (-dot(v, down)).atan2(dot(v, along)).to_degrees();
    Some([strike, dip, rake])
}

pub(crate) fn geometry(e: &Event, frame: Option<&Frame>) -> Value {
    let [a, b] = e.planes;
    let slab = frame.filter(|f| !f.overlap).map(|f| {
        let (strike, dip) = attitude(f.normal);
        let down_dip = strike.map(|azimuth| {
            let (_, down) = directions(azimuth, dip);
            // T and P of the orthogonal double couple. Either sign of
            // the P axis gives the same angle with the down-dip line.
            [add(a, b), sub(a, b)].map(|v| acute(scale(v, FRAC_1_SQRT_2), down))
        });
        json!({
            "id": f.id, "depth_km": f.depth_km, "normal": f.normal,
            "strike_deg": strike, "dip_deg": dip, "rms_km": f.rms_km,
            // Both depths are relative to sea level. Positive inward
            // along the local normal, as in receiver::Inclusion.
            "offset_km": (e.depth - f.depth_km) * f.normal[0],
            "angles_deg": e.planes.map(|n| acute(n, f.normal)),
            "down_dip_angles_deg": down_dip
        })
    });
    let (year, month, day) = dates::date(e.time.floor() as i64);
    json!({
        "time": e.time, "date": format!("{year:04}-{month:02}-{day:02}"),
        "free_depth": e.free_depth, "fault": ocean::fault_class(e),
        "plunges": e.plunges, "planes": e.planes, "sdr": [sdr(a,b), sdr(b,a)],
        "overlap": frame.is_some_and(|f| f.overlap), "slab": slab
    })
}

pub fn export(root: &Path, archive: &[u8]) -> Result<(), Error> {
    let bytes = std::fs::read(root.join(".cache/loading/opposition.json"))?;
    let panel: Value = serde_json::from_slice(&bytes)?;
    let rows = panel["targets"].as_array().ok_or("missing targets")?;
    let events = ocean::history(root, archive)?;
    let slabs = Slabs::read(root)?;
    let model = Model::read(root, &events)?;
    let mut selected = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        if row["year"].as_i64().ok_or("missing year")? < 1986 {
            continue;
        }
        let (e, _) = state::receiver(&events, row);
        selected.push((index, row["cell"].as_u64().ok_or("missing cell")?, e));
    }
    let mut targets = Vec::new();
    for &(index, cell, e) in &selected {
        let mut target = geometry(e, slabs.at(e.lat, e.lon).as_ref());
        target["index"] = json!(index);
        target["tides"] = if e.depth > 70. {
            let (host, slab, _, _) = model.history_with_pressure(e, []);
            let donors = selected.iter().filter_map(|&(j, c, other)| {
                (j != index && c == cell && other.depth > 70.).then_some((j, other))
            });
            seven_tides::responses(e, &host, slab, donors)
        } else {
            Value::Null
        };
        targets.push(target);
    }
    serde_json::to_writer(
        std::io::stdout().lock(),
        &json!({"panel_sha256":format!("{:x}",Sha256::digest(bytes)), "targets":targets}),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::example;

    #[test]
    fn signed_slip_dip_and_rake() {
        let r = FRAC_1_SQRT_2;
        let n = [r, 0., r]; // east-dipping
        let v = [r, 0., -r];
        assert_eq!(sdr(n, v), Some([0., 45., 90.]));
        assert_eq!(sdr(v, n), Some([180., 45., 90.]));
        assert_eq!(sdr(n, scale(v, -1.)), Some([0., 45., -90.]));
        assert_eq!(sdr(scale(n, -1.), scale(v, -1.)), sdr(n, v));
        let [strike, dip, rake] = sdr([0., 1., 0.], [0., 0., 1.]).unwrap();
        assert_eq!([strike, dip], [90., 90.]);
        assert!(rake.abs() < 1e-12);
        assert_eq!(sdr([1., 0., 0.], [0., 0., 1.]), None);
    }

    #[test]
    fn inward_offset_and_axis_alignment_are_independent_of_plane_order() {
        let r = FRAC_1_SQRT_2;
        let mut e = example(dates::civil(2016, 2, 29) as f64, 179.9);
        e.depth = 90.;
        e.planes = [[1., 0., 0.], [0., 0., -1.]];
        let mut f = Frame {
            id: "abc".into(),
            depth_km: 80.,
            normal: [r, 0., r],
            rms_km: 0.,
            overlap: false,
        };
        let out = geometry(&e, Some(&f));
        assert_eq!(out["date"], "2016-02-29");
        assert_eq!(out["slab"]["offset_km"], 10. * r);
        let angles = &out["slab"]["down_dip_angles_deg"];
        assert!(angles[0].as_f64().unwrap() < 1e-5);
        assert!((angles[1].as_f64().unwrap() - 90.).abs() < 1e-12);
        e.planes.swap(0, 1);
        assert_eq!(geometry(&e, Some(&f))["slab"], out["slab"]);
        f.depth_km = 100.;
        f.normal = [1., 0., 0.];
        let flat = &geometry(&e, Some(&f))["slab"];
        assert_eq!(flat["offset_km"], -10.);
        assert_eq!(flat["angles_deg"], json!([90., 0.]));
        assert!(flat["down_dip_angles_deg"].is_null());
        f.overlap = true;
        assert!(geometry(&e, Some(&f))["slab"].is_null());
        assert!(geometry(&e, Some(&f))["overlap"].as_bool().unwrap());
        assert!(geometry(&e, None)["slab"].is_null());
    }
}
