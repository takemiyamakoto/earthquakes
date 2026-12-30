//! Join local fault orientations to the existing stress-rate sample.
//! Event-level data stay in the ignored loading cache.
use crate::{background::mechanism, ocean, state, Error, Event};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::Path;

fn orientations(events: &[Event], rows: &[Value]) -> Result<Vec<Value>, Error> {
    let mut targets = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        if row["year"].as_i64().ok_or("missing year")? < 1986 {
            continue;
        }
        let (e, _) = state::receiver(events, row);
        // Both unit normals are in local up, south, east. The signed
        // double couple has unit Frobenius norm in [uu, ss, ee, us, ue, se].
        targets.push(json!({
            "index": index, "time": e.time,
            "mechanism": mechanism(e, e.site), "planes": e.planes
        }));
    }
    Ok(targets)
}

pub fn export(root: &Path, archive: &[u8]) -> Result<(), Error> {
    let bytes = std::fs::read(root.join(".cache/loading/opposition.json"))?;
    let panel: Value = serde_json::from_slice(&bytes)?;
    let rows = panel["targets"].as_array().ok_or("missing targets")?;
    let events = ocean::history(root, archive)?;
    let targets = orientations(&events, rows)?;
    serde_json::to_writer(
        std::io::stdout().lock(),
        &json!({"panel_sha256":format!("{:x}",Sha256::digest(bytes)), "targets":targets}),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{dates, tests::example};
    use std::f64::consts::FRAC_1_SQRT_2;

    fn row(e: &Event) -> Value {
        json!({"time":e.time, "year":1986, "lat":e.lat, "lon":e.lon, "mw":e.mw, "depth":e.depth})
    }

    #[test]
    fn preserves_panel_index_and_local_basis() {
        let e = example(dates::civil(1986, 1, 1) as f64, -179.9);
        let out = orientations(&[e], &[json!({"year":1985}), row(&e)]).unwrap();
        assert_eq!(out.len(), 1);
        assert_eq!(out[0]["index"], 1);
        assert_eq!(out[0]["time"], e.time);
        assert_eq!(out[0]["planes"], json!(e.planes));
        assert_eq!(
            out[0]["mechanism"],
            json!([0., 0., 0., FRAC_1_SQRT_2, 0., 0.])
        );
    }

    #[test]
    fn swapping_planes_preserves_double_couple_and_reversing_slip_negates_it() {
        let mut e = example(dates::civil(1986, 7, 1) as f64, 0.);
        e.planes = [[0., 0., 1.], [1., 0., 0.]];
        let tensor = |e| orientations(&[e], &[row(&e)]).unwrap()[0]["mechanism"].clone();
        let original = tensor(e);
        assert_eq!(original, json!([0., 0., 0., 0., FRAC_1_SQRT_2, 0.]));
        e.planes.swap(0, 1);
        assert_eq!(tensor(e), original);
        e.planes[1] = e.planes[1].map(|v| -v);
        assert_eq!(tensor(e), json!([0., 0., 0., 0., -FRAC_1_SQRT_2, 0.]));
    }
}
