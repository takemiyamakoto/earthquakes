//! Local-only sequence input. Keep the entire chronological history, including
//! possible parents outside the target cells, depth bands and study years.
use crate::{coupled::STEPS, elastic::phases, ocean, state, Error, Event};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::Path;

/// A common offset in days keeps within-sequence lags intact, even across
/// calendar boundaries. Slot zero is the original centroid time.
fn shifted(t: f64, i: usize) -> f64 {
    let half = STEPS / 2;
    let slot = ((i + half) % STEPS) as i32 - half as i32;
    t + f64::from(slot) * (365.2425 / STEPS as f64)
}

fn clock(t: f64) -> Vec<[f64; 4]> {
    (0..STEPS)
        .map(|i| {
            let [m2, s2, _, _] = phases(shifted(t, i));
            [m2.re, m2.im, s2.re, s2.im]
        })
        .collect()
}

fn history(events: &[Event], rows: &[Value]) -> Result<Value, Error> {
    let mut targets = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        if row["year"].as_i64().ok_or("missing year")? < 1986 {
            continue;
        }
        let (e, _) = state::receiver(events, row);
        // Preserve the exact receiver even when two centroid times coincide.
        let first = events.partition_point(|v| v.time < e.time);
        let offset = events[first..]
            .iter()
            .position(|v| std::ptr::eq(v, e))
            .ok_or("receiver outside history")?;
        targets.push(json!({"index":index, "event":first+offset, "clock":clock(e.time)}));
    }
    // Days since 1970-01-01 UTC, degrees north and east, km down, Mw.
    let catalog: Vec<_> = events
        .iter()
        .map(|e| [e.time, e.lat, e.lon, e.depth, e.mw])
        .collect();
    Ok(json!({"events":catalog, "targets":targets}))
}

pub fn export(root: &Path, archive: &[u8]) -> Result<(), Error> {
    let bytes = std::fs::read(root.join(".cache/loading/opposition.json"))?;
    let panel: Value = serde_json::from_slice(&bytes)?;
    let rows = panel["targets"].as_array().ok_or("missing targets")?;
    let events = ocean::history(root, archive)?;
    let mut output = history(&events, rows)?;
    output["panel_sha256"] = json!(format!("{:x}", Sha256::digest(bytes)));
    serde_json::to_writer(std::io::stdout().lock(), &output)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{dates, tests::example};

    #[test]
    fn retains_earlier_unselected_sources_and_distinct_simultaneous_events() {
        let time = dates::civil(1986, 1, 1) as f64 + 0.25;
        let mut source = example(time - 1., 30.);
        source.mw = 4.8;
        source.depth = 310.;
        let events = [source, example(time, 179.9), example(time, -179.9)];
        let row = json!({"year":1986,"time":time,"lat":0.,"lon":-179.9,"depth":15.,"mw":5.5});
        let v = history(&events, &[json!({"year":1985}), row]).unwrap();
        assert_eq!(v["targets"].as_array().unwrap().len(), 1);
        let target = &v["targets"][0];
        assert_eq!(target["index"], 1);
        assert_eq!(target["event"], 2);
        let [m, s, _, _] = phases(time);
        assert_eq!(target["clock"][0], json!([m.re, m.im, s.re, s.im]));
        assert_eq!(v["events"].as_array().unwrap().len(), 3);
        assert_eq!(v["events"][0], json!([time - 1., 0., 30., 310., 4.8]));
        assert_eq!(v["events"][2], json!([time, 0., -179.9, 15., 5.5]));
    }

    #[test]
    fn common_offsets_preserve_lags_across_a_leap_year_boundary() {
        let t = dates::civil(2001, 1, 1) as f64;
        assert_eq!(clock(t).len(), 127);
        assert_eq!(shifted(t, 0), t);
        assert_eq!(shifted(t, 63), t + 63. * (365.2425 / 127.));
        assert_eq!(shifted(t, 64), t - 63. * (365.2425 / 127.));
        assert_eq!(shifted(t, 126), t - 365.2425 / 127.);
        for i in 0..STEPS {
            assert!((shifted(t + 0.2, i) - shifted(t - 0.1, i) - 0.3).abs() < 1e-10);
        }
    }

    #[test]
    fn missing_year_is_rejected() {
        assert!(history(&[], &[json!({})]).is_err());
    }
}
