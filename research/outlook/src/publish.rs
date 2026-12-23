//! Write a model in the form the website reads: small settings as JSON and
//! fixed maps as bytes.
use crate::data::{Quake, Result};
use crate::fold::Surface;
use crate::reference::{Params, M0, MEMORY, PARAMETERS};
use crate::space::{Maps, FIXED, NAMES};
use crate::study::HORIZONS;
use serde_json::{json, Value};
use std::path::Path;

const SIZES: [f64; 7] = [5., 5.5, 6., 6.5, 7., 7.5, 8.];

/// One byte per cell and map, scaled between the map's own limits.
fn pack(maps: &Maps) -> (Vec<u8>, Vec<[f64; 2]>) {
    let (mut bytes, mut ranges) = (vec![], vec![]);
    for m in &maps.fixed {
        let low = m.iter().copied().fold(f64::INFINITY, f64::min);
        let high = m.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let span = (high - low).max(1e-9);
        bytes.extend(m.iter().map(|v| (255. * (v - low) / span).round() as u8));
        ranges.push([low, low + span]);
    }
    (bytes, ranges)
}

/// Share of M5+ earthquakes that reach each size, over the model's memory.
/// Older catalogs list fewer small events, which would inflate the large ones.
fn sizes(past: &[Quake]) -> Vec<Value> {
    let last = past.last().map_or(0., |e| e.time);
    let past = &past[past.partition_point(|e| e.time < last - MEMORY)..];
    SIZES
        .iter()
        .map(|&m| {
            let n = past.iter().filter(|e| e.mag >= m).count();
            json!({"magnitude": m, "share": n as f64 / past.len() as f64, "events": n})
        })
        .collect()
}

/// `past` holds the M5+ earthquakes the model has seen, up to `through`.
pub fn publish(
    folder: &Path,
    through: &str,
    past: &[Quake],
    maps: &Maps,
    fits: &[(Params, Option<Surface>)],
) -> Result<()> {
    let (bytes, ranges) = pack(maps);
    let model = json!({
        "bands": crate::places::BANDS,
        "minimum_magnitude": M0,
        "memory_days": MEMORY,
        "trained_through": through,
        "events": past.len(),
        "features": NAMES,
        "fixed": FIXED,
        "ranges": ranges,
        "parameter_names": PARAMETERS,
        "horizons": HORIZONS.iter().zip(fits).map(|(days, (p, s))| json!({"days": days, "parameters": p, "surface": s})).collect::<Vec<_>>(),
        "sizes": sizes(past),
    });
    std::fs::create_dir_all(folder)?;
    std::fs::write(folder.join("outlook-maps.bin"), bytes)?;
    std::fs::write(
        folder.join("outlook-model.json"),
        serde_json::to_string(&model)? + "\n",
    )?;
    println!("wrote {}/outlook-model.json and its maps", folder.display());
    Ok(())
}
